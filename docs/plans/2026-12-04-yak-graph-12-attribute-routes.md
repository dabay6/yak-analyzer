# yak-graph plan 12: how an attribute route is composed: implementation plan

**Goal:** an attribute-routed controller written as ASP.NET writes it links to the calls that reach it:
an attribute with no template lends its method or makes no route where the rule says so, a token takes a
type's or a method's name, a root marker drops the prefixes, each prefix attribute of a type or a type it
extends is a prefix of its own, and a method's overloads are told apart (the spec's amendment of
2026-12-05).

**Architecture:** an HTTP route rule gains four optional fields (`lends`, `needsPrefix`, `tokens`,
`rootMarkers`), read and checked with the rule, and a field a rule's kind does not have is refused as one a
newer analyzer may know; a reader reports, with an attribute's string use, the line of the declaration the
attribute is on (`on`), the C# reader and the built-in reader alike; and the linking of route ends composes
each attribute route from the attributes on its handler, its type's prefix attributes and its base types',
and the rule's fields. This is plan 12, its own pull request stacked on plan 11's.

**Spec:** docs/specs/2026-11-30-yak-graph-first-slice-design.md

**Implements:** FACT-11, RULE-11, RULE-12, RULE-13, RULE-14, RULE-15, RULE-16, TEST-8

## Global constraints

- A rule's data names every framework and convention; the analyzer names none (RULE-1). The ASP.NET
  behaviors are rule fields; a rule that sets none reads its attribute routes as before, but for RULE-16,
  which holds for every rule.
- The analyzer's interface version stays 1 (VERS-1): the hand-off schema and the reader protocol only add.
- A reader never runs the project's code, never writes inside a checkout, never uses the network and starts
  no program (READ-5); the declaration's line comes from the source alone.
- The motivating repositories are private: every test uses made-up projects (TEST-7, TEST-8).
- Nothing of this item's stacked branches merges until TEST-5 passes on the motivating repositories.

## The decisions this plan makes

1. **Four tasks, by where the code is.** The rule's fields and the hand-off schema (task 1); the fact, the
   reader protocol, the built-in reader and the linking of route ends, together since the fact's new field
   changes every place that builds or matches an attribute site (task 2); the C# reader (task 3); and
   TEST-1's made-up projects (task 4).
2. **The protocol's field is `on`,** a line from 1 inside the attribute site, which a reader may leave out.
   The C# reader gives the line of the declaration's name where it has one (a method, a constructor, a
   type, a delegate, a property, an event with accessors, an enum member, a local function, a parameter),
   of a field declaration's variables for a field or a field-like event, and of the declaration's first
   token otherwise. The built-in reader gives the line of the innermost
   class, method or property being walked: a class's name, or its keyword for a class with none, and a
   method's or a property's key; a parameter's decorator takes its method's.
3. **A handler is a symbol and its `on`.** Attributes with no `on`, from a reader that gives none, are on
   one handler per symbol. Only the attributes a route rule maps on a method are grouped; a type's
   attributes are prefixes.
4. **The rule an attribute route reads** for `lends`, `needsPrefix` and `rootMarkers` is the first rule, in
   the hand-off file's order, whose attributes name it; its methods are those every rule that names it
   gives, each once, as before.
5. **Lending.** An empty template whose methods are all named lends them to each attribute on the handler
   whose template is not empty and whose methods are all any; the lender then makes no route, and the
   taker's routes take the lent methods, each once, in the order of the lenders' strings. A lender with no
   taker makes its own route; a taker with no lender keeps its own.
6. **Which ends come first:** the ends of each attribute route come at its string's place in the file's
   order, as before; under several prefixes, one end per prefix, the type's own first and then each base
   type's, nearest first; and for each prefix, one end per method.
7. **A token is found ignoring the case of ASCII letters,** the longer token where two start at one place,
   in a constant and in each constant part of a template, never across a part known only at run time. A
   value with no constant text stays as it is, and its route has no path, as before. The tokens of every
   rule pool, the first rule's where two name one text ignoring case.
8. **A root marker is the longest one the route's rule names at the start of the template's constant text**
   (a constant, or a template's first part). A prefix's marker is taken off the same way, with the route's
   rule's markers.
9. **A type's bases are followed through the facts' relations whose target resolved to a type the project
   declares,** breadth first, each type once; an interface is followed too, and gives none, since it holds
   no prefix attribute.
10. **A rule that names only composition fields** names no list, and is refused as one that names none.
11. **The generic pack's rules for ASP.NET (RULE-15)** belong to yakshaver's content pack, through the work item this
    item opens there (OWED-2): no block here writes them, and the tests write the same rule in made-up form.

## Review focus

- **A reader that gives no `on`, with a rule that sets `lends`:** every attribute of a method's overloads is
  on one handler, so `[HttpGet] Get()` beside `[HttpGet] [Route("{id}")] Get(int id)` loses `GET api/items`.
  Task 2's `overloads_are_told_apart_by_the_line_of_their_declarations` pins both.
- **A route attribute two rules name, the first without `lends`:** the first rule's fields decide (decision
  4). Task 2's tests read each rule alone; the pooled tokens are pinned by
  `a_token_is_replaced_by_the_types_or_the_handlers_name_with_its_ending_trimmed`.
- **A partial controller:** its parts' prefix attributes all count, each a prefix of its own, as one type's
  (RULE-16). No test writes two parts.
- **The time the grouping takes:** each attribute route looks at every other attribute route of its project
  for its handler's, so a project with thousands of them takes their square in comparisons. TEST-5's run
  after a restart and straight after it measures it (SPEED-1).

### Task 1: a route rule's composition fields, and a field a newer analyzer may know

**Implements:** RULE-15

**Test:** `cargo test --release --locked --bins -- hand_off::`

**Files:**
- Modify: `src/hand_off/rules.rs`
- Modify: `src/hand_off/rules/tests.rs`
- Modify: `src/hand_off/store/tests.rs`
- Modify: `tests/hand-off/hand-off-2.schema.json`

**Interfaces:**
- Consumes: nothing new.
- Produces: `rules::Route` gains `lends: bool`, `needs_prefix: bool`, `tokens: Vec<Token>` and
  `root_markers: Vec<String>`; `rules::Token { text: String, from: Source, trim: Vec<String> }`;
  `rules::Source { Type, Handler }`. A field a rule's kind does not have is refused with `newer: true`.

- [ ] **Step 1: Write the failing tests**

