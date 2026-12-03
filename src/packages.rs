//! Packages: the folders that hold a `package.json`, which of them the workspace names, and which
//! package each file belongs to (spec PACK-1 to PACK-6); and, for the graph, the version each states and
//! whether it is private (yak-graph spec FACT-6).

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use serde_json::{Map, Value};

use crate::files::{File, Kind};
use crate::glob::Glob;
use crate::notice::Notice;
use crate::stop::{Fault, Stop};
use crate::tree::Tree;
use crate::yaml::{self, Node, Unread};

/// The workspace's list that pnpm reads, at the root.
pub const PNPM_LIST: &str = "pnpm-workspace.yaml";

/// One package.
#[derive(Debug)]
pub struct Package {
    /// Its folder, relative to the root; `.` for the root itself.
    pub folder: String,
    /// The `name` its `package.json` states, where it states one.
    pub name: Option<String>,
    /// Whether the workspace names it, so an import by its name leads to it (spec PACK-3).
    pub workspace: bool,
    /// Whether its folder is one the design spec reports the entry-point kinds in (spec PACK-4).
    pub detected: bool,
    /// The packages its four lists of dependencies name, each with the version it asks for.
    pub dependencies: BTreeMap<String, String>,
    /// Its `exports`, which say what an import of the package by name may reach (spec RES-6).
    pub exports: Option<Value>,
    /// Its `imports`, the names that begin with `#` (spec RES-5).
    pub imports: Option<Value>,
    /// The targets of its `types` (or `typings`), `module` and `main`, in that order, those it states.
    pub entries: Vec<String>,
    /// The fields that make files entry points, each with the target it states: `types` (or
    /// `typings`), `module`, `main`, then each of `bin` (spec ENTRY-1).
    pub starts: Vec<(&'static str, String)>,
    /// The commands of its `scripts`, by the scripts' names (spec ENTRY-7).
    pub scripts: Vec<String>,
    /// The `version` its `package.json` states, where it states one as text (yak-graph spec FACT-6).
    pub version: Option<String>,
    /// Whether its `package.json` sets `private` to `true`, so it is not published (yak-graph spec
    /// FACT-6).
    pub private: bool,
    /// The line each key of its `package.json` first stands on, counted from one, by the key.
    pub lines: KeyLines,
}

/// The line each key of a `package.json` first stands on, counted from one, by the key.
type KeyLines = BTreeMap<String, u32>;

/// A `package.json` read: the folder it lies in, its fields, and the line each of its keys first stands
/// on.
type Manifest = (String, Map<String, Value>, KeyLines);

/// What a `package.json` states that a package keeps.
struct Fields {
    name: Option<String>,
    version: Option<String>,
    private: bool,
    dependencies: BTreeMap<String, String>,
    exports: Option<Value>,
    imports: Option<Value>,
    entries: Vec<(&'static str, String)>,
    bin: Vec<String>,
    scripts: Vec<String>,
}

/// The packages of a project, and which package each file belongs to.
#[derive(Debug)]
pub struct Packages {
    /// The packages, by folder, byte by byte.
    pub list: Vec<Package>,
    /// The folder of the package each file belongs to, by the file's path; a file with no package
    /// above it is not here.
    pub of_file: BTreeMap<String, String>,
}

/// The `package.json` files that make packages and the workspace's list, read but not yet checked field
/// by field, which RUN-4 asks for later, after the tsconfig files are read (spec RUN-4, steps 8 to 11).
pub struct Loaded {
    /// Each `package.json` by the folder it lies in, in the order of the list, with the line each of its
    /// keys first stands on.
    read: Vec<Manifest>,
    /// The workspace's list that pnpm reads, where the list holds one.
    pnpm: Option<Rc<Node>>,
    /// Whether a file whose field does not have its form is skipped rather than stopping the run, as at
    /// the base (dead-code spec COMMIT-4).
    skipping: bool,
}

/// Reads every `package.json` that makes a package, then the workspace's list. `data` is the files
/// declared as data, whose `package.json` makes no package (spec KEY-4). At the base, a file that
/// cannot be read is skipped with a notice: a `package.json` makes no package, and the workspace's list
/// adds no folder (dead-code spec COMMIT-4).
pub fn load(tree: &Tree, files: &[File], data: &BTreeSet<String>, notices: &mut Vec<Notice>) -> Result<Loaded, Stop> {
    let manifests: Vec<&File> = files
        .iter()
        .filter(|file| file.kind == Kind::Manifest && !data.contains(&file.path))
        .collect();

    // Each `package.json` is read first, then the workspace's list, so that two faults always give the
    // same line (spec RUN-4).
    let mut read: Vec<Manifest> = Vec::with_capacity(manifests.len());

    for manifest in &manifests {
        if let Some((fields, lines)) = kept(tree, &manifest.path, object(tree, &manifest.path), notices)? {
            read.push((folder_of(&manifest.path), fields, lines));
        }
    }

    let pnpm = if files.iter().any(|file| file.path == PNPM_LIST) && !data.contains(PNPM_LIST) {
        kept(tree, PNPM_LIST, yaml(tree), notices)?
    } else {
        None
    };

    Ok(Loaded {
        read,
        pnpm,
        skipping: tree.is_base(),
    })
}

/// What reading a file gave: its content, or at the base, where a file that cannot be read is skipped
/// with a notice, none (dead-code spec COMMIT-4).
fn kept<T>(tree: &Tree, file: &str, read: Result<T, Stop>, notices: &mut Vec<Notice>) -> Result<Option<T>, Stop> {
    match read {
        Ok(read) => Ok(Some(read)),
        Err(stop) if tree.is_base() => {
            notices.push(Notice::skipped(file, &stop));

            Ok(None)
        }
        Err(stop) => Err(stop),
    }
}

impl Loaded {
    /// Checks the fields the analyzer reads and makes the packages. `detection` is the folders yak's
    /// detection looked in, with a hand-off file. A field of a form it does not have is a fault of the
    /// file that holds it (spec PACK-6).
    pub fn checked(
        self,
        files: &[File],
        detection: Option<&[String]>,
        notices: &mut Vec<Notice>,
    ) -> Result<Packages, Fault> {
        let mut faults = Vec::new();
        let mut names: BTreeMap<&str, (Fields, &KeyLines)> = BTreeMap::new();
        // At the base, a fault skips its file with a notice rather than stopping the run (dead-code spec
        // COMMIT-4).
        let mut fault = |file: &str, stop: Stop| {
            if self.skipping {
                notices.push(Notice::skipped(file, &stop));
            } else {
                faults.push(Fault::new(file, stop));
            }
        };

        for (folder, fields, lines) in &self.read {
            let file = manifest_path(folder);

            match self::fields(fields, &file) {
                Ok(read) => {
                    names.insert(folder, (read, lines));
                }
                Err(stop) => fault(&file, stop),
            }
        }

        // Each source of the workspace's globs, with the file that states them.
        let mut sources = Vec::new();

        if let Some((_, fields, _)) = self.read.iter().find(|(folder, _, _)| folder == ".") {
            match workspaces(fields) {
                Ok(patterns) => sources.push(("package.json", patterns)),
                Err(stop) => fault("package.json", stop),
            }
        }

        if let Some(pnpm) = &self.pnpm {
            match pnpm_packages(pnpm) {
                Ok(patterns) => sources.push((PNPM_LIST, patterns)),
                Err(stop) => fault(PNPM_LIST, stop),
            }
        }

        let mut included = Vec::new();
        let mut excluded = Vec::new();

        for (file, patterns) in &sources {
            match compile(patterns) {
                Ok((include, exclude)) => {
                    included.extend(include);
                    excluded.extend(exclude);
                }
                Err(stop) => fault(file, stop),
            }
        }

        if let Some(fault) = Fault::first(faults) {
            return Err(fault);
        }

        let detection: Option<BTreeSet<&str>> = detection.map(|folders| folders.iter().map(String::as_str).collect());
        let mut list: Vec<Package> = names
            .into_iter()
            .map(|(folder, (fields, lines))| {
                let listed = folder != "."
                    && included.iter().any(|glob| glob.matches(folder))
                    && !excluded.iter().any(|glob| glob.matches(folder));
                let workspace =
                    folder == "." || listed || detection.as_ref().is_some_and(|found| found.contains(folder));
                let detected = match &detection {
                    Some(found) => found.contains(folder),
                    None => folder == "." || listed,
                };

                let starts = fields
                    .entries
                    .iter()
                    .cloned()
                    .chain(fields.bin.iter().map(|target| ("bin", target.clone())))
                    .collect();

                Package {
                    folder: folder.to_owned(),
                    name: fields.name,
                    workspace,
                    detected,
                    dependencies: fields.dependencies,
                    exports: fields.exports,
                    imports: fields.imports,
                    entries: fields.entries.into_iter().map(|(_, target)| target).collect(),
                    starts,
                    scripts: fields.scripts,
                    version: fields.version,
                    private: fields.private,
                    lines: lines.clone(),
                }
            })
            .collect();

        list.sort_by(|a, b| a.folder.as_bytes().cmp(b.folder.as_bytes()));
        repeated_names(&list, notices);

        let folders: BTreeSet<&str> = list.iter().map(|package| package.folder.as_str()).collect();
        let of_file = files
            .iter()
            .filter_map(|file| nearest(&file.path, &folders).map(|folder| (file.path.clone(), folder)))
            .collect();

        Ok(Packages { list, of_file })
    }
}

/// The fields of one `package.json` that a package keeps, each checked for its form (spec PACK-6).
fn fields(fields: &Map<String, Value>, file: &str) -> Result<Fields, Stop> {
    Ok(Fields {
        name: name(fields, file)?,
        // Read as text and never checked for their form, so a value the analyzer only passes on cannot
        // stop a run (yak-graph spec FACT-6).
        version: fields.get("version").and_then(Value::as_str).map(str::to_owned),
        private: fields.get("private") == Some(&Value::Bool(true)),
        dependencies: dependencies(fields, file)?,
        exports: targets(fields, "exports", file)?,
        imports: imports(fields, file)?,
        entries: entries(fields, file)?,
        bin: bin(fields, file)?,
        scripts: scripts(fields, file)?,
    })
}

/// The folder a `package.json` lies in, `.` for the root.
fn folder_of(path: &str) -> String {
    path.rsplit_once('/')
        .map_or_else(|| ".".to_owned(), |(folder, _)| folder.to_owned())
}

/// The path of the `package.json` in a folder.
pub fn manifest_path(folder: &str) -> String {
    if folder == "." {
        "package.json".to_owned()
    } else {
        format!("{folder}/package.json")
    }
}

/// The content of a file, with a byte-order mark at its start passed over.
fn text(tree: &Tree, path: &str) -> Result<String, String> {
    let bytes = tree.read(path).map_err(|error| error.to_string())?;
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);

