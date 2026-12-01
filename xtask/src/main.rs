//! Repo tooling: `cargo xtask login`, `check` and `input`.
//!
//! `login` signs in to adventofcode.com through GitHub, prompting for your
//! credentials and 2FA code on the terminal (see `github.rs`).
//!
//! `login --browser` instead opens a real browser window on a dedicated profile with remote
//! debugging enabled, lets you log in to adventofcode.com however you like
//! (GitHub/Google/Reddit, 2FA, ...), then reads the `session` cookie over
//! WebDriver BiDi (Firefox family) or the Chrome DevTools Protocol (Chromium
//! family), verifies it, and stores it in the repo-root `.env`.

use clap::{Parser, Subcommand};
use serde_json::{Value, json};
use std::{
    error::Error,
    fs,
    io::{self, BufRead, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket, stream::MaybeTlsStream};

mod github;

pub(crate) type Result<T> = std::result::Result<T, Box<dyn Error>>;

const LOGIN_URL: &str = "https://adventofcode.com/auth/login";
pub(crate) const DEFAULT_UA: &str = "advent-of-code xtask (personal use)";

#[derive(Parser)]
#[command(name = "cargo xtask", about = "Advent of Code repo tooling")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Log in to adventofcode.com (via GitHub) and save the session cookie to .env
    Login {
        /// GitHub username or email (default: AOC_GITHUB_USER from .env, else prompt)
        #[arg(long)]
        user: Option<String>,
        /// Log in in a browser window instead (for Google/Reddit/Twitter or
        /// passkey-only 2FA). Optionally name it: firefox | librewolf |
        /// waterfox | chrome | chromium | brave | edge | <flatpak app id>
        #[arg(long, num_args = 0..=1, default_missing_value = "auto", value_name = "NAME")]
        browser: Option<String>,
        /// Skip the browser and paste the cookie value instead
        #[arg(long)]
        paste: bool,
        /// With --browser: give up after this many seconds
        #[arg(long, default_value_t = 600)]
        timeout: u64,
        /// (testing) run the browser headless
        #[arg(long, hide = true)]
        headless: bool,
        /// (testing) plant this cookie value before polling
        #[arg(long, hide = true)]
        test_cookie: Option<String>,
    },
    /// Check whether the saved session cookie still works
    Check,
    /// Print a day's puzzle description (both parts once part 1 is solved)
    Puzzle { year: u32, day: String },
    /// Download a day's input to YEAR/input/NN.txt
    Input {
        year: u32,
        day: String,
        /// Overwrite an existing input file
        #[arg(long)]
        force: bool,
    },
}

