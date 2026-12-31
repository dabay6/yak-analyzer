//! The tools: what each is called, what it takes, what it answers, and how it is narrowed (MCP server
//! spec TOOL-1 to TOOL-7, ANS-1 to ANS-5, CHK-1; several questions spec ASK-1 to ASK-4).

mod questions;

use std::path::Path;
use std::sync::Arc;

use rmcp::model::{CallToolResult, ContentBlock, JsonObject, Tool, ToolAnnotations};
use serde_json::{Map, Value, json};

use super::checkout::{self, Asked};
use super::cut;
use crate::audit;
use crate::cli;
use crate::complexity;
use crate::duplication;
use crate::entry_points;
use crate::explain::{self, Question};
use crate::git;
use crate::narrow::Narrow;
use crate::stop::Stop;

/// A tool the server offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Name {
    /// `audit` (spec TOOL-1).
    Audit,
    /// `complexity` (spec TOOL-2).
    Complexity,
    /// `duplicates` (spec TOOL-3).
    Duplicates,
    /// `entry_points` (spec TOOL-4).
    EntryPoints,
    /// `explain_export` (spec TOOL-5).
    ExplainExport,
    /// `explain_file` (spec TOOL-6).
    ExplainFile,
    /// `import_path` (spec TOOL-7).
    ImportPath,
    /// `explain` (several questions spec ASK-1).
    Explain,
}

/// The kind of an argument's value.
#[derive(Clone, Copy)]
enum Kind {
    /// A string.
    Text,
    /// True or false.
    Flag,
    /// A line number, counted from one.
    Line,
    /// A list of explain questions.
    Questions,
}

/// One argument a tool takes: its name, its kind and what it says.
type Argument = (&'static str, Kind, &'static str);

/// The lists of a document that can be cut, each by its name and its JSON pointer.
type Lists = &'static [(&'static str, &'static str)];

/// The lists of `explain_export`'s document (spec TOOL-5).
const EXPORT_LISTS: Lists = &[("uses", "/uses"), ("unfollowed", "/unfollowed")];

/// The lists of `explain_file`'s document (spec TOOL-6).
const FILE_LISTS: Lists = &[
    ("importers", "/importers"),
    ("imports", "/imports"),
    ("exports", "/exports"),
];

/// The lists of `import_path`'s document: a chain of hops is never cut (spec TOOL-7).
const CHAIN_LISTS: Lists = &[];

/// What every tool takes: the checkout it is about (spec CHK-1).
const CHECKOUT: Argument = (
    "checkout",
    Kind::Text,
    "The absolute path of the top folder of the repository's checkout to answer about; left out, the \
     server's own checkout.",
);

/// The file or folder an answer is narrowed to.
const PATH: Argument = (
    "path",
    Kind::Text,
    "A file or folder, by its path from the root, with `/` between folders: only what is in it is kept.",
);

/// The file a question is about.
const FILE: Argument = (
    "path",
    Kind::Text,
    "A file, by its path from the root, with `/` between folders.",
);

/// Whether a list holds everything.
const ALL: Argument = (
    "all",
    Kind::Flag,
    "List everything, not only what a person should act on.",
);

