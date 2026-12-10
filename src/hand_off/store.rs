//! Reads the hand-off file of format 2, which yak writes for a store: its projects, each with its
//! declarations and the link rules that apply to it, and the readers (yak-graph spec HO-1 to HO-4).
//!
//! The file is checked in format 1's order: that it can be read, its format version, the shape of each
//! field, and each stack's interface version; then each project's declarations and rules, which stop the
//! run naming who states them (yak-graph spec HO-3).

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use super::rules::{self, Rule};
use super::{
    Fault, Format, Stack, absolute_path, folders, format_version, interface_version, loaded, stacks, truncated,
};
use crate::declarations;
use crate::files::{DECLARATION_ENDINGS, SCRIPT_ENDINGS};
use crate::packages::PNPM_LIST;
use crate::stop::Stop;

/// The endings the built-in reader takes besides a script's and a type declaration's, which no reader
/// entry may name (yak-graph spec HO-2).
const PAGE_ENDINGS: [&str; 3] = [".vue", ".mdx", ".html"];

/// The file names the built-in reader takes, as a reader entry's file names are written, which no reader
/// entry's file names may match (yak-graph Python spec HOX-2).
const BUILT_IN_NAMES: [&str; 4] = ["package.json", "tsconfig*.json", "jsconfig.json", PNPM_LIST];

/// The words for what a reader's files supply, in the order the format lists them (yak-graph spec
/// LINK-6).
const SUPPLIES: [(&str, Supply); 4] = [
    ("route", Supply::Route),
    ("call", Supply::Call),
    ("procedure", Supply::Procedure),
    ("package", Supply::Package),
];

/// What the analyzer takes from a hand-off file of format 2.
#[derive(Debug, PartialEq)]
pub struct Store {
    /// The store's name, which answers print.
    pub name: String,
    /// The projects, in the file's order.
    pub projects: Vec<Project>,
    /// The reader programs, in the file's order.
    pub readers: Vec<Reader>,
}

/// One project of the store.
#[derive(Debug, PartialEq)]
pub struct Project {
    /// `<owner>/<repository>`, with `#<label>` after it for a labelled checkout.
    pub id: String,
    /// The folder to read.
    pub root: PathBuf,
    /// The folders yak's detection looked in, each relative to the root; the first is `.`.
    pub folders: Vec<String>,
    /// Whether yak's detection stopped at its limit.
    pub truncated: bool,
    /// The stacks that carry declarations, in the order yak applies them.
    pub stacks: Vec<Stack>,
    /// The link rules that apply to the project.
    pub rules: Vec<Rule>,
}

/// One reader program, or a language that has none on this machine.
#[derive(Debug, PartialEq)]
pub struct Reader {
    /// The reader's name.
    pub name: String,
    /// The reader's version.
    pub version: String,
    /// The extensions of the files it takes, in lower case.
    pub extensions: Vec<String>,
    /// The names of the files it takes besides, each exact or with one `*`, in lower case (yak-graph Python
    /// spec HOX-1).
    pub file_names: Vec<String>,
    /// The runtime it needs, as a person names it.
    pub runtime: String,
    /// The kinds of link end its files supply.
    pub supplies: Vec<Supply>,
    /// How it is started, or why it cannot be.
    pub start: Start,
}

/// A kind of link end a reader's files supply (yak-graph spec LINK-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Supply {
    /// HTTP routes.
    Route,
    /// HTTP calls.
    Call,
    /// Procedure declarations.
    Procedure,
    /// Published packages.
    Package,
}

/// How a reader is started, or why it cannot be (yak-graph spec SKIP-2).
#[derive(Debug, PartialEq)]
pub enum Start {
    /// The program and arguments that start it, and the command a person runs to update it.
    Command {
        /// The program and its arguments.
        command: Vec<String>,
        /// The command that updates the reader.
        update: String,
    },
    /// Why it cannot be started, with the fix where there is one.
    Unavailable {
        /// Why it cannot be started.
        reason: String,
        /// What a person does about it.
        fix: Option<String>,
    },
}

