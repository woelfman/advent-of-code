use glam::IVec2;
use miette::{LabeledSpan, Result, miette};
use tracing::instrument;

/// The map of trees. Positions are `IVec2 { x: column, y: row }` with `y`
/// growing down, signed so callers can step off the edge freely; everything
/// outside the map is ground.
pub struct Forest {
    /// `true` where there is a tree.
    rows: Vec<Vec<bool>>,
}

impl Forest {
    /// Width and height of the map.
    pub fn size(&self) -> IVec2 {
        let width = self.rows.first().map_or(0, Vec::len);
        IVec2::new(width as i32, self.rows.len() as i32)
    }

    /// Whether there is a tree at `p`; `false` off the map.
    pub fn has_tree(&self, p: IVec2) -> bool {
        usize::try_from(p.x)
            .ok()
            .zip(usize::try_from(p.y).ok())
            .and_then(|(x, y)| self.rows.get(y)?.get(x).copied())
            .unwrap_or(false)
    }

    /// Positions of every tree, row by row.
    pub fn trees(&self) -> impl Iterator<Item = IVec2> + '_ {
        self.rows.iter().enumerate().flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &tree)| tree)
                .map(move |(x, _)| IVec2::new(x as i32, y as i32))
        })
    }
}

/// Parse a map of `#` (tree) and `.` (ground). Rows must all be the same
/// width; any other character is reported with a pointer into the input.
#[instrument(level = "debug", skip_all, fields(bytes = input.len()))]
pub fn parse(input: &str) -> Result<Forest> {
    let mut rows = Vec::new();
    let mut offset = 0;
    for line in input.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let line = line.trim_end();
        if line.is_empty() {
            continue;
        }
        let row = line
            .char_indices()
            .map(|(i, c)| match c {
                '#' => Ok(true),
                '.' => Ok(false),
                _ => Err(miette!(
                    labels = vec![LabeledSpan::at(start + i..start + i + c.len_utf8(), "here")],
                    help = "the map only contains trees (#) and ground (.)",
                    "unexpected map character {c:?}",
                )
                .with_source_code(input.to_string())),
            })
            .collect::<Result<Vec<_>>>()?;
        if rows
            .first()
            .is_some_and(|first: &Vec<bool>| first.len() != row.len())
        {
            return Err(miette!(
                labels = vec![LabeledSpan::at(start..start + line.len(), "this row")],
                "row is {} wide, expected {}",
                row.len(),
                rows[0].len(),
            )
            .with_source_code(input.to_string()));
        }
        rows.push(row);
    }
    let forest = Forest { rows };
    tracing::debug!(size = ?forest.size(), trees = forest.trees().count(), "parsed forest");
    Ok(forest)
}
