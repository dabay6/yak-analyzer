//! Reads every project of a store afresh: lists each project's files through git, gives each reader the
//! files whose extensions it takes, and reads the projects in the order of their ids, each reader started
//! at most once and shut down once it has read the last project it takes (yak-graph spec READ-4, READ-6,
//! PROTO-1, PROTO-5, SKIP-1 to SKIP-3, FACT-5, FRESH-1).
//!
//! The built-in reader takes every file the existing reading takes, with each `package.json`, tsconfig and
//! the root's workspace list, which no other reader is given. Every other file goes to the reader entry
//! one of whose file names names it, else to the one with the longest extension its name ends with, letter
//! case aside; a file no entry takes, or one the declarations mark as data, is not in the graph. A project
//! whose files git cannot list is skipped whole; a reader that cannot read a project skips the files it
//! takes, and the project is skipped in part.

#[cfg(test)]
mod tests;

use std::path::Path;
use std::time::{Duration, Instant};

use super::built_in::BuiltIn;
use super::external::{External, Limits};
use super::{Outcome, Reader, Request};
use crate::facts::Facts;
use crate::files::{self, Kind, Listing};
use crate::git;
use crate::hand_off::HandOff;
use crate::hand_off::store::{self, Project, Store, Supply};
use crate::marks;
use crate::packages::PNPM_LIST;
use crate::stop::Stop;
use crate::work_tree::WorkTree;

/// The language a skip of the built-in reader's files names (yak-graph spec SKIP-1).
pub const BUILT_IN: &str = "TypeScript and JavaScript";

/// The kinds of link end the built-in reader's files supply (yak-graph spec LINK-6).
const BUILT_IN_SUPPLIES: [Supply; 3] = [Supply::Route, Supply::Call, Supply::Package];

/// What was read of a store: each project, and the time each reader took (yak-graph spec SPEED-1).
pub struct Reading {
    /// What was read of each project, in the order of their ids.
    pub reads: Vec<Read>,
    /// The time each reader took: the built-in reader's first, then each entry's in the hand-off file's
    /// order.
    pub spent: Vec<Spent>,
}

/// The time one reader took over every project it read (yak-graph spec SPEED-1).
#[derive(Debug, PartialEq)]
pub struct Spent {
    /// The reader's name, or `BUILT_IN`.
    pub reader: String,
    /// Starting it and reading its `hello`; nothing for the built-in reader.
    pub starting: Duration,
    /// Reading the projects, after it started.
    pub reading: Duration,
}

/// A reader, and the time its reading took.
struct Timed<'r> {
    /// The reader.
    reader: &'r mut dyn Reader,
    /// The time its `read` took, over every project.
    spent: Duration,
}

impl<'r> Timed<'r> {
    /// The reader given, with no time spent yet.
    fn new(reader: &'r mut dyn Reader) -> Self {
        Self {
            reader,
            spent: Duration::ZERO,
        }
    }
}

impl Reader for Timed<'_> {
    fn read(&mut self, request: &Request<'_>) -> Outcome {
        let began = Instant::now();
        let outcome = self.reader.read(request);

        self.spent += began.elapsed();

        outcome
    }

    fn finish(&mut self) {
        self.reader.finish();
    }
}

/// What was read of one project.
#[derive(Debug, PartialEq)]
pub struct Read {
    /// The project's id.
    pub id: String,
    /// Every reader's facts of its files, the built-in reader's first, then each entry's in the hand-off
    /// file's order.
    pub facts: Facts,
    /// The project's files that were not read, with why and the fix (yak-graph spec SKIP-1).
    pub skips: Vec<Skip>,
    /// The kinds of link end the files not read would have supplied, each once (yak-graph spec LINK-6).
    pub unread: Vec<Supply>,
}

/// Files of a project that were not read, with why and the fix (yak-graph spec SKIP-1).
#[derive(Debug, PartialEq)]
pub enum Skip {
    /// None of its files: git could not list them (yak-graph spec FACT-5).
    Whole(String),
    /// The files one reader takes.
    Part {
        /// The reader's name, or `BUILT_IN`.
        reader: String,
        /// Why, and the fix.
        line: String,
    },
}

