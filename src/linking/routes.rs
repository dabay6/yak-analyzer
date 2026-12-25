//! The route ends the HTTP route rules of a project make: each string a rule says is a route template,
//! with the prefixes of the groups it is mapped under, outermost first: a group type's, then each group
//! call's along the receiver chain from the outermost call in, or an attribute's on the type before one
//! on the method (yak-graph spec RULE-2).
//!
//! A route takes the prefixes of every route rule that applies to its project, not only those of the
//! rule that maps it: a source two rules both name (the same kind, name, member or argument, and
//! joins) is one source, and a call or attribute two rules both name maps one route, so nothing is
//! joined twice (yak-graph spec RULE-9).
//!
//! An attribute's route is composed as the first rule that maps it says: its tokens replaced by names,
//! a root marker at its start dropping its prefixes, one route under each prefix attribute of its type
//! and of the types it extends, and an attribute with an empty template lending its method or making no
//! route (yak-graph spec RULE-11 to RULE-14, RULE-16). Which attributes are on one method, the facts say
//! by the line of the declaration each is on (yak-graph spec FACT-11).
//!
//! A route whose template or one of whose prefixes is not a constant, whose group type's prefix cannot
//! be read, whose group call does not give the argument the rule names, or whose token has no name to
//! take, is an end with no path, which matches nothing.
//!
//! A rule may say that only decorators map its routes, and name a call's argument whose strings are its
//! methods (yak-graph Python spec RT-2, RT-4). A route mapped on a receiver bound to a name takes, for each
//! call that registers that name, the prefixes of the receiver it is registered on, then the
//! registration's, then its own unless the registration replaces them; with none, its own (yak-graph Python
//! spec RT-3). A call's arguments are told apart from another call's by the call they are given to, its
//! receiver, the symbol they are in and the line, which a reader gives as the call's own.

// cspell:ignore unrooted

#[cfg(test)]
mod tests;

use super::names::{names, names_call};
use super::paths::{Path, joined};
use super::{End, EndKind, Index};
use crate::facts::{Argument, File, Piece, Receiver, Site, StringUse, SymbolKind, Value};
use crate::hand_off::rules::{self, GroupType, Joins, Mapped, Method, Position, Registration, Route, Source, Token};

/// A type that supplies a prefix to the routes it groups.
struct Group<'a> {
    /// The group type's full name.
    name: String,
    /// Which routes its prefix joins.
    joins: &'a Joins,
    /// Its prefix, or nothing when the member that holds it has no constant value.
    prefix: Option<&'a Value>,
}

/// A string a route rule maps as the template of an attribute on a method.
struct Attributed<'a> {
    /// The file it is in.
    file: &'a File,
    /// The string.
    string: &'a StringUse,
    /// The methods its attribute means, as the rules that map it say, each once.
    methods: Vec<Method>,
    /// The first rule that maps it, whose fields compose its route.
    rule: &'a Route,
    /// The method it is on: the method's symbol, and the line of its declaration where the reader gives
    /// it (yak-graph spec FACT-11).
    handler: (&'a str, Option<u32>),
}

impl Attributed<'_> {
    /// Whether its template is empty as written: given no argument, or the empty string (yak-graph spec
    /// FACT-7).
    fn is_empty(&self) -> bool {
        matches!(&self.string.value, Value::Constant(text) if text.is_empty())
    }

    /// Whether it lends its methods to the templated attributes on its method that name none (yak-graph
    /// spec RULE-11).
    fn lends(&self) -> bool {
        self.rule.lends && self.is_empty() && self.methods.iter().all(|method| *method != Method::Any)
    }

    /// Whether it takes the methods an attribute with an empty template lends.
    fn takes(&self) -> bool {
        !self.is_empty() && self.methods.iter().all(|method| *method == Method::Any)
    }
}

/// The names a token may be replaced by: the simple name of the route's type, where it has one, and of
/// the method its attribute is on.
struct Names<'n> {
    /// The type's simple name.
    owner: Option<&'n str>,
    /// The method's simple name.
    handler: &'n str,
}

impl Names<'_> {
    /// The name a token is replaced by, with the first ending it ends with taken off; nothing when it has
    /// none to take (yak-graph spec RULE-13).
    fn of(&self, token: &Token) -> Option<String> {
        let name = match token.from {
            Source::Type => self.owner?,
            Source::Handler => self.handler,
        };
        let trimmed = token
            .trim
            .iter()
            .find_map(|ending| name.strip_suffix(ending.as_str()))
            .unwrap_or(name);

        Some(trimmed.to_owned())
    }
}

