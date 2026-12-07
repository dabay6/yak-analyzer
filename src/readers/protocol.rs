//! The reader protocol, version 1: the messages the analyzer writes to a reader program and those it reads
//! back, each one JSON object on one line, and the facts a reader's messages carry (yak-graph spec PROTO-2
//! to PROTO-6). `tests/reader/protocol.schema.json` states the same messages as a JSON Schema.
//!
//! A field the analyzer does not know is ignored, and a list left out is empty, so a reader may say more
//! than this version asks for; a field this version asks for that is missing or of the wrong form breaks
//! the protocol, with a line naming the field.

#[cfg(test)]
mod tests;

use std::path::Path;

use serde_json::{Map, Value as Json, json};

use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, File, Given, Helper, Note, Piece, Published, Receiver, Reference,
    Relation, Site, StringUse, SymbolKind, Target, Unparsed, Value,
};
use crate::hand_off::rules::Position;

/// The protocol version the analyzer speaks (yak-graph spec PROTO-3).
pub const VERSION: u64 = 1;

/// A message from a reader.
#[derive(Debug, PartialEq)]
pub enum Message {
    /// The reader's `hello`, which opens the session.
    Hello(Hello),
    /// The facts of one file it was given.
    File(File),
    /// A file it was given and could not read (yak-graph spec FACT-5).
    Unparsed(Unparsed),
    /// A package the project publishes (yak-graph spec FACT-6).
    Published(Published),
    /// A package the project depends on (yak-graph spec FACT-6).
    Dependency(Dependency),
    /// What the reader did not follow in a file it was given (yak-graph spec CS-2).
    Note(Note),
    /// The end of the facts of a `read`.
    Done,
    /// The reader could not read the project, with its one line saying why.
    Failed(String),
}

/// What a reader says of itself in its `hello` (yak-graph spec PROTO-3).
#[derive(Debug, PartialEq)]
pub struct Hello {
    /// The protocol versions it speaks.
    pub protocols: Vec<u64>,
    /// Its name.
    pub name: String,
    /// Its version.
    pub version: String,
    /// The extensions it reads, as it writes them.
    pub extensions: Vec<String>,
    /// The names of the files it reads besides, as it writes them (yak-graph Python spec HOX-2a).
    pub file_names: Vec<String>,
}

/// The analyzer's `hello`, which gives the protocol version it speaks.
pub fn hello() -> String {
    json!({ "type": "hello", "protocol": VERSION }).to_string()
}

/// A `read` request: the project's root, and the paths from it of the files the reader takes.
pub fn read(root: &Path, files: &[&str]) -> String {
    json!({ "type": "read", "root": root.display().to_string(), "files": files }).to_string()
}

/// The `shutdown` request, which ends the session.
pub fn shutdown() -> String {
    json!({ "type": "shutdown" }).to_string()
}

/// Reads one line a reader wrote, or says how it breaks the protocol.
pub fn message(line: &str) -> Result<Message, String> {
    let parsed: Json = serde_json::from_str(line).map_err(|error| format!("a line is not JSON ({error})"))?;
    let fields = parsed
        .as_object()
        .ok_or_else(|| "a line is not one JSON object".to_owned())?;
    let kind = fields
        .get("type")
        .and_then(Json::as_str)
        .ok_or_else(|| "a message has no `type`".to_owned())?;
    let within = |problem: String| format!("in a `{kind}` message, {problem}");

    match kind {
        "hello" => reader_hello(fields).map(Message::Hello).map_err(within),
        "file" => file(fields).map(Message::File).map_err(within),
        "unparsed" => unparsed(fields).map(Message::Unparsed).map_err(within),
        "published" => published(fields).map(Message::Published).map_err(within),
        "dependency" => dependency(fields).map(Message::Dependency).map_err(within),
        "note" => note(fields).map(Message::Note).map_err(within),
        "done" => Ok(Message::Done),
        "failed" => text(fields, "reason").map(Message::Failed).map_err(within),
        other => Err(format!("`{other}` is not a message of protocol version {VERSION}")),
    }
}

/// A reader's `hello`.
fn reader_hello(fields: &Map<String, Json>) -> Result<Hello, String> {
    let protocols = list(fields, "protocols")?
        .iter()
        .map(Json::as_u64)
        .collect::<Option<Vec<u64>>>()
        .filter(|protocols| !protocols.is_empty())
        .ok_or_else(|| "`protocols` must be a list of at least one whole number".to_owned())?;

    Ok(Hello {
        protocols,
        name: text(fields, "name")?,
        version: text(fields, "version")?,
        extensions: texts(fields, "extensions")?,
        file_names: texts(fields, "fileNames")?,
    })
}