    String::from_utf8(bytes.to_vec()).map_err(|_| "it is not valid UTF-8".to_owned())
}

/// A `package.json` read as a JSON object (spec PACK-2), with the line each of its keys first stands on.
fn object(tree: &Tree, path: &str) -> Result<(Map<String, Value>, KeyLines), Stop> {
    let refused = |why: String| {
        Stop::new(format!(
            "the package.json {path} cannot be read as a JSON object ({why}); fix it, or declare it as data \
             if it is broken on purpose"
        ))
    };
    let content = text(tree, path).map_err(refused)?;

    match serde_json::from_str::<Value>(&content) {
        Ok(Value::Object(fields)) => Ok((fields, key_lines(&content))),
        Ok(_) => Err(refused("it holds something other than an object".to_owned())),
        Err(error) => Err(refused(format!("line {}, column {}", error.line(), error.column()))),
    }
}

/// The line each key of a JSON text first stands on, counted from one: each string followed by a `:`,
/// at any depth, read as written with each escaped character taken as itself.
fn key_lines(text: &str) -> KeyLines {
    let mut lines = BTreeMap::new();
    let mut line = 1_u32;
    let mut characters = text.chars().peekable();

    while let Some(character) = characters.next() {
        match character {
            '\n' => line += 1,
            '"' => {
                let start = line;
                let mut key = String::new();

                while let Some(inner) = characters.next() {
                    match inner {
                        '"' => break,
                        '\\' => key.extend(characters.next()),
                        '\n' => {
                            line += 1;
                            key.push(inner);
                        }
                        _ => key.push(inner),
                    }
                }

                while let Some(space) = characters.next_if(|next| next.is_whitespace()) {
                    if space == '\n' {
                        line += 1;
                    }
                }

                if characters.peek() == Some(&':') {
                    lines.entry(key).or_insert(start);
                }
            }
            _ => {}
        }
    }

    lines
}

/// The workspace's list that pnpm reads, its first document, read within the YAML bounds; an empty
/// file is a null (spec PACK-3; comparison spec CI-7).
fn yaml(tree: &Tree) -> Result<Rc<Node>, Stop> {
    let refused = |why: String| {
        Stop::new(format!(
            "the workspace's list {PNPM_LIST} cannot be read ({why}); fix it, or declare it as data"
        ))
    };
    let content = text(tree, PNPM_LIST).map_err(refused)?;
    let documents = yaml::read(&content).map_err(|unread| {
        refused(match unread {
            Unread::Invalid(why) => why,
            Unread::TooLarge => "it is over 1 MiB, or holds more than 100,000 values, 4 MiB of text or \
                                 1,000 levels of nesting once its aliases are followed"
                .to_owned(),
            Unread::SelfAlias => "it holds an alias inside the value it names".to_owned(),
        })
    })?;

    Ok(documents
        .into_iter()
        .next()
        .unwrap_or_else(|| Rc::new(Node::Plain(String::new()))))
}

/// The stop for a field that holds a value of a form it does not have (spec PACK-6).
pub fn misshapen(field: &str, file: &str, form: &str) -> Stop {
    Stop::new(format!(
        "the field `{field}` in {file} holds a value of a form it does not have; it must be {form}; fix it"
    ))
}

/// The `name` a `package.json` states.
fn name(fields: &Map<String, Value>, file: &str) -> Result<Option<String>, Stop> {
    match fields.get("name") {
        None => Ok(None),
        Some(Value::String(name)) => Ok(Some(name.clone())),
        Some(_) => Err(misshapen("name", file, "text")),
    }
}

/// The form a target of `exports` or `imports` may take: a path, null, a list of targets, or an object
/// of conditions whose values are targets.
fn is_target(value: &Value) -> bool {
    match value {
        Value::String(_) | Value::Null => true,
        Value::Array(targets) => targets.iter().all(is_target),
        Value::Object(conditions) => conditions.values().all(is_target),
        _ => false,
    }
}

/// A `package.json`'s `exports`: one target, or an object whose keys are all subpaths, which begin with
/// `.`, or all conditions, none of which does.
fn targets(fields: &Map<String, Value>, field: &str, file: &str) -> Result<Option<Value>, Stop> {
    let form = "a path, a list, or an object whose keys are all subpaths beginning with `.` or all \
                conditions";
    let Some(value) = fields.get(field) else {
        return Ok(None);
    };
    let keys_agree = value.as_object().is_none_or(|keys| {
        let subpaths = keys.keys().filter(|key| key.starts_with('.')).count();

        subpaths == 0 || subpaths == keys.len()
    });

    if is_target(value) && keys_agree {
        Ok(Some(value.clone()))
    } else {
        Err(misshapen(field, file, form))
    }
}

/// A `package.json`'s `imports`: an object whose keys begin with `#` and whose values are targets.
fn imports(fields: &Map<String, Value>, file: &str) -> Result<Option<Value>, Stop> {
    let form = "an object whose keys begin with `#` and whose values are paths, lists or conditions";

    match fields.get("imports") {
        None => Ok(None),
        Some(Value::Object(map)) if map.iter().all(|(key, value)| key.starts_with('#') && is_target(value)) => {
            Ok(fields.get("imports").cloned())
        }
        Some(_) => Err(misshapen("imports", file, form)),
    }
}

/// The targets of a `package.json`'s `types` (or its older name `typings`), `module` and `main`, in
/// that order, those it states, each with the field that states it.
fn entries(fields: &Map<String, Value>, file: &str) -> Result<Vec<(&'static str, String)>, Stop> {
    let types = if fields.contains_key("types") {
        "types"
    } else {
        "typings"
    };
    let mut entries = Vec::new();

    for field in [types, "module", "main"] {
        match fields.get(field) {
            None => {}
            Some(Value::String(target)) => entries.push((field, target.clone())),
            Some(_) => return Err(misshapen(field, file, "a path")),
        }
    }

    Ok(entries)
}

/// The paths a `package.json`'s `bin` states: one path, or an object that maps each command to a path,
/// by the commands' names (spec ENTRY-1, PACK-6).
fn bin(fields: &Map<String, Value>, file: &str) -> Result<Vec<String>, Stop> {
    let form = "a path, or an object that maps each command to a path";

    match fields.get("bin") {
        None => Ok(Vec::new()),
        Some(Value::String(target)) => Ok(vec![target.clone()]),
        Some(Value::Object(commands)) => commands
            .values()
            .map(|target| {
                target
                    .as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| misshapen("bin", file, form))
            })
            .collect(),
        Some(_) => Err(misshapen("bin", file, form)),
    }
}