```rust edit path=src/hand_off/rules/tests.rs
<<<<<<< find
use super::{
    Argument, Call, Dispatch, Globbed, GroupType, Joins, Kind, Mapped, Marked, Method, Name, Position, Procedure,
    Refusal, Route, Rule, Valued, read,
};
=======
use super::{
    Argument, Call, Dispatch, Globbed, GroupType, Joins, Kind, Mapped, Marked, Method, Name, Position, Procedure,
    Refusal, Route, Rule, Source, Token, Valued, read,
};
>>>>>>> replace
<<<<<<< find
            group_calls: vec![Argument {
                name: simple("MapGroup"),
                argument: Position::Index(0),
            }],
        })))
    );
}
=======
            group_calls: vec![Argument {
                name: simple("MapGroup"),
                argument: Position::Index(0),
            }],
            ..Route::default()
        })))
    );
}

#[test]
fn reads_how_a_route_rule_composes_its_attribute_routes() {
    let rule = of(&json!({
        "kind": "httpRoute",
        "attributes": [{ "name": "HttpGet", "method": "GET", "argument": 0 }],
        "lends": true,
        "needsPrefix": true,
        "tokens": [
            { "text": "[controller]", "from": "type", "trim": ["Controller"] },
            { "text": "[action]", "from": "handler" }
        ],
        "rootMarkers": ["/", "~/"]
    }));

    assert_eq!(
        rule,
        Ok(generic(Kind::Route(Route {
            attributes: vec![Mapped {
                name: simple("HttpGet"),
                method: get(),
                argument: Position::Index(0),
            }],
            lends: true,
            needs_prefix: true,
            tokens: vec![
                Token {
                    text: "[controller]".to_owned(),
                    from: Source::Type,
                    trim: vec!["Controller".to_owned()],
                },
                Token {
                    text: "[action]".to_owned(),
                    from: Source::Handler,
                    trim: Vec::new(),
                },
            ],
            root_markers: vec!["/".to_owned(), "~/".to_owned()],
            ..Route::default()
        })))
    );
}
>>>>>>> replace
<<<<<<< find
    assert_eq!(
        refusal.fix(),
        "change it in the pack, or, if the kind is newer than this analyzer, update the analyzer's version \
         pinned in the pack"
    );
}
=======
    assert_eq!(
        refusal.fix(),
        "change it in the pack, or, if the kind or a field of it is newer than this analyzer, update the \
         analyzer's version pinned in the pack"
    );
}

#[test]
fn refuses_a_field_it_does_not_know_as_one_a_newer_analyzer_may() {
    let refusal = of(&json!({ "kind": "httpRoute", "path": "items", "calls": [{ "name": "MapGet", "argument": 0 }] }))
        .expect_err("the field is not known");

    assert_eq!(
        refusal,
        Refusal {
            why: "`path` is not a field of a rule of the kind `httpRoute`".to_owned(),
            newer: true,
        }
    );
}
>>>>>>> replace
<<<<<<< find
        (
            json!({ "kind": "httpRoute", "path": "items", "calls": [{ "name": "MapGet", "argument": 0 }] }),
            "`path` is not a field of a rule of the kind `httpRoute`",
        ),
=======
        (
            json!({ "kind": "httpRoute", "lends": true }),
            "a rule of the kind `httpRoute` names at least one of `calls`, `attributes`, `groupTypes`, \
             `groupAttributes` and `groupCalls`",
        ),
        (
            json!({ "kind": "httpRoute", "attributes": [{ "name": "HttpGet", "argument": 0 }], "lends": "yes" }),
            "`lends` must be `true` or `false`",
        ),
        (
            json!({ "kind": "httpRoute", "attributes": [{ "name": "HttpGet", "argument": 0 }], "rootMarkers": [""] }),
            "`rootMarkers` must be a list of text that is not empty",
        ),
        (
            json!({
                "kind": "httpRoute",
                "attributes": [{ "name": "HttpGet", "argument": 0 }],
                "tokens": [{ "text": "[controller]", "from": "base" }]
            }),
            "in `tokens[0]`, `from` must be `type` or `handler`",
        ),
        (
            json!({
                "kind": "httpRoute",
                "attributes": [{ "name": "HttpGet", "argument": 0 }],
                "tokens": [{ "text": "[action]", "from": "handler", "trim": [""] }]
            }),
            "in `tokens[0]`, `trim` must be a list of text that is not empty",
        ),
>>>>>>> replace
```

```rust edit path=src/hand_off/store/tests.rs
<<<<<<< find
            "groupAttributes": [{ "name": "Route", "argument": "template" }],
            "groupCalls": [{ "name": "MapGroup", "argument": 0 }]
        },
=======
            "groupAttributes": [{ "name": "Route", "argument": "template" }],
            "groupCalls": [{ "name": "MapGroup", "argument": 0 }],
            "lends": true,
            "needsPrefix": true,
            "tokens": [{ "text": "[controller]", "from": "type", "trim": ["Controller"] }],
            "rootMarkers": ["/", "~/"]
        },
>>>>>>> replace
<<<<<<< find
             `httpRoute`, `httpCall`, `dispatch` and `procedure`; change it in the pack, or, if the kind is \
             newer than this analyzer, update the analyzer's version pinned in the pack"
=======
             `httpRoute`, `httpCall`, `dispatch` and `procedure`; change it in the pack, or, if the kind or a \
             field of it is newer than this analyzer, update the analyzer's version pinned in the pack"
>>>>>>> replace
<<<<<<< find
    let wrong: [(&str, Change); 10] = [
=======
    let wrong: [(&str, Change); 11] = [
>>>>>>> replace
<<<<<<< find
        ("a field a rule does not have", |handed| {
            handed["projects"][0]["rules"][0]["path"] = json!("items");
        }),
=======
        ("a field a rule does not have", |handed| {
            handed["projects"][0]["rules"][0]["path"] = json!("items");
        }),
        ("an empty root marker", |handed| {
            handed["projects"][0]["rules"][0]["rootMarkers"] = json!([""]);
        }),
>>>>>>> replace
```

```json edit path=tests/hand-off/hand-off-2.schema.json
<<<<<<< find
        "groupAttributes": { "type": "array", "items": { "$ref": "#/$defs/named" } },
        "groupCalls": { "type": "array", "items": { "$ref": "#/$defs/named" } }
      },
=======
        "groupAttributes": { "type": "array", "items": { "$ref": "#/$defs/named" } },
        "groupCalls": { "type": "array", "items": { "$ref": "#/$defs/named" } },
        "lends": { "type": "boolean" },
        "needsPrefix": { "type": "boolean" },
        "tokens": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "text": { "$ref": "#/$defs/text" },
              "from": { "enum": ["type", "handler"] },
              "trim": { "type": "array", "items": { "$ref": "#/$defs/text" } }
            },
            "required": ["text", "from"],
            "additionalProperties": false
          }
        },
        "rootMarkers": { "type": "array", "items": { "$ref": "#/$defs/text" } }
      },
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --release --locked --bins -- hand_off::`
Expected: it does not compile: `Route` has no field `lends`, and `Source` and `Token` are not in `rules`.

- [ ] **Step 3: Write the code**

