//! The `explain` tool: several explain questions about one checkout, answered from one reading, each with
//! an answer or an error of its own (several questions spec ASK-1 to ASK-3, REPLY-1 to REPLY-7, LONG-1 to
//! LONG-3).

use std::path::Path;

use serde_json::{Value, json};

use super::{
    Argument, CHAIN_LISTS, CHECKOUT, EXPORT_LISTS, FILE_LISTS, Given, Lists, Name, chain, export, file, needs, tool_of,
};
use crate::INTERFACE_VERSION;
use crate::explain::{self, Question};
use crate::notice::{self, Notice};
use crate::serve::checkout::{self, Asked};
use crate::serve::cut;
use crate::stop::{self, Stop};

/// The most questions one call holds (spec ASK-1).
const MOST: usize = 20;

/// The longest an `error` is, as JSON text (spec LONG-3).
const ERROR: usize = 500;

/// The longest a question is, as JSON text, to be looked up and given back (spec LONG-3).
const QUESTION: usize = 700;

/// The most that what cannot be cut in the answers of one call takes together, as JSON text (spec LONG-3).
const FIXED: usize = 25_000;

/// What a question holds, for the error of one that is not one (spec REPLY-4).
const HELD: &str = "a question is an object whose `ask` is the kind it is, with that kind's own fields beside it: \
                    `explain_export` with `path` and `name`, `explain_file` with `path`, or `import_path` with \
                    `from` and `to`";

/// A question that can be looked up in the reading.
struct Wanted {
    /// The single tool that answers it alone.
    tool: Name,
    /// The lists of that tool's document that can be cut.
    lists: Lists,
    /// The question, its paths as the reading writes them.
    question: Question,
}

/// A question's answer.
struct Answered {
    /// The single tool that answers it alone.
    tool: Name,
    /// The lists of the answer that can be cut.
    lists: Lists,
    /// The answer.
    document: Value,
}

impl Answered {
    /// How long the answer is with every list that can be cut taken as empty (spec LONG-3).
    fn fixed(&self) -> usize {
        let lists: usize = self
            .lists
            .iter()
            .filter_map(|(_, pointer)| self.document.pointer(pointer))
            .map(|list| size(list) - "[]".len())
            .sum();

        size(&self.document) - lists
    }
}

/// The input schema of the list of questions: each a flat object that needs its `ask` alone, since not
/// every host is known to pass on a schema of alternatives (spec ASK-3).
pub fn schema(said: &str) -> Value {
    let field = |said: &str| json!({ "type": "string", "description": said });

    json!({
        "type": "array",
        "minItems": 1,
        "maxItems": MOST,
        "description": said,
        "items": {
            "type": "object",
            "properties": {
                "ask": {
                    "type": "string",
                    "enum": ["explain_export", "explain_file", "import_path"],
                    "description": "The kind of question, by the name of the tool that answers it alone.",
                },
                "path": field(
                    "With `explain_export` and `explain_file`: the file, by its path from the root, with `/` between \
                     folders."
                ),
                "name": field("With `explain_export`: the export's name, as the file exports it."),
                "from": field("With `import_path`: the file the chain starts from, by its path from the root."),
                "to": field("With `import_path`: the file the chain ends at, by its path from the root."),
            },
            "required": ["ask"],
            "additionalProperties": false,
        },
    })
}

/// The answers to the questions, in the order asked, about the checkout given or the server's own. The
/// project is read once, and not at all when no question can be looked up (spec REPLY-1, REPLY-2,
/// REPLY-5). A number of questions the tool does not take, a checkout that is refused and a reading that
/// stops refuse the whole call (spec REPLY-6).
pub fn document(hand_off: Option<&Path>, checkout: Option<&str>, questions: &[Value]) -> Result<Value, Stop> {
    if questions.is_empty() {
        return Err(Stop::new("`questions` is empty; give 1 to 20 questions"));
    }

    if questions.len() > MOST {
        return Err(Stop::new(format!(
            "`questions` holds {} questions, and one call takes at most {MOST}; ask the rest in another call",
            questions.len()
        )));
    }

    let Asked {
        start, checkout, place, ..
    } = checkout::asked(hand_off, checkout)?;
    let wanted: Vec<Result<Wanted, String>> = questions.iter().map(wanted).collect();
    let (mut answers, notices): (Vec<Result<Answered, String>>, Vec<Notice>) = if wanted.iter().any(Result::is_ok) {
        let reading = explain::read(start)?;
        let answers = wanted
            .into_iter()
            .map(|wanted| {
                let Wanted { tool, lists, question } = wanted?;

                match explain::answer(&reading, &question) {
                    Ok(document) => Ok(Answered { tool, lists, document }),
                    Err(stop) => Err(shortened(stop.line(), tool)),
                }
            })
            .collect();

        (answers, reading.notices)
    } else {
        (
            wanted.into_iter().filter_map(Result::err).map(Err).collect(),
            start.notices,
        )
    };

    if questions.len() > 1 {
        replace_longest(&mut answers);
    }

    let mut document = shared(questions, answers, notices);

    document["checkout"] = json!(checkout);
    document["place"] = json!(place);

    Ok(document)
}

