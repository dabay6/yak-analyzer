//! The package links: a project that depends on a package another project of the graph publishes links
//! to it, with the range it asks for and the version the publisher's source states, and each of its
//! references into the package lands on the symbol of that name in the publisher's source, or on the
//! package as a whole (yak-graph spec RULE-6, LINK-4). An import of a TypeScript or JavaScript package
//! lands on the source file its entry point leads to in the publisher, by the existing reading's mapping
//! of build output back to source.
//!
//! A Python import of a module outside the project lands in each publisher whose top-level modules
//! hold the first name of the module it names: on the symbol of its dotted name there, else the class
//! or module that holds it, else the package as a whole (yak-graph Python spec PKG-4).
//!
//! Two projects that publish one name make the link ambiguous, both listed. A package's name compares
//! as its ecosystem compares it: npm's exactly, `NuGet`'s without regard to letter case. A project's
//! dependency on a package it publishes itself is not a package link: inside one project, the reader's
//! own reference is the link (yak-graph spec LINK-1).

// cspell:ignore rfind

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use super::{End, EndKind, Index, Link, LinkKind, Place, linked, projects};
use crate::facts::{Dependency, Ecosystem, Entry, File, Published, Reference};
use crate::imports::EVERY;

/// The packages the project depends on and those it publishes, as link ends.
pub fn ends(index: &Index<'_>) -> Vec<End> {
    let facts = index.project.facts;

    facts
        .dependencies
        .iter()
        .map(|dependency| dependency_end(index, dependency))
        .chain(facts.published.iter().map(|published| End {
            place: index.place(&published.file, None, published.line),
            kind: EndKind::Publication {
                ecosystem: published.ecosystem,
                name: published.name.clone(),
                version: published.version.clone(),
            },
        }))
        .collect()
}

