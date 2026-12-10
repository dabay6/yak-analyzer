//! The link rules a store's hand-off file carries: each of one of the four kinds the analyzer knows,
//! with everything else about it the rule's data, and the check of each rule's shape (yak-graph spec
//! RULE-1 to RULE-5, HO-3).
//!
//! What a rule means, which facts it makes link ends of, is the graph's; this part only reads what the
//! pack wrote.

#[cfg(test)]
mod tests;

use serde_json::{Map, Value};

use crate::declarations::glob_problem;

/// The kinds of rule the analyzer knows, as a hand-off file names them (yak-graph spec RULE-1).
pub const KINDS: [&str; 4] = ["httpRoute", "httpCall", "dispatch", "procedure"];

/// The lists a route rule may name, of which it names at least one (yak-graph spec RULE-2).
const ROUTE_LISTS: [&str; 5] = ["calls", "attributes", "groupTypes", "groupAttributes", "groupCalls"];

/// The fields of a route rule: its lists, how its attribute routes are composed, whether only decorators
/// make its routes, and the calls that register a group (yak-graph spec RULE-2, RULE-15; yak-graph Python
/// spec RT-2, RT-3).
const ROUTE_FIELDS: [&str; 11] = [
    "calls",
    "attributes",
    "groupTypes",
    "groupAttributes",
    "groupCalls",
    "lends",
    "needsPrefix",
    "tokens",
    "rootMarkers",
    "decoratorsOnly",
    "registrations",
];

/// The lists a call rule may name, of which it names at least one (yak-graph spec RULE-3).
const CALL_LISTS: [&str; 4] = ["exports", "types", "files", "calls"];

/// The fields of a call rule: its lists, the helper calls that build a path, and whether its calls go to
/// the page's own server (yak-graph spec RULE-3, RULE-17; yak-graph Python spec CALL-3).
const CALL_FIELDS: [&str; 6] = ["exports", "types", "files", "calls", "formats", "sameOrigin"];

/// The fields of a dispatch rule (yak-graph spec RULE-4).
const DISPATCH_FIELDS: [&str; 4] = ["handler", "message", "sends", "handles"];

/// The lists a procedure rule may name (yak-graph spec RULE-5).
const PROCEDURE_FIELDS: [&str; 3] = ["calls", "members", "constants"];

/// One rule, with the pack that states it.
#[derive(Debug, PartialEq)]
pub struct Rule {
    /// The pack that states the rule, which the lines about it name.
    pub pack: String,
    /// The rule's kind, with its data.
    pub kind: Kind,
}

/// A rule's kind, with its data.
#[derive(Debug, PartialEq)]
pub enum Kind {
    /// Makes HTTP route ends (yak-graph spec RULE-2).
    Route(Route),
    /// Makes HTTP call ends (yak-graph spec RULE-3).
    Call(Call),
    /// Links the places that send a message to its handler, through a mediator (yak-graph spec RULE-4).
    Dispatch(Dispatch),
    /// Makes procedure-call ends (yak-graph spec RULE-5).
    Procedure(Procedure),
}

/// Which string uses are route templates, and where their prefixes come from (yak-graph spec RULE-2).
#[derive(Debug, Default, PartialEq)]
pub struct Route {
    /// Calls whose argument is a route template, each name with its HTTP method.
    pub calls: Vec<Mapped>,
    /// Attributes on a method whose argument is a route template, each with its HTTP method.
    pub attributes: Vec<Mapped>,
    /// Types that supply a prefix, from a member, to the routes they group.
    pub group_types: Vec<GroupType>,
    /// Attributes on a type whose argument is a prefix to the routes of its methods.
    pub group_attributes: Vec<Argument>,
    /// Calls whose argument is a prefix to the routes mapped on the value they return.
    pub group_calls: Vec<Argument>,
    /// Whether an attribute of the rule with an empty template lends its method to the templated
    /// attributes on its method that name none (yak-graph spec RULE-11).
    pub lends: bool,
    /// Whether an attribute of the rule with an empty template makes no route when its method's type has
    /// no prefix (yak-graph spec RULE-12).
    pub needs_prefix: bool,
    /// The tokens a template or a type's prefix may hold, each replaced by a name (yak-graph spec RULE-13).
    pub tokens: Vec<Token>,
    /// The texts at a template's start that make its route start from the root (yak-graph spec RULE-14).
    pub root_markers: Vec<String>,
    /// Whether only a decorator call makes the rule's routes, never a call in a function's body
    /// (yak-graph Python spec RT-2).
    pub decorators_only: bool,
    /// The calls that register a group call's result on another, with a prefix (yak-graph Python spec
    /// RT-3).
    pub registrations: Vec<Registration>,
}