/// The commands of a `package.json`'s `scripts`, an object that maps each script's name to its command,
/// by the scripts' names (spec ENTRY-7, PACK-6).
fn scripts(fields: &Map<String, Value>, file: &str) -> Result<Vec<String>, Stop> {
    let form = "an object that maps each script's name to its command";

    match fields.get("scripts") {
        None => Ok(Vec::new()),
        Some(Value::Object(scripts)) => scripts
            .values()
            .map(|command| {
                command
                    .as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| misshapen("scripts", file, form))
            })
            .collect(),
        Some(_) => Err(misshapen("scripts", file, form)),
    }
}

/// The packages a `package.json`'s four lists of dependencies name, each with the version it asks for.
fn dependencies(fields: &Map<String, Value>, file: &str) -> Result<BTreeMap<String, String>, Stop> {
    let mut named = BTreeMap::new();

    for list in [
        "dependencies",
        "devDependencies",
        "peerDependencies",
        "optionalDependencies",
    ] {
        let form = "an object that maps each package's name to the version it asks for";
        let entries = match fields.get(list) {
            None => continue,
            Some(Value::Object(entries)) => entries,
            Some(_) => return Err(misshapen(list, file, form)),
        };

        for (package, version) in entries {
            let version = version.as_str().ok_or_else(|| misshapen(list, file, form))?;

            named.entry(package.clone()).or_insert_with(|| version.to_owned());
        }
    }

    Ok(named)
}