```rust edit path=src/hand_off/rules.rs
<<<<<<< find
/// The lists a route rule may name (yak-graph spec RULE-2).
const ROUTE_FIELDS: [&str; 5] = ["calls", "attributes", "groupTypes", "groupAttributes", "groupCalls"];
=======
/// The lists a route rule may name, of which it names at least one (yak-graph spec RULE-2).
const ROUTE_LISTS: [&str; 5] = ["calls", "attributes", "groupTypes", "groupAttributes", "groupCalls"];

/// The fields of a route rule: its lists, and how its attribute routes are composed (yak-graph spec RULE-2,
/// RULE-15).
const ROUTE_FIELDS: [&str; 9] = [
    "calls",
    "attributes",
    "groupTypes",
    "groupAttributes",
    "groupCalls",
    "lends",
    "needsPrefix",
    "tokens",
    "rootMarkers",
];
>>>>>>> replace
<<<<<<< find
    /// Calls whose argument is a prefix to the routes mapped on the value they return.
    pub group_calls: Vec<Argument>,
}
=======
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
}
>>>>>>> replace
<<<<<<< find
/// An export or a type whose string values are paths, with the HTTP method they mean.
=======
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
>>>>>>> replace
<<<<<<< find
    /// Whether the rule's kind is one this analyzer does not know, which a newer analyzer may.
    pub newer: bool,
=======
    /// Whether the rule's kind, or a field of it, is one this analyzer does not know, which a newer
    /// analyzer may.
    pub newer: bool,
>>>>>>> replace
<<<<<<< find
    /// Where a person changes the rule: in the pack, or, for a kind the analyzer does not know, also by
    /// the update that brings a newer analyzer.
    pub const fn fix(&self) -> &'static str {
        if self.newer {
            "change it in the pack, or, if the kind is newer than this analyzer, update the analyzer's version \
             pinned in the pack"
=======
    /// Where a person changes the rule: in the pack, or, for a kind or a field the analyzer does not know,
    /// also by the update that brings a newer analyzer.
    pub const fn fix(&self) -> &'static str {
        if self.newer {
            "change it in the pack, or, if the kind or a field of it is newer than this analyzer, update the \
             analyzer's version pinned in the pack"
>>>>>>> replace
<<<<<<< find
    let refused = |why: String| Refusal { why, newer: false };
    let kind = match required_text(rule, "kind").map_err(refused)? {
        "httpRoute" => route(rule).map(Kind::Route),
        "httpCall" => call(rule).map(Kind::Call),
        "dispatch" => dispatch(rule).map(Kind::Dispatch),
        "procedure" => procedure(rule).map(Kind::Procedure),
        other => {
            return Err(Refusal {
                why: format!(
                    "`{other}` is not a kind of rule this analyzer knows, which are {}",
                    listed(&KINDS)
                ),
                newer: true,
            });
        }
    }
    .map_err(refused)?;
=======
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
>>>>>>> replace
<<<<<<< find
/// A route rule's lists (yak-graph spec RULE-2).
fn route(rule: &Map<String, Value>) -> Result<Route, String> {
    only(rule, "httpRoute", &ROUTE_FIELDS)?;

    let route = Route {
        calls: entries(rule, "calls", mapped)?,
        attributes: entries(rule, "attributes", mapped)?,
        group_types: entries(rule, "groupTypes", group_type)?,
        group_attributes: entries(rule, "groupAttributes", argument)?,
        group_calls: entries(rule, "groupCalls", argument)?,
    };

    if route == Route::default() {
        Err(none_named("httpRoute", &ROUTE_FIELDS))
    } else {
        Ok(route)
    }
}
=======
/// A route rule's lists, and how its attribute routes are composed (yak-graph spec RULE-2, RULE-11 to
/// RULE-15).
fn route(rule: &Map<String, Value>) -> Result<Route, String> {
    let route = Route {
        calls: entries(rule, "calls", mapped)?,
        attributes: entries(rule, "attributes", mapped)?,
        group_types: entries(rule, "groupTypes", group_type)?,
        group_attributes: entries(rule, "groupAttributes", argument)?,
        group_calls: entries(rule, "groupCalls", argument)?,
        lends: flag(rule, "lends")?,
        needs_prefix: flag(rule, "needsPrefix")?,
        tokens: entries(rule, "tokens", token)?,
        root_markers: filled(rule, "rootMarkers")?,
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
>>>>>>> replace
<<<<<<< find
    only(rule, "httpCall", &CALL_FIELDS)?;

    let call = Call {
=======
    let call = Call {
>>>>>>> replace
<<<<<<< find
    only(rule, "dispatch", &DISPATCH_FIELDS)?;

    let handler = name_of(rule, "handler")?;
=======
    let handler = name_of(rule, "handler")?;
>>>>>>> replace
<<<<<<< find
    only(rule, "procedure", &PROCEDURE_FIELDS)?;

    let procedure = Procedure {
=======
    let procedure = Procedure {
>>>>>>> replace
<<<<<<< find
/// Refuses a field an entry does not have.
=======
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
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --release --locked --bins -- hand_off::`
Expected: every test passes, `reads_how_a_route_rule_composes_its_attribute_routes` and
`refuses_a_field_it_does_not_know_as_one_a_newer_analyzer_may` among them.

- [ ] **Step 5: Commit**

```bash
git add src/hand_off tests/hand-off/hand-off-2.schema.json
git commit -m "feat(graph): read how a route rule composes its attribute routes"
```
Expected: one commit, the hooks passing.

### Task 2: the declaration an attribute is on, and how an attribute route is composed

**Implements:** FACT-11, RULE-11, RULE-12, RULE-13, RULE-14, RULE-16, TEST-8

**Test:** `cargo test --release --locked --bins -- linking::routes readers::protocol strings::`

**Files:**
- Modify: `src/facts.rs`
- Modify: `src/readers/protocol.rs`
- Modify: `src/readers/protocol/tests.rs`
- Modify: `tests/reader/protocol.schema.json`
- Modify: `src/strings.rs`
- Modify: `src/strings/tests.rs`
- Create (whole): `src/linking/routes.rs`
- Modify: `src/linking/routes/tests.rs`

**Interfaces:**
- Consumes: task 1's `Route` fields, `Token` and `Source`.
- Produces: `Site::Attribute { name, position, on: Option<u32> }`; the protocol's attribute site reads an
  optional `on`; `routes::ends(index, rules)` keeps its signature and composes attribute routes.

- [ ] **Step 1: Write the failing tests**

```rust edit path=src/readers/protocol/tests.rs
<<<<<<< find
            site: Site::Attribute {
                name: named("Route"),
                position: Position::Index(0),
            },
=======
            site: Site::Attribute {
                name: named("Route"),
                position: Position::Index(0),
                on: Some(3),
            },
>>>>>>> replace
<<<<<<< find
        r#"{"within":"Api.Items","value":"items","site":{"attribute":{"name":{"name":"Route"},"position":0}},"line":2},"#,
=======
        r#"{"within":"Api.Items","value":"items","site":{"attribute":{"name":{"name":"Route"},"position":0,"on":3}},"line":2},"#,
>>>>>>> replace
```

```rust edit path=src/strings/tests.rs
<<<<<<< find
    let attribute = |name: &str| Site::Attribute {
        name: named(name),
        position: Position::Index(0),
    };

    assert_eq!(
        strings("src/items.ts", script),
        vec![
            text(constant("items"), attribute("Controller"), 1, &["Items"]),
            text(constant(""), attribute("Get"), 3, &["Items"]),
            text(constant(":id"), attribute("Get"), 5, &["Items"]),
            text(constant(""), attribute("Injectable"), 7, &["Items"]),
        ]
    );
=======
    // Each with the line of the declaration it is on (FACT-11).
    let attribute = |name: &str, on: u32| Site::Attribute {
        name: named(name),
        position: Position::Index(0),
        on: Some(on),
    };

    assert_eq!(
        strings("src/items.ts", script),
        vec![
            text(constant("items"), attribute("Controller", 2), 1, &["Items"]),
            text(constant(""), attribute("Get", 4), 3, &["Items"]),
            text(constant(":id"), attribute("Get", 6), 5, &["Items"]),
            text(constant(""), attribute("Injectable", 8), 7, &["Items"]),
        ]
    );
>>>>>>> replace
```