/// Links each dependency to the other projects that publish its package, with the references into the
/// package, and gives the dependencies no project publishes; a dependency on a package the project
/// publishes itself is neither.
pub fn links(indexes: &[Index<'_>]) -> (Vec<Link>, Vec<End>) {
    let mut links = Vec::new();
    let mut unmatched = Vec::new();

    for index in indexes {
        for (at, dependency) in index.project.facts.dependencies.iter().enumerate() {
            // A package the project publishes itself is reached by the reader's own references (yak-graph
            // spec LINK-1).
            if index
                .project
                .facts
                .published
                .iter()
                .any(|published| same_package(published, dependency))
            {
                continue;
            }

            let publishers: Vec<(&Index<'_>, &Published)> = indexes
                .iter()
                .filter(|other| other.project.id != index.project.id)
                .flat_map(|other| {
                    other
                        .project
                        .facts
                        .published
                        .iter()
                        .filter(|published| same_package(published, dependency))
                        .map(move |published| (other, published))
                })
                .collect();
            let end = dependency_end(index, dependency);

            if publishers.is_empty() {
                unmatched.push(end);
                continue;
            }

            let targets: Vec<(Place, LinkKind)> = publishers
                .iter()
                .map(|(other, published)| {
                    (
                        other.place(&published.file, None, published.line),
                        package(dependency, published),
                    )
                })
                .collect();
            let ambiguous = projects(targets.iter().map(|(place, _)| place)) > 1;

            links.extend(linked(&end.place, targets, ambiguous));

            // The references into a package land once, with the range of the project's first entry for it.
            let first = !index.project.facts.dependencies[..at].iter().any(|earlier| {
                earlier.ecosystem == dependency.ecosystem
                    && same_name(dependency.ecosystem, &earlier.name, &dependency.name)
            });

            if first {
                links.extend(landed(index, dependency, &publishers));
            }
        }
    }

    (links, unmatched)
}

/// Where each of the depending project's references into the package lands: for an import of an entry
/// point the publisher's source serves, the export that declares the name it uses in that source, through
/// the entry's re-exports, or all of the file where it passes nothing on; otherwise the symbol of the name
/// it is written as, in full, under each namespace it may be in, or as written, in each publisher's
/// source; or each publisher's package as a whole when none declares one. One landing is exact, several
/// ambiguous, save that the places an entry's names lead to in one file are one landing (yak-graph spec
/// LINK-4, CS-3). Each link carries the range of the dependency given, the project's first entry for the
/// package.
fn landed(index: &Index<'_>, dependency: &Dependency, publishers: &[(&Index<'_>, &Published)]) -> Vec<Link> {
    let mut links = Vec::new();

    for file in index.files() {
        for reference in &file.references {
            let to = &reference.to;

            if let Some(module) = &to.module {
                links.extend(module_landed(index, file, reference, module, dependency, publishers));
                continue;
            }

            let Some(holder) = &to.package else {
                continue;
            };

            if !same_name(dependency.ecosystem, holder, &dependency.name) {
                continue;
            }

            let written: Vec<String> = to
                .full
                .iter()
                .cloned()
                .chain(to.namespaces.iter().map(|namespace| format!("{namespace}.{}", to.name)))
                .chain([to.name.clone()])
                .collect();
            // Each place, with whether an entry point's names led to it.
            let mut found: Vec<(Place, LinkKind, bool)> = publishers
                .iter()
                .flat_map(|(other, published)| {
                    let entry = served(published, to.subpath.as_deref());

                    // An import of an entry point the publisher's source serves lands on that source: the
                    // export that declares the name it uses, through the entry's re-exports, else all of
                    // each file of the entry where none passes a name on (yak-graph spec LINK-4).
                    let names = match entry {
                        Some(entry) => {
                            let declared: Vec<String> = entry
                                .exports
                                .iter()
                                .filter(|(name, _)| *name == to.name)
                                .map(|(_, full)| full.clone())
                                .collect();

                            if declared.is_empty() && !entry.passes {
                                entry.files.iter().map(|file| format!("{file}.{EVERY}")).collect()
                            } else {
                                declared
                            }
                        }
                        None => written.clone(),
                    };

                    names
                        .into_iter()
                        .filter_map(|name| {
                            other.find(&name).map(|(path, declaration)| {
                                (
                                    other.place(path, Some(&name), declaration.line),
                                    package(dependency, published),
                                    entry.is_some(),
                                )
                            })
                        })
                        .collect::<Vec<_>>()
                })
                .collect();

            if found.is_empty() {
                found = publishers
                    .iter()
                    .map(|(other, published)| {
                        (
                            other.place(&published.file, None, published.line),
                            package(dependency, published),
                            false,
                        )
                    })
                    .collect();
            }

            // The places an entry point's names lead to in one file are one choice, as all of a namespace
            // the entry passes on is; any other place is a choice of its own.
            let ambiguous = found
                .iter()
                .map(|(place, _, entry)| (&place.project, &place.file, (!entry).then_some(place)))
                .collect::<BTreeSet<_>>()
                .len()
                > 1;
            let mut targets: Vec<(Place, LinkKind)> = found.into_iter().map(|(place, kind, _)| (place, kind)).collect();

            targets.sort();
            targets.dedup();

            links.extend(linked(
                &index.place(&file.path, reference.within.as_deref(), reference.line),
                targets,
                ambiguous,
            ));
        }
    }

    links
}

