//! Log in to adventofcode.com through GitHub without a browser.
//!
//! Follows the same redirects a browser would, filling in whichever GitHub
//! form comes up (password, 2FA code, emailed device-verification code, OAuth
//! "Authorize" button) with values prompted for on the terminal. Forms are
//! submitted with all of their own fields (CSRF token, timestamps, honeypots)
//! so this doesn't depend on GitHub's exact field list.

use crate::{DEFAULT_UA, Result};
use scraper::{ElementRef, Html, Selector};
use std::io::{self, BufRead, IsTerminal, Write};
use ureq::{Agent, ResponseExt, http::Uri};

const START: &str = "https://adventofcode.com/auth/github";

struct Page {
    uri: Uri,
    status: u16,
    html: String,
}

#[derive(Debug)]
struct Form {
    action: String,
    /// successful controls a browser would submit, in document order
    fields: Vec<(String, String)>,
    /// named `<button>`s / submit inputs: only the clicked one is sent
    buttons: Vec<(String, String)>,
}

impl Form {
    fn has(&self, name: &str) -> bool {
        self.fields.iter().any(|(n, _)| n == name)
    }
    fn set(&mut self, name: &str, value: &str) {
        for (n, v) in &mut self.fields {
            if n == name {
                *v = value.to_string();
            }
        }
    }
    fn otp_field(&self) -> Option<String> {
        self.fields
            .iter()
            .map(|(n, _)| n)
            .find(|n| n.ends_with("otp"))
            .cloned()
    }
}

pub fn login(user: Option<String>) -> Result<(String, String)> {
    let agent: Agent = Agent::config_builder()
        .http_status_as_error(false)
        .user_agent(std::env::var("AOC_USER_AGENT").unwrap_or_else(|_| DEFAULT_UA.into()))
        .build()
        .into();

    let mut page = get(&agent, START)?;
    let mut user = user;
    let mut tried_password = false;
    let mut otp_tries = 0;
    let mut tried_app_2fa = false;

    for _ in 0..15 {
        if page.uri.host() == Some("adventofcode.com") {
            let jar = agent.cookie_jar_lock();
            return match jar.get("adventofcode.com", "/", "session") {
                Some(c) => Ok((c.value().to_string(), user.unwrap_or_default())),
                None => Err(format!(
                    "back on {} but Advent of Code didn't set a session cookie",
                    page.uri
                )
                .into()),
            };
        }
        if page.uri.host() != Some("github.com") {
            return Err(format!("unexpected redirect to {}", page.uri).into());
        }

        let path = page.uri.path().to_string();
        let mut forms = parse_forms(&page.html);

        // 1. username + password
        if let Some(mut form) = take(&mut forms, |f| f.has("login") && f.has("password")) {
            if tried_password {
                let why = flash(&page.html)
                    .unwrap_or_else(|| "GitHub rejected the username or password".into());
                return Err(why.into());
            }
            tried_password = true;
            let u = match user.clone() {
                Some(u) => u,
                None => prompt("GitHub username or email: ")?,
            };
            let pw = read_password()?;
            form.set("login", &u);
            form.set("password", &pw);
            user = Some(u);
            page = submit(&agent, &page.uri, form, None)?;
            continue;
        }

        // 2. any one-time-code form: app_otp (authenticator), sms_otp, otp (emailed device code)
        if let Some(mut form) = take(&mut forms, |f| f.otp_field().is_some()) {
            if otp_tries >= 3 {
                let why = flash(&page.html).unwrap_or_else(|| "code rejected".into());
                return Err(format!("GitHub: {why}").into());
            }
            otp_tries += 1;
            let field = form.otp_field().unwrap();
            let label = match field.as_str() {
                "app_otp" => "authenticator app code: ",
                "sms_otp" => "code GitHub texted you: ",
                _ if path.contains("verified-device") => {
                    "GitHub emailed you a device verification code: "
                }
                _ => "GitHub verification code: ",
            };
            if let Some(why) = flash(&page.html).filter(|_| otp_tries > 1) {
                eprintln!("GitHub: {why}");
            }
            let code = prompt(label)?;
            form.set(&field, code.trim());
            page = submit(&agent, &page.uri, form, None)?;
            continue;
        }

        // 3. 2FA defaulting to passkey / security key / GitHub Mobile: switch to the app-code page
        if path.starts_with("/sessions/two-factor") {
            if !tried_app_2fa {
                tried_app_2fa = true;
                page = get(&agent, "https://github.com/sessions/two-factor/app")?;
                continue;
            }
            return Err("this account's 2FA needs a passkey/security key or GitHub Mobile, \
                        which only a browser can do; use `just login --browser`"
                .into());
        }

        // 4. first-time OAuth consent for the Advent of Code app
        if let Some(form) = take(&mut forms, |f| f.buttons.iter().any(|(n, _)| n == "authorize")) {
            println!("authorizing the Advent of Code app on your GitHub account (first login)");
            let button = form.buttons.iter().find(|(n, _)| n == "authorize").cloned();
            page = submit(&agent, &page.uri, form, button)?;
            continue;
        }

        // 5. "OAuth application authorized" and similar interstitials, which hand
        //    the browser back to Advent of Code via meta refresh / JS / a link
        if let Some(url) = find_callback(&page.html) {
            page = get(&agent, &url)?;
            continue;
        }

        let title = select_text(&page.html, "title").unwrap_or_default();
        let dump = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/login-debug.html");
        let saved = std::fs::write(&dump, &page.html)
            .map(|_| format!("\npage saved to {}", dump.display()))
            .unwrap_or_default();
        let why = flash(&page.html).map(|f| format!(": {f}")).unwrap_or_default();
        return Err(format!(
            "don't know what to do with {} (HTTP {}, \"{}\"){why}; \
             try `just login --browser`{saved}",
            page.uri,
            page.status,
            title.trim()
        )
        .into());
    }
    Err("too many steps; giving up".into())
}