```rust edit path=src/linking/routes/tests.rs
<<<<<<< find
use crate::facts::{Argument, Facts, File, Given, Receiver, Relation, Site, StringUse, SymbolKind, Value};
use crate::hand_off::rules::{Kind, Method, Position};
use crate::linking::paths::form;
use crate::linking::sample::{argument, constant, declared, file, place, project, rule, string, top_type, unresolved};
=======
use crate::facts::{Argument, Declaration, Facts, File, Given, Receiver, Relation, Site, StringUse, SymbolKind, Value};
use crate::hand_off::rules::{Kind, Method, Position, Route};
use crate::linking::paths::form;
use crate::linking::sample::{
    argument, constant, declared, file, place, project, resolved, rule, string, top_type, unresolved,
};
>>>>>>> replace
<<<<<<< find
/// An attribute's first argument.
fn attribute(name: &str) -> Site {
    Site::Attribute {
        name: unresolved(name, &["Microsoft.AspNetCore.Mvc"]),
        position: Position::Index(0),
    }
}
=======
/// An attribute's first argument, from a reader that does not give the line of its declaration.
fn attribute(name: &str) -> Site {
    Site::Attribute {
        name: unresolved(name, &["Microsoft.AspNetCore.Mvc"]),
        position: Position::Index(0),
        on: None,
    }
}

/// An attribute's first argument, on the declaration on the line given (yak-graph spec FACT-11).
fn attribute_on(name: &str, on: u32) -> Site {
    Site::Attribute {
        name: unresolved(name, &["Microsoft.AspNetCore.Mvc"]),
        position: Position::Index(0),
        on: Some(on),
    }
}

/// The route ends the rules written make of the facts of the project `acme/api`, each as the pack
/// `generic` states it.
fn read_all(facts: &Facts, written: &[Json]) -> Vec<End> {
    let routes: Vec<Route> = written
        .iter()
        .map(|written| {
            let Kind::Route(route) = rule(written).kind else {
                panic!("each rule is a route rule");
            };

            route
        })
        .collect();
    let project = project("acme/api", &[], facts);

    ends(&Index::new(&project), &routes.iter().collect::<Vec<_>>())
}

/// The rule for ASP.NET's attribute-routed controllers, as the generic pack states it (yak-graph spec
/// RULE-15).
fn controllers() -> Json {
    json!({
        "kind": "httpRoute",
        "attributes": [
            { "name": "HttpGet", "method": "GET", "argument": 0 },
            { "name": "HttpPost", "method": "POST", "argument": 0 },
            { "name": "HttpHead", "method": "HEAD", "argument": 0 },
            { "name": "Route", "argument": 0 }
        ],
        "groupAttributes": [{ "name": "Route", "argument": 0 }],
        "lends": true,
        "needsPrefix": true,
        "tokens": [
            { "text": "[controller]", "from": "type", "trim": ["Controller"] },
            { "text": "[action]", "from": "handler", "trim": ["Async"] }
        ],
        "rootMarkers": ["/", "~/"]
    })
}

/// The rule written, without the field named.
fn without(mut written: Json, field: &str) -> Json {
    written.as_object_mut().expect("a rule is an object").remove(field);
    written
}

/// The method POST.
fn post() -> Method {
    Method::Named("POST".to_owned())
}

/// The method HEAD.
fn head() -> Method {
    Method::Named("HEAD".to_owned())
}

/// The facts of one file of controllers in `Acme.Web`, `Controllers.cs`: its types and its methods, each
/// method with its type, declared on the lines given, and the strings given.
fn controllers_file(types: &[(&str, u32)], methods: &[(&str, &str, u32)], strings: Vec<StringUse>) -> Facts {
    Facts {
        files: vec![File {
            declarations: types
                .iter()
                .map(|&(name, line)| top_type("Acme.Web", name, line))
                .chain(
                    methods.iter().map(|&(owner, name, line)| {
                        declared(SymbolKind::Member, &format!("Acme.Web.{owner}"), name, line)
                    }),
                )
                .collect(),
            strings,
            ..file("Controllers.cs")
        }],
        ..Facts::default()
    }
}

/// A constant string used in `Acme.Web.<symbol>`.
fn web(symbol: &str, value: &str, site: Site, line: u32) -> StringUse {
    string(&format!("Acme.Web.{symbol}"), constant(value), site, line)
}

/// A route end of `Controllers.cs`, in `Acme.Web.<symbol>`, with its path as written, or none.
fn mapped(symbol: &str, line: u32, method: Method, path: Option<&str>) -> End {
    route("Controllers.cs", &format!("Acme.Web.{symbol}"), line, method, path)
}
>>>>>>> replace
<<<<<<< find
                Some("api/items/all")
            ),
        ]
    );
}
=======
                Some("api/items/all")
            ),
        ]
    );
}

#[test]
fn an_empty_template_lends_its_method_to_the_handlers_route_that_names_none() {
    let facts = controllers_file(
        &[("ItemsController", 2)],
        &[
            ("ItemsController", "Get", 5),
            ("ItemsController", "Both", 9),
            ("ItemsController", "List", 12),
            ("ItemsController", "Find", 15),
            ("ItemsController", "Probe", 20),
        ],
        vec![
            web("ItemsController", "api/items", attribute_on("Route", 2), 1),
            web("ItemsController.Get", "", attribute_on("HttpGet", 5), 3),
            web("ItemsController.Get", "{id}", attribute_on("Route", 5), 4),
            web("ItemsController.Both", "", attribute_on("HttpGet", 9), 7),
            web("ItemsController.Both", "x", attribute_on("HttpPost", 9), 8),
            web("ItemsController.List", "", attribute_on("HttpGet", 12), 11),
            web("ItemsController.Find", "find", attribute_on("Route", 15), 14),
            web("ItemsController.Probe", "", attribute_on("HttpGet", 20), 17),
            web("ItemsController.Probe", "", attribute_on("HttpHead", 20), 18),
            web("ItemsController.Probe", "{id}/probe", attribute_on("Route", 20), 19),
        ],
    );

    // `[HttpGet]` with `[Route("{id}")]` is one route, with `[HttpHead]` too two, and with
    // `[HttpPost("x")]` two of their own; an empty template on one method lends nothing to another's
    // (RULE-11).
    assert_eq!(
        read(&facts, &controllers()),
        vec![
            mapped("ItemsController.Get", 4, get(), Some("api/items/{id}")),
            mapped("ItemsController.Both", 7, get(), Some("api/items")),
            mapped("ItemsController.Both", 8, post(), Some("api/items/x")),
            mapped("ItemsController.List", 11, get(), Some("api/items")),
            mapped("ItemsController.Find", 14, Method::Any, Some("api/items/find")),
            mapped("ItemsController.Probe", 19, get(), Some("api/items/{id}/probe")),
            mapped("ItemsController.Probe", 19, head(), Some("api/items/{id}/probe")),
        ]
    );

    // A rule that does not set it keeps each attribute's own route (RULE-8).
    assert_eq!(
        read(&facts, &without(controllers(), "lends")),
        vec![
            mapped("ItemsController.Get", 3, get(), Some("api/items")),
            mapped("ItemsController.Get", 4, Method::Any, Some("api/items/{id}")),
            mapped("ItemsController.Both", 7, get(), Some("api/items")),
            mapped("ItemsController.Both", 8, post(), Some("api/items/x")),
            mapped("ItemsController.List", 11, get(), Some("api/items")),
            mapped("ItemsController.Find", 14, Method::Any, Some("api/items/find")),
            mapped("ItemsController.Probe", 17, get(), Some("api/items")),
            mapped("ItemsController.Probe", 18, head(), Some("api/items")),
            mapped("ItemsController.Probe", 19, Method::Any, Some("api/items/{id}/probe")),
        ]
    );
}

#[test]
fn overloads_are_told_apart_by_the_line_of_their_declarations() {
    let facts = |site: fn(&str, u32) -> Site| {
        controllers_file(
            &[("ItemsController", 2)],
            &[("ItemsController", "Get", 4)],
            vec![
                web("ItemsController", "api/items", site("Route", 2), 1),
                web("ItemsController.Get", "", site("HttpGet", 4), 3),
                web("ItemsController.Get", "", site("HttpGet", 8), 6),
                web("ItemsController.Get", "{id}", site("Route", 8), 7),
            ],
        )
    };
    let unknown = |name: &str, _: u32| attribute(name);

    // `[HttpGet] Get()` beside `[HttpGet] [Route("{id}")] Get(int id)` is two routes (FACT-11).
    assert_eq!(
        read(&facts(attribute_on), &controllers()),
        vec![
            mapped("ItemsController.Get", 3, get(), Some("api/items")),
            mapped("ItemsController.Get", 7, get(), Some("api/items/{id}")),
        ]
    );

    // A reader that does not give the line leaves every attribute of the method on one handler.
    assert_eq!(
        read(&facts(unknown), &controllers()),
        vec![mapped("ItemsController.Get", 7, get(), Some("api/items/{id}"))]
    );
}

#[test]
fn an_empty_template_under_no_prefix_makes_no_route_where_the_rule_says_so() {
    let facts = controllers_file(
        &[("Plain", 2), ("Rooted", 12)],
        &[("Plain", "List", 4), ("Plain", "Get", 8), ("Rooted", "List", 14)],
        vec![
            web("Plain.List", "", attribute_on("HttpGet", 4), 3),
            web("Plain.Get", "", attribute_on("HttpGet", 8), 6),
            web("Plain.Get", "{id}", attribute_on("Route", 8), 7),
            web("Rooted", "", attribute_on("Route", 12), 11),
            web("Rooted.List", "", attribute_on("HttpGet", 14), 13),
        ],
    );

    // A type with no prefix maps no empty template, though what it lends stands; a prefix attribute given
    // no argument is a prefix (RULE-12).
    assert_eq!(
        read(&facts, &controllers()),
        vec![
            mapped("Plain.Get", 7, get(), Some("{id}")),
            mapped("Rooted.List", 13, get(), Some("")),
        ]
    );

    // A rule that does not set it keeps the root path (RULE-8).
    assert_eq!(
        read(&facts, &without(controllers(), "needsPrefix")),
        vec![
            mapped("Plain.List", 3, get(), Some("")),
            mapped("Plain.Get", 7, get(), Some("{id}")),
            mapped("Rooted.List", 13, get(), Some("")),
        ]
    );
}

#[test]
fn a_token_is_replaced_by_the_types_or_the_handlers_name_with_its_ending_trimmed() {
    let mut facts = controllers_file(
        &[("PartsController", 2), ("Stock", 10)],
        &[
            ("PartsController", "GetAsync", 5),
            ("PartsController", "Area", 8),
            ("Stock", "List", 12),
        ],
        vec![
            web("PartsController", "api/[controller]", attribute_on("Route", 2), 1),
            web(
                "PartsController.GetAsync",
                "[action]/{id}",
                attribute_on("HttpGet", 5),
                4,
            ),
            web("PartsController.Area", "[area]/x", attribute_on("HttpGet", 8), 7),
            web("Stock", "api/[Controller]", attribute_on("Route", 10), 9),
            web("Stock.List", "", attribute_on("HttpGet", 12), 11),
            web("Map", "[controller]", attribute_on("HttpGet", 20), 19),
        ],
    );

    // A method outside every type, as a top-level function.
    facts.files[0].declarations.push(Declaration {
        kind: SymbolKind::Member,
        name: "Map".to_owned(),
        namespace: Some("Acme.Web".to_owned()),
        within: None,
        arity: 0,
        line: 20,
    });

    // `[controller]` takes the type's name and `[action]` the method's, each trimmed; a token is found
    // whatever its case; a name without the ending stays whole; a token with no name to take leaves the
    // route with no path; a bracketed text no rule names stays (RULE-13).
    assert_eq!(
        read(&facts, &controllers()),
        vec![
            mapped("PartsController.GetAsync", 4, get(), Some("api/Parts/Get/{id}")),
            mapped("PartsController.Area", 7, get(), Some("api/Parts/[area]/x")),
            mapped("Stock.List", 11, get(), Some("api/Stock")),
            mapped("Map", 19, get(), None),
        ]
    );

    // Tokens pool: a second pack's token is read in the first pack's routes (RULE-13).
    let routes = json!({ "kind": "httpRoute", "attributes": [{ "name": "HttpGet", "method": "GET", "argument": 0 }] });
    let tokens = json!({
        "kind": "httpRoute",
        "groupAttributes": [{ "name": "Route", "argument": 0 }],
        "tokens": [{ "text": "[controller]", "from": "type", "trim": ["Controller"] }]
    });

    assert_eq!(
        read_all(&facts, &[routes, tokens]),
        vec![
            mapped("PartsController.GetAsync", 4, get(), Some("api/Parts/[action]/{id}")),
            mapped("PartsController.Area", 7, get(), Some("api/Parts/[area]/x")),
            mapped("Stock.List", 11, get(), Some("api/Stock")),
            mapped("Map", 19, get(), None),
        ]
    );
}

#[test]
fn a_template_starting_with_a_root_marker_takes_no_prefix() {
    let facts = controllers_file(
        &[("ItemsController", 2)],
        &[
            ("ItemsController", "Health", 4),
            ("ItemsController", "Root", 6),
            ("ItemsController", "List", 8),
        ],
        vec![
            web("ItemsController", "~/api/items", attribute_on("Route", 2), 1),
            web("ItemsController.Health", "/health", attribute_on("HttpGet", 4), 3),
            web("ItemsController.Root", "/", attribute_on("HttpGet", 6), 5),
            web("ItemsController.List", "all", attribute_on("HttpGet", 8), 7),
        ],
    );

    // A marker on a template drops every prefix, `/` alone being the root path; a marker on a prefix is
    // taken off and the prefix joins (RULE-14).
    assert_eq!(
        read(&facts, &controllers()),
        vec![
            mapped("ItemsController.Health", 3, get(), Some("health")),
            mapped("ItemsController.Root", 5, get(), Some("")),
            mapped("ItemsController.List", 7, get(), Some("api/items/all")),
        ]
    );

    // A rule that names none joins as before.
    assert_eq!(
        read(&facts, &without(controllers(), "rootMarkers")),
        vec![
            mapped("ItemsController.Health", 3, get(), Some("~/api/items/health")),
            mapped("ItemsController.Root", 5, get(), Some("~/api/items")),
            mapped("ItemsController.List", 7, get(), Some("~/api/items/all")),
        ]
    );
}

#[test]
fn each_prefix_attribute_of_a_type_or_a_type_it_extends_is_a_prefix_of_its_own() {
    let mut facts = controllers_file(
        &[
            ("ItemsController", 3),
            ("BaseController", 12),
            ("PartsController", 16),
            ("Other", 20),
        ],
        &[
            ("ItemsController", "List", 5),
            ("PartsController", "List", 18),
            ("Other", "List", 22),
        ],
        vec![
            web("ItemsController", "api/items", attribute_on("Route", 3), 1),
            web("ItemsController", "v2/items", attribute_on("Route", 3), 2),
            web("ItemsController.List", "all", attribute_on("HttpGet", 5), 4),
            web("BaseController", "api/[controller]", attribute_on("Route", 12), 11),
            web("PartsController.List", "", attribute_on("HttpGet", 18), 17),
            web("Other.List", "", attribute_on("HttpGet", 22), 21),
        ],
    );

    facts.files[0].relations = vec![
        Relation {
            from: "Acme.Web.PartsController".to_owned(),
            to: resolved("BaseController", "Acme.Web.BaseController"),
            arguments: Vec::new(),
        },
        Relation {
            from: "Acme.Web.Other".to_owned(),
            to: unresolved("ControllerBase", &["Microsoft.AspNetCore.Mvc"]),
            arguments: Vec::new(),
        },
    ];

    // Two `Route`s are two routes; a base controller's `Route` reaches the controller that extends it, with
    // that controller's name; a base type the reader did not resolve gives none (RULE-16).
    assert_eq!(
        read(&facts, &controllers()),
        vec![
            mapped("ItemsController.List", 4, get(), Some("api/items/all")),
            mapped("ItemsController.List", 4, get(), Some("v2/items/all")),
            mapped("PartsController.List", 17, get(), Some("api/Parts")),
        ]
    );
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --release --locked --bins -- linking::routes readers::protocol strings::`
Expected: it does not compile: `Site::Attribute` has no field `on`.

