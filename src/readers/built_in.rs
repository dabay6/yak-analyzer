//! The built-in reader: the analyzer's own reading of a project's TypeScript and JavaScript, made the
//! facts every reader reports, through the readers' interface and with no process (yak-graph spec READ-3,
//! FACT-1 to FACT-6).
//!
//! It reports files and their exports (yak-graph spec FACT-2). Each file it read declares its exports and
//! `*`, the file's own code outside every export's declaration; each export's full name is the file's
//! path, then its name, so two files' exports of one name are two symbols. Each export depends on `*`,
//! since that code may run for any of them; a use inside an export's declaration is that export's, and
//! one outside every export's is `*`'s. A use of an import lands where the existing reading passes it on
//! to, the declaring file's export, or all of that file for a use of every export; a use of a package
//! names the package where a `package.json` above the file lists it (yak-graph spec FACT-3). A use that
//! is a call's argument carries that call, named as the code writes it, and the argument's position.
//!
//! Each member of an exported object literal, at any depth, is a symbol of its own, named by its path from
//! the export, as `Uri.billing.run`, declared within the object that holds it; a use inside it is its, a
//! read of it by that path names it, and the object depends on each of its members (yak-graph spec FACT-9,
//! IMP-8). A string a call is given, or a template's part, that reads an import is worked out from the
//! file the import leads to, where that file's own code gives it a value (yak-graph spec FACT-10); a read
//! that is the whole string takes each value a conditional there gives it, one use for each (yak-graph
//! spec FACT-12).
//!
//! A re-export statement that passes a name on, as `export { A } from './a'` or an imported binding
//! exported again, is a use of what the name lands on, held by the file as a whole and on the line the
//! name is written; one that passes a whole module on is none (re-export spec REX-1 to REX-3).

#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::{Outcome, Reader, Request};
use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, Entry, Facts, File, Published, Reference, Site, StringUse,
    SymbolKind, Target, Unparsed, Value,
};
use crate::hand_off::HandOff;
use crate::hand_off::rules::Position;
use crate::imports::{EVERY, Named, Read};
use crate::packages;
use crate::reading::{self, Reading};
use crate::resolve::{self, Outcome as Led, Place};
use crate::strings::{Imported, Text, Worked};
use crate::uses::Landing;

/// How many imports deep a string's value is followed from file to file before it is taken as known only
/// at run time, so that files whose values read each other in a circle end (yak-graph spec FACT-10).
const DEPTH: usize = 32;

/// The strings that give a file's own symbols their values, each by its file's path and the symbol's name
/// there: an export's, as `ROUTE`, or an exported object's member's, as `Uri.billing.run` (yak-graph spec
/// FACT-10). A conditional gives a symbol one string for each branch (yak-graph spec FACT-12).
type Constants<'s> = BTreeMap<(&'s str, &'s str), Vec<&'s Text>>;

/// What a symbol a read of an import lands on was found to be, by the file that declares it, its name
/// there and the depth its strings were worked out at: its values, each once, and whether a string of it
/// is a branch of a conditional (spec MEMO-1).
type Found<'s> = HashMap<(&'s str, String, usize), (Vec<Value>, bool)>;

/// The analyzer's own reader of TypeScript and JavaScript.
pub struct BuiltIn;

impl Reader for BuiltIn {
    /// Reads the project's scripts, type declaration files, Vue components, MDX documents and HTML pages,
    /// with its `package.json` files, tsconfig files and workspace list. A file that cannot be read or
    /// does not parse is a fact of its own; any other fault that stops an audit's reading skips the
    /// files this reader takes, with the fault's line and its fix (yak-graph spec FACT-5).
    fn read(&mut self, request: &Request<'_>) -> Outcome {
        let project = request.project;
        let handed = HandOff {
            root: project.root.clone(),
            folders: project.folders.clone(),
            truncated: project.truncated,
            stacks: project.stacks.clone(),
            siblings: None,
            base: None,
        };

        match reading::store(&handed, request.work.clone(), request.listing.clone()) {
            Ok(reading) => Outcome::Read(facts(&reading)),
            Err(stop) => Outcome::Skipped(stop.text().to_owned()),
        }
    }
}