/// A call that registers a route receiver bound to a name, with the prefix it gives (yak-graph Python spec
/// RT-3).
struct Registered<'a> {
    /// The full name of the symbol the receiver registered is bound to.
    bound: &'a str,
    /// The receiver it is registered on.
    on: Option<&'a Receiver>,
    /// The prefix it gives, where the call gives the argument the rule names.
    prefix: Option<&'a Value>,
    /// Whether that prefix replaces the registered receiver's own.
    replaces: bool,
}

/// The prefixes a route is mapped under, outermost first, or nothing when one of them cannot be read.
type Prefixes<'a> = Option<Vec<&'a Value>>;

/// What every route rule of a project gives the routes it maps, each once: the group types, the
/// attributes and calls that give prefixes, the registrations, and the tokens (yak-graph spec RULE-9,
/// RULE-13; yak-graph Python spec RT-3).
struct Linker<'a> {
    /// The project's facts.
    index: &'a Index<'a>,
    /// The project's route rules, in the hand-off file's order.
    rules: &'a [&'a Route],
    /// The types that supply a prefix.
    groups: Vec<Group<'a>>,
    /// The attributes on a type whose argument is a prefix.
    group_attributes: Vec<&'a rules::Argument>,
    /// The calls whose argument is a prefix.
    group_calls: Vec<&'a rules::Argument>,
    /// The calls that register a receiver bound to a name, in the order of the files and their uses.
    registered: Vec<Registered<'a>>,
    /// The tokens, the first rule's where two rules name one text, ignoring the case of ASCII letters.
    tokens: Vec<&'a Token>,
}

/// The route ends the route rules that apply to the project make of its facts, each route with the
/// prefixes of every one of the rules.
pub fn ends(index: &Index<'_>, rules: &[&Route]) -> Vec<End> {
    let linker = Linker::new(index, rules);
    let attributed = linker.attributed();
    let mut next = attributed.iter().peekable();
    let mut ends = Vec::new();

    for file in index.files() {
        for string in &file.strings {
            if let Site::Argument(argument) = &string.site {
                ends.extend(linker.called(file, string, argument));
            } else if let Some(one) = next.next_if(|one| std::ptr::eq(one.string, string)) {
                ends.extend(linker.composed(one, &attributed));
            }
        }
    }

    ends
}