/// The globs of the root `package.json`'s `workspaces`: a list, or an object with `packages`.
fn workspaces(fields: &Map<String, Value>) -> Result<Vec<String>, Stop> {
    let form = "a list of globs, or an object whose `packages` is one";
    let list = match fields.get("workspaces") {
        None => return Ok(Vec::new()),
        Some(Value::Array(list)) => list,
        Some(Value::Object(object)) => match object.get("packages") {
            None => return Ok(Vec::new()),
            Some(Value::Array(list)) => list,
            Some(_) => return Err(misshapen("workspaces", "package.json", form)),
        },
        Some(_) => return Err(misshapen("workspaces", "package.json", form)),
    };

    list.iter()
        .map(|entry| {
            entry
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| misshapen("workspaces", "package.json", form))
        })
        .collect()
}

/// The globs of pnpm's `packages`: none where the document or `packages` is a null or `packages` is
/// absent, the last `packages` where the mapping holds two (spec PACK-3; comparison spec CI-7).
fn pnpm_packages(document: &Node) -> Result<Vec<String>, Stop> {
    let form = "a list of globs";
    let packages = match document {
        Node::Map(entries) => entries
            .iter()
            .rev()
            .find(|(key, _)| key == "packages")
            .map(|(_, value)| &**value),
        node if is_null(node) => return Ok(Vec::new()),
        _ => {
            return Err(misshapen("packages", PNPM_LIST, "a mapping that holds `packages`"));
        }
    };

    match packages {
        None => Ok(Vec::new()),
        Some(node) if is_null(node) => Ok(Vec::new()),
        Some(Node::List(list)) => list
            .iter()
            .map(|entry| {
                glob_text(entry)
                    .map(str::to_owned)
                    .ok_or_else(|| misshapen("packages", PNPM_LIST, form))
            })
            .collect(),
        Some(_) => Err(misshapen("packages", PNPM_LIST, form)),
    }
}