/// Where a Python reference to a module outside the project lands, when a publisher of the dependency
/// given holds the module's first name among its top-level modules: in each such publisher, on the symbol
/// of the reference's dotted name, else the nearest symbol that holds it, out to the module, else the
/// package as a whole. One publisher is exact, several ambiguous (yak-graph Python spec PKG-4).
fn module_landed(
    index: &Index<'_>,
    file: &File,
    reference: &Reference,
    module: &str,
    dependency: &Dependency,
    publishers: &[(&Index<'_>, &Published)],
) -> Vec<Link> {
    let top = module.split('.').next().unwrap_or(module);
    let mut targets: Vec<(Place, LinkKind)> = publishers
        .iter()
        .filter(|(_, published)| published.ecosystem == Ecosystem::Python)
        .filter_map(|(other, published)| {
            let base = provided(published, top)?;
            // The reference's dotted name and its module's, as the publisher names them from its root.
            let full = format!("{base}{}", reference.to.name.strip_prefix(top).unwrap_or_default());
            let outermost = format!("{base}{}", module.strip_prefix(top).unwrap_or_default());
            let place = std::iter::successors(Some(full.as_str()), |name| {
                name.rfind('.')
                    .map(|dot| &name[..dot])
                    .filter(|name| name.len() >= outermost.len())
            })
            .find_map(|name| {
                other
                    .find(name)
                    .map(|(path, declaration)| other.place(path, Some(name), declaration.line))
            })
            .unwrap_or_else(|| other.place(&published.file, None, published.line));

            Some((place, package(dependency, published)))
        })
        .collect();

    targets.sort();
    targets.dedup();

    let ambiguous = projects(targets.iter().map(|(place, _)| place)) > 1;

    linked(
        &index.place(&file.path, reference.within.as_deref(), reference.line),
        targets,
        ambiguous,
    )
}

/// The dotted name, from the publisher's root, of its top-level module of the name given, as `src.shared`
/// for `shared` under `src/` (yak-graph Python spec PKG-1, PYF-1a).
fn provided(published: &Published, top: &str) -> Option<String> {
    published.modules.iter().find_map(|path| {
        let path = path.strip_suffix(".py").unwrap_or(path);
        let name = path.rsplit_once('/').map_or(path, |(_, name)| name);

        (name == top).then(|| path.replace('/', "."))
    })
}

/// The entry point of a package an import names, in its publisher's source, where the import names one
/// and the publisher's reader could tell (yak-graph spec LINK-4).
fn served<'p>(published: &'p Published, subpath: Option<&str>) -> Option<&'p Entry> {
    let subpath = subpath?;

    published.entries.iter().find(|entry| entry.subpath == subpath)
}

/// The package link from a dependency to one of its publishers, with the range asked for and the
/// version published.
fn package(dependency: &Dependency, published: &Published) -> LinkKind {
    LinkKind::Package {
        range: dependency.range.clone(),
        version: published.version.clone(),
    }
}

/// A dependency as a link end.
fn dependency_end(index: &Index<'_>, dependency: &Dependency) -> End {
    End {
        place: index.place(&dependency.file, None, dependency.line),
        kind: EndKind::Dependency {
            ecosystem: dependency.ecosystem,
            name: dependency.name.clone(),
            range: dependency.range.clone(),
        },
    }
}

/// Whether a project publishes the package a dependency names.
fn same_package(published: &Published, dependency: &Dependency) -> bool {
    published.ecosystem == dependency.ecosystem && same_name(dependency.ecosystem, &published.name, &dependency.name)
}

/// Whether two package names are one, as the ecosystem compares them: Python's as PEP 503 normalizes them
/// (yak-graph Python spec PKG-3).
fn same_name(ecosystem: Ecosystem, one: &str, other: &str) -> bool {
    match ecosystem {
        Ecosystem::Npm => one == other,
        Ecosystem::NuGet => one.eq_ignore_ascii_case(other),
        Ecosystem::Python => normalized(one) == normalized(other),
    }
}

/// A Python package's name as PEP 503 normalizes it: in lower case, with each run of `-`, `_` and `.` as one
/// `-`.
fn normalized(name: &str) -> String {
    let mut normal = String::with_capacity(name.len());

    for character in name.chars() {
        if matches!(character, '-' | '_' | '.') {
            if !normal.ends_with('-') {
                normal.push('-');
            }
        } else {
            normal.extend(character.to_lowercase());
        }
    }

    normal
}