/// A call that registers a route receiver on another, with a prefix, as Flask's `register_blueprint` and
/// `FastAPI`'s `include_router` (yak-graph Python spec RT-3).
#[derive(Debug, PartialEq)]
pub struct Registration {
    /// The call's name.
    pub name: Name,
    /// The argument that is the receiver registered.
    pub receiver: Position,
    /// The argument that is the prefix.
    pub argument: Position,
    /// Whether the prefix replaces the registered receiver's own, as Flask's does, rather than going before
    /// it, as `FastAPI`'s does.
    pub replaces: bool,
}

/// Which string uses are request paths (yak-graph spec RULE-3).
#[derive(Debug, Default, PartialEq)]
pub struct Call {
    /// Exports whose object's string values are paths.
    pub exports: Vec<Valued>,
    /// Types whose members' string values are paths.
    pub types: Vec<Valued>,
    /// Files whose constants are paths.
    pub files: Vec<Globbed>,
    /// Calls whose argument is a path, each name with its HTTP method.
    pub calls: Vec<Mapped>,
    /// Helper calls whose argument at a position is the path of the call they are passed to (yak-graph spec
    /// RULE-17).
    pub formats: Vec<Argument>,
    /// Whether a call with no host goes to the server the page came from, as a browser's `fetch` does
    /// (yak-graph Python spec CALL-3).
    pub same_origin: bool,
}

/// A mediator's handler type, and how its messages are sent and handled (yak-graph spec RULE-4).
#[derive(Debug, PartialEq)]
pub struct Dispatch {
    /// The generic type a handler implements.
    pub handler: Name,
    /// The position of the message type among the handler type's type arguments, from 0.
    pub message: u32,
    /// The calls through which a reference to the message type sends it; with none, every reference does.
    pub sends: Vec<Name>,
    /// The names of a handler's handling methods.
    pub handles: Vec<String>,
}

/// Which string uses name a procedure (yak-graph spec RULE-5).
#[derive(Debug, Default, PartialEq)]
pub struct Procedure {
    /// Calls whose argument names the procedure.
    pub calls: Vec<Argument>,
    /// Members whose assigned value names the procedure, in a method that references the marker.
    pub members: Vec<Marked>,
    /// Markers whose reference makes the constants of a method that are shaped like an object's name
    /// procedure names.
    pub constants: Vec<Name>,
}

/// A call or attribute whose argument is a template or a path, with the HTTP method it means.
#[derive(Debug, PartialEq)]
pub struct Mapped {
    /// The call's or attribute's name.
    pub name: Name,
    /// The HTTP method it means; with a method argument, the method when that argument is absent.
    pub method: Method,
    /// Which of its arguments.
    pub argument: Position,
    /// For a call, the argument whose string uses are its methods, where the rule names one (yak-graph
    /// Python spec RT-4, CALL-2).
    pub method_argument: Option<Position>,
}

/// A call or attribute whose argument is a prefix or a procedure's name.
#[derive(Debug, PartialEq)]
pub struct Argument {
    /// The call's or attribute's name.
    pub name: Name,
    /// Which of its arguments.
    pub argument: Position,
}