/// The tools, in the order `tools/list` gives them: each one's name, description, arguments and the
/// line its cut and its over-time answer say narrows it.
const TOOLS: [(Name, &str, &str, &[Argument], &str); 8] = [
    (
        Name::Audit,
        "audit",
        "Audits the checkout against a base commit, as the gate does, and answers the SARIF report: unused \
         files, exports and types, unresolved imports, circular dependencies, complexity and duplication, each \
         new or unchanged since the base. Use it to see what a change brings in. Left out, the base is the one \
         yak states for the checkout, or the merge base of HEAD with origin/HEAD.",
        &[
            ("base", Kind::Text, "The commit to compare with, by any name git reads."),
            PATH,
            (
                "rule",
                Kind::Text,
                "A rule's name, as the report names it: only its results are kept.",
            ),
            CHECKOUT,
        ],
        "narrow it with `path` or `rule`",
    ),
    (
        Name::Complexity,
        "complexity",
        "Answers each function's cyclomatic and cognitive scores against the project's limits: the functions \
         over a limit, or with `all` every function. Use it to find what is hard to read or test.",
        &[PATH, ALL, CHECKOUT],
        "narrow it with `path`, or leave out `all`",
    ),
    (
        Name::Duplicates,
        "duplicates",
        "Answers the groups of copied code, each with its kind, size and copies: those a person has not \
         accepted, or with `all` every group. Use it to find the copies of a piece of code: name its file with \
         `path`, and its lines with `startLine` and `endLine`.",
        &[
            PATH,
            (
                "startLine",
                Kind::Line,
                "The first line of a range in the file `path` names.",
            ),
            (
                "endLine",
                Kind::Line,
                "The last line of a range in the file `path` names.",
            ),
            ALL,
            CHECKOUT,
        ],
        "narrow it with `path`, with `startLine` and `endLine`, or leave out `all`",
    ),
    (
        Name::EntryPoints,
        "entry_points",
        "Answers the project's entry points, each with every source that made it one, and the packages whose \
         entry points could not all be found. Use it to see where the project starts, which decides what is \
         used.",
        &[PATH, CHECKOUT],
        "narrow it with `path`",
    ),
    (
        Name::ExplainExport,
        "explain_export",
        "Answers why an export of a file is used or unused: the export of that name with its line and its \
         dead-code finding, every use of it, by a file and line or by an entry point, whether the entry points \
         reach its file, and, when nothing uses it, the files whose imports cannot be followed. Use it before \
         removing an export, or to see who depends on it. For more than one question, ask them together with \
         `explain`.",
        &[
            FILE,
            ("name", Kind::Text, "The export's name, as the file exports it."),
            CHECKOUT,
        ],
        "no argument narrows it; ask `explain_file` about a file that uses it",
    ),
    (
        Name::ExplainFile,
        "explain_file",
        "Answers a file's place in the import graph: its kind and package, whether it is an entry point and why, \
         whether the entry points reach it, the files that import it, its own imports and where each leads, its \
         exports and whether each is used, and its dead-code findings. Use it to see what depends on a file and \
         what it depends on. For more than one question, ask them together with `explain`.",
        &[FILE, CHECKOUT],
        "no argument narrows it; ask `explain_export` about one of its exports",
    ),
    (
        Name::ImportPath,
        "import_path",
        "Answers whether one file reaches another through imports, and the shortest chain of imports from the \
         first to the second, each hop with its file, line and specifier and whether it imports types only. Use \
         it to see why a file is loaded, or how two files are tied. For more than one question, ask them \
         together with `explain`.",
        &[
            (
                "from",
                Kind::Text,
                "The file the chain starts from, by its path from the root.",
            ),
            (
                "to",
                Kind::Text,
                "The file the chain ends at, by its path from the root.",
            ),
            CHECKOUT,
        ],
        "no argument narrows it",
    ),
    (
        Name::Explain,
        "explain",
        "Answers several questions about one checkout from one reading of it, sooner than a call for each. Use it \
         whenever you have more than one question. Each question is of one of three kinds, which one call may mix: \
         `explain_export`, why an export is used or unused and who uses it; `explain_file`, what a file imports, \
         what imports it and what it exports; and `import_path`, how one file reaches another through imports. \
         The answers come in the order asked, and a question that cannot be answered has an error of its own \
         beside the others' answers.",
        &[
            (
                "questions",
                Kind::Questions,
                "The questions, 1 to 20, each with the kind it is as `ask` and that kind's own fields.",
            ),
            CHECKOUT,
        ],
        "ask fewer questions at once",
    ),
];

/// The arguments a tool needs, which every call of it gives (spec TOOL-5 to TOOL-7).
const fn needs(tool: Name) -> &'static [&'static str] {
    match tool {
        Name::ExplainExport => &["path", "name"],
        Name::ExplainFile => &["path"],
        Name::ImportPath => &["from", "to"],
        Name::Explain => &["questions"],
        Name::Audit | Name::Complexity | Name::Duplicates | Name::EntryPoints => &[],
    }
}

