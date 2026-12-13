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
use crate::tree::Tree;
use crate::work_tree::WorkTree;

/// Reads the working tree for its entry points, with the hand-off file given or with none, and returns
/// the document `entry-points` prints, with the entry points in the file or folder the narrowing keeps.
pub fn run(hand_off: Option<&Path>, narrow: Narrow) -> Result<String, Stop> {
    let start = reading::start(hand_off)?;
    let narrow = narrow.checked(&start.root)?;

    document(start, &narrow).map(|document| format!("{document:#}"))
}

/// Reads the working tree from the start given, for its entry points alone, and returns the document:
/// the entry points the narrowing keeps, as `graph` prints them, the packages whose entry points could
/// not all be found, and the notices (entry points at fallow's time spec CUT-1).
pub fn document(start: Start, narrow: &Narrow) -> Result<Value, Stop> {
    let Start {
        handed,
        root,
        mut notices,
    } = start;
    let work = WorkTree::open(root, &mut notices);
    let listing = files::list(&work, &mut notices)?;
    let reading = reading::entries(handed.as_ref(), &Tree::working(work), listing, notices)?;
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