/// The facts of a store's reading of one project.
fn facts(reading: &Reading) -> Facts {
    let landing = Landing::new(&reading.scripts, &reading.resolved);
    let constants = constants(reading);
    // One for the whole project, so a symbol many files read is worked out once (spec MEMO-3).
    let follower = Follower {
        reading,
        landing: &landing,
        constants: &constants,
        found: RefCell::default(),
    };
    let files = reading
        .scripts
        .read
        .iter()
        .map(|(path, read)| file(reading, &landing, &follower, path, read))
        .collect();
    let (published, dependencies) = packaged(reading, &landing);

    Facts {
        files,
        published,
        dependencies,
        unparsed: reading
            .scripts
            .unparsed
            .iter()
            .map(|(path, reason)| Unparsed {
                path: path.clone(),
                reason: reason.clone(),
            })
            .collect(),
        notes: Vec::new(),
    }
}

/// The facts of one file that was read.
fn file<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
    follower: &Follower<'s, '_>,
    path: &'s str,
    read: &'s Read,
) -> File {
    let mut declarations = vec![export(path, EVERY, 1)];
    let mut references = References::default();

    for each in &read.exports {
        declarations.push(export(path, &each.name, line(each.line)));
        // An export depends on the file's own code outside every export.
        references.add(
            Some(&full(path, &each.name)),
            resolved(path, read, EVERY),
            None,
            line(each.line),
        );
    }

    for each in &read.members {
        let Some((object, name)) = each.name.rsplit_once('.') else {
            continue;
        };
        let at = line(each.line);

        declarations.push(Declaration {
            kind: SymbolKind::Member,
            name: name.to_owned(),
            namespace: None,
            within: Some(full(path, object)),
            arity: 0,
            line: at,
        });
        // A member depends on the file's own code outside every export, as its export does; and the object
        // that holds it depends on it (yak-graph spec IMP-8).
        references.add(Some(&full(path, &each.name)), resolved(path, read, EVERY), None, at);
        references.add(Some(&full(path, object)), resolved(path, read, &each.name), None, at);
    }

    for refer in &read.refers {
        let targets = match &refer.to {
            Named::Own(name) => vec![refined(path, read, name, &refer.members)],
            Named::Import { import, name } => {
                targets(reading, landing, path, read, *import, name.as_deref(), &refer.members)
            }
        };

        for within in holders(path, read, &refer.within) {
            for target in &targets {
                references.add(Some(&within), target.clone(), refer.call.as_ref(), line(refer.line));
            }
        }
    }

    // A re-export statement is a use of what each name it passes on lands on, held by the file as a whole
    // (re-export spec REX-1 to REX-3).
    for (index, import) in read.imports.iter().enumerate() {
        for name in import.names.iter().filter(|name| name.name != EVERY) {
            for at in &name.lines {
                for target in passed_on(reading, landing, path, read, index, &name.name) {
                    references.add(None, target, None, line(*at));
                }
            }
        }
    }

    let strings = read
        .strings
        .iter()
        // A branch of a declared conditional known only at run time is kept for a read of the name alone
        // (yak-graph spec FACT-12).
        .filter(|text| !(text.branch && text.value == Value::Unknown))
        .flat_map(|text| {
            let values = follower.valued(path, read, text, 0);

            holders(path, read, &text.within).into_iter().flat_map(move |within| {
                values.clone().into_iter().map(move |value| StringUse {
                    within: Some(within.clone()),
                    value,
                    site: text.site.clone(),
                    line: line(text.line),
                    passed: text.passed.clone(),
                    decorator: false,
                    helper: text.helper.clone(),
                })
            })
        })
        .collect();

    File {
        path: path.to_owned(),
        declarations,
        references: references.list,
        strings,
        relations: Vec::new(),
    }
}

/// What tells two references apart: the symbol each is in, none for the file as a whole, the name and
/// full name it names, its package and the entry point of it, the call it is an argument of, by its name
/// and the argument's position, and its line.
type Seen = (
    Option<String>,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<(String, Position)>,
    u32,
);