- [ ] **Step 3: Write the code**

```rust edit path=src/facts.rs
<<<<<<< find
    /// As an attribute's argument, by position or by name, as `[HttpGet("items")]`.
    Attribute {
        /// The attribute.
        name: Target,
        /// Which of its arguments.
        position: Position,
    },
=======
    /// As an attribute's argument, by position or by name, as `[HttpGet("items")]`.
    Attribute {
        /// The attribute.
        name: Target,
        /// Which of its arguments.
        position: Position,
        /// The line of the declaration the attribute is on, where the reader gives it, which tells a
        /// method's overloads apart (yak-graph spec FACT-11).
        on: Option<u32>,
    },
>>>>>>> replace
```

```rust edit path=src/readers/protocol.rs
<<<<<<< find
/// An attribute's argument.
fn attribute(fields: &Map<String, Json>) -> Result<Site, String> {
    Ok(Site::Attribute {
        name: nested(fields, "name", target)?,
        position: position(fields)?,
    })
}
=======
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
>>>>>>> replace
```

```json edit path=tests/reader/protocol.schema.json
<<<<<<< find
                "name": { "$ref": "#/$defs/target" },
                "position": { "$ref": "#/$defs/position" }
              },
              "required": ["name", "position"],
=======
                "name": { "$ref": "#/$defs/target" },
                "position": { "$ref": "#/$defs/position" },
                "on": { "$ref": "#/$defs/line" }
              },
              "required": ["name", "position"],
>>>>>>> replace
```