/// A type that supplies a prefix to the routes it groups (yak-graph spec RULE-2).
#[derive(Debug, PartialEq)]
pub struct GroupType {
    /// The type a group type implements or extends.
    pub implements: Name,
    /// The property or constant whose value is the prefix.
    pub member: String,
    /// Which routes the prefix joins.
    pub joins: Joins,
}

/// Which routes a group type's prefix joins (yak-graph spec RULE-2).
#[derive(Debug, PartialEq)]
pub enum Joins {
    /// Those mapped in types of the group type's namespace, and not of namespaces under it.
    Namespace,
    /// Those mapped in types declared within the group type's body.
    Nested,
}

/// A token a route template or prefix may hold, replaced by a name (yak-graph spec RULE-13).
#[derive(Debug, PartialEq)]
pub struct Token {
    /// The token's text, as `[controller]`, found ignoring letter case.
    pub text: String,
    /// Where the name that replaces it comes from.
    pub from: Source,
    /// The endings to take off that name, in order: the first it ends with is taken off.
    pub trim: Vec<String>,
}

/// Where a token's name comes from (yak-graph spec RULE-13).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The simple name of the type the route is mapped in.
    Type,
    /// The simple name of the method the route's attribute is on.
    Handler,
}

/// An export or a type whose string values are paths, with the HTTP method they mean.
#[derive(Debug, PartialEq)]
pub struct Valued {
    /// The export's or type's name.
    pub name: Name,
    /// The HTTP method its paths mean.
    pub method: Method,
}

/// Files whose constants are paths, with the HTTP method they mean.
#[derive(Debug, PartialEq)]
pub struct Globbed {
    /// The glob that matches the files, relative to the project's root.
    pub glob: String,
    /// The HTTP method their paths mean.
    pub method: Method,
}

/// A member whose assigned value names a procedure, in a method that references a marker.
#[derive(Debug, PartialEq)]
pub struct Marked {
    /// The member's name.
    pub member: String,
    /// The symbol the method must reference.
    pub marker: Name,
}

/// The HTTP method a source of templates or paths means.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Method {
    /// Every method: the rule names none.
    Any,
    /// One method, in capitals.
    Named(String),
}

/// Which argument of a call or attribute.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Position {
    /// The argument at this position, from 0.
    Index(u32),
    /// The argument of this name.
    Name(String),
}

/// A type's or member's name as a rule writes it (yak-graph spec RULE-1).
#[derive(Clone, Debug, PartialEq)]
pub struct Name {
    /// What comes before the simple name: a type's namespace, or a member's type.
    pub qualifier: Option<String>,
    /// The simple name.
    pub simple: String,
    /// The generic arity, where the rule gives one.
    pub arity: Option<u32>,
}

impl Name {
    /// Reads a name as a rule writes it, or nothing when it is not one.
    pub fn parse(text: &str) -> Option<Self> {
        let (path, arity) = match text.split_once('`') {
            Some((path, arity)) => (path, Some(Self::arity(arity)?)),
            None => (text, None),
        };

        if !path.split('.').all(is_identifier) {
            return None;
        }

        let (qualifier, simple) = path
            .rsplit_once('.')
            .map_or((None, path), |(qualifier, simple)| (Some(qualifier.to_owned()), simple));

        Some(Self {
            qualifier,
            simple: simple.to_owned(),
            arity,
        })
    }

    /// A generic arity as written after `` ` ``: a whole number from 1, with no leading 0.
    fn arity(text: &str) -> Option<u32> {
        if !text.is_empty() && !text.starts_with('0') && text.bytes().all(|byte| byte.is_ascii_digit()) {
            text.parse().ok()
        } else {
            None
        }
    }
}

/// Why a rule cannot be used.
#[derive(Debug, PartialEq)]
pub struct Refusal {
    /// What is wrong with the rule.
    pub why: String,
    /// Whether the rule's kind, or a field of it, is one this analyzer does not know, which a newer
    /// analyzer may.
    pub newer: bool,
}