/// The question as it can be looked up, or its error: what can be told without reading the project (spec
/// REPLY-4, REPLY-5).
fn wanted(question: &Value) -> Result<Wanted, String> {
    if size(question) > QUESTION {
        return Err(stop::line(&format!(
            "the question is too long, over {QUESTION} bytes as JSON; ask it with the tool that answers it alone"
        )));
    }

    let fields = question.as_object().ok_or_else(|| stop::line(HELD))?;
    let (tool, made, lists): (Name, fn(&Given<'_>) -> Question, Lists) = match fields.get("ask").and_then(Value::as_str)
    {
        Some("explain_export") => (Name::ExplainExport, export, EXPORT_LISTS),
        Some("explain_file") => (Name::ExplainFile, file, FILE_LISTS),
        Some("import_path") => (Name::ImportPath, chain, CHAIN_LISTS),
        _ => return Err(stop::line(HELD)),
    };
    let (_, name, _, takes, _) = tool_of(tool);
    let takes: Vec<Argument> = takes
        .iter()
        .copied()
        .filter(|(argument, _, _)| *argument != CHECKOUT.0)
        .collect();
    let mut own = fields.clone();

    own.remove("ask");

    Given::checked(name, &takes, needs(tool), &own)
        .and_then(|given| explain::checked(&made(&given)))
        .map(|question| Wanted { tool, lists, question })
        .map_err(|stop| shortened(stop.line(), tool))
}

/// Replaces the answer with the most that cannot be cut by an error that names its single tool, while what
/// cannot be cut in all of them takes more than its share of the document (spec LONG-3).
fn replace_longest(answers: &mut [Result<Answered, String>]) {
    let mut sizes: Vec<usize> = answers
        .iter()
        .map(|answer| answer.as_ref().map_or(0, Answered::fixed))
        .collect();

    while sizes.iter().sum::<usize>() > FIXED {
        let Some((longest, _)) = sizes
            .iter()
            .enumerate()
            .max_by_key(|(index, size)| (**size, std::cmp::Reverse(*index)))
        else {
            break;
        };

        if let Ok(Answered { tool, .. }) = &answers[longest] {
            answers[longest] = Err(stop::line(&format!(
                "the answer is too long to share a call with others; ask `{}` for it alone",
                tool_of(*tool).1
            )));
        }

        sizes[longest] = 0;
    }
}

/// The document of the answers and errors, each beside its question, its lists cut together under the
/// limits of one answer, and each answer with a word of what its own lists left out (spec REPLY-2, LONG-1,
/// LONG-2).
fn shared(questions: &[Value], answers: Vec<Result<Answered, String>>, notices: Vec<Notice>) -> Value {
    let mut entries = Vec::with_capacity(answers.len());
    let mut pointers = Vec::new();
    let mut cuts = Vec::new();
    let mut room = 0;

    for (index, (question, answer)) in questions.iter().zip(answers).enumerate() {
        let shown = if size(question) > QUESTION {
            &Value::Null
        } else {
            question
        };
        let mut entry = json!({ "question": shown });

        match answer {
            Ok(Answered { tool, lists, document }) => {
                let narrow = format!("{}; a call of its own may hold more", tool_of(tool).4);
                // No list can leave out more than all it holds, so no `cut` is longer than this one.
                let whole = lists.iter().map(|(name, pointer)| {
                    (
                        *name,
                        document.pointer(pointer).and_then(Value::as_array).map_or(0, Vec::len),
                    )
                });

                room += size(&cut::said(whole, &narrow)) + r#","cut":"#.len();
                pointers.extend(
                    lists
                        .iter()
                        .map(|(_, pointer)| format!("/answers/{index}/answer{pointer}")),
                );
                cuts.push((index, lists, narrow));
                entry["answer"] = document;
            }
            Err(error) => entry["error"] = json!(error),
        }

        entries.push(entry);
    }

    let mut document = json!({ "interfaceVersion": INTERFACE_VERSION, "notices": notice::printed(notices) });

    document["answers"] = Value::Array(entries);

    let mut left = cut::shorten(&mut document, &pointers, room).into_iter();

    for (index, lists, narrow) in cuts {
        document["answers"][index]["answer"]["cut"] =
            cut::said(lists.iter().map(|(name, _)| *name).zip(left.by_ref()), &narrow);
    }

    document
}

/// An error's line, cut at the longest an error is, where it then says that the single tool gives it whole
/// (spec LONG-3).
fn shortened(line: String, tool: Name) -> String {
    if size(&json!(line)) <= ERROR {
        return line;
    }

    let end = format!("... (cut here; `{}` gives it whole)", tool_of(tool).1);
    let mut left = ERROR - size(&json!(end));
    let mut kept: String = line
        .chars()
        .take_while(|character| {
            let taken = size(&json!(character)) - r#""""#.len();
            let fits = taken <= left;

            left = left.saturating_sub(taken);
            fits
        })
        .collect();

    kept.push_str(&end);
    kept
}

/// How long a value is as compact JSON text, in bytes, as a cut counts it.
fn size(value: &Value) -> usize {
    value.to_string().len()
}

#[cfg(test)]
mod tests;
