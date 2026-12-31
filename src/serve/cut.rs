//! Cutting a long answer: each list a tool names is cut at its limit of entries, and the answer is kept
//! under its limit of characters, with a word of what was left out and how to narrow it (MCP server spec
//! ANS-3, design spec MCP-4). Several answers in one document share the limit of characters (several
//! questions spec LONG-1).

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
    let pointers: Vec<&str> = lists.iter().map(|(_, pointer)| *pointer).collect();
    let left = shorten(document, &pointers, 0);

    said(lists.iter().map(|(name, _)| *name).zip(left), narrow)
}

/// What `cut` holds: `null` when no list left an entry out, and otherwise how many each left out, by its
/// name, and the line that says how to narrow the question.
pub fn said<'a>(left: impl IntoIterator<Item = (&'a str, usize)>, narrow: &str) -> Value {
    let left: Map<String, Value> = left
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(name, count)| (name.to_owned(), json!(count)))
        .collect();

    if left.is_empty() {
        Value::Null
    } else {
        json!({ "left": left, "narrow": narrow })
    }
}

/// Shortens the lists at the JSON pointers given, as `cut` says, with the room given kept for fields
/// added later, beside the room every answer keeps. Returns how many entries each list left out, in the
/// order of the pointers: none for a list the document does not hold.
pub fn shorten(document: &mut Value, pointers: &[impl AsRef<str>], room: usize) -> Vec<usize> {
    let mut left = vec![0_usize; pointers.len()];
    let mut kept: Vec<Vec<usize>> = Vec::with_capacity(pointers.len());

    for (left, pointer) in left.iter_mut().zip(pointers) {
        let Some(Value::Array(entries)) = document.pointer_mut(pointer.as_ref()) else {
            kept.push(Vec::new());
            continue;
        };

        *left = entries.len().saturating_sub(ENTRIES);
        entries.truncate(ENTRIES);
        kept.push(entries.iter().map(|entry| entry.to_string().len()).collect());
    }

    let mut total = document.to_string().len();
    let mut taken = vec![0_usize; kept.len()];

    // Taking the last entry of an array of more than one removes it and the comma before it.
    while total + room > CHARACTERS - ROOM {
        let Some((most, _)) = kept
            .iter()
            .enumerate()
            .map(|(index, sizes)| (index, sizes.len() - taken[index]))
            .filter(|(_, remaining)| *remaining > 0)
            .max_by_key(|(index, remaining)| (*remaining, std::cmp::Reverse(*index)))
        else {
            break;
        };
        let sizes = &kept[most];
        let remaining = sizes.len() - taken[most];

        total -= sizes[remaining - 1] + usize::from(remaining > 1);
        taken[most] += 1;
    }

    for (((left, pointer), sizes), taken) in left.iter_mut().zip(pointers).zip(&kept).zip(taken) {
        if taken == 0 {
            continue;
        }

        if let Some(Value::Array(entries)) = document.pointer_mut(pointer.as_ref()) {
            entries.truncate(sizes.len() - taken);
        }

        *left += taken;
    }

    left
}

#[cfg(test)]
mod tests;
