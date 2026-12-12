//! The `impact` command: reads a store afresh, links it, and prints what changing a place affects, as
//! text for a person or as one JSON document for yak (yak-graph spec CMD-1, CMD-4, IMP-1 to IMP-6).
//!
//! Every answer also says what it could not see: each project's folder, commit and changes not committed,
//! its files not read with why and the fix, the files that did not parse, what a reader did not follow,
//! how many names were not resolved, how many call ends matched nothing, and whether the answer was cut
//! (yak-graph spec IMP-5).

mod document;
#[cfg(test)]
mod sample;
mod text;

use std::path::Path;

use crate::impact::{self, Answer, Question};
use crate::linking;
use crate::readers::run::Spent;
use crate::stop::Stop;
use crate::store_reading::{self, Seen, Unmatched};
use crate::timings::Stages;

/// What an answer prints: the question, the answer, and what the reading could not see.
pub struct Report<'a> {
    /// The store's name.
    pub store: &'a str,
    /// What was asked.
    pub question: &'a Question<'a>,
    /// What changing the place affects.
    pub answer: &'a Answer,
    /// What each project's reading could not see, in the order of their ids.
    pub seen: Vec<Seen<'a>>,
    /// How many call ends of the graph matched nothing.
    pub unmatched: Unmatched,
}

impl Report<'_> {
    /// Whether the answer is short of the whole truth: a project's reading missed something, a call end
    /// matched nothing, a call site may reach a changed place, the answer was cut, or it lists the direct
    /// uses, which leave out re-export statements. Such an answer never says that nothing else is affected
    /// (yak-graph spec IMP-5; impact closeness spec LATER-2).
    pub fn short(&self) -> bool {
        self.seen.iter().any(Seen::missed)
            || self.unmatched.any()
            || !self.answer.possible.is_empty()
            || self.answer.cut.is_some()
            || self.question.direct
    }
}

/// Reads the store the hand-off file describes, links it and answers the question: the document, as
/// text, or as JSON when `json` is set, with the time each reader took. A question the graph cannot
/// answer stops the run with the one line that says why, as a file that cannot be used does. The stages
/// given keep the time of the reading, the linking and the answer (yak-graph spec SPEED-1).
pub fn run(
    hand_off: &Path,
    question: &Question<'_>,
    json: bool,
    stages: &mut Stages,
) -> Result<(String, Vec<Spent>), Stop> {
    let reading = stages.time("read", || store_reading::read(hand_off))?;
    let projects = reading.projects();
    let graph = stages.time("link", || linking::link(&projects));
    let answer = stages.time("answer", || impact::answer(&projects, &graph, question))?;
    let report = Report {
        store: &reading.store.name,
        question,
        answer: &answer,
        seen: reading.seen(),
        unmatched: store_reading::unmatched(&graph),
    };

    let document = if json {
        document::printed(&report).to_string()
    } else {
        text::printed(&report)
    };

    Ok((document, reading.spent))
}
