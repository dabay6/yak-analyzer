//! The `explain-export`, `explain-file` and `import-path` commands and their tools: why an export is used
//! or unused, a file's place in the import graph, and the shortest chain of imports from one file to
//! another, each a view of one reading with no reading of its own (MCP server spec TOOL-5 to TOOL-8,
//! CLI-1).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;

use serde_json::{Value, json};

use crate::INTERFACE_VERSION;
use crate::entries::Source;
use crate::files::{self, File};
use crate::findings::{self, Finding, Rule};
use crate::graph;
use crate::imports::{Export, Form, Import, Read};
use crate::narrow;
use crate::notice;
use crate::reading::{self, Reading, Start};
use crate::resolve::Outcome;
use crate::stop::Stop;
use crate::timings::Stages;
use crate::tree::Tree;
use crate::uses::{Reach, Use};
use crate::work_tree::WorkTree;

/// A question an explain command or tool answers, its paths from the root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Question {
    /// Why the exports of a name that a file declares are used or unused (spec TOOL-5).
    Export { path: String, name: String },
    /// A file's place in the import graph (spec TOOL-6).
    File { path: String },
    /// The shortest chain of imports from one file to another (spec TOOL-7).
    Path { from: String, to: String },
}

/// Reads the working tree as `audit` does, with the hand-off file given or with none, and returns the
/// document the question's command prints.
pub fn run(hand_off: Option<&Path>, question: &Question) -> Result<String, Stop> {
    document(reading::start(hand_off)?, question).map(|document| format!("{document:#}"))
}

/// Reads the working tree from the start given and returns the answer to the question, with the
/// notices. A path that leaves the root is refused before anything is read (spec CHK-5); a file the
/// checkout does not hold, and a name the file does not export, are refused after (spec ANS-4).
pub fn document(start: Start, question: &Question) -> Result<Value, Stop> {
    let question = checked(question)?;
    let reading = read(start)?;
    let mut document = answer(&reading, &question)?;

    document["interfaceVersion"] = json!(INTERFACE_VERSION);
    document["notices"] = json!(notice::printed(reading.notices));
    // An object's keys in order, whatever order they were added in.
    document.sort_all_objects();

    Ok(document)
}

/// Reads the working tree from the start given, for any number of questions.
pub fn read(start: Start) -> Result<Reading, Stop> {
    let Start {
        handed,
        root,
        mut notices,
    } = start;
    let work = WorkTree::open(root, &mut notices);
    let listing = files::list(&work, &mut notices)?;

    reading::read(
        handed.as_ref(),
        &Tree::working(work),
        listing,
        notices,
        &mut Stages::new(false),
    )
}

/// The answer to a question `checked` returned, from a reading and with none of its own; the interface
/// version and the notices are the caller's to add.
pub fn answer(reading: &Reading, question: &Question) -> Result<Value, Stop> {
    match question {
        Question::Export { path, name } => export(reading, path, name),
        Question::File { path } => file(reading, path),
        Question::Path { from, to } => chain(reading, from, to),
    }
}

/// The question with each path as the reading writes it, from the root, or the refusal of a path that
/// leaves the root (spec CHK-5).
pub fn checked(question: &Question) -> Result<Question, Stop> {
    Ok(match question {
        Question::Export { path, name } => Question::Export {
            path: narrow::path_from_root(path)?,
            name: name.clone(),
        },
        Question::File { path } => Question::File {
            path: narrow::path_from_root(path)?,
        },
        Question::Path { from, to } => Question::Path {
            from: narrow::path_from_root(from)?,
            to: narrow::path_from_root(to)?,
        },
    })
}