/// A project's rules as written, not yet read: each rule's object, with the pack that states it.
type Written<'d> = Vec<(String, &'d Map<String, Value>)>;

/// A project as its shape was read, with its rules not yet read.
type Listed<'d> = (Project, Written<'d>);

/// Reads and checks the hand-off file of format 2 at the path given.
pub fn read(path: &Path) -> Result<Store, Stop> {
    checked(&loaded(path, "this store")?, &path.display().to_string())
}

/// Checks a parsed hand-off file of format 2, which every line names as `shown`.
fn checked(document: &Value, shown: &str) -> Result<Store, Stop> {
    let shape = |problem: String| {
        Stop::new(format!(
            "the hand-off file {shown} is not format 2: {problem}; yak writes this file, so write it again with \
             yak"
        ))
    };
    let fields = document
        .as_object()
        .ok_or_else(|| shape("the file must hold one object".to_owned()))?;

    format_version(fields, shown, Format::Store).map_err(|stopped| match stopped {
        Fault::Stop(stop) => stop,
        Fault::Shape(problem) => shape(problem),
    })?;

    // The fields are checked in the order the format lists them (yak-graph spec HO-2).
    let name = text(fields, "store").map_err(shape)?;
    let listed = projects(fields).map_err(shape)?;
    let readers = readers(fields).map_err(shape)?;

    distinct(&listed, &readers).map_err(shape)?;

    for (project, _) in &listed {
        for stack in &project.stacks {
            interface_version(stack, shown)?;
        }
    }

    let mut projects = Vec::with_capacity(listed.len());

    for (mut project, written) in listed {
        declarations::check(&project.stacks)?;

        for (index, (pack, rule)) in written.into_iter().enumerate() {
            let rule = rules::read(&pack, rule).map_err(|refusal| {
                Stop::new(format!(
                    "cannot use the rule `rules[{index}]` that the pack `{pack}` states for the project `{}` in \
                     {shown}: {}; {}",
                    project.id,
                    refusal.why,
                    refusal.fix()
                ))
            })?;

            project.rules.push(rule);
        }

        projects.push(project);
    }

    Ok(Store {
        name,
        projects,
        readers,
    })
}

/// The projects, each with an id, a root, the detection's folders, stacks and rules; a field the format
/// does not know is ignored, as at the top (design HAND-2).
fn projects(fields: &Map<String, Value>) -> Result<Vec<Listed<'_>>, String> {
    let listed = fields
        .get("projects")
        .ok_or_else(|| "`projects` is missing".to_owned())?
        .as_array()
        .ok_or_else(|| "`projects` must be a list".to_owned())?;
    let mut projects = Vec::with_capacity(listed.len());

    for (index, project) in listed.iter().enumerate() {
        let within = |problem: String| format!("in `projects[{index}]`, {problem}");
        let project = project
            .as_object()
            .ok_or_else(|| format!("`projects[{index}]` must be an object"))?;
        let id = text(project, "id").map_err(within)?;

        if !is_id(&id) {
            return Err(within(format!(
                "`id` must be `<owner>/<repository>`, with `#<label>` after it for a labelled checkout, and \
                 `{id}` is not"
            )));
        }

        let root = absolute_path(project, "root").map_err(within)?;
        let folders = folders(project).map_err(within)?;
        let truncated = truncated(project).map_err(within)?;
        let stacks = stacks(project).map_err(within)?;
        let written = written_rules(project).map_err(within)?;

        projects.push((
            Project {
                id,
                root,
                folders,
                truncated,
                stacks,
                rules: Vec::new(),
            },
            written,
        ));
    }

    Ok(projects)
}