impl<'a> Linker<'a> {
    /// The sources every rule gives, each once.
    fn new(index: &'a Index<'a>, rules: &'a [&'a Route]) -> Self {
        let group_types = distinct(rules.iter().flat_map(|rule| &rule.group_types));
        let mut tokens: Vec<&Token> = Vec::new();

        for token in rules.iter().flat_map(|rule| &rule.tokens) {
            if !tokens.iter().any(|kept| kept.text.eq_ignore_ascii_case(&token.text)) {
                tokens.push(token);
            }
        }

        Self {
            index,
            rules,
            groups: groups(index, &group_types),
            group_attributes: distinct(rules.iter().flat_map(|rule| &rule.group_attributes)),
            group_calls: distinct(rules.iter().flat_map(|rule| &rule.group_calls)),
            registered: registered(index, &distinct(rules.iter().flat_map(|rule| &rule.registrations))),
            tokens,
        }
    }

    /// The route ends a call's argument makes, with the methods of each rule's call that names it, under
    /// its type's groups and its receiver chain's group calls, once for each registration of its receiver.
    fn called(&self, file: &File, string: &StringUse, argument: &Argument) -> Vec<End> {
        // Each rule maps the string by the first of its calls that names it, a rule of decorators only when
        // the call is a decorator; the same call in two rules maps it once.
        let mapped = distinct(
            self.rules
                .iter()
                .filter(|rule| string.decorator || !rule.decorators_only)
                .filter_map(|rule| {
                    rule.calls.iter().find(|mapped| {
                        names_call(&mapped.name, &argument.call, argument.receiver.as_deref())
                            && mapped.argument == argument.position
                    })
                }),
        );

        if mapped.is_empty() {
            return Vec::new();
        }

        let within = string.within.as_deref();
        let outer = self.outer(within);
        let mut ends: Vec<End> = Vec::new();

        for inner in self.prefixes(argument.receiver.as_deref(), &mut Vec::new()) {
            let path = outer
                .clone()
                .zip(inner)
                .and_then(|(outer, inner)| joined(outer.into_iter().chain(inner).chain([&string.value])));

            for method in mapped.iter().flat_map(|mapped| methods(file, string, argument, mapped)) {
                let end = End {
                    place: self.index.place(&file.path, within, string.line),
                    kind: EndKind::Route {
                        method,
                        path: path.clone(),
                    },
                };

                if !ends.contains(&end) {
                    ends.push(end);
                }
            }
        }

        ends
    }

    /// The prefixes a receiver chain gives a route, outermost first, once for each way its receiver is
    /// registered: the prefixes of the receiver each registration is on, its own, then the chain's own
    /// unless it replaces them; the chain's own alone when its receiver is registered nowhere. A receiver
    /// already being followed is not followed again, so registrations in a circle end (yak-graph Python
    /// spec RT-3).
    fn prefixes(&self, receiver: Option<&'a Receiver>, following: &mut Vec<&'a str>) -> Vec<Prefixes<'a>> {
        let own = called(&self.group_calls, receiver);
        let Some(bound) = receiver.and_then(|receiver| receiver.bound.as_deref()) else {
            return vec![own];
        };
        let registrations: Vec<&Registered<'a>> = self
            .registered
            .iter()
            .filter(|registered| registered.bound == bound)
            .collect();

        if registrations.is_empty() || following.contains(&bound) {
            return vec![own];
        }

        following.push(bound);

        let mut every = Vec::new();

        for registration in registrations {
            for outer in self.prefixes(registration.on, following) {
                every.push(outer.and_then(|mut prefixes| {
                    prefixes.extend(registration.prefix);

                    if !(registration.replaces && registration.prefix.is_some()) {
                        prefixes.extend(own.clone()?);
                    }

                    Some(prefixes)
                }));
            }
        }

        following.pop();
        every
    }

    /// The prefixes of the group types whose routes include those mapped in a symbol's type; none for a
    /// symbol in no type, and nothing when one of them cannot be read.
    fn outer(&self, within: Option<&str>) -> Option<Vec<&'a Value>> {
        match within.and_then(|symbol| self.index.type_of(symbol)) {
            Some(owner) => grouped(self.index, &self.groups, &owner),
            None => Some(Vec::new()),
        }
    }

    /// The strings the rules map as the template of an attribute on a method, in the order of the files
    /// and their strings.
    fn attributed(&self) -> Vec<Attributed<'a>> {
        let mut attributed = Vec::new();

        for file in self.index.files() {
            for string in &file.strings {
                let (Site::Attribute { name, position, on }, Some(within)) = (&string.site, string.within.as_deref())
                else {
                    continue;
                };
                // An attribute on a method maps a route; one on a type only supplies a prefix.
                let on_method = self
                    .index
                    .declaration(within)
                    .is_some_and(|declaration| declaration.kind != SymbolKind::Type);
                let naming = |rule: &'a Route| {
                    rule.attributes
                        .iter()
                        .find(|mapped| names(&mapped.name, name) && mapped.argument == *position)
                };
                let first = self.rules.iter().copied().find(|rule| naming(rule).is_some());

                let (true, Some(rule)) = (on_method, first) else {
                    continue;
                };
                let mut methods = Vec::new();

                // The same attribute in two rules maps it once.
                for mapped in self.rules.iter().copied().filter_map(naming) {
                    if !methods.contains(&mapped.method) {
                        methods.push(mapped.method.clone());
                    }
                }

                attributed.push(Attributed {
                    file,
                    string,
                    methods,
                    rule,
                    handler: (within, *on),
                });
            }
        }

        attributed
    }

    /// The route ends an attribute's template makes, with the methods the empty templates on its method
    /// lend it, under each prefix its type's attributes give, its tokens replaced and a root marker at its
    /// start dropping its prefixes (yak-graph spec RULE-11 to RULE-14, RULE-16).
    fn composed(&self, one: &Attributed<'a>, attributed: &[Attributed<'a>]) -> Vec<End> {
        let siblings = || {
            attributed
                .iter()
                .filter(|other| other.handler == one.handler && !std::ptr::eq(other.string, one.string))
        };
        let methods = if one.lends() {
            // It lends its methods to a templated attribute that names none, and makes no route of its own.
            if siblings().any(Attributed::takes) {
                return Vec::new();
            }

            one.methods.clone()
        } else if one.takes() {
            let mut lent = Vec::new();

            for method in siblings()
                .filter(|other| other.lends())
                .flat_map(|other| &other.methods)
            {
                if !lent.contains(method) {
                    lent.push(method.clone());
                }
            }

            if lent.is_empty() { one.methods.clone() } else { lent }
        } else {
            one.methods.clone()
        };

        let (within, _) = one.handler;
        let owner = self.index.type_of(within);
        let names = Names {
            owner: owner.as_deref().map(simple),
            handler: simple(within),
        };
        let markers = &one.rule.root_markers;
        let outer = self.outer(Some(within));
        let prefixes: Vec<Option<Value>> = owner
            .as_deref()
            .map_or_else(Vec::new, |owner| inherited(self.index, &self.group_attributes, owner))
            .into_iter()
            .map(|prefix| {
                self.filled(prefix, &names)
                    .map(|prefix| unrooted(&prefix, markers).unwrap_or(prefix))
            })
            .collect();
        let has_prefix = outer.as_ref().is_none_or(|outer| !outer.is_empty()) || !prefixes.is_empty();

        // An empty template under no prefix makes no route of its own where the rule says so.
        if one.rule.needs_prefix && one.is_empty() && !has_prefix {
            return Vec::new();
        }

        let template = self.filled(&one.string.value, &names);
        let rooted = template.as_ref().and_then(|template| unrooted(template, markers));
        let paths: Vec<Option<Path>> = match rooted {
            // A template starting with a root marker takes no prefix.
            Some(rooted) => vec![joined([&rooted])],
            None if prefixes.is_empty() => vec![path(outer.as_deref(), None, template.as_ref())],
            None => prefixes
                .iter()
                .map(|prefix| path(outer.as_deref(), Some(prefix), template.as_ref()))
                .collect(),
        };
        let place = self.index.place(&one.file.path, Some(within), one.string.line);
        let mut ends = Vec::new();

        for path in paths {
            for method in &methods {
                ends.push(End {
                    place: place.clone(),
                    kind: EndKind::Route {
                        method: method.clone(),
                        path: path.clone(),
                    },
                });
            }
        }

        ends
    }

    /// A value with each token in its constant text replaced by its name; nothing when a token has no
    /// name to take (yak-graph spec RULE-13).
    fn filled(&self, value: &Value, names: &Names<'_>) -> Option<Value> {
        match value {
            Value::Constant(text) => self.replaced(text, names).map(Value::Constant),
            Value::Template(pieces) => pieces
                .iter()
                .map(|piece| match piece {
                    Piece::Literal(text) => self.replaced(text, names).map(Piece::Literal),
                    Piece::Hole => Some(Piece::Hole),
                })
                .collect::<Option<Vec<_>>>()
                .map(Value::Template),
            Value::Unknown => Some(Value::Unknown),
        }
    }

    /// A text with each token in it replaced by its name, the longer token where two start at one place;
    /// nothing when a token has no name to take.
    fn replaced(&self, text: &str, names: &Names<'_>) -> Option<String> {
        let mut replaced = String::with_capacity(text.len());
        let mut rest = text;

        while let Some(first) = rest.chars().next() {
            let token = self
                .tokens
                .iter()
                .filter(|token| {
                    rest.get(..token.text.len())
                        .is_some_and(|start| start.eq_ignore_ascii_case(&token.text))
                })
                .max_by_key(|token| token.text.len());

            if let Some(token) = token {
                replaced.push_str(&names.of(token)?);
                rest = &rest[token.text.len()..];
            } else {
                replaced.push(first);
                rest = &rest[first.len_utf8()..];
            }
        }

        Some(replaced)
    }
}