/// A project's files, as the readers take them.
struct Listed {
    /// The whole list, from which the built-in reader takes what it reads.
    all: Listing,
    /// The working tree the list was read from.
    work: WorkTree,
    /// For each reader entry, in the hand-off file's order, the files whose extensions it takes.
    taken: Vec<Listing>,
}

/// Reads every project of the store, starting the reader programs it names in the folder given, the one
/// that holds the hand-off file (yak-graph spec READ-6). A git that cannot be started, or is too old,
/// stops the run.
pub fn read(store: &Store, home: &Path) -> Result<Reading, Stop> {
    git::usable()?;

    let mut built_in = BuiltIn;
    let mut externals: Vec<External<'_>> = store
        .readers
        .iter()
        .map(|entry| External::new(entry, home, Limits::STANDARD))
        .collect();
    let mut built_in = Timed::new(&mut built_in);
    let mut timed: Vec<Timed<'_>> = externals.iter_mut().map(|external| Timed::new(external)).collect();
    let mut readers: Vec<&mut dyn Reader> = timed.iter_mut().map(|timed| timed as &mut dyn Reader).collect();
    let reads = read_with(store, &mut built_in, &mut readers);
    let taken: Vec<Duration> = timed.iter().map(|timed| timed.spent).collect();
    let mut spent = vec![Spent {
        reader: BUILT_IN.to_owned(),
        starting: Duration::ZERO,
        reading: built_in.spent,
    }];

    drop(timed);
    spent.extend(externals.iter().zip(taken).map(|(external, taken)| Spent {
        reader: external.name().to_owned(),
        starting: external.starting(),
        reading: taken.saturating_sub(external.starting()),
    }));

    Ok(Reading { reads, spent })
}

/// Reads every project of the store with the readers given: the built-in one, and one for each of the
/// store's reader entries, in the entries' order.
fn read_with(store: &Store, built_in: &mut dyn Reader, readers: &mut [&mut dyn Reader]) -> Vec<Read> {
    let mut projects: Vec<&Project> = store.projects.iter().collect();

    // By UTF-8 bytes, so which projects a failure skips is the same on every run (yak-graph spec SKIP-3).
    projects.sort_by(|one, other| one.id.cmp(&other.id));

    let listed: Vec<Result<Listed, String>> = projects.iter().map(|project| listed(project, store)).collect();
    // The last project each reader takes, after which it is shut down; a reader no project needs is never
    // started.
    let last: Vec<Option<usize>> = (0..readers.len())
        .map(|reader| {
            listed.iter().rposition(|listed| {
                listed
                    .as_ref()
                    .is_ok_and(|listed| !listed.taken[reader].files.is_empty())
            })
        })
        .collect();
    let mut reads = Vec::with_capacity(projects.len());

    for (index, (project, listed)) in projects.iter().zip(listed).enumerate() {
        reads.push(match listed {
            Ok(listed) => read_project(project, store, &listed, built_in, readers),
            Err(line) => skipped_whole(project, store, line),
        });

        for (reader, last) in readers.iter_mut().zip(&last) {
            if *last == Some(index) {
                reader.finish();
            }
        }
    }

    reads
}