impl Refusal {
    /// Where a person changes the rule: in the pack, or, for a kind or a field the analyzer does not know,
    /// also by the update that brings a newer analyzer.
    pub const fn fix(&self) -> &'static str {
        if self.newer {
            "change it in the pack, or, if the kind or a field of it is newer than this analyzer, update the \
             analyzer's version pinned in the pack"
        } else {
            "change it in the pack"
        }
    }
}

/// Reads one rule that the pack named states, from its object in the hand-off file.
pub fn read(pack: &str, rule: &Map<String, Value>) -> Result<Rule, Refusal> {
    let refused = |why: String| Refusal { why, newer: false };
    let kind = required_text(rule, "kind").map_err(refused)?;
    let fields: &[&str] = match kind {
        "httpRoute" => &ROUTE_FIELDS,
        "httpCall" => &CALL_FIELDS,
        "dispatch" => &DISPATCH_FIELDS,
        "procedure" => &PROCEDURE_FIELDS,
        other => {
            return Err(Refusal {
                why: format!(
                    "`{other}` is not a kind of rule this analyzer knows, which are {}",
                    listed(&KINDS)
                ),
                newer: true,
            });
        }
    };

    // A field the kind does not have may be one a newer analyzer reads (yak-graph spec RULE-15).
    only(rule, kind, fields).map_err(|why| Refusal { why, newer: true })?;

    let kind = match kind {
        "httpRoute" => route(rule).map(Kind::Route),
        "httpCall" => call(rule).map(Kind::Call),
        "dispatch" => dispatch(rule).map(Kind::Dispatch),
        _ => procedure(rule).map(Kind::Procedure),
    }
    .map_err(refused)?;

    Ok(Rule {
        pack: pack.to_owned(),
        kind,
    })
}

/// A route rule's lists, and how its attribute routes are composed (yak-graph spec RULE-2, RULE-11 to
/// RULE-15).
fn route(rule: &Map<String, Value>) -> Result<Route, String> {
    let route = Route {
        calls: entries(rule, "calls", mapped_call)?,
        attributes: entries(rule, "attributes", mapped)?,
        group_types: entries(rule, "groupTypes", group_type)?,
        group_attributes: entries(rule, "groupAttributes", argument)?,
        group_calls: entries(rule, "groupCalls", argument)?,
        lends: flag(rule, "lends")?,
        needs_prefix: flag(rule, "needsPrefix")?,
        tokens: entries(rule, "tokens", token)?,
        root_markers: filled(rule, "rootMarkers")?,
        decorators_only: flag(rule, "decoratorsOnly")?,
        registrations: entries(rule, "registrations", registration)?,
    };
    let names_no_list = route.calls.is_empty()
        && route.attributes.is_empty()
        && route.group_types.is_empty()
        && route.group_attributes.is_empty()
        && route.group_calls.is_empty();

    if names_no_list {
        Err(none_named("httpRoute", &ROUTE_LISTS))
    } else {
        Ok(route)
    }
}

/// A call rule's lists, and its formats (yak-graph spec RULE-3, RULE-17).
fn call(rule: &Map<String, Value>) -> Result<Call, String> {
    let call = Call {
        exports: entries(rule, "exports", valued)?,
        types: entries(rule, "types", valued)?,
        files: entries(rule, "files", globbed)?,
        calls: entries(rule, "calls", mapped_call)?,
        formats: entries(rule, "formats", argument)?,
        same_origin: flag(rule, "sameOrigin")?,
    };
    let names_no_list =
        call.exports.is_empty() && call.types.is_empty() && call.files.is_empty() && call.calls.is_empty();

    if names_no_list {
        Err(none_named("httpCall", &CALL_LISTS))
    } else {
        Ok(call)
    }
}