/// The references of one file, each once.
#[derive(Default)]
struct References {
    list: Vec<Reference>,
    seen: BTreeSet<Seen>,
}

impl References {
    /// Adds a use, from the symbol of the full name given, or from the file as a whole for none, with the
    /// call it is an argument of, unless it names that symbol itself or was added already.
    fn add(&mut self, within: Option<&str>, to: Target, call: Option<&Argument>, line: u32) {
        if within.is_some() && to.full.as_deref() == within {
            return;
        }

        let key = (
            within.map(str::to_owned),
            to.name.clone(),
            to.full.clone(),
            to.package.clone(),
            to.subpath.clone(),
            call.map(|argument| (argument.call.name.clone(), argument.position.clone())),
            line,
        );

        if self.seen.insert(key) {
            self.list.push(Reference {
                within: within.map(str::to_owned),
                to,
                call: call.cloned(),
                line,
                candidates: Vec::new(),
            });
        }
    }
}

/// The strings that give each file's own symbols their values: a constant declared as an export, or a
/// member of an exported object, each held by that symbol alone (yak-graph spec FACT-10).
fn constants(reading: &Reading) -> Constants<'_> {
    let mut constants = BTreeMap::new();

    for (path, read) in &reading.scripts.read {
        for text in &read.strings {
            let (Site::Declared(declared), [holder]) = (&text.site, text.within.as_slice()) else {
                continue;
            };
            let gives = holder == declared || holder.split_once('.').is_some_and(|(_, member)| member == declared);

            if gives {
                constants
                    .entry((path.as_str(), holder.as_str()))
                    .or_insert_with(Vec::new)
                    .push(text);
            }
        }
    }

    constants
}

/// Works out the values of a project's strings that read imports, keeping what each symbol they land on
/// was found to be, so that a symbol read many times, from one file or many, is worked out once at each
/// depth (spec MEMO-1 to MEMO-4). Its methods each take the lifetime of the strings they are given, which
/// may be shorter than the project's, as a symbol's strings are found by a name built for the read.
struct Follower<'s, 'f> {
    /// The project's reading, whose files the reads land in.
    reading: &'s Reading,
    /// Where each read of an import lands.
    landing: &'f Landing<'s>,
    /// The strings that give each file's own symbols their values.
    constants: &'f Constants<'s>,
    /// What each symbol was found to be, filled as it is first worked out.
    found: RefCell<Found<'s>>,
}