/// The methods a call's route answers: with a method argument, one for each string the call gives it, a
/// string of no constant value meaning every method, or the rule's method when the call gives none; else
/// the rule's method (yak-graph Python spec RT-4).
pub fn methods(file: &File, string: &StringUse, argument: &Argument, mapped: &Mapped) -> Vec<Method> {
    let Some(position) = &mapped.method_argument else {
        return vec![mapped.method.clone()];
    };
    let mut given: Vec<Method> = Vec::new();

    for value in alongside(file, string, argument, position) {
        let method = match value {
            Value::Constant(text) => Method::Named(text.to_ascii_uppercase()),
            _ => Method::Any,
        };

        if !given.contains(&method) {
            given.push(method);
        }
    }

    if given.is_empty() {
        vec![mapped.method.clone()]
    } else {
        given
    }
}

/// The values of the strings a file gives at a position of the same call as a string's argument: the same
/// call and receiver, in the same symbol, on the same line.
fn alongside<'a>(
    file: &'a File,
    string: &StringUse,
    argument: &Argument,
    position: &Position,
) -> impl Iterator<Item = &'a Value> {
    file.strings
        .iter()
        .filter(move |other| {
            other.line == string.line
                && other.within == string.within
                && matches!(&other.site, Site::Argument(other) if other.position == *position
                    && other.call == argument.call
                    && other.receiver == argument.receiver)
        })
        .map(|other| &other.value)
}