/// A dispatch rule's handler type, its message's position, and its sending and handling names
/// (yak-graph spec RULE-4).
fn dispatch(rule: &Map<String, Value>) -> Result<Dispatch, String> {
    let handler = name_of(rule, "handler")?;
    let message = rule
        .get("message")
        .ok_or_else(|| "`message` is missing".to_owned())
        .map(whole)?
        .ok_or_else(|| {
            "`message` must be the position, from 0, of the message type among the handler type's type arguments"
                .to_owned()
        })?;

    if let Some(arity) = handler.arity.filter(|arity| message >= *arity) {
        return Err(format!(
            "`message` is {message}, and `{}` takes {arity} type arguments, counted from 0",
            handler.simple
        ));
    }

    let sends = texts(rule, "sends")?
        .into_iter()
        .map(|text| Name::parse(text).ok_or_else(|| not_a_name("sends", text)))
        .collect::<Result<Vec<_>, _>>()?;
    let methods = texts(rule, "handles")?
        .into_iter()
        .map(|text| {
            if is_identifier(text) {
                Ok(text.to_owned())
            } else {
                Err(not_an_identifier("handles", text))
            }
        })
        .collect::<Result<Vec<_>, _>>()?;

    if methods.is_empty() {
        return Err("`handles` must be a list of at least one method name".to_owned());
    }

    Ok(Dispatch {
        handler,
        message,
        sends,
        handles: methods,
    })
}

/// A procedure rule's lists (yak-graph spec RULE-5).
fn procedure(rule: &Map<String, Value>) -> Result<Procedure, String> {
    let procedure = Procedure {
        calls: entries(rule, "calls", argument)?,
        members: entries(rule, "members", marked)?,
        constants: entries(rule, "constants", marker)?,
    };

    if procedure == Procedure::default() {
        Err(none_named("procedure", &PROCEDURE_FIELDS))
    } else {
        Ok(procedure)
    }
}

/// Refuses a field a rule of the kind does not have; `pack` and `kind` are every rule's.
fn only(rule: &Map<String, Value>, kind: &str, fields: &[&str]) -> Result<(), String> {
    match rule
        .keys()
        .find(|key| !matches!(key.as_str(), "pack" | "kind") && !fields.contains(&key.as_str()))
    {
        Some(other) => Err(format!("`{other}` is not a field of a rule of the kind `{kind}`")),
        None => Ok(()),
    }
}

/// Why a rule that names none of its kind's lists cannot be used.
fn none_named(kind: &str, fields: &[&str]) -> String {
    format!("a rule of the kind `{kind}` names at least one of {}", listed(fields))
}

/// Words, each in backticks, joined with commas and a last `and`.
fn listed(words: &[&str]) -> String {
    let quoted: Vec<String> = words.iter().map(|word| format!("`{word}`")).collect();

    match quoted.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => quoted.concat(),
    }
}

/// The entries of a rule's list, each an object read by the function given; a list the rule does not
/// name is empty.
fn entries<T>(
    rule: &Map<String, Value>,
    field: &str,
    each: fn(&Map<String, Value>) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    let Some(listed) = rule.get(field) else {
        return Ok(Vec::new());
    };
    let listed = listed.as_array().ok_or_else(|| format!("`{field}` must be a list"))?;

    listed
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let entry = entry
                .as_object()
                .ok_or_else(|| format!("`{field}[{index}]` must be an object"))?;

            each(entry).map_err(|problem| format!("in `{field}[{index}]`, {problem}"))
        })
        .collect()
}

/// An attribute whose argument is a template or a path.
fn mapped(entry: &Map<String, Value>) -> Result<Mapped, String> {
    only_in(entry, &["name", "method", "argument"])?;

    Ok(Mapped {
        name: name_of(entry, "name")?,
        method: method(entry)?,
        argument: position(entry)?,
        method_argument: None,
    })
}

/// A call whose argument is a template or a path, with the argument that gives its methods where it names
/// one (yak-graph Python spec RT-4, CALL-2).
fn mapped_call(entry: &Map<String, Value>) -> Result<Mapped, String> {
    only_in(entry, &["name", "method", "argument", "methodArgument"])?;

    Ok(Mapped {
        name: name_of(entry, "name")?,
        method: method(entry)?,
        argument: position(entry)?,
        method_argument: entry
            .contains_key("methodArgument")
            .then(|| position_in(entry, "methodArgument"))
            .transpose()?,
    })
}

