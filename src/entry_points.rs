//! The `entry-points` command and the `entry_points` tool: a project's entry points, each with every
//! source that made it one (design spec ENT-1; MCP server spec TOOL-4, CLI-1).

use std::path::Path;

use serde_json::{Value, json};

use crate::INTERFACE_VERSION;
use crate::files;
use crate::graph;
use crate::narrow::Narrow;
use crate::notice;
use crate::reading::{self, Start};
use crate::stop::Stop;
use crate::timings::Stages;
use crate::tree::Tree;

/// Reads the working tree as `audit` does, with the hand-off file given or with none, and returns the
/// document `entry-points` prints, with the entry points in the file or folder the narrowing keeps.
pub fn run(hand_off: Option<&Path>, narrow: Narrow) -> Result<String, Stop> {
    let start = reading::start(hand_off)?;
    let narrow = narrow.checked(&start.root)?;

    document(start, &narrow).map(|document| format!("{document:#}"))
}

/// Reads the working tree from the start given and returns the document: the entry points the
/// narrowing keeps, as `graph` prints them, the packages whose entry points could not all be found,
/// and the notices.
pub fn document(start: Start, narrow: &Narrow) -> Result<Value, Stop> {
    let Start {
        handed,
        root,
        mut notices,
    } = start;
    let listing = files::list(&root, &mut notices)?;
    let reading = reading::read(
        handed.as_ref(),
        &Tree::working(root),
        listing,
        notices,
        &mut Stages::new(false),
    )?;
    let entries: Vec<Value> = graph::entry_points(&reading.entries)
        .into_iter()
        .filter(|entry| entry["path"].as_str().is_some_and(|path| narrow.holds(path)))
        .collect();
    let mut document = json!({
        "entries": entries,
        "entryFaults": graph::entry_faults(&reading.entries),
        "interfaceVersion": INTERFACE_VERSION,
        "notices": notice::printed(reading.notices),
    });

    // An object's keys in order, whatever order they were added in.
    document.sort_all_objects();

    Ok(document)
}