```rust edit path=src/strings.rs
<<<<<<< find
use oxc_ast::ast::{
    Argument as Passed, AssignmentExpression, AssignmentOperator, AssignmentTarget, BinaryExpression, BinaryOperator,
    CallExpression, Decorator, Expression, IdentifierReference, NewExpression, ObjectExpression, ObjectPropertyKind,
    Program, PropertyDefinition, PropertyKind, StaticMemberExpression, TemplateLiteral, VariableDeclarator,
};
=======
use oxc_ast::ast::{
    Argument as Passed, AssignmentExpression, AssignmentOperator, AssignmentTarget, BinaryExpression, BinaryOperator,
    CallExpression, Class, Decorator, Expression, IdentifierReference, MethodDefinition, NewExpression,
    ObjectExpression, ObjectPropertyKind, Program, PropertyDefinition, PropertyKind, StaticMemberExpression,
    TemplateLiteral, VariableDeclarator,
};
>>>>>>> replace
<<<<<<< find
    values: RefCell<HashMap<(NodeId, usize), Option<Worked>>>,
}
=======
    values: RefCell<HashMap<(NodeId, usize), Option<Worked>>>,
    /// Where each declaration being walked starts, the innermost last: a decorator is on the innermost
    /// (yak-graph spec FACT-11).
    declaring: Vec<u32>,
}
>>>>>>> replace
<<<<<<< find
        values: RefCell::default(),
    };
=======
        values: RefCell::default(),
        declaring: Vec::new(),
    };
>>>>>>> replace
<<<<<<< find
        let attribute = |position| Site::Attribute {
            name: target(name.clone()),
            position: Position::Index(position),
        };
=======
        let on = self
            .declaring
            .last()
            .map(|offset| u32::try_from(self.lines.at(*offset)).unwrap_or(u32::MAX));
        let attribute = |position| Site::Attribute {
            name: target(name.clone()),
            position: Position::Index(position),
            on,
        };
>>>>>>> replace
<<<<<<< find
    fn visit_property_definition(&mut self, property: &PropertyDefinition<'a>) {
        if let (Some(name), Some(value)) = (property.key.static_name(), &property.value) {
            self.declares(name.display().to_string(), value);
        }

        walk::walk_property_definition(self, property);
    }
=======
    fn visit_class(&mut self, class: &Class<'a>) {
        // A decorator is on the innermost class, method or property being walked (yak-graph spec FACT-11).
        self.declaring
            .push(class.id.as_ref().map_or(class.span.start, |id| id.span.start));
        walk::walk_class(self, class);
        self.declaring.pop();
    }

    fn visit_method_definition(&mut self, method: &MethodDefinition<'a>) {
        self.declaring.push(method.key.span().start);
        walk::walk_method_definition(self, method);
        self.declaring.pop();
    }

    fn visit_property_definition(&mut self, property: &PropertyDefinition<'a>) {
        if let (Some(name), Some(value)) = (property.key.static_name(), &property.value) {
            self.declares(name.display().to_string(), value);
        }

        self.declaring.push(property.key.span().start);
        walk::walk_property_definition(self, property);
        self.declaring.pop();
    }
>>>>>>> replace
```

```rust path=src/linking/routes.rs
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

#[cfg(test)]
mod tests;

use super::names::names;
use super::paths::{Path, joined};
use super::{End, EndKind, Index};
use crate::facts::{Argument, File, Piece, Receiver, Site, StringUse, SymbolKind, Value};
use crate::hand_off::rules::{self, GroupType, Joins, Method, Route, Source, Token};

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

/// What every route rule of a project gives the routes it maps, each once: the group types, the
/// attributes and calls that give prefixes, and the tokens (yak-graph spec RULE-9, RULE-13).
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
            tokens,
        }
    }

    /// The route ends a call's argument makes, with the method of each rule's call that names it, under
    /// its type's groups and its receiver chain's group calls.
    fn called(&self, file: &File, string: &StringUse, argument: &Argument) -> Vec<End> {
        // Each rule maps the string by the first of its calls that names it; the same call in two rules
        // maps it once.
        let mapped = distinct(self.rules.iter().filter_map(|rule| {
            rule.calls
                .iter()
                .find(|mapped| names(&mapped.name, &argument.call) && mapped.argument == argument.position)
        }));

        if mapped.is_empty() {
            return Vec::new();
        }

        let within = string.within.as_deref();
        let inner = called(&self.group_calls, argument.receiver.as_deref());
        let path = self
            .outer(within)
            .zip(inner)
            .and_then(|(outer, inner)| joined(outer.into_iter().chain(inner).chain([&string.value])));

        mapped
            .iter()
            .map(|mapped| End {
                place: self.index.place(&file.path, within, string.line),
                kind: EndKind::Route {
                    method: mapped.method.clone(),
                    path: path.clone(),
                },
            })
            .collect()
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

/// The prefixes the group calls along a receiver chain supply, outermost first; nothing when one of
/// them does not give the argument the rule names.
fn called<'a>(group_calls: &[&rules::Argument], receiver: Option<&'a Receiver>) -> Option<Vec<&'a Value>> {
    let mut prefixes = Vec::new();
    let mut step = receiver;

    while let Some(receiver) = step {
        for group_call in group_calls
            .iter()
            .filter(|group_call| names(&group_call.name, &receiver.call))
        {
            let given = receiver
                .strings
                .iter()
                .find(|given| given.position == group_call.argument)?;

            prefixes.push(&given.value);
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
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --release --locked --bins -- linking::routes readers::protocol strings::`
Expected: every test passes, the six new route tests among them.