/// The facts of one file.
fn file(fields: &Map<String, Json>) -> Result<File, String> {
    Ok(File {
        path: text(fields, "path")?,
        declarations: each(fields, "declarations", declaration)?,
        references: each(fields, "references", reference)?,
        strings: each(fields, "strings", string_use)?,
        relations: each(fields, "relations", relation)?,
    })
}

/// A file the reader could not read.
fn unparsed(fields: &Map<String, Json>) -> Result<Unparsed, String> {
    Ok(Unparsed {
        path: text(fields, "path")?,
        reason: text(fields, "reason")?,
    })
}

/// What the reader did not follow in a file.
fn note(fields: &Map<String, Json>) -> Result<Note, String> {
    Ok(Note {
        path: text(fields, "path")?,
        text: text(fields, "text")?,
    })
}

/// A package the project publishes.
fn published(fields: &Map<String, Json>) -> Result<Published, String> {
    Ok(Published {
        ecosystem: ecosystem(fields)?,
        name: text(fields, "name")?,
        version: optional_text(fields, "version")?,
        file: text(fields, "file")?,
        line: line(fields)?,
        entries: Vec::new(),
        modules: texts(fields, "modules")?,
    })
}

/// A package the project depends on.
fn dependency(fields: &Map<String, Json>) -> Result<Dependency, String> {
    Ok(Dependency {
        ecosystem: ecosystem(fields)?,
        name: text(fields, "name")?,
        range: optional_text(fields, "range")?,
        file: text(fields, "file")?,
        line: line(fields)?,
    })
}

/// A symbol a file declares.
fn declaration(fields: &Map<String, Json>) -> Result<Declaration, String> {
    let kind = match fields.get("kind").and_then(Json::as_str) {
        Some("type") => SymbolKind::Type,
        Some("member") => SymbolKind::Member,
        Some("procedure") => SymbolKind::Procedure,
        Some("object") => SymbolKind::Object,
        Some("export") => SymbolKind::Export,
        Some("module") => SymbolKind::Module,
        Some("function") => SymbolKind::Function,
        _ => {
            return Err(
                "`kind` must be `type`, `member`, `procedure`, `object`, `export`, `module` or `function`".to_owned(),
            );
        }
    };

    Ok(Declaration {
        kind,
        name: text(fields, "name")?,
        namespace: optional_text(fields, "namespace")?,
        within: optional_text(fields, "within")?,
        arity: count(fields, "arity")?,
        line: line(fields)?,
    })
}

/// A use of a symbol.
fn reference(fields: &Map<String, Json>) -> Result<Reference, String> {
    Ok(Reference {
        within: optional_text(fields, "within")?,
        to: nested(fields, "to", target)?,
        call: optional(fields, "call", argument)?,
        line: line(fields)?,
        candidates: texts(fields, "candidates")?,
    })
}

/// A symbol as a use names it.
fn target(fields: &Map<String, Json>) -> Result<Target, String> {
    Ok(Target {
        name: text(fields, "name")?,
        full: optional_text(fields, "full")?,
        namespaces: texts(fields, "namespaces")?,
        arity: count(fields, "arity")?,
        package: optional_text(fields, "package")?,
        subpath: None,
        module: optional_text(fields, "module")?,
    })
}

/// The call a string or a reference is an argument of.
fn argument(fields: &Map<String, Json>) -> Result<Argument, String> {
    Ok(Argument {
        call: nested(fields, "call", target)?,
        position: position(fields)?,
        receiver: optional(fields, "receiver", receiver)?.map(Box::new),
    })
}

/// A call whose result another call is made on.
fn receiver(fields: &Map<String, Json>) -> Result<Receiver, String> {
    Ok(Receiver {
        call: nested(fields, "call", target)?,
        strings: each(fields, "strings", given)?,
        outer: optional(fields, "outer", receiver)?.map(Box::new),
        bound: optional_text(fields, "bound")?,
    })
}

/// A string argument of a receiver's call.
fn given(fields: &Map<String, Json>) -> Result<Given, String> {
    Ok(Given {
        position: position(fields)?,
        value: value(fields)?,
    })
}

/// A string constant the code uses, and where.
fn string_use(fields: &Map<String, Json>) -> Result<StringUse, String> {
    Ok(StringUse {
        within: optional_text(fields, "within")?,
        value: value(fields)?,
        site: nested(fields, "site", site)?,
        line: line(fields)?,
        passed: passed(fields)?,
        helper: optional(fields, "helper", helper)?,
        decorator: decorator(fields)?,
    })
}