impl<'s> Follower<'s, '_> {
    /// A string's values: as its file works it out, with each read of an import given the value the file
    /// the import leads to gives it, followed no more than [`DEPTH`] imports deep (yak-graph spec FACT-10);
    /// a read that is the whole string gives each of the values that file gives it, one for each branch of
    /// a conditional (yak-graph spec FACT-12).
    fn valued<'t>(&self, path: &'t str, read: &'t Read, text: &'t Text, depth: usize) -> Vec<Value>
    where
        's: 't,
    {
        match &text.imported {
            Some(Worked::Unknown(Some(imported))) if depth < DEPTH => {
                let (values, _) = self.values_of(path, read, imported, depth);

                if values.is_empty() {
                    vec![Value::Unknown]
                } else {
                    values
                }
            }
            Some(worked) if depth < DEPTH => {
                vec![worked.settled(&mut |imported| self.known(path, read, imported, depth))]
            }
            Some(worked) => vec![worked.settled(&mut |_| None)],
            None => vec![text.value.clone()],
        }
    }

    /// The value a read of an import stands for in a part of a template: the one value the symbol it lands
    /// on is given, where that value is a constant or a template; nothing otherwise, as where the file that
    /// declares it gives it none, or gives it a conditional, whatever its branches are (yak-graph spec
    /// FACT-12).
    fn known<'t>(&self, path: &'t str, read: &'t Read, imported: &'t Imported, depth: usize) -> Option<Value>
    where
        's: 't,
    {
        match self.values_of(path, read, imported, depth) {
            (values, false) => match values.as_slice() {
                [value @ (Value::Constant(_) | Value::Template(_))] => Some(value.clone()),
                _ => None,
            },
            (_, true) => None,
        }
    }

    /// The values a read of an import stands for: those the symbol it lands on is given in the file that
    /// declares it, each once; where it lands in several files, the values they agree on, and none where
    /// they differ; none where a file that declares it gives it none. With them, whether a file gives it a
    /// conditional (yak-graph spec FACT-12).
    fn values_of<'t>(&self, path: &'t str, read: &'t Read, imported: &'t Imported, depth: usize) -> (Vec<Value>, bool)
    where
        's: 't,
    {
        let Some(import) = read.imports.get(imported.import) else {
            return (Vec::new(), false);
        };
        let mut given: Vec<Vec<Value>> = Vec::new();
        let mut conditional = false;

        // Read at the read's lifetime, which may be shorter than the project's.
        let landing: &Landing<'t> = self.landing;

        for (_, reached) in landing.of(path, imported.import, import, Some(&imported.name)) {
            for (file, export) in reached {
                let Some(export) = export else {
                    return (Vec::new(), conditional);
                };
                // A file that only passes the name on gives it no value of its own.
                let Some((file, target)) = self
                    .reading
                    .scripts
                    .read
                    .get_key_value(&file)
                    .filter(|(_, target)| target.exports.iter().any(|each| each.name == export))
                else {
                    continue;
                };
                let symbol = std::iter::once(export)
                    .chain(imported.members.iter().cloned())
                    .collect::<Vec<_>>()
                    .join(".");
                let Some(texts) = self.constants.get(&(file.as_str(), symbol.as_str())) else {
                    return (Vec::new(), conditional);
                };
                let (values, branch) = self.found(file, &symbol, target, texts, depth + 1);

                conditional |= branch;

                // Files agree when they give the same values, whatever order their branches are in.
                if !given
                    .iter()
                    .any(|each| each.len() == values.len() && each.iter().all(|value| values.contains(value)))
                {
                    given.push(values);
                }
            }
        }

        match given.as_slice() {
            [values] => (values.clone(), conditional),
            _ => (Vec::new(), conditional),
        }
    }

    /// What a symbol is found to be from the strings its file gives it, worked out at the depth given: its
    /// values, each once, and whether a string of it is a branch of a conditional. It is worked out once
    /// for each depth: the borrow of what was found ends before the strings are worked out, since they may
    /// read more symbols (spec MEMO-1, MEMO-2, MEMO-4).
    fn found<'t>(
        &self,
        file: &'s str,
        symbol: &str,
        target: &'t Read,
        texts: &[&'t Text],
        depth: usize,
    ) -> (Vec<Value>, bool)
    where
        's: 't,
    {
        let key = (file, symbol.to_owned(), depth);

        if let Some(found) = self.found.borrow().get(&key) {
            return found.clone();
        }

        let mut values = Vec::new();
        let mut branch = false;

        for text in texts {
            branch |= text.branch;

            for value in self.valued(file, target, text, depth) {
                if !values.contains(&value) {
                    values.push(value);
                }
            }
        }

        self.found.borrow_mut().insert(key, (values.clone(), branch));

        (values, branch)
    }
}