fn main() {
    if let Err(e) = run(Cli::parse()) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<()> {
    match cli.cmd {
        Cmd::Login { user, browser, paste, timeout, headless, test_cookie } => {
            let session = if paste {
                read_pasted()?
            } else if let Some(b) = browser {
                let opts = LoginOpts {
                    timeout: Duration::from_secs(timeout),
                    headless,
                    test_cookie,
                };
                browser_login((b != "auto").then_some(b.as_str()), &opts)?
            } else {
                let user = user.or_else(|| env_var("AOC_GITHUB_USER"));
                let (session, user) = github::login(user)?;
                if !user.is_empty() {
                    set_env_var("AOC_GITHUB_USER", &user)?;
                }
                session
            };
            if !session_is_valid(&session)? {
                return Err("adventofcode.com rejected that session cookie".into());
            }
            set_env_var("SESSION", &session)?;
            println!("saved SESSION={} to {}", mask(&session), env_path().display());
            Ok(())
        }
        Cmd::Check => {
            let s = load_session()?;
            if session_is_valid(&s)? {
                println!("SESSION {} is valid", mask(&s));
                Ok(())
            } else {
                Err("SESSION is expired or invalid; run `just login`".into())
            }
        }
        Cmd::Input { year, day, force } => download_input(year, &day, force),
        Cmd::Puzzle { year, day } => print_puzzle(year, &day),
    }
}

// ---------------------------------------------------------------- paths/.env

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn env_path() -> PathBuf {
    repo_root().join(".env")
}

/// From the environment, else the repo-root `.env`.
fn env_var(key: &str) -> Option<String> {
    if let Ok(v) = std::env::var(key)
        && !v.trim().is_empty()
    {
        return Some(v.trim().to_string());
    }
    let text = fs::read_to_string(env_path()).ok()?;
    let prefix = format!("{key}=");
    text.lines()
        .find_map(|l| l.trim().strip_prefix(prefix.as_str()))
        .map(|v| v.trim().trim_matches('"').to_string())
        .filter(|v| !v.is_empty())
}

fn load_session() -> Result<String> {
    env_var("SESSION").ok_or_else(|| "no SESSION in .env; run `just login`".into())
}

fn set_env_var(key: &str, value: &str) -> Result<()> {
    let path = env_path();
    let old = fs::read_to_string(&path).unwrap_or_default();
    let prefix = format!("{key}=");
    let mut lines: Vec<String> = old
        .lines()
        .filter(|l| !l.trim_start().starts_with(&prefix))
        .map(String::from)
        .collect();
    lines.push(format!("{key}={value}"));
    fs::write(&path, lines.join("\n") + "\n")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

fn mask(s: &str) -> String {
    let n = s.len();
    if n <= 8 { "****".into() } else { format!("{}…{}", &s[..4], &s[n - 4..]) }
}

fn read_pasted() -> Result<String> {
    eprint!("paste the value of the adventofcode.com `session` cookie: ");
    io::stderr().flush()?;
    let echo_off = Command::new("stty").arg("-echo").stdin(Stdio::inherit()).status();
    let mut line = String::new();
    let read = io::stdin().lock().read_line(&mut line);
    if matches!(echo_off, Ok(s) if s.success()) {
        let _ = Command::new("stty").arg("echo").stdin(Stdio::inherit()).status();
        eprintln!();
    }
    read?;
    let v = line.trim().trim_start_matches("session=").to_string();
    if v.is_empty() { Err("nothing pasted".into()) } else { Ok(v) }
}

// ---------------------------------------------------------------- http

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(30)))
        .build()
        .into()
}

fn aoc_get(url: &str, session: &str) -> Result<(u16, String)> {
    let ua = std::env::var("AOC_USER_AGENT").unwrap_or_else(|_| DEFAULT_UA.into());
    let mut resp = agent()
        .get(url)
        .header("Cookie", &format!("session={session}"))
        .header("User-Agent", &ua)
        .call()?;
    let status = resp.status().as_u16();
    Ok((status, resp.body_mut().read_to_string()?))
}

/// Any logged-in account can fetch 2015 day 1's input.
fn session_is_valid(session: &str) -> Result<bool> {
    let (status, _) = aoc_get("https://adventofcode.com/2015/day/1/input", session)?;
    Ok(status == 200)
}

fn parse_day(day: &str) -> Result<u32> {
    Ok(day
        .trim_start_matches("day-")
        .parse()
        .ok()
        .filter(|d| (1..=25).contains(d))
        .ok_or("day must be a number from 1 to 25")?)
}

fn print_puzzle(year: u32, day: &str) -> Result<()> {
    let day = parse_day(day)?;
    let url = format!("https://adventofcode.com/{year}/day/{day}");
    let (status, html) = aoc_get(&url, &load_session()?)?;
    if status != 200 {
        return Err(format!("HTTP {status} for {url}").into());
    }
    let doc = scraper::Html::parse_document(&html);
    let article = scraper::Selector::parse("article.day-desc").unwrap();
    let answers = scraper::Selector::parse("main > p").unwrap();
    for a in doc.select(&article) {
        println!("{}\n", html_to_text(a).trim());
    }
    for p in doc.select(&answers) {
        let t: String = p.text().collect();
        if t.starts_with("Your puzzle answer was") {
            println!("{}", t.trim());
        }
    }
    Ok(())
}