/// Whether the call a string is an argument of is a decorator, which an argument site may say (yak-graph
/// Python spec PYF-9).
fn decorator(fields: &Map<String, Json>) -> Result<bool, String> {
    match fields
        .get("site")
        .and_then(|site| site.get("argument"))
        .and_then(|argument| argument.get("decorator"))
    {
        None => Ok(false),
        Some(Json::Bool(decorator)) => Ok(*decorator),
        Some(_) => Err("in `site`, in `argument`, `decorator` must be true or false".to_owned()),
    }
}

/// The call the helper call a string is an argument of is passed to, which an argument site may name
/// (yak-graph spec FACT-13).
fn passed(fields: &Map<String, Json>) -> Result<Option<Argument>, String> {
    match fields
        .get("site")
        .and_then(|site| site.get("argument"))
        .and_then(Json::as_object)
    {
        // The message names where the field is, as a field read through `nested` does.
        Some(argument) => optional(argument, "passed", self::argument)
            .map_err(|problem| format!("in `site`, in `argument`, {problem}")),
        None => Ok(None),
    }
}

/// The helper call a string of no value is the result of (yak-graph spec FACT-13).
fn helper(fields: &Map<String, Json>) -> Result<Helper, String> {
    Ok(Helper {
        call: nested(fields, "call", target)?,
        receiver: optional(fields, "receiver", receiver)?.map(Box::new),
        strings: positions(fields)?,
    })
}

/// The positions of a helper call's arguments that may be strings: each a whole number from 0, or a name.
fn positions(fields: &Map<String, Json>) -> Result<Vec<Position>, String> {
    let wrong = || "`strings` must be a list of whole numbers from 0 and argument names".to_owned();

    match fields.get("strings") {
        None => Ok(Vec::new()),
        Some(Json::Array(listed)) => listed
            .iter()
            .map(|each| match each {
                Json::Number(number) => number
                    .as_u64()
                    .and_then(|number| u32::try_from(number).ok())
                    .map(Position::Index),
                Json::String(name) if !name.is_empty() => Some(Position::Name(name.clone())),
                _ => None,
            })
            .collect::<Option<Vec<Position>>>()
            .ok_or_else(wrong),
        Some(_) => Err(wrong()),
    }
}

/// How a string is used: the one field of `argument`, `attribute`, `assigned` and `declared` its site has.
fn site(fields: &Map<String, Json>) -> Result<Site, String> {
    let mut kinds = fields
        .keys()
        .filter(|key| matches!(key.as_str(), "argument" | "attribute" | "assigned" | "declared"));
    let (Some(kind), None) = (kinds.next(), kinds.next()) else {
        return Err("a site must have one of `argument`, `attribute`, `assigned` and `declared`".to_owned());
    };

    match kind.as_str() {
        "argument" => nested(fields, "argument", argument).map(Site::Argument),
        "attribute" => nested(fields, "attribute", attribute),
        "assigned" => text(fields, "assigned").map(Site::Assigned),
        _ => text(fields, "declared").map(Site::Declared),
    }
}

/// An attribute's argument, with the line of the declaration it is on where the reader gives it.
fn attribute(fields: &Map<String, Json>) -> Result<Site, String> {
    Ok(Site::Attribute {
        name: nested(fields, "name", target)?,
        position: position(fields)?,
        on: declaration_line(fields)?,
    })
}

/// The line of the declaration an attribute is on, which a reader may leave out (yak-graph spec FACT-11).
fn declaration_line(fields: &Map<String, Json>) -> Result<Option<u32>, String> {
    fields
        .get("on")
        .map(|on| {
            on.as_u64()
                .and_then(|on| u32::try_from(on).ok())
                .filter(|on| *on >= 1)
                .ok_or_else(|| "`on` must be a whole number from 1".to_owned())
        })
        .transpose()
}

/// A type's or member's relation to what it implements, extends or overrides.
fn relation(fields: &Map<String, Json>) -> Result<Relation, String> {
    Ok(Relation {
        from: text(fields, "from")?,
        to: nested(fields, "to", target)?,
        arguments: each(fields, "arguments", target)?,
    })
}

/// A package's ecosystem.
fn ecosystem(fields: &Map<String, Json>) -> Result<Ecosystem, String> {
    match fields.get("ecosystem").and_then(Json::as_str) {
        Some("npm") => Ok(Ecosystem::Npm),
        Some("nuget") => Ok(Ecosystem::NuGet),
        Some("python") => Ok(Ecosystem::Python),
        _ => Err("`ecosystem` must be `npm`, `nuget` or `python`".to_owned()),
    }
}

