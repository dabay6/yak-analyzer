//! Cutting a long answer: each list a tool names is cut at its limit of entries, and the answer is kept
//! under its limit of characters, with a word of what was left out and how to narrow it (MCP server spec
//! ANS-3, design spec MCP-4).

use serde_json::{Map, Value, json};

/// The most entries a list keeps (spec ANS-3).
pub const ENTRIES: usize = 500;

/// The most characters an answer's text holds (spec ANS-3).
const CHARACTERS: usize = 60_000;

/// The room kept for the fields the server adds after the cut: `checkout`, `place` and `cut` itself.
const ROOM: usize = 2_000;

/// Cuts each list named, by its name and its JSON pointer in the document, at the limit of entries, and
/// then, while the document's compact text is over the limit of characters and a list still has entries,
/// takes one from the end of the list with the most left. Returns what `cut` holds: `null` when nothing
/// was cut, and otherwise how many entries each list left out and the line that says how to narrow the
/// question. A list the document does not hold is passed over.
pub fn cut(document: &mut Value, lists: &[(&str, &str)], narrow: &str) -> Value {
    let mut left: Map<String, Value> = Map::new();
    let mut kept: Vec<(&str, &str, Vec<usize>)> = Vec::new();

    for (name, pointer) in lists {
        let Some(Value::Array(entries)) = document.pointer_mut(pointer) else {
            continue;
        };
        let over = entries.len().saturating_sub(ENTRIES);

        entries.truncate(ENTRIES);

        if over > 0 {
            left.insert((*name).to_owned(), json!(over));
        }

        let sizes = entries.iter().map(|entry| entry.to_string().len()).collect();

        kept.push((name, pointer, sizes));
    }

    let mut total = document.to_string().len();
    let mut taken = vec![0_usize; kept.len()];

    // Taking the last entry of an array of more than one removes it and the comma before it.
    while total > CHARACTERS - ROOM {
        let Some((most, _)) = kept
            .iter()
            .enumerate()
            .map(|(index, (_, _, sizes))| (index, sizes.len() - taken[index]))
            .filter(|(_, remaining)| *remaining > 0)
            .max_by_key(|(index, remaining)| (*remaining, std::cmp::Reverse(*index)))
        else {
            break;
        };
        let sizes = &kept[most].2;
        let remaining = sizes.len() - taken[most];

        total -= sizes[remaining - 1] + usize::from(remaining > 1);
        taken[most] += 1;
    }

    for ((name, pointer, sizes), taken) in kept.iter().zip(taken) {
        if taken == 0 {
            continue;
        }

        if let Some(Value::Array(entries)) = document.pointer_mut(pointer) {
            entries.truncate(sizes.len() - taken);
        }

        let before = left.get(*name).and_then(Value::as_u64).unwrap_or(0);

        left.insert((*name).to_owned(), json!(before + taken as u64));
    }

    if left.is_empty() {
        Value::Null
    } else {
        json!({ "left": left, "narrow": narrow })
    }
}

#[cfg(test)]
mod tests;