/// Plain-text rendering good enough for puzzle descriptions.
fn html_to_text(el: scraper::ElementRef) -> String {
    use scraper::Node;
    let mut out = String::new();
    for child in el.children() {
        match child.value() {
            Node::Text(t) => out.push_str(t),
            Node::Element(e) => {
                let Some(c) = scraper::ElementRef::wrap(child) else { continue };
                match e.name() {
                    "pre" => {
                        out.push_str("\n```\n");
                        out.push_str(&c.text().collect::<String>());
                        out.push_str("```\n");
                    }
                    "h2" => out.push_str(&format!("\n## {}\n", html_to_text(c).trim())),
                    "p" => out.push_str(&format!("\n{}\n", html_to_text(c).trim())),
                    "li" => out.push_str(&format!("- {}\n", html_to_text(c).trim())),
                    "ul" | "ol" => out.push_str(&format!("\n{}", html_to_text(c))),
                    "code" => out.push_str(&format!("`{}`", c.text().collect::<String>())),
                    "em" => out.push_str(&format!("*{}*", html_to_text(c))),
                    _ => out.push_str(&html_to_text(c)),
                }
            }
            _ => {}
        }
    }
    out
}

fn download_input(year: u32, day: &str, force: bool) -> Result<()> {
    let day = parse_day(day)?;
    let dir = repo_root().join(year.to_string()).join("input");
    let path = dir.join(format!("{day:02}.txt"));
    if path.exists() && !force {
        println!("{} already exists (use --force to re-download)", path.display());
        return Ok(());
    }
    let session = load_session()?;
    let url = format!("https://adventofcode.com/{year}/day/{day}/input");
    println!("fetching {url}");
    let (status, body) = aoc_get(&url, &session)?;
    match status {
        200 => {}
        400 | 500 => return Err(format!("HTTP {status}: session expired? run `just login`").into()),
        404 => return Err(format!("HTTP 404: {year} day {day} isn't unlocked yet").into()),
        s => return Err(format!("HTTP {s}: {}", body.trim()).into()),
    }
    fs::create_dir_all(&dir)?;
    fs::write(&path, body)?;
    println!("wrote {}", path.display());
    Ok(())
}

// ---------------------------------------------------------------- browsers

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Firefox,  // WebDriver BiDi
    Chromium, // Chrome DevTools Protocol
}

struct Browser {
    name: &'static str,
    kind: Kind,
    /// program + leading args, e.g. ["flatpak", "run", "org.mozilla.firefox"]
    cmd: Vec<String>,
    profile: PathBuf,
}

/// (name, kind, native binaries, flatpak app id)
const KNOWN: &[(&str, Kind, &[&str], &str)] = &[
    ("firefox", Kind::Firefox, &["firefox"], "org.mozilla.firefox"),
    ("librewolf", Kind::Firefox, &["librewolf"], "io.gitlab.librewolf-community"),
    ("waterfox", Kind::Firefox, &["waterfox"], "net.waterfox.waterfox"),
    ("chromium", Kind::Chromium, &["chromium", "chromium-browser"], "org.chromium.Chromium"),
    ("chrome", Kind::Chromium, &["google-chrome", "google-chrome-stable"], "com.google.Chrome"),
    ("brave", Kind::Chromium, &["brave-browser", "brave"], "com.brave.Browser"),
    ("edge", Kind::Chromium, &["microsoft-edge", "microsoft-edge-stable"], "com.microsoft.Edge"),
    (
        "ungoogled-chromium",
        Kind::Chromium,
        &[],
        "io.github.ungoogled_software.ungoogled_chromium",
    ),
];

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").expect("HOME is set"))
}

fn on_path(bin: &str) -> Option<PathBuf> {
    std::env::var_os("PATH")?
        .to_str()?
        .split(':')
        .map(|d| Path::new(d).join(bin))
        .find(|p| p.is_file())
}