/// A project's rules, each an object naming the pack that states it; the rest of each is read once the
/// stacks are checked (yak-graph spec HO-3).
fn written_rules(project: &Map<String, Value>) -> Result<Written<'_>, String> {
    project
        .get("rules")
        .ok_or_else(|| "`rules` is missing".to_owned())?
        .as_array()
        .ok_or_else(|| "`rules` must be a list".to_owned())?
        .iter()
        .enumerate()
        .map(|(index, rule)| {
            let rule = rule
                .as_object()
                .ok_or_else(|| format!("`rules[{index}]` must be an object"))?;
            let pack = text(rule, "pack").map_err(|problem| format!("in `rules[{index}]`, {problem}"))?;

            Ok((pack, rule))
        })
        .collect()
}

/// The readers, each with its name, version, extensions, the runtime it needs, what its files supply,
/// and how it is started or why it cannot be (yak-graph spec HO-2, SKIP-2). A field the format does not
/// know is ignored.
fn readers(fields: &Map<String, Value>) -> Result<Vec<Reader>, String> {
    let listed = fields
        .get("readers")
        .ok_or_else(|| "`readers` is missing".to_owned())?
        .as_array()
        .ok_or_else(|| "`readers` must be a list".to_owned())?;
    let mut readers = Vec::with_capacity(listed.len());

    for (index, reader) in listed.iter().enumerate() {
        let within = |problem: String| format!("in `readers[{index}]`, {problem}");
        let reader = reader
            .as_object()
            .ok_or_else(|| format!("`readers[{index}]` must be an object"))?;

        readers.push(Reader {
            name: text(reader, "name").map_err(within)?,
            version: text(reader, "version").map_err(within)?,
            extensions: extensions(reader).map_err(within)?,
            file_names: file_names(reader).map_err(within)?,
            runtime: text(reader, "runtime").map_err(within)?,
            supplies: supplies(reader).map_err(within)?,
            start: start(reader).map_err(within)?,
        });
    }

    Ok(readers)
}

/// A reader's extensions: at least one, each `.` and a name, kept in lower case, none twice.
fn extensions(reader: &Map<String, Value>) -> Result<Vec<String>, String> {
    let listed = reader
        .get("extensions")
        .ok_or_else(|| "`extensions` is missing".to_owned())?
        .as_array()
        .filter(|listed| !listed.is_empty())
        .ok_or_else(|| "`extensions` must be a list of at least one extension".to_owned())?;
    let mut extensions: Vec<String> = Vec::with_capacity(listed.len());

    for (index, extension) in listed.iter().enumerate() {
        let extension = extension
            .as_str()
            .filter(|extension| is_extension(extension))
            .map(str::to_lowercase)
            .ok_or_else(|| {
                format!("`extensions[{index}]` must be an extension: `.` and a name with no `/`, `\\` or space")
            })?;

        if extensions.contains(&extension) {
            return Err(format!("`extensions[{index}]` takes `{extension}` a second time"));
        }

        extensions.push(extension);
    }

    Ok(extensions)
}

/// Whether text is an extension: `.` and a name with no `/`, `\` or white space.
fn is_extension(text: &str) -> bool {
    text.len() > 1 && text.starts_with('.') && !text.contains(['/', '\\']) && !text.chars().any(char::is_whitespace)
}

/// A reader's file names, which it may leave out: each a file's name, or one with a `*` in it, kept in
/// lower case, none twice (yak-graph Python spec HOX-1).
fn file_names(reader: &Map<String, Value>) -> Result<Vec<String>, String> {
    let Some(listed) = reader.get("fileNames") else {
        return Ok(Vec::new());
    };
    let listed = listed
        .as_array()
        .ok_or_else(|| "`fileNames` must be a list of file names".to_owned())?;
    let mut names: Vec<String> = Vec::with_capacity(listed.len());

    for (index, name) in listed.iter().enumerate() {
        let name = name
            .as_str()
            .filter(|name| is_file_name(name))
            .map(str::to_lowercase)
            .ok_or_else(|| {
                format!(
                    "`fileNames[{index}]` must be a file's name with no `/`, `\\`, space, `?` or `[`, and at most \
                     one `*`"
                )
            })?;

        if names.contains(&name) {
            return Err(format!("`fileNames[{index}]` takes `{name}` a second time"));
        }

        names.push(name);
    }

    Ok(names)
}