/// Every tool, as `tools/list` gives it, each with an input schema and the read-only annotation (spec
/// ANS-5).
pub fn listed() -> Vec<Tool> {
    TOOLS
        .iter()
        .map(|(tool, name, description, arguments, _)| {
            let properties: Map<String, Value> = arguments
                .iter()
                .map(|(argument, kind, said)| {
                    let shape = match kind {
                        Kind::Text => json!({ "type": "string", "description": said }),
                        Kind::Flag => json!({ "type": "boolean", "description": said }),
                        Kind::Line => json!({ "type": "integer", "minimum": 1, "description": said }),
                        Kind::Questions => questions::schema(said),
                    };

                    ((*argument).to_owned(), shape)
                })
                .collect();
            let mut schema = JsonObject::new();

            schema.insert("type".to_owned(), json!("object"));
            schema.insert("properties".to_owned(), Value::Object(properties));
            schema.insert("additionalProperties".to_owned(), json!(false));

            if !needs(*tool).is_empty() {
                schema.insert("required".to_owned(), json!(needs(*tool)));
            }

            Tool::new(*name, *description, Arc::new(schema)).with_annotations(ToolAnnotations::new().read_only(true))
        })
        .collect()
}

/// The tool of the name given, where the server offers one.
pub fn named(name: &str) -> Option<Name> {
    TOOLS.iter().find(|tool| tool.1 == name).map(|tool| tool.0)
}

/// The tools' names, for the refusal of a tool the server does not offer.
pub fn names() -> String {
    TOOLS
        .iter()
        .map(|tool| format!("`{}`", tool.1))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The answer to a call that runs over its time, saying which arguments narrow it (spec SRV-6a).
pub fn over_time(tool: Name) -> String {
    format!(
        "the call ran over its time of {} seconds and was stopped waiting for; {}, and call it again",
        super::LIMIT.as_secs(),
        tool_of(tool).4
    )
}

/// Answers a call: the tool's document, written compactly, or the stop's line as an error (spec ANS-1,
/// ANS-4).
pub fn answer(tool: Name, hand_off: Option<&Path>, arguments: &JsonObject) -> CallToolResult {
    match document(tool, hand_off, arguments) {
        Ok(document) => CallToolResult::success(vec![ContentBlock::text(document.to_string())]),
        Err(stop) => CallToolResult::error(vec![ContentBlock::text(stop.line())]),
    }
}

/// The tool's document: its command's, narrowed, with the checkout and place it is about and what the
/// cut left out (spec ANS-2, ANS-3, CHK-4).
fn document(tool: Name, hand_off: Option<&Path>, arguments: &JsonObject) -> Result<Value, Stop> {
    let (_, name, _, takes, narrowing) = tool_of(tool);
    let given = Given::checked(name, takes, needs(tool), arguments)?;

    if tool == Name::Explain {
        return questions::document(hand_off, given.text("checkout"), given.questions());
    }

    let asked = checkout::asked(hand_off, given.text("checkout"))?;
    let narrow = Narrow {
        path: given.text("path").map(str::to_owned),
        rule: given.text("rule").map(str::to_owned),
        start_line: given.line("startLine"),
        end_line: given.line("endLine"),
    }
    .checked(&asked.start.root)?;
    let Asked {
        start,
        checkout,
        place,
        base,
    } = asked;
    let (mut document, lists): (Value, &[(&str, &str)]) = match tool {
        Name::Audit => {
            let (commit, from) = match (given.text("base"), base) {
                (Some(named), _) => {
                    cli::refuse_base(named).map_err(Stop::new)?;
                    (git::commit(&start.root, named)?, "argument")
                }
                (None, Some(stated)) => (git::commit(&start.root, &stated)?, "hand-off"),
                (None, None) => match git::default_base(&start.root)? {
                    Some(merged) => (merged, "merge-base"),
                    None => {
                        return Err(Stop::new(
                            "the repository has no origin/HEAD to take a base from, and yak states none for this \
                             checkout; name the commit to compare with as `base`",
                        ));
                    }
                },
            };
            let mut report = audit::report(start, Some(&commit), &narrow)?;

            new_first(&mut report);
            (
                json!({ "base": { "commit": commit, "from": from }, "report": report }),
                &[("results", "/report/runs/0/results")],
            )
        }
        Name::Complexity => (
            complexity::document(start, given.flag("all"), &narrow)?,
            &[("functions", "/functions")],
        ),
        Name::Duplicates => (
            duplication::document(start, given.flag("all"), &narrow)?,
            &[("groups", "/groups")],
        ),
        Name::EntryPoints => (entry_points::document(start, &narrow)?, &[("entries", "/entries")]),
        Name::ExplainExport => (explain::document(start, &export(&given))?, EXPORT_LISTS),
        Name::ExplainFile => (explain::document(start, &file(&given))?, FILE_LISTS),
        Name::ImportPath => (explain::document(start, &chain(&given))?, CHAIN_LISTS),
        Name::Explain => unreachable!("`explain` was answered above"),
    };
    let said = cut::cut(&mut document, lists, narrowing);

    if let Some(fields) = document.as_object_mut() {
        fields.insert("checkout".to_owned(), json!(checkout));
        fields.insert("place".to_owned(), json!(place));
        fields.insert("cut".to_owned(), said);
    }

    Ok(document)
}

/// The question of a call of `explain_export`.
fn export(given: &Given<'_>) -> Question {
    Question::Export {
        path: given.needed("path"),
        name: given.needed("name"),
    }
}

/// The question of a call of `explain_file`.
fn file(given: &Given<'_>) -> Question {
    Question::File {
        path: given.needed("path"),
    }
}

/// The question of a call of `import_path`.
fn chain(given: &Given<'_>) -> Question {
    Question::Path {
        from: given.needed("from"),
        to: given.needed("to"),
    }
}

/// The tool's entry in the list.
fn tool_of(tool: Name) -> &'static (Name, &'static str, &'static str, &'static [Argument], &'static str) {
    TOOLS
        .iter()
        .find(|entry| entry.0 == tool)
        .expect("every tool the server names has its entry in the list")
}