/// Whether a value is a null as YAML reads one: a plain scalar that is empty, `~` or `null`, as the
/// YAML loader read it (comparison spec CI-7).
fn is_null(node: &Node) -> bool {
    matches!(node, Node::Plain(text) if matches!(text.as_str(), "" | "~" | "null"))
}

/// The text of a value that YAML reads as a text: a quoted scalar, or a plain one that is not a null, a
/// boolean or a number as the YAML loader read them (comparison spec CI-7).
fn glob_text(node: &Node) -> Option<&str> {
    match node {
        Node::Quoted(text) => Some(text),
        Node::Plain(text) if !typed(text) => Some(text),
        _ => None,
    }
}

/// Whether the YAML loader read a plain scalar as a null, a boolean or a number rather than a text.
fn typed(plain: &str) -> bool {
    let radix =
        |digits: Option<&str>, radix: u32| digits.is_some_and(|digits| i64::from_str_radix(digits, radix).is_ok());
    let special = [
        ".inf", ".Inf", ".INF", "+.inf", "+.Inf", "+.INF", "-.inf", "-.Inf", "-.INF", ".nan", ".NaN", ".NAN",
    ];

    radix(plain.strip_prefix("0x"), 16)
        || radix(plain.strip_prefix("0o"), 8)
        || plain
            .strip_prefix('+')
            .is_some_and(|number| number.parse::<i64>().is_ok())
        || matches!(
            plain,
            "" | "~" | "null" | "true" | "True" | "TRUE" | "false" | "False" | "FALSE"
        )
        || plain.parse::<i64>().is_ok()
        || special.contains(&plain)
        || (plain.bytes().any(|byte| byte.is_ascii_digit()) && plain.parse::<f64>().is_ok())
}