/// What a use of an import of a file names: the export it lands on in each file it is passed on to, or
/// all of a file for a use of every export, the member of it read off it where it is an object whose
/// members are symbols; a package's export by its name, with the package where a `package.json` lists
/// it; nothing for a module built into Node; and otherwise the name as written, unresolved (yak-graph
/// spec FACT-3, FACT-9).
fn targets<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
    path: &'s str,
    read: &'s Read,
    index: usize,
    name: Option<&'s str>,
    members: &[String],
) -> Vec<Target> {
    let written = name.unwrap_or(EVERY);

    match reading
        .resolved
        .get(path)
        .and_then(|imports| imports.get(index))
        .map(|resolution| &resolution.outcome)
    {
        Some(Led::Files(_)) => landing
            .of(path, index, &read.imports[index], name)
            .into_iter()
            .flat_map(|(start, reached)| {
                let landed: Vec<Target> = reached
                    .into_iter()
                    .flat_map(|(file, export)| {
                        let Some(target) = reading.scripts.read.get(&file) else {
                            return Vec::new();
                        };

                        match export {
                            Some(export) => vec![refined(&file, target, &export, members)],
                            None => std::iter::once(EVERY)
                                .chain(target.exports.iter().map(|each| each.name.as_str()))
                                .map(|each| resolved(&file, target, each))
                                .collect(),
                        }
                    })
                    .collect();

                if landed.is_empty() {
                    // A name a file the import leads to neither declares nor passes on, as a Vue
                    // component's default export or a CommonJS script's beside its type declaration
                    // twin, lands on that file's `*` where it was read.
                    reading
                        .scripts
                        .read
                        .get(start)
                        .map(|target| resolved(start, target, written))
                        .into_iter()
                        .collect()
                } else {
                    landed
                }
            })
            .collect(),
        Some(Led::Outside(Place::Builtin)) => Vec::new(),
        Some(Led::Outside(Place::Package { name: package, listed })) => {
            let mut target = unresolved(written, listed.then(|| package.clone()));

            // The entry point of the package the import names, where its import lands in the publisher's
            // source (yak-graph spec LINK-4).
            if *listed {
                target.subpath = Some(resolve::subpath(&read.imports[index].specifier));
            }

            vec![target]
        }
        _ => vec![unresolved(written, None)],
    }
}

/// What a name a file passes on through the import at the place given is a use of: each single export a
/// use of the name lands on, with the `*` of each file it passes through on the way, or the export of a
/// package the project lists. A landing on a whole file, as a namespace passed on is, or on the file
/// itself, is none, and so is an import that leads nowhere the reader can name (re-export spec REX-1,
/// REX-1a, REX-2, REX-3).
fn passed_on<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
    path: &'s str,
    read: &'s Read,
    index: usize,
    name: &'s str,
) -> Vec<Target> {
    match reading
        .resolved
        .get(path)
        .and_then(|imports| imports.get(index))
        .map(|resolution| &resolution.outcome)
    {
        Some(Led::Files(_)) => landing
            .of(path, index, &read.imports[index], Some(name))
            .into_iter()
            .filter(|(start, _)| *start != path)
            .flat_map(|(start, reached)| {
                if reached.is_empty() {
                    // A name the file the import leads to neither declares nor passes on lands on its `*`,
                    // as a use of it does.
                    return reading
                        .scripts
                        .read
                        .get(start)
                        .map(|target| resolved(start, target, name))
                        .into_iter()
                        .collect();
                }

                reached
                    .into_iter()
                    .filter(|(file, _)| file != path)
                    .filter_map(|(file, export)| {
                        let target = reading.scripts.read.get(&file)?;

                        Some(refined(&file, target, &export?, &[]))
                    })
                    .collect::<Vec<_>>()
            })
            .collect(),
        Some(Led::Outside(Place::Package {
            name: package,
            listed: true,
        })) => {
            let mut target = unresolved(name, Some(package.clone()));

            target.subpath = Some(resolve::subpath(&read.imports[index].specifier));

            vec![target]
        }
        _ => Vec::new(),
    }
}

/// A use the reader resolved to an export of a file it read: that export, or `*` when the file declares
/// no export of that name, as a Vue component's default export or a name the file only passes on.
fn resolved(path: &str, read: &Read, name: &str) -> Target {
    Target {
        name: name.to_owned(),
        full: Some(symbol(path, read, name)),
        namespaces: Vec::new(),
        arity: 0,
        package: None,
        subpath: None,
        module: None,
    }
}

/// A use of a file's export with the members read off it by name: the deepest member of an exported
/// object those reads name, or else the export itself (yak-graph spec FACT-9).
fn refined(path: &str, read: &Read, name: &str, members: &[String]) -> Target {
    (1..=members.len())
        .rev()
        .map(|count| {
            std::iter::once(name)
                .chain(members[..count].iter().map(String::as_str))
                .collect::<Vec<_>>()
                .join(".")
        })
        .find(|member| read.members.iter().any(|each| each.name == *member))
        .map_or_else(
            || resolved(path, read, name),
            |member| Target {
                name: member.clone(),
                full: Some(full(path, &member)),
                namespaces: Vec::new(),
                arity: 0,
                package: None,
                subpath: None,
                module: None,
            },
        )
}