// ---------------------------------------------------------------- http

fn get(agent: &Agent, url: &str) -> Result<Page> {
    page(agent.get(url).call()?)
}

fn submit(agent: &Agent, base: &Uri, form: Form, button: Option<(String, String)>) -> Result<Page> {
    let url = resolve(base, &form.action);
    let mut fields = form.fields;
    fields.extend(button);
    page(agent.post(&url).header("Referer", &base.to_string()).send_form(fields)?)
}

fn page(mut resp: ureq::http::Response<ureq::Body>) -> Result<Page> {
    let uri = resp.get_uri().clone();
    let status = resp.status().as_u16();
    let html = resp.body_mut().read_to_string()?;
    if status == 429 {
        return Err("GitHub is rate limiting; wait a bit and try again".into());
    }
    Ok(Page { uri, status, html })
}

fn resolve(base: &Uri, action: &str) -> String {
    if action.starts_with("http://") || action.starts_with("https://") {
        action.to_string()
    } else if action.starts_with('/') {
        format!("{}://{}{action}", base.scheme_str().unwrap_or("https"), base.host().unwrap_or(""))
    } else if action.is_empty() {
        base.to_string()
    } else {
        let p = base.path();
        let dir = &p[..=p.rfind('/').unwrap_or(0)];
        format!("{}://{}{dir}{action}", base.scheme_str().unwrap_or("https"), base.host().unwrap_or(""))
    }
}

// ---------------------------------------------------------------- html

/// The Advent of Code OAuth callback URL, wherever it appears in the page
/// (meta refresh, `<a href>`, inline JS or JSON), with escapes undone.
fn find_callback(html: &str) -> Option<String> {
    const NEEDLE: &str = "adventofcode.com/auth/github/callback";
    let decode = |s: &str| {
        s.replace("\\/", "/")
            .replace("\\u0026", "&")
            .replace("&amp;", "&")
            .replace("&#x2F;", "/")
            .replace("&#47;", "/")
            .replace("&#x3D;", "=")
            .replace("&#61;", "=")
    };
    let text = decode(html);
    let mut from = 0;
    while let Some(i) = text[from..].find(NEEDLE).map(|i| i + from) {
        from = i + NEEDLE.len();
        let start = text[..i].rfind("https://")?;
        if !text[start..i].chars().all(|c| c.is_ascii_alphanumeric() || ".:/-".contains(c)) {
            continue;
        }
        let end = text[i..]
            .find(|c: char| c.is_whitespace() || "\"'<>`)".contains(c))
            .map_or(text.len(), |e| i + e);
        let url = &text[start..end];
        // only a callback that carries the authorization code is useful
        if url.contains("code=") {
            return Some(url.to_string());
        }
    }
    None
}

fn sel(s: &str) -> Selector {
    Selector::parse(s).expect("valid selector")
}

fn parse_forms(html: &str) -> Vec<Form> {
    let doc = Html::parse_document(html);
    let controls = sel("input, button, textarea, select");
    doc.select(&sel("form"))
        .filter(|f| f.value().attr("method").is_some_and(|m| m.eq_ignore_ascii_case("post")))
        .map(|f| {
            let mut fields = Vec::new();
            let mut buttons = Vec::new();
            for c in f.select(&controls) {
                let el = c.value();
                let Some(name) = el.attr("name") else { continue };
                if el.attr("disabled").is_some() {
                    continue;
                }
                let value = el.attr("value").unwrap_or("").to_string();
                let kind = el.attr("type").unwrap_or("").to_ascii_lowercase();
                match (el.name(), kind.as_str()) {
                    ("button", "" | "submit") | ("input", "submit" | "image") => {
                        buttons.push((name.into(), value))
                    }
                    ("button", _) | ("input", "button" | "reset" | "file") => {}
                    ("input", "checkbox" | "radio") => {
                        if el.attr("checked").is_some() {
                            let v = if value.is_empty() { "on".into() } else { value };
                            fields.push((name.into(), v));
                        }
                    }
                    ("textarea", _) => fields.push((name.into(), text(c))),
                    ("select", _) => {
                        let opt = c
                            .select(&sel("option[selected]"))
                            .next()
                            .or_else(|| c.select(&sel("option")).next());
                        let v = opt.map(|o| o.value().attr("value").map(String::from).unwrap_or_else(|| text(o)));
                        fields.push((name.into(), v.unwrap_or_default()));
                    }
                    _ => fields.push((name.into(), value)),
                }
            }
            Form {
                action: f.value().attr("action").unwrap_or("").to_string(),
                fields,
                buttons,
            }
        })
        .collect()
}