/// Whether text is a file name a reader entry may give: not empty and not only a `*`, with no `/`, `\`,
/// white space, `?` or `[`, and at most one `*`.
fn is_file_name(text: &str) -> bool {
    !text.is_empty()
        && text != "*"
        && !text.contains(['/', '\\', '?', '['])
        && !text.chars().any(char::is_whitespace)
        && text.matches('*').count() <= 1
}

/// Whether a file's name, in lower case, is one a reader entry's file name gives: the same name, or, for
/// a name with a `*`, one that starts with what is before it and ends with what is after it (yak-graph
/// Python spec HOX-1).
pub fn names_file(given: &str, name: &str) -> bool {
    match given.split_once('*') {
        Some((start, end)) => name.len() >= start.len() + end.len() && name.starts_with(start) && name.ends_with(end),
        None => given == name,
    }
}

/// Whether two file names a reader entry gives could both match one file's name, each in lower case: two
/// exact names that are the same, an exact name the other matches, or two names with a `*` whose starts
/// agree and whose ends agree, one starting or ending the other (yak-graph Python spec HOX-2).
fn overlap(one: &str, other: &str) -> bool {
    match (one.split_once('*'), other.split_once('*')) {
        (None, None) => one == other,
        (None, Some(_)) => names_file(other, one),
        (Some(_), None) => names_file(one, other),
        (Some((one_start, one_end)), Some((other_start, other_end))) => {
            (one_start.starts_with(other_start) || other_start.starts_with(one_start))
                && (one_end.ends_with(other_end) || other_end.ends_with(one_end))
        }
    }
}

/// Whether a file name a reader entry gives could match a file whose name ends with the ending given: an
/// exact name that ends with it, or a name with a `*` whose end ends with it or ends it.
fn ends_with(given: &str, ending: &str) -> bool {
    match given.split_once('*') {
        Some((_, end)) => end.ends_with(ending) || ending.ends_with(end),
        None => given.ends_with(ending),
    }
}

/// What a reader's files supply, each word once.
fn supplies(reader: &Map<String, Value>) -> Result<Vec<Supply>, String> {
    let listed = reader
        .get("supplies")
        .ok_or_else(|| "`supplies` is missing".to_owned())?
        .as_array()
        .ok_or_else(|| "`supplies` must be a list".to_owned())?;
    let mut supplies = Vec::with_capacity(listed.len());

    for (index, word) in listed.iter().enumerate() {
        let word = word.as_str().unwrap_or_default();
        let supply = SUPPLIES
            .iter()
            .find(|(named, _)| *named == word)
            .map(|(_, supply)| *supply)
            .ok_or_else(|| format!("`supplies[{index}]` must be one of `route`, `call`, `procedure` and `package`"))?;

        if supplies.contains(&supply) {
            return Err(format!("`supplies[{index}]` names `{word}` a second time"));
        }

        supplies.push(supply);
    }

    Ok(supplies)
}

/// How a reader is started, with the command that updates it, or why it cannot be (yak-graph spec
/// SKIP-2).
fn start(reader: &Map<String, Value>) -> Result<Start, String> {
    match (reader.get("command"), reader.get("unavailable")) {
        (Some(command), None) => {
            let command = command
                .as_array()
                .filter(|words| !words.is_empty())
                .and_then(|words| {
                    words
                        .iter()
                        .map(|word| word.as_str().filter(|word| !word.is_empty()).map(str::to_owned))
                        .collect::<Option<Vec<_>>>()
                })
                .ok_or_else(|| {
                    "`command` must be a list of at least one word, each text that is not empty".to_owned()
                })?;

            Ok(Start::Command {
                command,
                update: text(reader, "update")?,
            })
        }
        (None, Some(unavailable)) => {
            let unavailable = unavailable
                .as_object()
                .ok_or_else(|| "`unavailable` must be an object".to_owned())?;

            if let Some(other) = unavailable.keys().find(|key| !matches!(key.as_str(), "reason" | "fix")) {
                return Err(format!("`unavailable.{other}` is not a field of the format"));
            }

            let within = |problem: String| format!("in `unavailable`, {problem}");
            let reason = text(unavailable, "reason").map_err(within)?;
            let fix = unavailable
                .contains_key("fix")
                .then(|| text(unavailable, "fix"))
                .transpose()
                .map_err(within)?;

            Ok(Start::Unavailable { reason, fix })
        }
        _ => Err("a reader has a `command` or, when it cannot be started, `unavailable`, and not both".to_owned()),
    }
}