/// A use the reader could not resolve, by the name it is written as.
fn unresolved(name: &str, package: Option<String>) -> Target {
    Target {
        name: name.to_owned(),
        full: None,
        namespaces: Vec::new(),
        arity: 0,
        package,
        subpath: None,
        module: None,
    }
}

/// The full names of the symbols a use is in: each export whose declaration holds it, or the innermost
/// member of an exported object that does, or `*` outside every one.
fn holders(path: &str, read: &Read, within: &[String]) -> Vec<String> {
    if within.is_empty() {
        vec![full(path, EVERY)]
    } else {
        within.iter().map(|name| symbol(path, read, name)).collect()
    }
}

/// The full name of a file's export, or of a member of an exported object: the file's path, then its
/// name, or `*` when the file declares no export or member of that name.
fn symbol(path: &str, read: &Read, name: &str) -> String {
    if read.exports.iter().any(|each| each.name == name) || read.members.iter().any(|each| each.name == name) {
        full(path, name)
    } else {
        full(path, EVERY)
    }
}

/// The full name of a symbol of a file.
fn full(path: &str, name: &str) -> String {
    format!("{path}.{name}")
}

/// A file's export, or its `*`, as a declaration.
fn export(path: &str, name: &str, line: u32) -> Declaration {
    Declaration {
        kind: SymbolKind::Export,
        name: name.to_owned(),
        namespace: Some(path.to_owned()),
        within: None,
        arity: 0,
        line,
    }
}

/// A line counted from one, as the facts hold it.
fn line(line: usize) -> u32 {
    u32::try_from(line).unwrap_or(u32::MAX)
}

/// The packages the project's `package.json` files publish, each that has a name and is not private, with
/// the source each entry point leads to, and those they depend on, with the range each asks for
/// (yak-graph spec FACT-6, LINK-4).
fn packaged<'s>(reading: &'s Reading, landing: &Landing<'s>) -> (Vec<Published>, Vec<Dependency>) {
    let mut published = Vec::new();
    let mut dependencies = Vec::new();

    for package in &reading.packages.list {
        let file = packages::manifest_path(&package.folder);
        let at = |key: &str| package.lines.get(key).copied().unwrap_or(1);

        if let Some(name) = package.name.as_ref().filter(|_| !package.private) {
            published.push(Published {
                ecosystem: Ecosystem::Npm,
                name: name.clone(),
                version: package.version.clone(),
                file: file.clone(),
                line: at("name"),
                entries: reading
                    .served
                    .get(&package.folder)
                    .into_iter()
                    .flatten()
                    .map(|(subpath, files)| entry(reading, landing, subpath, files))
                    .collect(),
                modules: Vec::new(),
            });
        }

        dependencies.extend(package.dependencies.iter().map(|(name, range)| Dependency {
            ecosystem: Ecosystem::Npm,
            name: name.clone(),
            range: Some(range.clone()),
            file: file.clone(),
            line: at(name),
        }));
    }

    (published, dependencies)
}

/// An entry point of a published package, with the export that declares each name it offers, followed
/// through its files' re-exports to the file that declares it; a namespace passed on names that file's `*`
/// and each of its exports, as a use of it inside the project does (yak-graph spec LINK-4).
fn entry<'s>(reading: &'s Reading, landing: &Landing<'s>, subpath: &str, files: &'s [String]) -> Entry {
    let mut exports = BTreeSet::new();
    let mut passes = false;

    for file in files {
        let (declared, passing) = landing.declared(file);

        passes |= passing;

        for (name, path, export) in declared {
            match export {
                Some(export) => {
                    exports.insert((name.to_owned(), full(path, export)));
                }
                None => exports.extend(
                    std::iter::once(EVERY)
                        .chain(
                            reading
                                .scripts
                                .read
                                .get(path)
                                .into_iter()
                                .flat_map(|target| target.exports.iter().map(|each| each.name.as_str())),
                        )
                        .map(|each| (name.to_owned(), full(path, each))),
                ),
            }
        }
    }

    Entry {
        subpath: subpath.to_owned(),
        files: files.to_vec(),
        exports: exports.into_iter().collect(),
        passes,
    }
}
