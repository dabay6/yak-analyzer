//! What narrows a command's list or a tool's answer: a file or folder, a rule, and a range of lines in a
//! file (MCP server spec TOOL-1 to TOOL-4, CLI-1, CLI-2, CHK-5).

use std::path::Path;

use crate::hand_off;
use crate::stop::Stop;

/// What a question is narrowed to; nothing narrows it where nothing is given.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Narrow {
    /// A file or a folder, by its path from the root, with `/` between folders.
    pub path: Option<String>,
    /// A rule's name, as the report names it.
    pub rule: Option<String>,
    /// The first line of a range in the file `path` names.
    pub start_line: Option<usize>,
    /// The last line of that range.
    pub end_line: Option<usize>,
}

impl Narrow {
    /// Checks a narrowing against the root it is about: a path that leaves the root, or holds a `\`, is
    /// refused (spec CHK-5), and so is a range of lines without a path, or with a path that is a folder
    /// (spec TOOL-3). A path is read from the root: a leading `./` is dropped, and `.` or an empty path
    /// is the root itself.
    pub fn checked(mut self, root: &Path) -> Result<Self, Stop> {
        if let Some(path) = &self.path {
            let path = from_root(path);

            refuse_leaving(&path)?;
            self.path = Some(path);
        }

        if self.start_line.is_some() || self.end_line.is_some() {
            let Some(path) = &self.path else {
                return Err(Stop::new(
                    "a range of lines needs the file it is in; name the file with the path",
                ));
            };

            if root.join(path).is_dir() {
                return Err(Stop::new(format!(
                    "`{path}` is a folder, and a range of lines is in a file; name a file, or leave the lines out"
                )));
            }
        }

        Ok(self)
    }

    /// Whether a path from the root is the narrowing's file, or under its folder; every path is, where
    /// no path narrows.
    pub fn holds(&self, path: &str) -> bool {
        self.path.as_deref().is_none_or(|narrowed| within(path, narrowed))
    }

    /// Whether a run of lines in a file is kept: in the narrowing's file or folder, and where a range is
    /// given, in its file with a line in the range (spec TOOL-3).
    pub fn overlaps(&self, path: &str, start_line: usize, end_line: usize) -> bool {
        if self.start_line.is_none() && self.end_line.is_none() {
            return self.holds(path);
        }

        self.path.as_deref() == Some(path)
            && self.start_line.is_none_or(|first| end_line >= first)
            && self.end_line.is_none_or(|last| start_line <= last)
    }

    /// Whether a rule's name is the narrowing's; every rule is, where no rule narrows.
    pub fn takes_rule(&self, rule: &str) -> bool {
        self.rule.as_deref().is_none_or(|narrowed| narrowed == rule)
    }
}

/// Refuses a path that leaves the root it is relative to: one that is absolute, names a drive or steps
/// out with `..`, and one that holds a `\`, which on Windows can do the same (spec CHK-5).
pub fn refuse_leaving(path: &str) -> Result<(), Stop> {
    if path.contains('\\') || hand_off::leaves_its_folder(path) {
        return Err(Stop::new(format!(
            "the path `{path}` leaves the root or holds a `\\`; give it from the root, with `/` between folders"
        )));
    }

    Ok(())
}

/// A path a question names, as the reading writes it from the root, or the refusal of one that leaves
/// the root (spec CHK-5).
pub fn path_from_root(path: &str) -> Result<String, Stop> {
    let path = from_root(path);

    refuse_leaving(&path)?;

    Ok(path)
}

/// A path as the reading writes it, from the root: with no leading `./` or trailing `/`, and `.` for the
/// root itself.
fn from_root(path: &str) -> String {
    let mut rest = path;

    while let Some(after) = rest.strip_prefix("./") {
        rest = after;
    }

    match rest.trim_end_matches('/') {
        "" => ".".to_owned(),
        rest => rest.to_owned(),
    }
}

/// Whether a path is the one given or under it, as a folder; every path is under the root, `.`.
fn within(path: &str, narrowed: &str) -> bool {
    let narrowed = narrowed.trim_end_matches('/');

    narrowed == "." || path == narrowed || path.strip_prefix(narrowed).is_some_and(|rest| rest.starts_with('/'))
}

#[cfg(test)]
mod tests;