/// Refuses two projects with one id, a reader naming an extension or a file name the built-in reader
/// takes, two readers taking one extension, and two readers' file names that could match one file
/// (yak-graph spec HO-2, HO-3; yak-graph Python spec HOX-2).
fn distinct(projects: &[Listed<'_>], readers: &[Reader]) -> Result<(), String> {
    let mut ids = BTreeSet::new();

    if let Some((project, _)) = projects.iter().find(|(project, _)| !ids.insert(project.id.as_str())) {
        return Err(format!("two projects have the id `{}`", project.id));
    }

    let mut taken: BTreeMap<&str, &str> = BTreeMap::new();

    for reader in readers {
        for extension in &reader.extensions {
            let built_in = SCRIPT_ENDINGS
                .iter()
                .chain(&DECLARATION_ENDINGS)
                .chain(&PAGE_ENDINGS)
                .any(|ending| *ending == extension.as_str());

            if built_in {
                return Err(format!(
                    "the reader `{}` names `{extension}`, which the analyzer's own reader takes",
                    reader.name
                ));
            }

            if let Some(other) = taken.insert(extension, &reader.name) {
                return Err(format!(
                    "the readers `{other}` and `{}` both take `{extension}`",
                    reader.name
                ));
            }
        }
    }

    let mut named: Vec<(usize, &str, &str)> = Vec::new();

    for (index, reader) in readers.iter().enumerate() {
        for name in &reader.file_names {
            let built_in = BUILT_IN_NAMES.iter().any(|built_in| overlap(name, built_in))
                || SCRIPT_ENDINGS
                    .iter()
                    .chain(&DECLARATION_ENDINGS)
                    .chain(&PAGE_ENDINGS)
                    .any(|ending| ends_with(name, ending));

            if built_in {
                return Err(format!(
                    "the reader `{}` names the file name `{name}`, which can name a file the analyzer's own reader \
                     takes",
                    reader.name
                ));
            }

            if let Some((_, other, given)) = named
                .iter()
                .find(|(entry, _, given)| *entry != index && overlap(name, given))
            {
                return Err(format!(
                    "the readers `{other}` and `{}` name the file names `{given}` and `{name}`, which can name one \
                     file",
                    reader.name
                ));
            }

            named.push((index, &reader.name, name));
        }
    }

    Ok(())
}

/// A field that must be text that is not empty.
fn text(fields: &Map<String, Value>, name: &str) -> Result<String, String> {
    fields
        .get(name)
        .ok_or_else(|| format!("`{name}` is missing"))?
        .as_str()
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| format!("`{name}` must be text that is not empty"))
}

/// Whether text is a project's id: `<owner>/<repository>`, with `#<label>` after it for a labelled
/// checkout, no part empty or holding `/`, `#` or white space (yak-graph spec HO-2).
fn is_id(id: &str) -> bool {
    let plain = |part: &str| !part.is_empty() && !part.contains(['/', '#']) && !part.chars().any(char::is_whitespace);
    let (repository, label) = id
        .split_once('#')
        .map_or((id, None), |(repository, label)| (repository, Some(label)));

    repository
        .split_once('/')
        .is_some_and(|(owner, name)| plain(owner) && plain(name))
        && label.is_none_or(plain)
}