/// Why the exports of a name a file declares are used or unused: each export with its kind, line, use
/// in its own file and dead-code finding, or, with none of its own, its file's unused-file finding; the
/// uses of the name; where the file stands with the entry points; and, when nothing uses it, the files
/// with imports that cannot be followed (spec TOOL-5, TOOL-8, design ENT-6).
fn export(reading: &Reading, path: &str, name: &str) -> Result<Value, Stop> {
    listed(reading, path)?;

    let Some(read) = reading.scripts.read.get(path) else {
        return Err(Stop::new(format!(
            "the analyzer does not read `{path}` for its imports and exports; name a script or a component"
        )));
    };
    let declared: Vec<&Export> = read.exports.iter().filter(|export| export.name == name).collect();

    if declared.is_empty() {
        let names: BTreeSet<&str> = read.exports.iter().map(|export| export.name.as_str()).collect();
        let exported = if names.is_empty() {
            "nothing".to_owned()
        } else {
            names
                .iter()
                .map(|name| format!("`{name}`"))
                .collect::<Vec<_>>()
                .join(", ")
        };

        return Err(Stop::new(not_declared(reading, path, name, read, &exported)));
    }

    let uses = uses_of(reading, path, name);
    let found = findings::counted(reading);
    let exports: Vec<Value> = declared
        .iter()
        .map(|export| {
            let rule = if export.is_type {
                Rule::UnusedType
            } else {
                Rule::UnusedExport
            };

            json!({
                "column": export.column,
                "finding": match finding(&found, &findings::fingerprint(rule, &[path, name])) {
                    Value::Null => finding(&found, &findings::fingerprint(Rule::UnusedFile, &[path])),
                    own => own,
                },
                "kind": kind(export),
                "line": export.line,
                "used": !uses.is_empty(),
                "usedInFile": export.used_in_file,
            })
        })
        .collect();
    // What the files with imports that cannot be followed load is unknown, so any of them may use an
    // export nothing else does (design ENT-6).
    let unfollowed: Vec<Value> = if uses.is_empty() {
        reading
            .scripts
            .read
            .iter()
            .filter(|(_, read)| read.computed > 0)
            .map(|(path, read)| json!({ "computedImports": read.computed, "path": path }))
            .collect()
    } else {
        Vec::new()
    };
    let (entry, reached, text) = standing(reading, path);

    Ok(json!({
        "entry": entry,
        "exports": exports,
        "name": name,
        "path": path,
        "reached": reached,
        "text": text,
        "unfollowed": unfollowed,
        "uses": uses.into_iter().map(graph::used).collect::<Vec<Value>>(),
    }))
}

/// A file's place in the import graph: its kind, package, tracking and marks; where it stands with the
/// entry points; the files that import it; its imports, each with where it leads; its exports, each
/// with whether it is used; its count of imports that cannot be followed; and its dead-code findings
/// (spec TOOL-6).
fn file(reading: &Reading, path: &str) -> Result<Value, Stop> {
    let listed = listed(reading, path)?;
    let importers: Vec<Value> = reading
        .scripts
        .read
        .iter()
        .flat_map(|(importer, read)| {
            read.imports
                .iter()
                .zip(reading.resolved.get(importer).into_iter().flatten())
                .filter(|(_, resolution)| leads_to(&resolution.outcome, path))
                .map(move |(import, _)| json!({ "line": import.line, "path": importer, "specifier": import.specifier }))
        })
        .collect();
    let read = reading.scripts.read.get(path);
    let imports: Vec<Value> = read
        .iter()
        .flat_map(|read| {
            read.imports
                .iter()
                .zip(reading.resolved.get(path).into_iter().flatten())
                .map(|(import, resolution)| graph::import(import, resolution))
        })
        .collect();
    let exports: Vec<Value> = read
        .iter()
        .flat_map(|read| &read.exports)
        .map(|export| {
            json!({
                "kind": kind(export),
                "line": export.line,
                "name": export.name,
                "used": !uses_of(reading, path, &export.name).is_empty(),
            })
        })
        .collect();
    let found: Vec<Value> = findings::counted(reading)
        .iter()
        .filter(|finding| finding.location.path == path)
        .map(|finding| {
            json!({
                "fingerprint": finding.fingerprint,
                "line": finding.location.line,
                "rule": finding.rule.name(),
            })
        })
        .collect();
    let (entry, reached, text) = standing(reading, path);

    Ok(json!({
        "computedImports": read.map(|read| read.computed),
        "data": reading.marks.data.contains(path),
        "entry": entry,
        "exports": exports,
        "findings": found,
        "generated": reading.marks.generated.contains(path),
        "importers": importers,
        "imports": imports,
        "kind": listed.kind.name(),
        "package": reading.packages.of_file.get(path),
        "path": path,
        "reached": reached,
        "text": text,
        "tracked": listed.tracked,
        "unreported": reading.marks.unreported.contains(path),
    }))
}

/// The shortest chain of imports from one file to another, over every import that leads to files, each
/// file's imports taken in their order in the file: among chains of one length, the one found first. A
/// file to itself is reachable with no hops (spec TOOL-7).
fn chain(reading: &Reading, from: &str, to: &str) -> Result<Value, Stop> {
    listed(reading, from)?;
    listed(reading, to)?;

    // Each file the walk reached, with the file and the import it was first reached through.
    let mut came: BTreeMap<&str, (&str, &Import)> = BTreeMap::new();
    let mut seen: BTreeSet<&str> = BTreeSet::from([from]);
    let mut waiting: VecDeque<&str> = VecDeque::from([from]);

    while let Some(at) = waiting.pop_front() {
        if at == to {
            break;
        }

        let Some(read) = reading.scripts.read.get(at) else {
            continue;
        };

        for (import, resolution) in read.imports.iter().zip(reading.resolved.get(at).into_iter().flatten()) {
            let Outcome::Files(targets) = &resolution.outcome else {
                continue;
            };

            for target in targets {
                if seen.insert(target) {
                    came.insert(target, (at, import));
                    waiting.push_back(target);
                }
            }
        }
    }

    let mut hops = Vec::new();
    let mut at = to;

    while let Some(&(before, import)) = came.get(at) {
        hops.push(json!({
            "from": before,
            "line": import.line,
            "specifier": import.specifier,
            "to": at,
            "typeOnly": import.type_only,
        }));
        at = before;
    }

    hops.reverse();

    Ok(json!({
        "from": from,
        "reachable": from == to || !hops.is_empty(),
        "hops": hops,
        "to": to,
    }))
}