Run: `cargo test --release --locked`
Expected: every target passes: the analyzer reads an attribute site without `on` as before, so the C#
reader that task 3 changes is not needed for any test here.

- [ ] **Step 5: Commit**

```bash
git add src tests/reader/protocol.schema.json
git commit -m "feat(graph): compose an attribute route as its rule says"
```
Expected: one commit, the hooks passing.

### Task 3: the C# reader gives the line of the declaration an attribute is on

**Implements:** FACT-11, TEST-8

**Test:** `dotnet test --solution readers/dotnet/Readers.slnx`

**Files:**
- Create (whole): `readers/dotnet/Protocol/AttributeSite.cs`
- Modify: `readers/dotnet/Protocol/Messages.cs`
- Modify: `readers/dotnet/CSharp/FileReader.cs`
- Modify: `readers/dotnet/Tests/CSharpReaderTests.cs`

**Interfaces:**
- Consumes: the protocol's `on` (task 2).
- Produces: `AttributeSite(Target Name, Position Position, int? On = null)`; every attribute's string use
  the C# reader reports carries `on`.

- [ ] **Step 1: Write the failing tests**

```csharp edit path=readers/dotnet/Tests/CSharpReaderTests.cs
<<<<<<< find
            """{"type":"file","path":"ItemsController.cs","declarations":[{"kind":"type","name":"ItemsController","namespace":"Shop","line":6},{"kind":"member","name":"List","within":"Shop.ItemsController","line":9},{"kind":"member","name":"Get","within":"Shop.ItemsController","line":12}],"references":[{"within":"Shop.ItemsController","to":{"name":"Route","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":5},{"within":"Shop.ItemsController.List","to":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":8},{"within":"Shop.ItemsController.Get","to":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":11}],"strings":[{"within":"Shop.ItemsController","value":"api/items","site":{"attribute":{"name":{"name":"Route","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0}},"line":5},{"within":"Shop.ItemsController.List","value":"","site":{"attribute":{"name":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0}},"line":8},{"within":"Shop.ItemsController.Get","value":"{id}","site":{"attribute":{"name":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0}},"line":11},{"within":"Shop.ItemsController.Get","value":"ById","site":{"attribute":{"name":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":"Name"}},"line":11}]}""");
    }
=======
            """{"type":"file","path":"ItemsController.cs","declarations":[{"kind":"type","name":"ItemsController","namespace":"Shop","line":6},{"kind":"member","name":"List","within":"Shop.ItemsController","line":9},{"kind":"member","name":"Get","within":"Shop.ItemsController","line":12}],"references":[{"within":"Shop.ItemsController","to":{"name":"Route","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":5},{"within":"Shop.ItemsController.List","to":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":8},{"within":"Shop.ItemsController.Get","to":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":11}],"strings":[{"within":"Shop.ItemsController","value":"api/items","site":{"attribute":{"name":{"name":"Route","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0,"on":6}},"line":5},{"within":"Shop.ItemsController.List","value":"","site":{"attribute":{"name":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0,"on":9}},"line":8},{"within":"Shop.ItemsController.Get","value":"{id}","site":{"attribute":{"name":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0,"on":12}},"line":11},{"within":"Shop.ItemsController.Get","value":"ById","site":{"attribute":{"name":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":"Name","on":12}},"line":11}]}""");
    }

    /// <summary>The line of the declaration each attribute is on, so a method's overloads, one symbol, are told apart (FACT-11).</summary>
    [Fact]
    public void ReportsTheLineOfTheDeclarationEachAttributeIsOnSoOverloadsAreToldApart()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("ItemsController.cs", "using Microsoft.AspNetCore.Mvc;\n\nnamespace Shop;\n\npublic sealed class ItemsController\n{\n    [HttpGet]\n    public int Get() => 0;\n\n    [HttpGet]\n    [Route(\"{id}\")]\n    public int Get(int id) => id;\n}\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"ItemsController.cs","declarations":[{"kind":"type","name":"ItemsController","namespace":"Shop","line":5},{"kind":"member","name":"Get","within":"Shop.ItemsController","line":8}],"references":[{"within":"Shop.ItemsController.Get","to":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":7},{"within":"Shop.ItemsController.Get","to":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":10},{"within":"Shop.ItemsController.Get","to":{"name":"Route","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":11}],"strings":[{"within":"Shop.ItemsController.Get","value":"","site":{"attribute":{"name":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0,"on":8}},"line":7},{"within":"Shop.ItemsController.Get","value":"","site":{"attribute":{"name":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0,"on":12}},"line":10},{"within":"Shop.ItemsController.Get","value":"{id}","site":{"attribute":{"name":{"name":"Route","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0,"on":12}},"line":11}]}""");
    }
>>>>>>> replace
<<<<<<< find
"strings":[{"within":"Shop.Settings.First","value":"name","site":{"attribute":{"name":{"name":"Column"},"position":0}},"line":5},{"within":"Shop.Settings.Second","value":"name","site":{"attribute":{"name":{"name":"Column"},"position":0}},"line":5},{"within":"Shop.Settings.Changed","value":"","site":{"attribute":{"name":{"name":"Logged"},"position":0}},"line":8}]}""");
=======
"strings":[{"within":"Shop.Settings.First","value":"name","site":{"attribute":{"name":{"name":"Column"},"position":0,"on":6}},"line":5},{"within":"Shop.Settings.Second","value":"name","site":{"attribute":{"name":{"name":"Column"},"position":0,"on":6}},"line":5},{"within":"Shop.Settings.Changed","value":"","site":{"attribute":{"name":{"name":"Logged"},"position":0,"on":9}},"line":8}]}""");
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `dotnet test --solution readers/dotnet/Readers.slnx`
Expected: the three attribute tests fail, each message lacking `"on"`; the rest pass.

- [ ] **Step 3: Write the code**

```csharp path=readers/dotnet/Protocol/AttributeSite.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, FACT-11, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>As an attribute's argument.</summary>
/// <param name="Name">The attribute.</param>
/// <param name="Position">Which of its arguments.</param>
/// <param name="On">The line of the declaration the attribute is on, which tells a method's overloads apart.</param>
public sealed record AttributeSite(Target Name, Position Position, int? On = null) : Site;
```

```csharp edit path=readers/dotnet/Protocol/Messages.cs
<<<<<<< find
                json.WritePropertyName("position");
                Position(json, site.Position);
                json.WriteEndObject();
                break;
            case AssignedSite site:
=======
                json.WritePropertyName("position");
                Position(json, site.Position);

                if (site.On is { } on)
                {
                    json.WriteNumber("on", on);
                }

                json.WriteEndObject();
                break;
            case AssignedSite site:
>>>>>>> replace
```

```csharp edit path=readers/dotnet/CSharp/FileReader.cs
<<<<<<< find
        var name = Target(node.Name, model.GetTypeInfo(node).Type is INamedTypeSymbol { TypeKind: not TypeKind.Error } type ? type : null);
        var withins = Withins(node);
=======
        var name = Target(node.Name, model.GetTypeInfo(node).Type is INamedTypeSymbol { TypeKind: not TypeKind.Error } type ? type : null);
        var withins = Withins(node);
        var on = On(node);
>>>>>>> replace
<<<<<<< find
                    file.Strings.Add(new StringUse(within, value, new AttributeSite(name, position), Line(argument)));
=======
                    file.Strings.Add(new StringUse(within, value, new AttributeSite(name, position, on), Line(argument)));
>>>>>>> replace
<<<<<<< find
                file.Strings.Add(new StringUse(within, new Constant(string.Empty), new AttributeSite(name, Protocol.Position.At(0)), Line(node)));
=======
                file.Strings.Add(new StringUse(within, new Constant(string.Empty), new AttributeSite(name, Protocol.Position.At(0), on), Line(node)));
>>>>>>> replace
<<<<<<< find
    /// <summary>The type a record declares, if the model knows it.</summary>
=======
    /// <summary>
    /// The line of the declaration an attribute is on: its name's, for a method, a constructor, a type, a delegate, a property,
    /// an event with accessors, an enum member, a local function or a parameter; its variables', for a field or a field-like
    /// event; else its first token's (yak-graph spec FACT-11).
    /// </summary>
    private static int? On(AttributeSyntax node) =>
        node.FirstAncestorOrSelf<AttributeListSyntax>()?.Parent switch
        {
            MethodDeclarationSyntax method => Line(method.Identifier),
            ConstructorDeclarationSyntax constructor => Line(constructor.Identifier),
            BaseTypeDeclarationSyntax type => Line(type.Identifier),
            DelegateDeclarationSyntax @delegate => Line(@delegate.Identifier),
            PropertyDeclarationSyntax property => Line(property.Identifier),
            EventDeclarationSyntax @event => Line(@event.Identifier),
            EnumMemberDeclarationSyntax member => Line(member.Identifier),
            LocalFunctionStatementSyntax function => Line(function.Identifier),
            ParameterSyntax parameter => Line(parameter.Identifier),
            BaseFieldDeclarationSyntax field => Line(field.Declaration),
            { } declaration => Line(declaration),
            null => null,
        };

    /// <summary>The type a record declares, if the model knows it.</summary>
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `dotnet test --solution readers/dotnet/Readers.slnx`
Expected: every test passes.

- [ ] **Step 5: Commit**

```bash
git add readers/dotnet
git commit -m "feat(readers): give the line of the declaration an attribute is on"
```
Expected: one commit, the hooks passing.

### Task 4: a controller written as ASP.NET's own template writes it, in TEST-1's made-up projects

**Implements:** TEST-8

**Test:** `cargo test --release --locked --test proof`

**Files:**
- Modify: `tests/proof.rs`

**Interfaces:**
- Consumes: tasks 1 to 3: the rule's fields, the composing of attribute routes, and the C# reader's `on`.
- Produces: nothing other tasks use.

- [ ] **Step 1: Write the failing test**

```rust edit path=tests/proof.rs
<<<<<<< find
            "groupAttributes": [{ "name": "Route", "argument": 0 }],
            "groupCalls": [{ "name": "MapGroup", "argument": 0 }]
        },
=======
            "groupAttributes": [{ "name": "Route", "argument": 0 }],
            "groupCalls": [{ "name": "MapGroup", "argument": 0 }],
            "lends": true,
            "needsPrefix": true,
            "tokens": [
                { "text": "[controller]", "from": "type", "trim": ["Controller"] },
                { "text": "[action]", "from": "handler", "trim": ["Async"] }
            ],
            "rootMarkers": ["/", "~/"]
        },
>>>>>>> replace
<<<<<<< find
                 http.get(`/api/orders/${id}`);\n\nexport const search = (path: string) => http.get(path);\n",
            )
            .commit();
=======
                 http.get(`/api/orders/${id}`);\n\nexport const search = (path: string) => http.get(path);\n",
            )
            .write(
                "src/parts.ts",
                "import { http } from './http';\n\nexport const parts = () => http.get('/api/parts');\n\nexport \
                 const part = (id: number) => http.get(`/api/parts/${id}`);\n",
            )
            .commit();
>>>>>>> replace
<<<<<<< find
                 [HttpGet]\n    public string[] List() => [];\n}\n",
            )
            .commit();
=======
                 [HttpGet]\n    public string[] List() => [];\n}\n",
            )
            .write(
                "Parts/PartsController.cs",
                "namespace Acme.Api.Parts;\n\n[Route(\"api/[controller]\")]\npublic class PartsController\n{\n    \
                 [HttpGet]\n    public string[] List() => [];\n\n    [HttpGet(\"{id}\")]\n    public string Get(int id) \
                 => \"\";\n}\n",
            )
            .commit();
>>>>>>> replace
<<<<<<< find
#[test]
fn a_front_end_that_uses_a_package_another_project_publishes_is_reached_through_the_package_link() {
=======
#[test]
fn a_controller_written_as_aspnets_own_template_writes_it_links_to_the_front_ends_calls() {
    let proof = Proof::new("proof-controller");
    let hand_off = proof.hand_off(&[], csharp());
    let links = links_of(&proof.links(&hand_off));

    // `[Route("api/[controller]")]` takes the controller's name, and a bare `[HttpGet]` maps the prefix
    // alone: each call's link is exact (RULE-13, RULE-11, TEST-8).
    for (from, to) in [
        ("src/parts.ts.parts", "Acme.Api.Parts.PartsController.List"),
        ("src/parts.ts.part", "Acme.Api.Parts.PartsController.Get"),
    ] {
        assert!(
            links.contains(&(
                format!("acme/web {from}"),
                format!("acme/api {to}"),
                "http".to_owned(),
                "exact".to_owned(),
            )),
            "{from}: {links:?}"
        );
    }
}

#[test]
fn a_front_end_that_uses_a_package_another_project_publishes_is_reached_through_the_package_link() {
>>>>>>> replace
```

- [ ] **Step 2: Run the test to see it fail**

Run: `cargo test --release --locked --test proof`
Expected: before tasks 1 to 3, the rule's new fields are refused and every proof test that hands it off
fails; with them written, only an error in this task's files fails.

- [ ] **Step 3: Write the code**

None: tasks 1 to 3 wrote it; this task adds the made-up controller and its calls.

- [ ] **Step 4: Run the test to see it pass**

Run: `cargo test --release --locked --test proof`
Expected: every proof test passes, the new one among them.

Run: `cargo fmt --check && cargo clippy --release --locked --all-targets -- -D warnings && cargo test --release --locked`
Expected: each passes, run with the toolchain `rust-toolchain.toml` names.

- [ ] **Step 5: Commit**

```bash
git add tests/proof.rs
git commit -m "test(graph): prove a controller written as its framework's template writes it"
```
Expected: one commit, the hooks passing.