fn flatpak_installed(app: &str) -> bool {
    Command::new("flatpak")
        .args(["info", app])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn find_browser(want: Option<&str>) -> Result<Browser> {
    for &(name, kind, bins, flatpak) in KNOWN {
        if want.is_some_and(|w| w != name && w != flatpak) {
            continue;
        }
        if let Some(bin) = bins.iter().find_map(|b| on_path(b)) {
            let cache = std::env::var_os("XDG_CACHE_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home().join(".cache"));
            return Ok(Browser {
                name,
                kind,
                cmd: vec![bin.to_string_lossy().into()],
                profile: cache.join("aoc-login").join(name),
            });
        }
        if flatpak_installed(flatpak) {
            return Ok(Browser {
                name,
                kind,
                cmd: vec!["flatpak".into(), "run".into(), flatpak.into()],
                // a flatpak can always read/write its own ~/.var/app/<id>
                profile: home().join(".var/app").join(flatpak).join("cache/aoc-login"),
            });
        }
    }
    let names: Vec<_> = KNOWN.iter().map(|k| k.0).collect();
    Err(match want {
        Some(w) => format!("browser `{w}` not found (supported: {})", names.join(", ")),
        None => format!(
            "no supported browser found (supported: {}); use `--paste` instead",
            names.join(", ")
        ),
    }
    .into())
}

struct LoginOpts {
    timeout: Duration,
    headless: bool,
    test_cookie: Option<String>,
}

fn browser_login(want: Option<&str>, opts: &LoginOpts) -> Result<String> {
    let b = find_browser(want)?;
    fs::create_dir_all(&b.profile)?;
    println!("opening {} ({})", b.name, b.cmd.join(" "));
    println!("log in to Advent of Code in the new window; it closes when the cookie is captured.");

    let (mut child, mut rpc) = match b.kind {
        Kind::Firefox => launch_firefox(&b, opts)?,
        Kind::Chromium => launch_chromium(&b, opts)?,
    };
    let result = poll_for_session(&mut rpc, b.kind, opts);
    // close politely so flatpak'd browsers actually exit, then make sure
    let _ = match b.kind {
        Kind::Firefox => rpc.call("browser.close", json!({})),
        Kind::Chromium => rpc.call("Browser.close", json!({})),
    };
    wait_or_kill(&mut child, Duration::from_secs(5));
    result
}

fn spawn(b: &Browser, args: &[String]) -> Result<Child> {
    Ok(Command::new(&b.cmd[0])
        .args(&b.cmd[1..])
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?)
}

fn wait_or_kill(child: &mut Child, grace: Duration) {
    let start = Instant::now();
    while start.elapsed() < grace {
        if let Ok(Some(_)) = child.try_wait() {
            return;
        }
        sleep(Duration::from_millis(100));
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn free_port() -> Result<u16> {
    Ok(TcpListener::bind("127.0.0.1:0")?.local_addr()?.port())
}

/// Retry `f` until it succeeds or `limit` passes.
fn retry<T>(limit: Duration, mut f: impl FnMut() -> Result<T>) -> Result<T> {
    let start = Instant::now();
    loop {
        match f() {
            Ok(v) => return Ok(v),
            Err(e) if start.elapsed() > limit => return Err(e),
            Err(_) => sleep(Duration::from_millis(250)),
        }
    }
}

fn launch_firefox(b: &Browser, opts: &LoginOpts) -> Result<(Child, Rpc)> {
    let port = free_port()?;
    let mut args: Vec<String> = vec![
        "--profile".into(),
        b.profile.to_string_lossy().into(),
        "--no-remote".into(),
        "--new-instance".into(),
        "--remote-debugging-port".into(),
        port.to_string(),
    ];
    if opts.headless {
        args.push("--headless".into());
    }
    args.push(LOGIN_URL.into());
    let child = spawn(b, &args)?;
    let url = format!("ws://127.0.0.1:{port}/session");
    let mut rpc = retry(Duration::from_secs(60), || Rpc::connect(&url))
        .map_err(|e| format!("couldn't reach {}'s WebDriver BiDi port: {e}", b.name))?;
    rpc.call("session.new", json!({ "capabilities": {} }))?;
    Ok((child, rpc))
}

fn launch_chromium(b: &Browser, opts: &LoginOpts) -> Result<(Child, Rpc)> {
    let active = b.profile.join("DevToolsActivePort");
    let _ = fs::remove_file(&active);
    let mut args: Vec<String> = vec![
        format!("--user-data-dir={}", b.profile.display()),
        "--remote-debugging-port=0".into(),
        "--no-first-run".into(),
        "--no-default-browser-check".into(),
        "--new-window".into(),
    ];
    if opts.headless {
        args.push("--headless=new".into());
    }
    args.push(LOGIN_URL.into());
    let child = spawn(b, &args)?;
    // Chromium writes "<port>\n<ws path>" once DevTools is listening.
    let url = retry(Duration::from_secs(60), || {
        let text = fs::read_to_string(&active)?;
        let mut lines = text.lines();
        match (lines.next(), lines.next()) {
            (Some(port), Some(path)) => Ok(format!("ws://127.0.0.1:{port}{path}")),
            _ => Err("DevToolsActivePort incomplete".into()),
        }
    })
    .map_err(|e| format!("{} didn't start its DevTools endpoint: {e}", b.name))?;
    let rpc = retry(Duration::from_secs(10), || Rpc::connect(&url))?;
    Ok((child, rpc))
}

fn poll_for_session(rpc: &mut Rpc, kind: Kind, opts: &LoginOpts) -> Result<String> {
    if let Some(v) = &opts.test_cookie {
        plant_cookie(rpc, kind, v)?;
    }
    let start = Instant::now();
    let mut rejected: Vec<String> = Vec::new();
    while start.elapsed() < opts.timeout {
        let found = match kind {
            Kind::Firefox => {
                let r = rpc.call("storage.getCookies", json!({ "filter": { "name": "session" } }))?;
                cookies(&r, |c| c["value"]["value"].as_str())
            }
            Kind::Chromium => {
                let r = rpc.call("Storage.getCookies", json!({}))?;
                cookies(&r, |c| c["value"].as_str())
            }
        };
        for value in found {
            if rejected.contains(&value) {
                continue;
            }
            if session_is_valid(&value)? {
                return Ok(value);
            }
            eprintln!("found a session cookie but adventofcode.com rejected it; still waiting…");
            rejected.push(value);
        }
        sleep(Duration::from_secs(1));
    }
    Err(format!("timed out after {}s waiting for a login", opts.timeout.as_secs()).into())
}

/// `session` cookies for adventofcode.com from a getCookies result.
fn cookies(result: &Value, value: impl Fn(&Value) -> Option<&str>) -> Vec<String> {
    result["cookies"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["name"] == "session")
        .filter(|c| {
            c["domain"]
                .as_str()
                .is_some_and(|d| d.trim_start_matches('.') == "adventofcode.com")
        })
        .filter_map(|c| value(c).map(String::from))
        .collect()
}

fn plant_cookie(rpc: &mut Rpc, kind: Kind, v: &str) -> Result<()> {
    match kind {
        Kind::Firefox => rpc.call(
            "storage.setCookie",
            json!({ "cookie": { "name": "session", "value": { "type": "string", "value": v },
                    "domain": "adventofcode.com", "path": "/", "secure": true } }),
        )?,
        Kind::Chromium => rpc.call(
            "Storage.setCookies",
            json!({ "cookies": [{ "name": "session", "value": v,
                    "domain": ".adventofcode.com", "path": "/", "secure": true }] }),
        )?,
    };
    Ok(())
}

// ---------------------------------------------------------------- json-rpc over websocket

/// Minimal request/response client; both BiDi and CDP use `{id, method, params}`.
struct Rpc {
    ws: WebSocket<MaybeTlsStream<TcpStream>>,
    next_id: u64,
}

impl Rpc {
    fn connect(url: &str) -> Result<Self> {
        let (ws, _) = tungstenite::connect(url)?;
        Ok(Rpc { ws, next_id: 1 })
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        let id = self.next_id;
        self.next_id += 1;
        let msg = json!({ "id": id, "method": method, "params": params });
        self.ws.send(Message::text(msg.to_string()))?;
        loop {
            let Message::Text(text) = self.ws.read().map_err(|e| {
                format!("lost connection to the browser (was the window closed?): {e}")
            })?
            else {
                continue;
            };
            let v: Value = serde_json::from_str(text.as_str())?;
            if v["id"] != id {
                continue; // an event
            }
            if let Some(err) = v.get("error") {
                let detail = v.get("message").unwrap_or(err);
                return Err(format!("{method} failed: {detail}").into());
            }
            return Ok(v["result"].clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_only_aoc_session_cookies() {
        let r = json!({ "cookies": [
            { "name": "session", "domain": ".adventofcode.com", "value": "a" },
            { "name": "session", "domain": "github.com", "value": "b" },
            { "name": "_ga", "domain": "adventofcode.com", "value": "c" },
            { "name": "session", "domain": "adventofcode.com", "value": "d" },
        ]});
        assert_eq!(cookies(&r, |c| c["value"].as_str()), ["a", "d"]);
    }

    #[test]
    fn masks() {
        assert_eq!(mask("0123456789abcdef"), "0123…cdef");
        assert_eq!(mask("short"), "****");
    }
}
