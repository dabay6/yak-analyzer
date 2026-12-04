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

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use super::{Outcome, Reader, Request};
use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, Entry, Facts, File, Published, Reference, StringUse, SymbolKind,
    Target, Unparsed,
};
use crate::hand_off::HandOff;
use crate::hand_off::rules::Position;
use crate::imports::{EVERY, Named, Read};
use crate::packages;
use crate::reading::{self, Reading};
use crate::resolve::{self, Outcome as Led, Place};
use crate::uses::Landing;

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
        };

        match reading::store(&handed, request.listing.clone()) {
            Ok(reading) => Outcome::Read(facts(&reading)),
            Err(stop) => Outcome::Skipped(stop.text().to_owned()),
        }
    }
}

/// The facts of a store's reading of one project.
fn facts(reading: &Reading) -> Facts {
    let landing = Landing::new(&reading.scripts, &reading.resolved);
    let files = reading
        .scripts
        .read
        .iter()
        .map(|(path, read)| file(reading, &landing, path, read))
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
fn file<'s>(reading: &'s Reading, landing: &Landing<'s>, path: &'s str, read: &'s Read) -> File {
    let mut declarations = vec![export(path, EVERY, 1)];
    let mut references = References::default();

    for each in &read.exports {
        declarations.push(export(path, &each.name, line(each.line)));
        // An export depends on the file's own code outside every export.
        references.add(
            &full(path, &each.name),
            resolved(path, read, EVERY),
            None,
            line(each.line),
        );
    }

    for refer in &read.refers {
        let targets = match &refer.to {
            Named::Own(name) => vec![resolved(path, read, name)],
            Named::Import { import, name } => targets(reading, landing, path, read, *import, name.as_deref()),
        };

        for within in holders(path, read, &refer.within) {
            for target in &targets {
                references.add(&within, target.clone(), refer.call.as_ref(), line(refer.line));
            }
        }
    }

    let strings = read
        .strings
        .iter()
        .flat_map(|text| {
            holders(path, read, &text.within).into_iter().map(|within| StringUse {
                within: Some(within),
                value: text.value.clone(),
                site: text.site.clone(),
                line: line(text.line),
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

/// What tells two references apart: the symbol each is in, the name and full name it names, its package
/// and the entry point of it, the call it is an argument of, by its name and the argument's position, and
/// its line.
type Seen = (
    String,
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
    /// Adds a use, from the symbol of the full name given, with the call it is an argument of, unless it
    /// names that symbol itself or was added already.
    fn add(&mut self, within: &str, to: Target, call: Option<&Argument>, line: u32) {
        if to.full.as_deref() == Some(within) {
            return;
        }

        let key = (
            within.to_owned(),
            to.name.clone(),
            to.full.clone(),
            to.package.clone(),
            to.subpath.clone(),
            call.map(|argument| (argument.call.name.clone(), argument.position.clone())),
            line,
        );

        if self.seen.insert(key) {
            self.list.push(Reference {
                within: Some(within.to_owned()),
                to,
                call: call.cloned(),
                line,
            });
        }
    }
}

/// What a use of an import of a file names: the export it lands on in each file it is passed on to, or
/// all of a file for a use of every export; a package's export by its name, with the package where a
/// `package.json` lists it; nothing for a module built into Node; and otherwise the name as written,
/// unresolved (yak-graph spec FACT-3).
fn targets<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
    path: &'s str,
    read: &'s Read,
    index: usize,
    name: Option<&'s str>,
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
                            Some(export) => vec![resolved(&file, target, &export)],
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
    }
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
    }
}

/// The full names of the symbols a use is in: each export whose declaration holds it, or `*` outside
/// every one.
fn holders(path: &str, read: &Read, within: &[String]) -> Vec<String> {
    if within.is_empty() {
        vec![full(path, EVERY)]
    } else {
        within.iter().map(|name| symbol(path, read, name)).collect()
    }
}

/// The full name of a file's export: the file's path, then its name, or `*` when the file declares no
/// export of that name.
fn symbol(path: &str, read: &Read, name: &str) -> String {
    if read.exports.iter().any(|each| each.name == name) {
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
