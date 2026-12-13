//! The readers: each reads one language's files in one project and reports facts, through one interface,
//! whether it is a program of its own or the analyzer's built-in reader (yak-graph spec READ-1 to READ-4).
//!
//! A reader reports what is in the code and nothing about what a link means. It is given a project and
//! the project's file list, and reads only the files it takes, from the project's root.

pub mod built_in;
pub mod external;
pub mod protocol;
pub mod run;

use crate::facts::Facts;
use crate::files::Listing;
use crate::hand_off::store::Project;
use crate::work_tree::WorkTree;

/// What a reader is asked to read: one project of the store, with its file list.
pub struct Request<'a> {
    /// The project, with its root, the folders yak's detection looked in and its declarations.
    pub project: &'a Project,
    /// The project's file list, as git lists it (yak-graph spec READ-4).
    pub listing: &'a Listing,
    /// The project's working tree, which the list was read from (entry points at fallow's time spec WT-8).
    pub work: &'a WorkTree,
}

/// What reading one project gave.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// The facts of the files the reader takes, those it could not read among them (yak-graph spec
    /// FACT-5).
    Read(Facts),
    /// The reader's files of the project were not read, with why and the fix, so the project is skipped
    /// in part (yak-graph spec SKIP-1).
    Skipped(String),
}

/// A reader: a program of its own, or the analyzer's built-in reader (yak-graph spec READ-3).
pub trait Reader {
    /// Reads the files of the project asked for that the reader takes.
    fn read(&mut self, request: &Request<'_>) -> Outcome;

    /// Ends the reader once it has read every project it takes (yak-graph spec PROTO-5); a reader with no
    /// process has nothing to end.
    fn finish(&mut self) {}
}