/// The workspace's globs, read: those that include folders, and those, written with `!`, that take
/// folders out again. A leading `./` and a trailing `/` say nothing and are passed over.
fn compile(patterns: &[String]) -> Result<(Vec<Glob>, Vec<Glob>), Stop> {
    let mut included = Vec::new();
    let mut excluded = Vec::new();

    for pattern in patterns {
        let (negated, written) = pattern
            .strip_prefix('!')
            .map_or((false, pattern.as_str()), |rest| (true, rest));
        let written = written.strip_prefix("./").unwrap_or(written).trim_end_matches('/');
        let glob = Glob::new(written).map_err(|why| {
            Stop::new(format!(
                "a glob of the workspace's list cannot be read: {why}; fix it in package.json or {PNPM_LIST}"
            ))
        })?;

        if negated {
            excluded.push(glob);
        } else {
            included.push(glob);
        }
    }

    Ok((included, excluded))
}

/// A notice for each workspace package whose name an earlier one already has (spec PACK-5).
fn repeated_names(list: &[Package], notices: &mut Vec<Notice>) {
    let mut first: BTreeMap<&str, &str> = BTreeMap::new();

    for package in list.iter().filter(|package| package.workspace) {
        let Some(name) = &package.name else {
            continue;
        };

        match first.get(name.as_str()) {
            Some(earlier) => notices.push(Notice::new(
                "package-name-repeated",
                Some(manifest_path(&package.folder)),
                format!(
                    "The workspace packages in `{earlier}` and `{}` are both named `{name}`; an import of `{name}` \
                     leads to the first, `{earlier}`.",
                    package.folder
                ),
            )),
            None => {
                first.insert(name, &package.folder);
            }
        }
    }
}

/// The folder of the nearest package at or above a file, searching no higher than the root (spec
/// PACK-1, LIST-8).
fn nearest(path: &str, folders: &BTreeSet<&str>) -> Option<String> {
    let mut folder = path;

    while let Some((above, _)) = folder.rsplit_once('/') {
        if folders.contains(above) {
            return Some(above.to_owned());
        }

        folder = above;
    }

    folders.contains(".").then(|| ".".to_owned())
}