/// The calls that register a receiver bound to a name: each use of that name's symbol as the argument a
/// registration rule names, with the prefix the same call gives, in the order of the files and their uses
/// (yak-graph Python spec RT-3).
fn registered<'a>(index: &Index<'a>, registrations: &[&'a Registration]) -> Vec<Registered<'a>> {
    let mut found = Vec::new();

    for file in index.files() {
        for reference in &file.references {
            let (Some(bound), Some(call)) = (reference.to.full.as_deref(), reference.call.as_ref()) else {
                continue;
            };

            for registration in registrations.iter().filter(|registration| {
                names_call(&registration.name, &call.call, call.receiver.as_deref())
                    && registration.receiver == call.position
            }) {
                let prefix = file
                    .strings
                    .iter()
                    .find(|string| {
                        string.line == reference.line
                            && string.within == reference.within
                            && matches!(&string.site, Site::Argument(argument) if argument.position
                                == registration.argument
                                && argument.call == call.call
                                && argument.receiver == call.receiver)
                    })
                    .map(|string| &string.value);

                found.push(Registered {
                    bound,
                    on: call.receiver.as_deref(),
                    prefix,
                    replaces: registration.replaces,
                });
            }
        }
    }

    found
}

/// The path of a template under its groups' prefixes and one prefix attribute's, where there is one;
/// nothing when one of them has none.
fn path(outer: Option<&[&Value]>, prefix: Option<&Option<Value>>, template: Option<&Value>) -> Option<Path> {
    let attribute = match prefix {
        Some(prefix) => Some(prefix.as_ref()?),
        None => None,
    };

    joined(outer?.iter().copied().chain(attribute).chain([template?]))
}

/// A value with the longest root marker at the start of its constant text taken off, or nothing when it
/// starts with none (yak-graph spec RULE-14).
fn unrooted(value: &Value, markers: &[String]) -> Option<Value> {
    let start = match value {
        Value::Constant(text) => text.as_str(),
        Value::Template(pieces) => match pieces.first() {
            Some(Piece::Literal(text)) => text.as_str(),
            _ => "",
        },
        Value::Unknown => "",
    };
    let marker = markers
        .iter()
        .filter(|marker| start.starts_with(marker.as_str()))
        .max_by_key(|marker| marker.len())?;

    Some(match value {
        Value::Constant(text) => Value::Constant(text[marker.len()..].to_owned()),
        Value::Template(pieces) => {
            let mut pieces = pieces.clone();

            if let Some(Piece::Literal(text)) = pieces.first_mut() {
                text.drain(..marker.len());
            }

            Value::Template(pieces)
        }
        Value::Unknown => Value::Unknown,
    })
}

/// A full name's simple name: its last part, without type arguments or arity.
fn simple(full: &str) -> &str {
    let last = full.rsplit('.').next().unwrap_or(full);

    last.split(['`', '<']).next().unwrap_or(last)
}

/// Each item once, in the order first given: a source or a mapping two rules both name is one.
fn distinct<'a, T: PartialEq>(items: impl IntoIterator<Item = &'a T>) -> Vec<&'a T> {
    let mut once: Vec<&T> = Vec::new();

    for item in items {
        if !once.contains(&item) {
            once.push(item);
        }
    }

    once
}