fn take(forms: &mut Vec<Form>, pred: impl Fn(&Form) -> bool) -> Option<Form> {
    let i = forms.iter().position(pred)?;
    Some(forms.swap_remove(i))
}

fn text(e: ElementRef) -> String {
    e.text().collect::<String>()
}

fn select_text(html: &str, selector: &str) -> Option<String> {
    let doc = Html::parse_document(html);
    let t = doc.select(&sel(selector)).next().map(text)?;
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    (!t.is_empty()).then_some(t)
}

/// GitHub's error banner, if any.
fn flash(html: &str) -> Option<String> {
    select_text(html, ".flash-error, .js-flash-alert, .flash.flash-error")
}

// ---------------------------------------------------------------- prompts

fn prompt(label: &str) -> Result<String> {
    if !io::stdin().is_terminal() {
        return Err(format!("need to ask for \"{}\" but stdin isn't a terminal", label.trim_end_matches([':', ' '])).into());
    }
    eprint!("{label}");
    io::stderr().flush()?;
    let mut s = String::new();
    io::stdin().lock().read_line(&mut s)?;
    let s = s.trim().to_string();
    if s.is_empty() { Err("nothing entered".into()) } else { Ok(s) }
}

/// Hidden prompt on the terminal, or the first line of stdin when piped
/// (e.g. `pass show github | just login`).
fn read_password() -> Result<String> {
    let pw = if io::stdin().is_terminal() {
        rpassword::prompt_password("GitHub password: ")?
    } else {
        let mut s = String::new();
        io::stdin().lock().read_line(&mut s)?;
        s
    };
    let pw = pw.trim_end_matches(['\r', '\n']).to_string();
    if pw.is_empty() { Err("empty password".into()) } else { Ok(pw) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOGIN: &str = r#"<form action="/session" method="post">
        <input type="hidden" name="authenticity_token" value="tok">
        <input type="text" name="login"><input type="password" name="password">
        <input type="text" name="required_field_ab" hidden>
        <input type="checkbox" name="remember"><input type="checkbox" name="x" checked>
        <input type="submit" name="commit" value="Sign in"></form>
        <form action="/search" method="get"><input name="q"></form>"#;

    #[test]
    fn parses_post_forms_like_a_browser() {
        let forms = parse_forms(LOGIN);
        assert_eq!(forms.len(), 1);
        let f = &forms[0];
        assert_eq!(f.action, "/session");
        let names: Vec<_> = f.fields.iter().map(|(n, v)| format!("{n}={v}")).collect();
        assert_eq!(names, ["authenticity_token=tok", "login=", "password=", "required_field_ab=", "x=on"]);
        assert_eq!(f.buttons, [("commit".to_string(), "Sign in".to_string())]);
    }

    #[test]
    fn finds_otp_fields() {
        let f = &parse_forms(r#"<form method="post" action="/sessions/two-factor"><input name="app_otp"></form>"#)[0];
        assert_eq!(f.otp_field().as_deref(), Some("app_otp"));
    }

    #[test]
    fn finds_callback_in_interstitials() {
        let want = "https://adventofcode.com/auth/github/callback?code=abc123&state=x";
        for html in [
            r#"<meta http-equiv="refresh" content="0;url=https://adventofcode.com/auth/github/callback?code=abc123&amp;state=x">"#,
            r#"<a href="https://adventofcode.com/auth/github/callback?code=abc123&amp;state=x">continue</a>"#,
            r#"<script>{"redirect":"https:\/\/adventofcode.com\/auth\/github\/callback?code=abc123\u0026state=x"}</script>"#,
            r#"<p>https://adventofcode.com/auth/github/callback (no code)</p><a href='https://adventofcode.com/auth/github/callback?code=abc123&state=x'>"#,
        ] {
            assert_eq!(find_callback(html).as_deref(), Some(want), "{html}");
        }
        assert_eq!(find_callback("<p>redirect_uri=https%3A%2F%2Fadventofcode.com</p>"), None);
    }

    #[test]
    fn resolves_actions() {
        let base: Uri = "https://github.com/sessions/two-factor/app?x=1".parse().unwrap();
        assert_eq!(resolve(&base, "/session"), "https://github.com/session");
        assert_eq!(resolve(&base, "sms"), "https://github.com/sessions/two-factor/sms");
        assert_eq!(resolve(&base, "https://a.b/c"), "https://a.b/c");
    }
}