/// An argument's position: a whole number from 0, or its name.
fn position(fields: &Map<String, Json>) -> Result<Position, String> {
    match fields.get("position") {
        Some(Json::Number(number)) => number
            .as_u64()
            .and_then(|number| u32::try_from(number).ok())
            .map(Position::Index)
            .ok_or_else(|| "`position` must be a whole number from 0, or the argument's name".to_owned()),
        Some(Json::String(name)) if !name.is_empty() => Ok(Position::Name(name.clone())),
        _ => Err("`position` must be a whole number from 0, or the argument's name".to_owned()),
    }
}

/// A string's value: text for a constant, a list of text and `null` holes for a template, `null` for a
/// value known only at run time (yak-graph spec FACT-4).
fn value(fields: &Map<String, Json>) -> Result<Value, String> {
    let wrong = || "`value` must be text, a list of text and `null` holes, or `null`".to_owned();

    match fields.get("value") {
        Some(Json::String(constant)) => Ok(Value::Constant(constant.clone())),
        Some(Json::Null) => Ok(Value::Unknown),
        Some(Json::Array(pieces)) => pieces
            .iter()
            .map(|piece| match piece {
                Json::String(literal) => Some(Piece::Literal(literal.clone())),
                Json::Null => Some(Piece::Hole),
                _ => None,
            })
            .collect::<Option<Vec<Piece>>>()
            .map(Value::Template)
            .ok_or_else(wrong),
        _ => Err(wrong()),
    }
}

/// A field's text, which must not be empty.
fn text(fields: &Map<String, Json>, name: &str) -> Result<String, String> {
    fields
        .get(name)
        .and_then(Json::as_str)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| format!("`{name}` must be text that is not empty"))
}

/// A field's text, where it has one: left out or `null`, it has none.
fn optional_text(fields: &Map<String, Json>, name: &str) -> Result<Option<String>, String> {
    match fields.get(name) {
        None | Some(Json::Null) => Ok(None),
        Some(Json::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("`{name}` must be text or `null`")),
    }
}

/// A field's list of text; left out, it is empty.
fn texts(fields: &Map<String, Json>, name: &str) -> Result<Vec<String>, String> {
    list(fields, name)?
        .iter()
        .map(|item| item.as_str().map(str::to_owned))
        .collect::<Option<Vec<String>>>()
        .ok_or_else(|| format!("`{name}` must be a list of text"))
}

/// A field's whole number; left out, it is 0.
fn count(fields: &Map<String, Json>, name: &str) -> Result<u32, String> {
    match fields.get(name) {
        None => Ok(0),
        Some(number) => number
            .as_u64()
            .and_then(|number| u32::try_from(number).ok())
            .ok_or_else(|| format!("`{name}` must be a whole number from 0")),
    }
}

/// The line a fact is on, from 1.
fn line(fields: &Map<String, Json>) -> Result<u32, String> {
    fields
        .get("line")
        .and_then(Json::as_u64)
        .and_then(|line| u32::try_from(line).ok())
        .filter(|line| *line >= 1)
        .ok_or_else(|| "`line` must be a whole number from 1".to_owned())
}

/// A field's list; left out, it is empty.
fn list<'f>(fields: &'f Map<String, Json>, name: &str) -> Result<&'f [Json], String> {
    match fields.get(name) {
        None => Ok(&[]),
        Some(Json::Array(items)) => Ok(items),
        Some(_) => Err(format!("`{name}` must be a list")),
    }
}

/// Reads each object of a field's list, naming the item in a problem.
fn each<T>(
    fields: &Map<String, Json>,
    name: &str,
    read: fn(&Map<String, Json>) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    list(fields, name)?
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let at = format!("{name}[{index}]");
            let item = item.as_object().ok_or_else(|| format!("`{at}` must be an object"))?;

            read(item).map_err(|problem| format!("in `{at}`, {problem}"))
        })
        .collect()
}

/// Reads the object a field holds, naming the field in a problem.
fn nested<T>(
    fields: &Map<String, Json>,
    name: &str,
    read: fn(&Map<String, Json>) -> Result<T, String>,
) -> Result<T, String> {
    let object = fields
        .get(name)
        .and_then(Json::as_object)
        .ok_or_else(|| format!("`{name}` must be an object"))?;

    read(object).map_err(|problem| format!("in `{name}`, {problem}"))
}

/// Reads the object a field holds, where it holds one: left out or `null`, it holds none.
fn optional<T>(
    fields: &Map<String, Json>,
    name: &str,
    read: fn(&Map<String, Json>) -> Result<T, String>,
) -> Result<Option<T>, String> {
    match fields.get(name) {
        None | Some(Json::Null) => Ok(None),
        Some(_) => nested(fields, name, read).map(Some),
    }
}