/// A call that registers a route receiver, with its receiver's and its prefix's arguments and how the
/// prefix joins the receiver's own (yak-graph Python spec RT-3).
fn registration(entry: &Map<String, Value>) -> Result<Registration, String> {
    only_in(entry, &["name", "receiver", "argument", "replaces"])?;

    Ok(Registration {
        name: name_of(entry, "name")?,
        receiver: position_in(entry, "receiver")?,
        argument: position(entry)?,
        replaces: flag(entry, "replaces")?,
    })
}

/// A call or attribute whose argument is a prefix or a procedure's name.
fn argument(entry: &Map<String, Value>) -> Result<Argument, String> {
    only_in(entry, &["name", "argument"])?;

    Ok(Argument {
        name: name_of(entry, "name")?,
        argument: position(entry)?,
    })
}

/// A type that supplies a prefix.
fn group_type(entry: &Map<String, Value>) -> Result<GroupType, String> {
    only_in(entry, &["implements", "member", "joins"])?;

    let implements = name_of(entry, "implements")?;
    let member = identifier(entry, "member")?;
    let joins = match required_text(entry, "joins")? {
        "namespace" => Joins::Namespace,
        "nested" => Joins::Nested,
        _ => return Err("`joins` must be `namespace` or `nested`".to_owned()),
    };

    Ok(GroupType {
        implements,
        member,
        joins,
    })
}

/// An export or a type whose string values are paths.
fn valued(entry: &Map<String, Value>) -> Result<Valued, String> {
    only_in(entry, &["name", "method"])?;

    Ok(Valued {
        name: name_of(entry, "name")?,
        method: method(entry)?,
    })
}

/// Files whose constants are paths.
fn globbed(entry: &Map<String, Value>) -> Result<Globbed, String> {
    only_in(entry, &["glob", "method"])?;

    let glob = required_text(entry, "glob")?;

    if let Some(problem) = glob_problem(glob) {
        return Err(format!("`glob`: {problem}"));
    }

    Ok(Globbed {
        glob: glob.to_owned(),
        method: method(entry)?,
    })
}

/// A member whose assigned value names a procedure.
fn marked(entry: &Map<String, Value>) -> Result<Marked, String> {
    only_in(entry, &["member", "marker"])?;

    Ok(Marked {
        member: identifier(entry, "member")?,
        marker: name_of(entry, "marker")?,
    })
}

/// A marker whose reference makes a method's constants procedure names.
fn marker(entry: &Map<String, Value>) -> Result<Name, String> {
    only_in(entry, &["marker"])?;

    name_of(entry, "marker")
}

/// A token a route template or prefix may hold, with where its name comes from and the endings to take
/// off it.
fn token(entry: &Map<String, Value>) -> Result<Token, String> {
    only_in(entry, &["text", "from", "trim"])?;

    let text = required_text(entry, "text")?.to_owned();
    let from = match required_text(entry, "from")? {
        "type" => Source::Type,
        "handler" => Source::Handler,
        _ => return Err("`from` must be `type` or `handler`".to_owned()),
    };

    Ok(Token {
        text,
        from,
        trim: filled(entry, "trim")?,
    })
}

/// A field that is `true` or `false`, which is `false` when the rule leaves it out.
fn flag(rule: &Map<String, Value>, field: &str) -> Result<bool, String> {
    match rule.get(field) {
        None => Ok(false),
        Some(written) => written
            .as_bool()
            .ok_or_else(|| format!("`{field}` must be `true` or `false`")),
    }
}

/// A list of text that is not empty, which is empty when the rule or entry leaves it out.
fn filled(entry: &Map<String, Value>, field: &str) -> Result<Vec<String>, String> {
    texts(entry, field)?
        .into_iter()
        .map(|text| {
            if text.is_empty() {
                Err(format!("`{field}` must be a list of text that is not empty"))
            } else {
                Ok(text.to_owned())
            }
        })
        .collect()
}