/// Puts the report's new results first and the unchanged after them, each in the report's order, so a cut
/// takes an unchanged result before a new one (spec TOOL-1).
fn new_first(report: &mut Value) {
    if let Some(Value::Array(results)) = report.pointer_mut("/runs/0/results") {
        results.sort_by_key(|result| result["baselineState"] != json!("new"));
    }
}

/// A call's arguments, checked against what its tool takes.
struct Given<'a>(&'a JsonObject);

impl<'a> Given<'a> {
    /// The arguments, when each is one the tool takes and of its kind, and each it needs is given;
    /// otherwise the refusal, naming the argument and what the tool takes (spec ANS-4).
    fn checked(tool: &str, takes: &[Argument], needs: &[&str], arguments: &'a JsonObject) -> Result<Self, Stop> {
        let listed = takes
            .iter()
            .map(|(name, kind, _)| {
                let shown = match kind {
                    Kind::Text => "a string",
                    Kind::Flag => "true or false",
                    Kind::Line => "a line number from 1",
                    Kind::Questions => "a list of 1 to 20 questions",
                };
                let needed = if needs.contains(name) { ", needed" } else { "" };

                format!("`{name}` ({shown}{needed})")
            })
            .collect::<Vec<_>>()
            .join(", ");

        for (name, value) in arguments {
            let fits = takes
                .iter()
                .find(|taken| taken.0 == name)
                .is_some_and(|(_, kind, _)| match kind {
                    Kind::Text => value.is_string(),
                    Kind::Flag => value.is_boolean(),
                    Kind::Line => value.as_u64().is_some_and(|line| line >= 1),
                    Kind::Questions => value.is_array(),
                });

            if !fits {
                return Err(Stop::new(format!(
                    "the argument `{name}` is not one `{tool}` takes, or not of its kind; it takes {listed}, each \
                     optional unless marked needed"
                )));
            }
        }

        if let Some(missing) = needs.iter().find(|needed| !arguments.contains_key(**needed)) {
            return Err(Stop::new(format!(
                "`{tool}` needs the argument `{missing}`; it takes {listed}, each optional unless marked needed"
            )));
        }

        Ok(Self(arguments))
    }

    /// A string argument the tool needs, which `checked` found given.
    fn needed(&self, name: &str) -> String {
        self.text(name).unwrap_or_default().to_owned()
    }

    /// A string argument, where it was given.
    fn text(&self, name: &str) -> Option<&'a str> {
        self.0.get(name).and_then(Value::as_str)
    }

    /// A true-or-false argument, false where it was not given.
    fn flag(&self, name: &str) -> bool {
        self.0.get(name).and_then(Value::as_bool).unwrap_or(false)
    }

    /// The questions, where they were given.
    fn questions(&self) -> &'a [Value] {
        self.0
            .get("questions")
            .and_then(Value::as_array)
            .map_or(&[], Vec::as_slice)
    }

    /// A line number argument, where it was given.
    fn line(&self, name: &str) -> Option<usize> {
        self.0
            .get(name)
            .and_then(Value::as_u64)
            .and_then(|line| usize::try_from(line).ok())
    }
}
