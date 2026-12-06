//! The `links` command: reads a store afresh, links it, and prints every link end, every link with its
//! state and every end that matched nothing, calls made at run time included, as one JSON document
//! (yak-graph spec CMD-2, CMD-4).
//!
//! It is the builder's, the tests' and a person's view of what the rules made, as `graph` is of a
//! reading, and is outside the interface version.

#[cfg(test)]
mod tests;

use std::path::Path;

use serde_json::{Value, json};

use crate::linking::{self, Graph, Unmatched, json};
use crate::stop::Stop;
use crate::store_reading;

/// Reads the store the hand-off file describes, links it, and prints what was linked.
pub fn run(hand_off: &Path) -> Result<String, Stop> {
    let reading = store_reading::read(hand_off)?;
    let graph = linking::link(&reading.projects());

    Ok(printed(&reading.store.name, &graph).to_string())
}

/// The document of a store's graph: its name, every end, every link and every end that matched nothing,
/// each list in the order of their places. An end that matched nothing is one with a constant path or
/// name that matched no other end, or a call made at run time, which has nothing to match and so names
/// no project as unknown; `impact` counts the same ends (yak-graph spec IMP-5).
fn printed(store: &str, graph: &Graph) -> Value {
    let at_run_time: Vec<Unmatched> = graph
        .ends
        .iter()
        .filter(|end| end.made_at_run_time())
        .map(|end| Unmatched {
            end: end.clone(),
            unknown: Vec::new(),
        })
        .collect();
    let mut unmatched: Vec<&Unmatched> = at_run_time.iter().chain(&graph.unmatched).collect();

    unmatched.sort();

    json!({
        "store": store,
        "ends": graph.ends.iter().map(json::end).collect::<Vec<_>>(),
        "links": graph.links.iter().map(json::link).collect::<Vec<_>>(),
        "unmatched": unmatched.into_iter().map(json::unmatched).collect::<Vec<_>>(),
    })
}