/// Refuses a field an entry does not have.
fn only_in(entry: &Map<String, Value>, fields: &[&str]) -> Result<(), String> {
    match entry.keys().find(|key| !fields.contains(&key.as_str())) {
        Some(other) => Err(format!("`{other}` is not a field of this entry")),
        None => Ok(()),
    }
}

/// The HTTP method an entry means: the one it names, in capitals, or every method.
fn method(entry: &Map<String, Value>) -> Result<Method, String> {
    let Some(written) = entry.get("method") else {
        return Ok(Method::Any);
    };

    written
        .as_str()
        .filter(|text| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_uppercase()))
        .map(|text| Method::Named(text.to_owned()))
        .ok_or_else(|| "`method` must be an HTTP method in capitals, as `GET`".to_owned())
}

/// Which argument an entry means: a position from 0, or a name.
fn position(entry: &Map<String, Value>) -> Result<Position, String> {
    position_in(entry, "argument")
}

/// Which argument a field of an entry means: a position from 0, or a name.
fn position_in(entry: &Map<String, Value>, field: &str) -> Result<Position, String> {
    let written = entry.get(field).ok_or_else(|| format!("`{field}` is missing"))?;

    whole(written)
        .map(Position::Index)
        .or_else(|| {
            written
                .as_str()
                .filter(|text| is_identifier(text))
                .map(|text| Position::Name(text.to_owned()))
        })
        .ok_or_else(|| format!("`{field}` must be an argument's position, from 0, or its name"))
}

/// A whole number from 0 that fits in 32 bits, written as JSON Schema's `integer` allows: `0` or `0.0`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the number is whole and within u32's range, so the cast is exact"
)]
fn whole(written: &Value) -> Option<u32> {
    written
        .as_f64()
        .filter(|number| number.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(number))
        .map(|number| number as u32)
}

/// A field that must be text that is not empty.
fn required_text<'e>(entry: &'e Map<String, Value>, field: &str) -> Result<&'e str, String> {
    entry
        .get(field)
        .ok_or_else(|| format!("`{field}` is missing"))?
        .as_str()
        .filter(|text| !text.is_empty())
        .ok_or_else(|| format!("`{field}` must be text that is not empty"))
}

/// A field that must hold a name as a rule writes it.
fn name_of(entry: &Map<String, Value>, field: &str) -> Result<Name, String> {
    let text = required_text(entry, field)?;

    Name::parse(text).ok_or_else(|| not_a_name(field, text))
}

/// A field that must hold a simple name.
fn identifier(entry: &Map<String, Value>, field: &str) -> Result<String, String> {
    let text = required_text(entry, field)?;

    if is_identifier(text) {
        Ok(text.to_owned())
    } else {
        Err(not_an_identifier(field, text))
    }
}

/// A list of text a rule may leave out, which is then empty.
fn texts<'r>(rule: &'r Map<String, Value>, field: &str) -> Result<Vec<&'r str>, String> {
    let Some(listed) = rule.get(field) else {
        return Ok(Vec::new());
    };

    listed
        .as_array()
        .and_then(|listed| listed.iter().map(Value::as_str).collect::<Option<Vec<_>>>())
        .ok_or_else(|| format!("`{field}` must be a list of text"))
}

/// Why text is not a name as a rule writes it.
fn not_a_name(field: &str, text: &str) -> String {
    format!(
        "`{field}` must be a name, with its namespace before it and `` `n `` after it where wanted, as \
         ``IHandler`2``, and `{text}` is not"
    )
}

/// Why text is not a simple name.
fn not_an_identifier(field: &str, text: &str) -> String {
    format!(
        "`{field}` must be a name of ASCII letters, digits, `_` and `$`, not beginning with a digit, and `{text}` is not"
    )
}

/// Whether text is a simple name: ASCII letters, digits, `_` and `$`, not beginning with a digit.
fn is_identifier(text: &str) -> bool {
    let mut characters = text.chars();

    characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_' || first == '$')
        && characters.all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '$')
}
