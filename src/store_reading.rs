//! A store's reading, as `impact` and `links` take it: the hand-off file of format 2, every project it
//! lists read afresh by its readers, from the root the file gives, and what each project's checkout was
//! (yak-graph spec SCOPE-1 to SCOPE-3, FRESH-1, IMP-5).
//!
//! The analyzer reads the projects the file lists and no other folder; a worktree stands in for its
//! project's checkout when yak writes the worktree's folder as the project's root.

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use crate::facts::{Facts, Note, Unparsed};
use crate::git;
use crate::hand_off::store::{self, Store};
use crate::linking::{EndKind, Graph, Project};
use crate::readers::run::{self, Read, Skip, Spent};
use crate::stop::Stop;

/// What was read of a store.
pub struct StoreReading {
    /// The hand-off file's store.
    pub store: Store,
    /// What was read of each project, in the order of their ids.
    pub reads: Vec<Read>,
    /// Each project's checkout as it was read, in the same order.
    pub checkouts: Vec<Checkout>,
    /// The time each reader took (yak-graph spec SPEED-1).
    pub spent: Vec<Spent>,
}

/// A project's checkout as it was read (yak-graph spec SCOPE-3).
pub struct Checkout {
    /// The folder read: the project's root in the hand-off file.
    pub folder: PathBuf,
    /// The commit checked out and whether there were changes not committed, or nothing when git could not
    /// tell.
    pub state: Option<git::State>,
}

/// What one project's reading could not see, for an answer to say (yak-graph spec IMP-5).
pub struct Seen<'a> {
    /// The project's id.
    pub id: &'a str,
    /// Its checkout as it was read.
    pub checkout: &'a Checkout,
    /// Its files that were not read, with why and the fix.
    pub skips: &'a [Skip],
    /// The files given that did not parse or could not be read.
    pub unparsed: &'a [Unparsed],
    /// What a reader did not follow in a file.
    pub notes: &'a [Note],
    /// How many uses of a symbol its readers could not resolve.
    pub unresolved: usize,
}

/// How many call ends in the graph matched nothing, of each kind: those made at run time, and those with
/// a constant path or name that matched no other end (yak-graph spec IMP-5).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Unmatched {
    /// HTTP calls.
    pub http_calls: usize,
    /// Procedure calls.
    pub procedure_calls: usize,
    /// Packages a project depends on that no project of the store publishes.
    pub dependencies: usize,
}

impl Unmatched {
    /// Whether any call end matched nothing.
    pub const fn any(&self) -> bool {
        self.http_calls + self.procedure_calls + self.dependencies > 0
    }
}

/// Reads the store the hand-off file of format 2 at the path given describes: every project, with its
/// readers started in the folder that holds the file (yak-graph spec READ-6), and each project's commit
/// and changes. A file that cannot be used, or a git that cannot be started, stops the run.
pub fn read(hand_off: &Path) -> Result<StoreReading, Stop> {
    let store = store::read(hand_off)?;
    let home = hand_off
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let run::Reading { reads, spent } = run::read(&store, home)?;
    let checkouts = reads
        .iter()
        .map(|read| {
            let folder = store
                .projects
                .iter()
                .find(|project| project.id == read.id)
                .map_or_default(|project| project.root.clone());
            // A project git cannot list is skipped whole, and its answer says git could not tell its
            // commit.
            let state = git::state(&folder).ok();

            Checkout { folder, state }
        })
        .collect();

    Ok(StoreReading {
        store,
        reads,
        checkouts,
        spent,
    })
}

impl StoreReading {
    /// Each project as the graph links it, in the order of their ids.
    pub fn projects(&self) -> Vec<Project<'_>> {
        self.reads
            .iter()
            .filter_map(|read| {
                let project = self.store.projects.iter().find(|project| project.id == read.id)?;

                Some(Project {
                    id: &read.id,
                    rules: &project.rules,
                    facts: &read.facts,
                    unread: &read.unread,
                })
            })
            .collect()
    }

    /// What each project's reading could not see, in the order of their ids.
    pub fn seen(&self) -> Vec<Seen<'_>> {
        self.reads
            .iter()
            .zip(&self.checkouts)
            .map(|(read, checkout)| Seen {
                id: &read.id,
                checkout,
                skips: &read.skips,
                unparsed: &read.facts.unparsed,
                notes: &read.facts.notes,
                unresolved: unresolved(&read.facts),
            })
            .collect()
    }
}

impl Seen<'_> {
    /// Whether the project's reading missed anything: a file not read, one that did not parse, a name not
    /// resolved or something a reader did not follow.
    pub const fn missed(&self) -> bool {
        !self.skips.is_empty() || !self.unparsed.is_empty() || !self.notes.is_empty() || self.unresolved > 0
    }
}

/// How many uses of a symbol the readers could not resolve: neither to a symbol's full name, to a package,
/// to a module outside the project, nor to several symbols of the project (yak-graph spec IMP-5, CS-2;
/// yak-graph Python spec PYF-3, PYF-7).
pub fn unresolved(facts: &Facts) -> usize {
    facts
        .files
        .iter()
        .flat_map(|file| &file.references)
        .filter(|reference| {
            reference.to.full.is_none()
                && reference.to.package.is_none()
                && reference.to.module.is_none()
                && reference.candidates.is_empty()
        })
        .count()
}

/// How many call ends of the graph matched nothing, of each kind.
pub fn unmatched(graph: &Graph) -> Unmatched {
    let mut counted = Unmatched::default();
    let at_run_time = graph.ends.iter().filter(|end| end.made_at_run_time());

    for kind in at_run_time
        .map(|end| &end.kind)
        .chain(graph.unmatched.iter().map(|unmatched| &unmatched.end.kind))
    {
        match kind {
            EndKind::Call { .. } => counted.http_calls += 1,
            EndKind::ProcedureCall { .. } => counted.procedure_calls += 1,
            EndKind::Dependency { .. } => counted.dependencies += 1,
            EndKind::Route { .. } | EndKind::Procedure { .. } | EndKind::Publication { .. } => {}
        }
    }

    counted
}