/// A project's files as git lists them, read in-process or through git, the whole list and each reader
/// entry's, or the line it is skipped with when they cannot be listed (yak-graph spec READ-4, FACT-5;
/// entry points at fallow's time spec WT-8).
fn listed(project: &Project, store: &Store) -> Result<Listed, String> {
    let mut notices = Vec::new();
    let work = WorkTree::open(project.root.clone(), &mut notices);
    let all = files::list(&work, &mut notices).map_err(|stop| stop.text().to_owned())?;
    let handed = HandOff {
        root: project.root.clone(),
        folders: project.folders.clone(),
        truncated: project.truncated,
        stacks: project.stacks.clone(),
        siblings: None,
        base: None,
    };
    let marks = marks::apply(&all.files, Some(&handed), &mut notices).map_err(|stop| stop.text().to_owned())?;
    let mut taken: Vec<Listing> = store.readers.iter().map(|_| Listing::default()).collect();

    for file in &all.files {
        // The built-in reader's files, the root's workspace list among them, are never another reader's
        // (yak-graph spec HO-2); a file declared data is not in the graph.
        if file.kind != Kind::Other || file.path == PNPM_LIST || marks.data.contains(&file.path) {
            continue;
        }

        if let Some(reader) = taker(&store.readers, &file.path) {
            taken[reader].files.push(file.clone());
        }
    }

    Ok(Listed { all, work, taken })
}

/// The reader entry that takes a file: the one one of whose file names names it, else the one with the
/// longest extension its name ends with, letter case aside (yak-graph spec READ-4; yak-graph Python spec
/// HOX-1).
fn taker(readers: &[store::Reader], path: &str) -> Option<usize> {
    let name = path.rsplit('/').next().unwrap_or(path).to_lowercase();

    if let Some(index) = readers
        .iter()
        .position(|reader| reader.file_names.iter().any(|given| store::names_file(given, &name)))
    {
        return Some(index);
    }

    readers
        .iter()
        .enumerate()
        .flat_map(|(index, reader)| reader.extensions.iter().map(move |extension| (index, extension)))
        .filter(|(_, extension)| name.len() > extension.len() && name.ends_with(extension.as_str()))
        .max_by_key(|(_, extension)| extension.len())
        .map(|(index, _)| index)
}

/// Reads one project with each reader that takes files of it.
fn read_project(
    project: &Project,
    store: &Store,
    listed: &Listed,
    built_in: &mut dyn Reader,
    readers: &mut [&mut dyn Reader],
) -> Read {
    let mut read = Read {
        id: project.id.clone(),
        facts: Facts::default(),
        skips: Vec::new(),
        unread: Vec::new(),
    };
    let outcome = built_in.read(&Request {
        project,
        listing: &listed.all,
        work: &listed.work,
    });

    read.take(outcome, BUILT_IN, &BUILT_IN_SUPPLIES);

    for ((reader, entry), taken) in readers.iter_mut().zip(&store.readers).zip(&listed.taken) {
        if taken.files.is_empty() {
            continue;
        }

        let outcome = reader.read(&Request {
            project,
            listing: taken,
            work: &listed.work,
        });

        read.take(outcome, &entry.name, &entry.supplies);
    }

    read
}

/// A project none of whose files could be read: every reader's kinds of link end are unread.
fn skipped_whole(project: &Project, store: &Store, line: String) -> Read {
    let mut read = Read {
        id: project.id.clone(),
        facts: Facts::default(),
        skips: vec![Skip::Whole(line)],
        unread: Vec::new(),
    };

    read.not_read(&BUILT_IN_SUPPLIES);

    for entry in &store.readers {
        read.not_read(&entry.supplies);
    }

    read
}

impl Read {
    /// Takes in what one reader made of the project: its facts, or its skip with what its files supply.
    fn take(&mut self, outcome: Outcome, reader: &str, supplies: &[Supply]) {
        match outcome {
            Outcome::Read(facts) => {
                self.facts.files.extend(facts.files);
                self.facts.published.extend(facts.published);
                self.facts.dependencies.extend(facts.dependencies);
                self.facts.unparsed.extend(facts.unparsed);
                self.facts.notes.extend(facts.notes);
            }
            Outcome::Skipped(line) => {
                self.skips.push(Skip::Part {
                    reader: reader.to_owned(),
                    line,
                });
                self.not_read(supplies);
            }
        }
    }

    /// Notes the kinds of link end that files not read would have supplied, each once.
    fn not_read(&mut self, supplies: &[Supply]) {
        for supply in supplies {
            if !self.unread.contains(supply) {
                self.unread.push(*supply);
            }
        }
    }
}