/// The types that supply a prefix: each type that implements or extends a group type rule's type, with
/// the value of its member the rule names, outermost first.
fn groups<'a>(index: &Index<'a>, group_types: &[&'a GroupType]) -> Vec<Group<'a>> {
    let mut groups = Vec::new();

    for &group_type in group_types {
        for file in index.files() {
            for relation in &file.relations {
                let is_type = index
                    .declaration(&relation.from)
                    .is_some_and(|declaration| declaration.kind == SymbolKind::Type);

                if is_type && names(&group_type.implements, &relation.to) {
                    groups.push(Group {
                        name: relation.from.clone(),
                        joins: &group_type.joins,
                        prefix: prefix(index, &relation.from, &group_type.member),
                    });
                }
            }
        }
    }

    groups.sort_by(|one, other| (one.name.len(), &one.name).cmp(&(other.name.len(), &other.name)));
    // A partial type whose parts each list the group type is one group: its prefix joins once.
    groups.dedup_by(|one, other| one.name == other.name && std::ptr::eq(one.joins, other.joins));
    groups
}

/// The constant value of a group type's member that holds its prefix.
fn prefix<'a>(index: &Index<'a>, group: &str, member: &str) -> Option<&'a Value> {
    let symbol = format!("{group}.{member}");

    index
        .files()
        .iter()
        .flat_map(|file| &file.strings)
        .find(|string| {
            string.within.as_deref() == Some(symbol.as_str())
                && matches!(&string.site, Site::Declared(name) if name == member)
        })
        .map(|string| &string.value)
        .filter(|value| matches!(value, Value::Constant(_)))
}

/// The prefixes of the group types whose routes include those mapped in a type: those of its namespace,
/// and those it is nested in; nothing when one of them cannot be read.
fn grouped<'a>(index: &Index<'_>, groups: &[Group<'a>], owner: &str) -> Option<Vec<&'a Value>> {
    let namespace = index.namespace_of(owner);

    groups
        .iter()
        .filter(|group| match group.joins {
            Joins::Namespace => index.namespace_of(&group.name) == namespace,
            Joins::Nested => owner
                .strip_prefix(group.name.as_str())
                .is_some_and(|rest| rest.starts_with('.')),
        })
        .map(|group| group.prefix)
        .collect()
}

/// The prefixes the group calls along a receiver chain supply, outermost first. A reader may leave out a
/// positional argument it could not read, so nothing when a group call does not give the positional
/// argument the rule names: its prefix is unknown. A reader always reports a named argument the call gives,
/// with an unknown value when it could not read it, so a group call that leaves out the named argument the
/// rule names supplies none, as `APIRouter()` has no prefix (yak-graph Python spec RT-1).
fn called<'a>(group_calls: &[&rules::Argument], receiver: Option<&'a Receiver>) -> Option<Vec<&'a Value>> {
    let mut prefixes = Vec::new();
    let mut step = receiver;

    while let Some(receiver) = step {
        for group_call in group_calls
            .iter()
            .filter(|group_call| names_call(&group_call.name, &receiver.call, receiver.outer.as_deref()))
        {
            match receiver
                .strings
                .iter()
                .find(|given| given.position == group_call.argument)
            {
                Some(given) => prefixes.push(&given.value),
                None if matches!(group_call.argument, Position::Name(_)) => {}
                None => return None,
            }
        }

        step = receiver.outer.as_deref();
    }

    prefixes.reverse();
    Some(prefixes)
}

/// The prefixes the attributes on a type give the routes of its methods: its own, then those of each type
/// it extends, followed through the facts' relations to the types the project declares, nearest first,
/// each type once (yak-graph spec RULE-16).
fn inherited<'a>(index: &Index<'a>, group_attributes: &[&rules::Argument], owner: &str) -> Vec<&'a Value> {
    let mut followed = vec![owner.to_owned()];
    let mut prefixes = Vec::new();
    let mut next = 0;

    while let Some(current) = followed.get(next).cloned() {
        prefixes.extend(given_on(index, group_attributes, &current));

        for relation in index
            .files()
            .iter()
            .flat_map(|file| &file.relations)
            .filter(|relation| relation.from == current)
        {
            let base = relation.to.full.as_deref().filter(|base| {
                index
                    .declaration(base)
                    .is_some_and(|declaration| declaration.kind == SymbolKind::Type)
            });

            if let Some(base) = base
                && !followed.iter().any(|done| done == base)
            {
                followed.push(base.to_owned());
            }
        }

        next += 1;
    }

    prefixes
}

/// The prefixes the attributes on one type give, in the order of the files and their strings.
fn given_on<'a>(index: &Index<'a>, group_attributes: &[&rules::Argument], owner: &str) -> Vec<&'a Value> {
    index
        .files()
        .iter()
        .flat_map(|file| &file.strings)
        .filter(|string| {
            string.within.as_deref() == Some(owner)
                && matches!(&string.site, Site::Attribute { name, position, .. } if group_attributes
                    .iter()
                    .any(|attribute| names(&attribute.name, name) && attribute.argument == *position))
        })
        .map(|string| &string.value)
        .collect()
}