/// The listed file at a path, where the reading still holds it, or the refusal (spec ANS-4).
fn listed<'r>(reading: &'r Reading, path: &str) -> Result<&'r File, Stop> {
    reading
        .files
        .iter()
        .find(|file| file.path == path && !reading.scripts.gone.contains(path))
        .ok_or_else(|| {
            Stop::new(format!(
                "the checkout holds no file `{path}` that the analyzer lists; give a file's path from the root, \
                 with `/` between folders"
            ))
        })
}

/// The uses of a name a file exports: those of the name, and those of every export of the file (spec
/// USE-2).
fn uses_of<'r>(reading: &'r Reading, path: &str, name: &str) -> Vec<&'r Use> {
    reading
        .uses
        .list
        .iter()
        .filter(|used| used.file == path && used.name.as_deref().is_none_or(|used| used == name))
        .collect()
}

/// Where a file stands with the entry points: the sources that make it one, whether they reach it, and
/// whether only as text (dead-code spec USE-6).
fn standing(reading: &Reading, path: &str) -> (Vec<Value>, bool, bool) {
    let entry = reading
        .entries
        .points
        .get(path)
        .map_or_else(Vec::new, |sources| sources.iter().map(Source::printed).collect());
    let reach = reading.uses.reached.get(path);

    (entry, reach.is_some(), reach == Some(&Reach::Text))
}

/// The dead-code finding of the fingerprint given, by its rule and fingerprint, or none (spec TOOL-8).
fn finding(found: &[Finding], fingerprint: &str) -> Value {
    found.iter().find(|finding| finding.fingerprint == fingerprint).map_or(
        Value::Null,
        |finding| json!({ "fingerprint": finding.fingerprint, "rule": finding.rule.name() }),
    )
}

/// Whether an export is a value or a type, as `graph` prints it.
const fn kind(export: &Export) -> &'static str {
    if export.is_type { "type" } else { "value" }
}

/// Why a file answers nothing about a name it does not declare: where it re-exports the name from, or
/// the files whose every export it re-exports, where the name may be declared; otherwise the names it
/// declares (spec TOOL-5).
fn not_declared(reading: &Reading, path: &str, name: &str, read: &Read, exported: &str) -> String {
    let resolved = reading.resolved.get(path);
    let through = |at: usize, import: &Import| {
        let leads = match resolved
            .and_then(|resolutions| resolutions.get(at))
            .map(|resolution| &resolution.outcome)
        {
            Some(Outcome::Files(files)) if !files.is_empty() => {
                let files: Vec<String> = files.iter().map(|file| format!("`{file}`")).collect();
                format!(", which leads to {}", files.join(", "))
            }
            _ => String::new(),
        };
        format!("`{}` (line {}){leads}", import.specifier, import.line)
    };
    let renamed = read.imports.iter().enumerate().find_map(|(at, import)| {
        import
            .names
            .iter()
            .find(|offered| offered.exported.iter().any(|again| again == name))
            .map(|offered| (at, import, offered))
    });

    if let Some((at, import, offered)) = renamed {
        let from = through(at, import);
        let how = if offered.name == "*" {
            format!(
                "it re-exports every export of {from}, as the namespace `{name}`; ask about its names in the file \
                 that declares them"
            )
        } else if offered.name == name {
            format!("it re-exports it from {from}; ask about the file that declares it")
        } else {
            format!(
                "it re-exports `{}` from {from}, as `{name}`; ask about `{}` in the file that declares it",
                offered.name, offered.name
            )
        };

        return format!("`{path}` declares no `{name}`: {how}. It declares {exported}");
    }

    let every: Vec<String> = read
        .imports
        .iter()
        .enumerate()
        .filter(|(_, import)| {
            import.form == Form::ExportAll && import.names.iter().all(|offered| offered.exported.is_empty())
        })
        .map(|(at, import)| through(at, import))
        .collect();

    if every.is_empty() {
        format!("`{path}` exports no `{name}`; it exports {exported}")
    } else {
        format!(
            "`{path}` declares no `{name}`; it declares {exported}, and re-exports every export of {}, where \
             `{name}` may be declared",
            every.join(" and ")
        )
    }
}

/// Whether an import's outcome leads to the file given.
fn leads_to(outcome: &Outcome, path: &str) -> bool {
    matches!(outcome, Outcome::Files(files) if files.iter().any(|file| file == path))
}
