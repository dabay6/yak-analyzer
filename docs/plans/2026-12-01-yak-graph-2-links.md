# yak-graph 2: facts, link ends and links: implementation plan

**Goal:** the analyzer holds the facts a reader reports about a project, makes link ends of them by the
rules the project's packs state, and matches the ends into links, exact, ambiguous or unknown, across the
store's projects.

**Architecture:** `src/facts.rs` holds the facts as Rust types: each file's declarations, references,
string uses and type relations, and each project's packages. `src/linking.rs` is the graph core: it
indexes each project's symbols by full name, runs each rule kind's module (`routes`, `calls`,
`procedures`, `dispatch`) over the facts of the projects the rule is listed under, finds the package ends
(`packages`), and matches the ends: calls to routes by `paths`' one form, procedure calls to procedures,
dependencies to publishers. `names` says how a rule's name matches a symbol. No reader and no command
exists yet, so every test writes its facts in the test (TEST-3), and the two modules are marked as not
yet used outside their tests. This is plan 2 of 7, each its own pull request stacked on the one before.

**Spec:** docs/specs/2026-11-30-yak-graph-first-slice-design.md

**Implements:** RULE-1, RULE-2, RULE-3, RULE-4, RULE-5, RULE-6, RULE-7, LINK-1, LINK-2, LINK-3, LINK-4, LINK-5, LINK-6, TEST-3

## Global constraints

- A rule's name with no namespace matches a symbol's simple name, and one with a namespace its full
  name; a generic type is named without its type arguments and matches every arity unless the rule
  gives one (``IHandler`2``). An unresolved name matches when its last part is the rule's simple name
  and, when the rule gives a namespace, that namespace is among its candidates (RULE-1, CS-3).
- Paths compare in one form: scheme, host and query dropped; split on `/`, empty segments dropped;
  each segment holding a placeholder (`{0}`, `{id}`, `{id:int}`, `:id`) or a template's hole is one
  parameter; segments compare without regard to letter case. A hole before the first constant `/` is a
  base URL, dropped with what comes before it; any other hole that could span segments makes the end
  unknown (LINK-2).
- Methods agree when they are equal or either is any (LINK-2, RULE-3).
- A procedure's name compares without brackets and without regard to letter case, with `dbo` for a name
  with no schema (SQL-2, LINK-3).
- A link is exact when every match is in one target (one project's routes of a path, one project's
  declarations of an object), and ambiguous when the matches lie in more than one (the same path in two
  projects, the same method and path twice in one project, the same procedure in two projects, the same
  package published by two projects): every candidate is a link, marked ambiguous, naming the others
  (LINK-5).
- An end whose path or name is not a constant is unknown and matches nothing; an end with a constant
  that matches nothing is listed apart, and is unknown when a project whose unread files supply the kind
  of end it matches could hold its match, naming those projects (LINK-5, LINK-6). The C# reader's entry
  supplies `route` and `package`, the SQL reader's `procedure`, the built-in reader `route`, `call` and
  `package` (LINK-6).
- A rule applies to the facts of the projects the hand-off file lists it under, and to no others
  (RULE-7).
- The same projects always give the same links, in the same order: projects are taken by id, and ends,
  links and unmatched ends are sorted (CMD-4).

## The decisions this plan makes

1. **The item is seven plans, not six** (owner, 2026-12-01: plan 2 carries the facts and the links,
   and impact its own plan). Plan 1, the hand-off file, is merged or in review; this is plan 2; plan 3
   is impact (IMP-1 to IMP-6) over these links; the later plans add the built-in reader's facts, the
   reader protocol and the program that runs readers, the C# and SQL readers, and last the `impact` and
   `links` commands. The `expect(dead_code)` reasons in `src/hand_off.rs` that named "the sixth plan"
   now say the last plan.
2. **The facts are Rust types here; their JSON shape is the protocol plan's.** That plan writes the
   protocol's schema (PROTO-6) and reads each fact into these types, so the names below are the
   builder's (Left to the builder) and may be renamed there.
3. **A symbol is named by its full name**: its namespace, or the full name of the symbol it is declared
   in, then its simple name, joined by `.`. A declaration says its simple name, its namespace when it is
   declared in no other symbol, and the full name of the symbol it is declared in; every use names the
   symbol it is in by that full name. A method's overloads are one symbol (IMP-2). A partial type
   declared in several files is found at the first file that declares it.
4. **The facts hold only what links read now.** A file that does not parse (FACT-5), a `ProjectReference`
   that leads outside the root (LINK-1), the C# reader's notes (CS-2) and the count of unresolved names
   (IMP-5) come with the plans that report them. A reference keeps the call it is an argument of
   (FACT-1) but not its type arguments, since dispatch finds the message type through the handler's
   type relation (CS-4).
5. **A template's hole after the first constant `/` stands within its segment**, as one parameter, so
   `items/${id}` matches `items/{id}`. A hole with no constant `/` after it, as `${path}` or
   `items${id}`, could be any path: such a template has no form, and its end is unknown (LINK-2). A
   value beginning `//` is taken to start with a host.
6. **Only a call's argument gives an unknown end.** For calls as for procedures, a value from an
   export, a type's member or a file's constant that is not a constant gives no end, since the rule
   names a holder of paths, not a call made at run time (RULE-3, mirroring RULE-5's last sentence).
7. **A procedure's name must be shaped like an object's name in every form**, not only the constant
   form: one or two SQL identifiers joined by a dot, bracketed or not, with no spaces, a regular one
   beginning with a letter or `_`, so `@id` is not one. A constant passed to a rule's call that is not
   shaped so gives no end, so a query's text passed to the same call is not a procedure call that
   matches nothing (RULE-5).
8. **A route attribute maps a route only on a method**; on a type it only supplies a prefix, so one
   attribute named in both lists does not make a route of a controller's own prefix (RULE-2).
9. **A route whose template or one of whose prefixes is not a constant**, or whose group type's prefix
   member has no constant value, or whose group call does not give the argument the rule names, is an
   end with no path: listed, matching nothing (RULE-2, Risks).
10. **Several group types that join one route** give their prefixes outermost first: shortest full name
    first, then by full name.
11. **A dispatch link is exact**, and a message with several handlers reaches each of them (RULE-4).
12. **A package's name compares as its ecosystem compares it**: npm's exactly, `NuGet`'s without regard
    to letter case. A project's dependency on a package it publishes itself is not a package link: inside
    one project the reader's own reference is the link (LINK-1).
13. **A reference into a package lands by name** in each publisher's declarations: its full name, or the
    name as written under each candidate namespace, or as written; one match is exact, several
    ambiguous, none lands on the package as a whole (LINK-4). For a TypeScript import, the existing
    reading's mapping from build output to source comes with the built-in reader's plan, which narrows
    the landing to the file the import names.
14. **What files went unread is the runner's input**: each project carries the kinds of end its unread
    files would have supplied, which the plan that runs readers works out from the hand-off file's
    reader entries (LINK-6, SKIP-1).
15. **`facts` and `linking` are marked unused outside their tests** with
    `#[cfg_attr(not(test), expect(dead_code, reason = ...))]`, as plan 1 marks `hand_off::rules` and
    `hand_off::store`, until the last plan's commands use them.
16. **Unit tests, one file per module** (`src/linking/<module>/tests.rs`), with `src/linking/sample.rs`
    holding the helpers that write facts and rules in few words. Each task's Test line filters the bin's
    tests to its modules and checks that some ran, since a test file no module declares yet runs
    nothing and would pass.
17. **`Method` gains `Clone`, `Eq` and an order, and `Name::parse` is public**, in `hand_off::rules`, so
    an end can keep its method and the tests can write a name as a rule writes it.

## Review focus

- **The same facts in another order give the same links** (CMD-4). `link` sorts projects by id and
  sorts its ends, links and unmatched ends; `links_a_call_to_every_route_of_its_path_in_one_project_exactly`
  passes the projects out of order.
- **A reader whose facts nest a symbol in itself.** `Index::namespace_of` walks up at most as many steps
  as the project declares symbols, so a cycle ends; no test writes one, since a reader that reports it is
  wrong, and the walk's bound is read in review.
- **A constant form that takes every name-shaped string in a marked method.** RULE-5's constant form
  takes `Saved` as readily as `get_item`; the tests pin that `@id` and a string with a space are not
  taken, and that an unmarked method's constants are not.
- **Attributes with no template.** `[HttpGet]` with no argument under a controller's `[Route]` is a
  route with only its prefix, but FACT-1 reports string constants only, so no string use carries it and
  it makes no end. This is a gap in the spec, raised with the owner; no task's tests cover it.

### Task 1: The facts, and how a rule's name matches a symbol

**Implements:** RULE-1

**Test:** `cargo test --release --locked --bins -- linking::names:: 2>&1 | grep -q "test result: ok. [1-9]"`

**Files:**
- Create: `src/facts.rs`, `src/linking.rs`, `src/linking/names.rs`, `src/linking/names/tests.rs`,
  `src/linking/sample.rs`
- Modify: `src/main.rs`, `src/hand_off.rs`, `src/hand_off/rules.rs`

**Interfaces:**
- Consumes: `hand_off::rules::{Name, Position, Rule, Method, read}`; `hand_off::store::Supply`.
- Produces: `facts::{Facts, File, Declaration, SymbolKind, Reference, Target, Argument, Receiver, Given,
  StringUse, Value, Piece, Site, Relation, Published, Dependency, Ecosystem}`, with
  `Declaration::full_name`; `linking::{Project, Place}` and the private `linking::Index`;
  `linking::names::{declares, names}`; `Name::parse`, now public; `Method` with `Clone`, `Eq` and
  `Ord`.

- [ ] **Step 1: Write the failing tests**

```rust path=src/linking/names/tests.rs
//! How a rule's name matches a declaration, and a use the reader resolved or could not (yak-graph spec
//! RULE-1, CS-3, TEST-3).

use super::{declares, names};
use crate::facts::SymbolKind;
use crate::linking::sample::{declared, name, resolved, top_type, unresolved};

#[test]
fn a_name_without_a_namespace_matches_the_simple_name_and_one_with_a_namespace_the_full_name() {
    let handler = top_type("Acme.Items", "ItemHandler", 4);
    let handle = declared(SymbolKind::Member, "Acme.Items.ItemHandler", "Handle", 9);

    assert!(declares(&name("ItemHandler"), &handler));
    assert!(declares(&name("Acme.Items.ItemHandler"), &handler));
    assert!(!declares(&name("Other.ItemHandler"), &handler));
    assert!(!declares(&name("Handler"), &handler));
    assert!(declares(&name("Handle"), &handle));
    assert!(declares(&name("Acme.Items.ItemHandler.Handle"), &handle));
    assert!(!declares(&name("ItemHandler.Handle"), &handle));
}

#[test]
fn an_arity_matches_only_that_many_type_parameters_and_no_arity_matches_every_one() {
    let mut handler = top_type("Acme.Mediator", "IHandler", 3);
    let mut used = unresolved("IHandler", &["Acme.Mediator"]);

    handler.arity = 2;
    used.arity = 2;

    assert!(declares(&name("IHandler"), &handler));
    assert!(declares(&name("IHandler`2"), &handler));
    assert!(!declares(&name("IHandler`1"), &handler));
    assert!(names(&name("IHandler"), &used));
    assert!(names(&name("Acme.Mediator.IHandler`2"), &used));
    assert!(!names(&name("IHandler`3"), &used));
}

#[test]
fn a_resolved_use_matches_by_its_full_name() {
    let used = resolved("CommandType.StoredProcedure", "System.Data.CommandType.StoredProcedure");

    assert!(names(&name("StoredProcedure"), &used));
    assert!(names(&name("System.Data.CommandType.StoredProcedure"), &used));
    assert!(!names(&name("CommandType.StoredProcedure"), &used));
    assert!(!names(&name("CommandType"), &used));
}

#[test]
fn an_unresolved_use_matches_as_written_or_under_a_namespace_its_file_brings_in() {
    let used = unresolved("CommandType.StoredProcedure", &["System", "System.Data"]);
    let mapped = unresolved("MapGet", &["Microsoft.AspNetCore.Builder"]);

    assert!(names(&name("StoredProcedure"), &used));
    assert!(names(&name("CommandType.StoredProcedure"), &used));
    assert!(names(&name("System.Data.CommandType.StoredProcedure"), &used));
    assert!(!names(&name("Other.CommandType.StoredProcedure"), &used));
    assert!(names(&name("MapGet"), &mapped));
    assert!(names(&name("Microsoft.AspNetCore.Builder.MapGet"), &mapped));
    assert!(!names(&name("MapPost"), &mapped));
}
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --bins -- linking::names:: 2>&1 | grep -q "test result: ok. [1-9]"
```

Expected: exit 1. No module declares the tests yet, so none runs.

- [ ] **Step 3: Write the code**

```rust edit path=src/hand_off/rules.rs
<<<<<<< find
    /// Reads a name as a rule writes it, or nothing when it is not one.
    fn parse(text: &str) -> Option<Self> {
=======
    /// Reads a name as a rule writes it, or nothing when it is not one.
    pub fn parse(text: &str) -> Option<Self> {
>>>>>>> replace
<<<<<<< find
/// The HTTP method a source of templates or paths means.
#[derive(Debug, PartialEq)]
pub enum Method {
=======
/// The HTTP method a source of templates or paths means.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Method {
>>>>>>> replace
```

```rust edit path=src/hand_off.rs
<<<<<<< find
        reason = "the commands that read a store's file, `impact` and `links`, come with yak-graph's sixth plan"
    )
)]
pub mod rules;
=======
        reason = "the commands that read a store's file, `impact` and `links`, come with yak-graph's last plan"
    )
)]
pub mod rules;
>>>>>>> replace
<<<<<<< find
        reason = "the commands that read a store's file, `impact` and `links`, come with yak-graph's sixth plan"
    )
)]
pub mod store;
=======
        reason = "the commands that read a store's file, `impact` and `links`, come with yak-graph's last plan"
    )
)]
pub mod store;
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
mod entries;
mod files;
=======
mod entries;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the commands that read a store's file, `impact` and `links`, come with yak-graph's last plan"
    )
)]
mod facts;
mod files;
>>>>>>> replace
<<<<<<< find
mod launcher;
mod marks;
=======
mod launcher;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the commands that read a store's file, `impact` and `links`, come with yak-graph's last plan"
    )
)]
mod linking;
mod marks;
>>>>>>> replace
```

```rust path=src/facts.rs
//! The facts a reader reports about one project's files: what each file declares, what it references,
//! the string constants it uses and where, and how its types relate; and the packages the project
//! publishes and depends on (yak-graph spec FACT-1 to FACT-6).
//!
//! A reader reports what is in the code and nothing about what a link means (yak-graph spec READ-1):
//! the rules that make link ends of these facts are the graph's, in `linking`. A symbol is named by its
//! full name, its namespace or the full name of the symbol it is declared in, then its simple name,
//! joined by `.`; a method's overloads are one symbol (yak-graph spec IMP-2).

use crate::hand_off::rules::Position;

/// What the readers reported about one project.
#[derive(Debug, Default, PartialEq)]
pub struct Facts {
    /// The files read.
    pub files: Vec<File>,
    /// The packages the project publishes (yak-graph spec FACT-6).
    pub published: Vec<Published>,
    /// The packages the project depends on (yak-graph spec FACT-6).
    pub dependencies: Vec<Dependency>,
}

/// What one file holds.
#[derive(Debug, Default, PartialEq)]
pub struct File {
    /// The file's path from the project's root, with `/` between folders, as git lists it.
    pub path: String,
    /// Each symbol the file declares.
    pub declarations: Vec<Declaration>,
    /// Each use of a symbol.
    pub references: Vec<Reference>,
    /// Each string constant the code uses, with where it is used.
    pub strings: Vec<StringUse>,
    /// What the file's types implement or extend, and what its members implement or override.
    pub relations: Vec<Relation>,
}

/// A symbol a file declares.
#[derive(Debug, PartialEq)]
pub struct Declaration {
    /// What kind of symbol it is.
    pub kind: SymbolKind,
    /// Its simple name.
    pub name: String,
    /// For a symbol declared in no other, its namespace or, in SQL, its schema.
    pub namespace: Option<String>,
    /// The full name of the symbol it is declared in.
    pub within: Option<String>,
    /// How many type parameters it takes.
    pub arity: u32,
    /// The line it is declared on, from 1.
    pub line: u32,
}

impl Declaration {
    /// Its full name: the symbol it is declared in, or else its namespace, then its simple name, joined
    /// by `.`.
    pub fn full_name(&self) -> String {
        match self.within.as_deref().or(self.namespace.as_deref()) {
            Some(outer) => format!("{outer}.{}", self.name),
            None => self.name.clone(),
        }
    }
}

/// A kind of symbol, at each language's level of detail (yak-graph spec FACT-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolKind {
    /// A type: a class, struct, interface, record or enum.
    Type,
    /// A type's method, property, field or constant.
    Member,
    /// A SQL procedure.
    Procedure,
    /// Another SQL schema object: a function, view, table, type or synonym.
    Object,
    /// A script's export.
    Export,
}

/// A use of a symbol.
#[derive(Debug, PartialEq)]
pub struct Reference {
    /// The full name of the symbol the use is in, or nothing for a use outside every symbol.
    pub within: Option<String>,
    /// The symbol it names.
    pub to: Target,
    /// When the use is an argument of a call, as `new GetItem(id)` passed to `Send`, that call.
    pub call: Option<Argument>,
    /// The line it is on.
    pub line: u32,
}

/// A symbol as a use names it, resolved where the reader could resolve it (yak-graph spec FACT-3).
#[derive(Debug, PartialEq)]
pub struct Target {
    /// The name as the code writes it, with the names before it that the code writes, as
    /// `CommandType.StoredProcedure`.
    pub name: String,
    /// Its full name, when the reader resolved it.
    pub full: Option<String>,
    /// When it is not resolved, the namespaces its file brings in, any of which may hold it (yak-graph
    /// spec CS-3).
    pub namespaces: Vec<String>,
    /// How many type arguments the use gives it.
    pub arity: u32,
    /// The package that holds it, when it is nothing in the project and the project's files say which
    /// package it is in.
    pub package: Option<String>,
}

/// The call a string or a reference is an argument of.
#[derive(Debug, PartialEq)]
pub struct Argument {
    /// The method or function called.
    pub call: Target,
    /// Which of its arguments.
    pub position: Position,
    /// The call whose result it is made on, in the same method, directly or through a local variable
    /// assigned once from it.
    pub receiver: Option<Box<Receiver>>,
}

/// A call whose result another call is made on: a step of a chain such as
/// `app.MapGroup("/v1").MapGroup("/items")`.
#[derive(Debug, PartialEq)]
pub struct Receiver {
    /// The method or function called.
    pub call: Target,
    /// Its string arguments.
    pub strings: Vec<Given>,
    /// The call whose result this one is made on, in turn.
    pub outer: Option<Box<Receiver>>,
}

/// A string argument of a receiver's call.
#[derive(Debug, PartialEq)]
pub struct Given {
    /// Which argument.
    pub position: Position,
    /// Its value.
    pub value: Value,
}

/// A string constant the code uses, and where (yak-graph spec FACT-1).
#[derive(Debug, PartialEq)]
pub struct StringUse {
    /// The full name of the symbol it is in, or nothing outside every symbol.
    pub within: Option<String>,
    /// Its value.
    pub value: Value,
    /// How it is used.
    pub site: Site,
    /// The line it is on.
    pub line: u32,
}

/// A string's value (yak-graph spec FACT-4).
#[derive(Debug, PartialEq)]
pub enum Value {
    /// A constant, with its value worked out where it is built from other constants.
    Constant(String),
    /// Constant text and run-time parts, as an interpolated string or a template literal.
    Template(Vec<Piece>),
    /// Not a constant and not a template: a value from run time.
    Unknown,
}

/// A part of a template.
#[derive(Debug, PartialEq)]
pub enum Piece {
    /// Constant text.
    Literal(String),
    /// A part known only at run time.
    Hole,
}

/// How a string is used (yak-graph spec FACT-1).
#[derive(Debug, PartialEq)]
pub enum Site {
    /// As an argument of a call, by position or by name.
    Argument(Argument),
    /// As an attribute's argument, by position or by name, as `[HttpGet("items")]`.
    Attribute {
        /// The attribute.
        name: Target,
        /// Which of its arguments.
        position: Position,
    },
    /// As the value assigned to a member of this name, as `CommandText`, in an assignment or an object
    /// initializer.
    Assigned(String),
    /// As the value of a declared constant, a local assigned once, a property or an object's member, of
    /// this name; an object's member is named by its path from the object, as `items.byId`.
    Declared(String),
}

/// A type's relation to a type it implements or extends, or a member's to the member it implements or
/// overrides.
#[derive(Debug, PartialEq)]
pub struct Relation {
    /// The full name of the type or member, declared in this file.
    pub from: String,
    /// The type or member it implements, extends or overrides.
    pub to: Target,
    /// The type arguments it gives that type, in order (yak-graph spec CS-4).
    pub arguments: Vec<Target>,
}

/// A package the project publishes.
#[derive(Debug, PartialEq)]
pub struct Published {
    /// Its ecosystem.
    pub ecosystem: Ecosystem,
    /// Its name.
    pub name: String,
    /// The version the project's source states, where it states one.
    pub version: Option<String>,
    /// The file that publishes it, as `package.json` or a `.csproj`, by its path from the root.
    pub file: String,
    /// The line that names it.
    pub line: u32,
}

/// A package the project depends on.
#[derive(Debug, PartialEq)]
pub struct Dependency {
    /// Its ecosystem.
    pub ecosystem: Ecosystem,
    /// Its name.
    pub name: String,
    /// The range of versions the project asks for, where it gives one.
    pub range: Option<String>,
    /// The file that names it, by its path from the root.
    pub file: String,
    /// The line that names it.
    pub line: u32,
}

/// An ecosystem packages are published in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ecosystem {
    /// npm's, named in `package.json`.
    Npm,
    /// `NuGet`'s, named in a `.csproj`.
    NuGet,
}
```

```rust path=src/linking.rs
//! The graph's links: the rules a project's packs state make link ends of its facts, and the ends are
//! matched into links, inside one project or across projects (yak-graph spec RULE-1 to RULE-7, LINK-1
//! to LINK-6).
//!
//! A reference a reader reports is a link of its own, inside its project, and stays in the facts
//! (yak-graph spec LINK-1); the links made here are the matches between ends, the dispatch a mediator
//! makes, and the packages one project depends on and another publishes. A match is exact when every
//! end it reaches is in one target, and ambiguous when they lie in more than one, each candidate then
//! naming the others, none chosen (yak-graph spec LINK-5). An end whose path or name is not a constant
//! is unknown and matches nothing; an end with one that matches nothing is listed apart, and is unknown
//! too when a project that could hold its match was not read whole (yak-graph spec LINK-6).

mod names;
#[cfg(test)]
mod sample;

use std::collections::BTreeMap;

use crate::facts::{Declaration, Facts, File, SymbolKind};
use crate::hand_off::rules::Rule;
use crate::hand_off::store::Supply;

/// One project as the graph links it.
pub struct Project<'a> {
    /// The project's id.
    pub id: &'a str,
    /// The rules the packs it installs state, which apply to its facts and no others' (yak-graph spec
    /// RULE-7).
    pub rules: &'a [Rule],
    /// What its readers reported.
    pub facts: &'a Facts,
    /// The kinds of link end that files of it no reader read would have supplied (yak-graph spec
    /// LINK-6).
    pub unread: &'a [Supply],
}

/// A place: a project, a file in it, the symbol in that file where there is one, and a line.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    /// The project's id.
    pub project: String,
    /// The file's path from the project's root.
    pub file: String,
    /// The symbol's full name.
    pub symbol: Option<String>,
    /// The line.
    pub line: u32,
}

/// One project's facts, with each symbol it declares found by its full name.
struct Index<'a> {
    /// The project.
    project: &'a Project<'a>,
    /// Each full name, with the first file that declares it and its declaration there.
    declared: BTreeMap<String, (&'a str, &'a Declaration)>,
}

impl<'a> Index<'a> {
    /// Finds each symbol the project's files declare.
    fn new(project: &'a Project<'a>) -> Self {
        let mut declared = BTreeMap::new();

        for file in &project.facts.files {
            for declaration in &file.declarations {
                declared
                    .entry(declaration.full_name())
                    .or_insert((file.path.as_str(), declaration));
            }
        }

        Self { project, declared }
    }

    /// The project's files.
    fn files(&self) -> &'a [File] {
        &self.project.facts.files
    }

    /// The first file that declares a symbol, and its declaration there.
    fn find(&self, symbol: &str) -> Option<(&'a str, &'a Declaration)> {
        self.declared.get(symbol).copied()
    }

    /// The declaration of a symbol.
    fn declaration(&self, symbol: &str) -> Option<&'a Declaration> {
        self.find(symbol).map(|(_, declaration)| declaration)
    }

    /// The full name of the type a symbol is, or is declared in.
    fn type_of(&self, symbol: &str) -> Option<String> {
        let declaration = self.declaration(symbol)?;

        if declaration.kind == SymbolKind::Type {
            Some(symbol.to_owned())
        } else {
            declaration.within.clone()
        }
    }

    /// The namespace a symbol is in: its own, or that of the symbol it is declared in. The walk takes
    /// no more steps than the project declares symbols, so facts that nest a symbol in itself end it.
    fn namespace_of(&self, symbol: &str) -> Option<&'a str> {
        let mut declaration = self.declaration(symbol)?;

        for _ in 0..self.declared.len() {
            if let Some(namespace) = &declaration.namespace {
                return Some(namespace);
            }

            declaration = self.declaration(declaration.within.as_deref()?)?;
        }

        None
    }

    /// A place in the project.
    fn place(&self, file: &str, symbol: Option<&str>, line: u32) -> Place {
        Place {
            project: self.project.id.to_owned(),
            file: file.to_owned(),
            symbol: symbol.map(str::to_owned),
            line,
        }
    }
}
```

```rust path=src/linking/names.rs
//! How a name in a rule matches a symbol: one a file declares, or one a use names, resolved or not
//! (yak-graph spec RULE-1).
//!
//! A name with no namespace matches a symbol's simple name, and one with a namespace its full name; a
//! name with an arity matches only a symbol with that many type parameters or arguments. A use the
//! reader could not resolve matches a name with a namespace when it is written as the name, or is the
//! name once one of the namespaces its file brings in is put before it (yak-graph spec CS-3).

#[cfg(test)]
mod tests;

use crate::facts::{Declaration, Target};
use crate::hand_off::rules::Name;

/// Whether the rule's name names a symbol a file declares.
pub fn declares(name: &Name, declaration: &Declaration) -> bool {
    arity_fits(name, declaration.arity)
        && match &name.qualifier {
            None => declaration.name == name.simple,
            Some(_) => declaration.full_name() == written(name),
        }
}

/// Whether the rule's name names the symbol a use names.
pub fn names(name: &Name, target: &Target) -> bool {
    if !arity_fits(name, target.arity) {
        return false;
    }

    match (&name.qualifier, &target.full) {
        (None, full) => last_part(full.as_deref().unwrap_or(target.name.as_str())) == name.simple,
        (Some(_), Some(full)) => *full == written(name),
        (Some(_), None) => {
            let wanted = written(name);

            target.name == wanted
                || target
                    .namespaces
                    .iter()
                    .any(|namespace| format!("{namespace}.{}", target.name) == wanted)
        }
    }
}

/// Whether a symbol's arity is the one the rule's name gives, when it gives one.
fn arity_fits(name: &Name, arity: u32) -> bool {
    name.arity.is_none_or(|wanted| wanted == arity)
}

/// The rule's name in full: its qualifier, then its simple name.
fn written(name: &Name) -> String {
    match &name.qualifier {
        Some(qualifier) => format!("{qualifier}.{}", name.simple),
        None => name.simple.clone(),
    }
}

/// The last part of a dotted name.
fn last_part(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}
```

```rust path=src/linking/sample.rs
//! Facts, rules and places written in the tests in few words.

use serde_json::Value as Json;

use super::{Place, Project};
use crate::facts::{Argument, Declaration, Facts, File, Piece, Site, StringUse, SymbolKind, Target, Value};
use crate::hand_off::rules::{self, Name, Position, Rule};

/// The rule written, as the pack `generic` states it.
pub fn rule(written: &Json) -> Rule {
    rules::read("generic", written.as_object().expect("a rule is an object")).expect("the rule can be used")
}

/// A name as a rule writes it.
pub fn name(text: &str) -> Name {
    Name::parse(text).expect("a name as a rule writes it")
}

/// A use of a symbol the reader could not resolve, with the namespaces its file brings in.
pub fn unresolved(name: &str, namespaces: &[&str]) -> Target {
    Target {
        name: name.to_owned(),
        full: None,
        namespaces: namespaces.iter().map(|namespace| (*namespace).to_owned()).collect(),
        arity: 0,
        package: None,
    }
}

/// A use of a symbol the reader resolved to its full name.
pub fn resolved(name: &str, full: &str) -> Target {
    Target {
        full: Some(full.to_owned()),
        ..unresolved(name, &[])
    }
}

/// A type declared at the top of a namespace.
pub fn top_type(namespace: &str, name: &str, line: u32) -> Declaration {
    Declaration {
        kind: SymbolKind::Type,
        name: name.to_owned(),
        namespace: Some(namespace.to_owned()),
        within: None,
        arity: 0,
        line,
    }
}

/// A symbol declared within another, named by its full name.
pub fn declared(kind: SymbolKind, within: &str, name: &str, line: u32) -> Declaration {
    Declaration {
        kind,
        name: name.to_owned(),
        namespace: None,
        within: Some(within.to_owned()),
        arity: 0,
        line,
    }
}

/// A script's export.
pub fn export(name: &str, line: u32) -> Declaration {
    Declaration {
        kind: SymbolKind::Export,
        name: name.to_owned(),
        namespace: None,
        within: None,
        arity: 0,
        line,
    }
}

/// A procedure a script creates or alters, on its first line.
pub fn procedure(schema: &str, name: &str) -> Declaration {
    Declaration {
        kind: SymbolKind::Procedure,
        name: name.to_owned(),
        namespace: Some(schema.to_owned()),
        within: None,
        arity: 0,
        line: 1,
    }
}

/// A constant string.
pub fn constant(text: &str) -> Value {
    Value::Constant(text.to_owned())
}

/// A template: each part constant text, or a hole where it is none.
pub fn template(pieces: &[Option<&str>]) -> Value {
    Value::Template(
        pieces
            .iter()
            .map(|piece| piece.map_or(Piece::Hole, |text| Piece::Literal(text.to_owned())))
            .collect(),
    )
}

/// A call's argument at a position, made on no other call's result.
pub fn argument(call: Target, position: u32) -> Site {
    Site::Argument(Argument {
        call,
        position: Position::Index(position),
        receiver: None,
    })
}

/// A string used in the symbol of the full name given.
pub fn string(within: &str, value: Value, site: Site, line: u32) -> StringUse {
    StringUse {
        within: Some(within.to_owned()),
        value,
        site,
        line,
    }
}

/// A file with nothing in it yet.
pub fn file(path: &str) -> File {
    File {
        path: path.to_owned(),
        ..File::default()
    }
}

/// A project whose files were all read.
pub fn project<'a>(id: &'a str, rules: &'a [Rule], facts: &'a Facts) -> Project<'a> {
    Project {
        id,
        rules,
        facts,
        unread: &[],
    }
}

/// A place in a project.
pub fn place(project: &str, file: &str, symbol: Option<&str>, line: u32) -> Place {
    Place {
        project: project.to_owned(),
        file: file.to_owned(),
        symbol: symbol.map(str::to_owned),
        line,
    }
}
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --bins -- linking::names::
```

Expected: the four tests in `linking::names::tests` pass.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo test --release --locked
git add src/facts.rs src/linking.rs src/linking src/main.rs src/hand_off.rs src/hand_off/rules.rs
git commit -m "feat(graph): hold a project's facts and match a rule's names"
```

Expected: `yak stack format` changes nothing or only formatting, which is committed with the work;
`yak stack check` reports no problem in the files committed; `cargo fmt --check` and the tests pass;
the commit is made on `feat/yak-graph-core`. Helpers in `sample.rs` that later tasks use may warn as
unused until then.

### Task 2: The one form an HTTP path is compared in

**Implements:** LINK-2, TEST-3

**Test:** `cargo test --release --locked --bins -- linking::paths:: 2>&1 | grep -q "test result: ok. [1-9]"`

**Files:**
- Create: `src/linking/paths.rs`, `src/linking/paths/tests.rs`
- Modify: `src/linking.rs`

**Interfaces:**
- Consumes: `facts::{Value, Piece}`; `linking::sample::{constant, template}`.
- Produces: `linking::paths::{Path, Segment, form, joined}`.

- [ ] **Step 1: Write the failing tests**

```rust path=src/linking/paths/tests.rs
//! Each step of the form both sides of an HTTP link are compared in (yak-graph spec LINK-2, TEST-3).

use super::{Path, Segment, form, joined};
use crate::facts::Value;
use crate::linking::sample::{constant, template};

/// A path of the segments given, each constant text in lower case or, where none, a parameter.
fn path(segments: &[Option<&str>]) -> Path {
    Path(
        segments
            .iter()
            .map(|segment| segment.map_or(Segment::Parameter, |text| Segment::Constant(text.to_owned())))
            .collect(),
    )
}

#[test]
fn drops_the_scheme_the_host_the_query_and_the_fragment() {
    assert_eq!(
        form(&constant("https://api.example.com:8080/Items/7?expand=all#top")),
        Some(path(&[Some("items"), Some("7")]))
    );
    assert_eq!(form(&constant("//cdn.example.com/items")), Some(path(&[Some("items")])));
    assert_eq!(form(&constant("https://api.example.com")), Some(path(&[])));
}

#[test]
fn splits_on_slashes_and_drops_empty_segments() {
    assert_eq!(form(&constant("/items//7/")), Some(path(&[Some("items"), Some("7")])));
    assert_eq!(form(&constant("items")), Some(path(&[Some("items")])));
    assert_eq!(form(&constant("")), Some(path(&[])));
}

#[test]
fn makes_a_segment_holding_a_placeholder_of_any_style_one_parameter() {
    for written in [
        "items/{0}",
        "items/{id}",
        "items/{id:int}",
        "items/:id",
        "items/{id}.json",
    ] {
        assert_eq!(
            form(&constant(written)),
            Some(path(&[Some("items"), None])),
            "{written}"
        );
    }
}

#[test]
fn compares_segments_without_regard_to_letter_case() {
    assert_eq!(form(&constant("/Items/Blue")), form(&constant("items/BLUE")));
    assert_eq!(
        form(&constant("/Items/Blue")),
        Some(path(&[Some("items"), Some("blue")]))
    );
}

#[test]
fn makes_a_segment_holding_a_templates_hole_one_parameter() {
    assert_eq!(
        form(&template(&[Some("items/"), None, Some("/parts")])),
        Some(path(&[Some("items"), None, Some("parts")]))
    );
    assert_eq!(
        form(&template(&[Some("items/item-"), None])),
        Some(path(&[Some("items"), None]))
    );
}

#[test]
fn drops_a_hole_before_the_first_slash_as_a_base_url() {
    assert_eq!(
        form(&template(&[None, Some("/items/"), None])),
        Some(path(&[Some("items"), None]))
    );
    assert_eq!(
        form(&template(&[Some("https://"), None, Some("/items")])),
        Some(path(&[Some("items")]))
    );
    assert_eq!(
        form(&template(&[Some("api"), None, Some("/items")])),
        Some(path(&[Some("items")]))
    );
}

#[test]
fn has_no_form_for_a_hole_no_slash_bounds_or_a_value_from_run_time() {
    assert_eq!(form(&template(&[None])), None);
    assert_eq!(form(&template(&[Some("items"), None])), None);
    assert_eq!(form(&Value::Unknown), None);
}

#[test]
fn joins_prefixes_and_a_template_outermost_first() {
    assert_eq!(
        joined([&constant("/v1"), &constant("items/"), &constant("{id}")]),
        Some(path(&[Some("v1"), Some("items"), None]))
    );
    assert_eq!(joined([&constant("/v1"), &Value::Unknown]), None);
}
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --bins -- linking::paths:: 2>&1 | grep -q "test result: ok. [1-9]"
```

Expected: exit 1. No module declares the tests yet, so none runs.

- [ ] **Step 3: Write the code**

```rust edit path=src/linking.rs
<<<<<<< find
mod names;
#[cfg(test)]
mod sample;
=======
mod names;
mod paths;
#[cfg(test)]
mod sample;
>>>>>>> replace
```

```rust path=src/linking/paths.rs
//! The one form both sides of an HTTP link are brought to before they are compared (yak-graph spec
//! LINK-2).
//!
//! The scheme, the host, the query and the fragment are dropped; the path is split on `/`, and empty
//! segments are dropped; a segment that holds a placeholder, in any style, or a template's hole is one
//! parameter; and every other segment compares without regard to letter case. A template whose hole
//! comes before the first constant `/`, as `${base}/items`, is a base URL and a path: the hole and what
//! comes before it are dropped. A template with a hole and no constant `/` after it could be any path,
//! so it has no form, and its end is unknown. Every other hole stands within its segment.

#[cfg(test)]
mod tests;

use crate::facts::{Piece, Value};

/// A constant `/`.
const SLASH: Token = Token::Character('/');

/// A path in the form both sides are compared in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Path(pub Vec<Segment>);

/// One segment of a path.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Segment {
    /// Constant text, in lower case.
    Constant(String),
    /// A placeholder or a template's hole.
    Parameter,
}

/// A constant character of a string's value, or one of a template's holes.
#[derive(Clone, Copy, PartialEq)]
enum Token {
    /// A constant character.
    Character(char),
    /// A part known only at run time.
    Hole,
}

/// The form of a string's value, or nothing when it has none: a value from run time, or a template
/// that could be any path.
pub fn form(value: &Value) -> Option<Path> {
    let mut tokens = Vec::new();

    match value {
        Value::Constant(text) => tokens.extend(text.chars().map(Token::Character)),
        Value::Template(pieces) => {
            for piece in pieces {
                match piece {
                    Piece::Literal(text) => tokens.extend(text.chars().map(Token::Character)),
                    Piece::Hole => tokens.push(Token::Hole),
                }
            }
        }
        Value::Unknown => return None,
    }

    path(&tokens)
}

/// The form of several values joined, outermost first, as a route's prefixes and its template; nothing
/// when one of them has none.
pub fn joined<'v>(values: impl IntoIterator<Item = &'v Value>) -> Option<Path> {
    let mut segments = Vec::new();

    for value in values {
        segments.extend(form(value)?.0);
    }

    Some(Path(segments))
}

/// The form of a value's characters and holes.
fn path(tokens: &[Token]) -> Option<Path> {
    // The query and the fragment are dropped.
    let end = tokens
        .iter()
        .position(|token| matches!(token, Token::Character('?' | '#')))
        .unwrap_or(tokens.len());
    let mut tokens = &tokens[..end];
    let mut host = false;

    // The scheme is dropped, and the host after it, which runs to the next `/`.
    if let Some(length) = scheme(tokens) {
        tokens = &tokens[length..];
        host = true;
    } else if tokens.starts_with(&[SLASH, SLASH]) {
        tokens = &tokens[2..];
        host = true;
    }

    let slash = tokens.iter().position(|token| *token == SLASH);
    let based = tokens[..slash.unwrap_or(tokens.len())].contains(&Token::Hole);

    if host || based {
        match slash {
            Some(at) => tokens = &tokens[at..],
            // A hole no constant `/` bounds could be any path.
            None if based => return None,
            None => tokens = &[],
        }
    }

    Some(Path(
        tokens
            .split(|token| *token == SLASH)
            .filter(|segment| !segment.is_empty())
            .map(segment)
            .collect(),
    ))
}

/// The length of a scheme and the `://` after it at the start of a value, as `https://`.
fn scheme(tokens: &[Token]) -> Option<usize> {
    let colon = tokens.iter().position(|token| {
        !matches!(token, Token::Character(character) if character.is_ascii_alphanumeric() || matches!(character, '+' | '-' | '.'))
    })?;
    let letter = matches!(tokens.first(), Some(Token::Character(first)) if first.is_ascii_alphabetic());

    (letter && tokens[colon..].starts_with(&[Token::Character(':'), SLASH, SLASH])).then_some(colon + 3)
}

/// A segment's form: a parameter when it holds a hole or a placeholder, else its text in lower case.
fn segment(tokens: &[Token]) -> Segment {
    let text: Option<String> = tokens
        .iter()
        .map(|token| match token {
            Token::Character(character) => Some(*character),
            Token::Hole => None,
        })
        .collect();

    match text {
        Some(text) if !is_placeholder(&text) => Segment::Constant(text.to_lowercase()),
        _ => Segment::Parameter,
    }
}

/// Whether a segment's text is a placeholder: a `{` with a `}` after it, as `{id}` or `{id:int}`, or a
/// `:` at its start, as `:id`.
fn is_placeholder(text: &str) -> bool {
    text.starts_with(':') || text.find('{').is_some_and(|open| text[open..].contains('}'))
}
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --bins -- linking::paths::
```

Expected: the eight tests in `linking::paths::tests` pass.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo test --release --locked
git add src/linking.rs src/linking
git commit -m "feat(graph): bring an HTTP path to the form it is compared in"
```

Expected: `yak stack format` changes nothing or only formatting, which is committed with the work;
`yak stack check` reports no problem in the files committed; the commit is made on
`feat/yak-graph-core`.

### Task 3: HTTP route and call ends, and the links between them

**Implements:** RULE-2, RULE-3, RULE-7, LINK-1, LINK-2, LINK-5, LINK-6, TEST-3

**Test:** `cargo test --release --locked --bins -- linking::routes:: linking::calls:: linking::tests:: 2>&1 | grep -q "test result: ok. [1-9]"`

**Files:**
- Create: `src/linking/routes.rs`, `src/linking/routes/tests.rs`, `src/linking/calls.rs`,
  `src/linking/calls/tests.rs`, `src/linking/tests.rs`
- Modify: `src/linking.rs`

**Interfaces:**
- Consumes: `linking::names::{declares, names}`; `linking::paths::{Path, form, joined}`;
  `hand_off::rules::{Kind, Route, Call, GroupType, Joins, Argument, Method}`; `glob::Glob`.
- Produces: `linking::link(&[Project]) -> Graph`; `Graph` (`ends`, `links`, `unmatched`), `End`
  (`place`, `kind`), `EndKind::{Route, Call}`, `Link` (`from`, `to`, `kind`, `state`),
  `LinkKind::Http`, `State::{Exact, Ambiguous}`, `Unmatched` (`end`, `unknown`);
  `linking::routes::ends`, `linking::calls::ends`; the private `linked`, `projects` and `judged`,
  which tasks 4 and 5 use.

- [ ] **Step 1: Write the failing tests**

```rust path=src/linking/routes/tests.rs
//! The route ends each source of templates and prefixes makes (yak-graph spec RULE-2, TEST-3).

use serde_json::{Value as Json, json};

use super::ends;
use crate::facts::{Argument, Facts, File, Given, Receiver, Relation, Site, StringUse, SymbolKind, Value};
use crate::hand_off::rules::{Kind, Method, Position};
use crate::linking::paths::form;
use crate::linking::sample::{argument, constant, declared, file, place, project, rule, string, top_type, unresolved};
use crate::linking::{End, EndKind, Index};

/// The route ends the rule written makes of the facts of the project `acme/api`.
fn read(facts: &Facts, written: &Json) -> Vec<End> {
    let Kind::Route(route) = rule(written).kind else {
        panic!("the rule is a route rule");
    };
    let project = project("acme/api", &[], facts);

    ends(&Index::new(&project), &route)
}

/// A route end of `acme/api`, with its path as written, or none.
fn route(file: &str, symbol: &str, line: u32, method: Method, path: Option<&str>) -> End {
    End {
        place: place("acme/api", file, Some(symbol), line),
        kind: EndKind::Route {
            method,
            path: path.and_then(|written| form(&constant(written))),
        },
    }
}

/// The method GET.
fn get() -> Method {
    Method::Named("GET".to_owned())
}

/// A type's relation to the type it implements, which a group type rule names.
fn implementing(from: &str, implemented: &str) -> Relation {
    Relation {
        from: from.to_owned(),
        to: unresolved(implemented, &["Acme.Web"]),
        arguments: Vec::new(),
    }
}

/// The value of the member of a group type that holds its prefix.
fn prefix(group: &str, member: &str, value: Value, line: u32) -> StringUse {
    string(
        &format!("{group}.{member}"),
        value,
        Site::Declared(member.to_owned()),
        line,
    )
}

/// A template passed to `MapGet` in the method given.
fn map_get(method: &str, template: Value, line: u32) -> StringUse {
    string(
        method,
        template,
        argument(unresolved("MapGet", &["Microsoft.AspNetCore.Builder"]), 0),
        line,
    )
}

/// An attribute's first argument.
fn attribute(name: &str) -> Site {
    Site::Attribute {
        name: unresolved(name, &["Microsoft.AspNetCore.Mvc"]),
        position: Position::Index(0),
    }
}

/// A call whose result another call is made on, by name, with its string arguments, made on the call
/// given.
fn on(call: &str, strings: Vec<Given>, outer: Option<Box<Receiver>>) -> Box<Receiver> {
    Box::new(Receiver {
        call: unresolved(call, &[]),
        strings,
        outer,
    })
}

/// A string argument at a position.
fn given(position: u32, value: Value) -> Given {
    Given {
        position: Position::Index(position),
        value,
    }
}

#[test]
fn joins_a_group_types_prefix_to_the_routes_mapped_in_its_namespace_only() {
    let facts = Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "ItemsGroup", 5),
                    declared(SymbolKind::Member, "Acme.Api.Items.ItemsGroup", "Prefix", 7),
                ],
                relations: vec![implementing("Acme.Api.Items.ItemsGroup", "IEndpointGroup")],
                strings: vec![prefix("Acme.Api.Items.ItemsGroup", "Prefix", constant("items"), 7)],
                ..file("Items/ItemsGroup.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "GetItem", 4),
                    declared(SymbolKind::Member, "Acme.Api.Items.GetItem", "Map", 6),
                ],
                strings: vec![
                    map_get("Acme.Api.Items.GetItem.Map", constant("/{id}"), 8),
                    map_get("Acme.Api.Items.GetItem.Map", Value::Unknown, 9),
                    string(
                        "Acme.Api.Items.GetItem.Map",
                        constant("Done"),
                        argument(unresolved("Log", &[]), 0),
                        10,
                    ),
                ],
                ..file("Items/GetItem.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Items.Parts", "GetPart", 3),
                    declared(SymbolKind::Member, "Acme.Api.Items.Parts.GetPart", "Map", 5),
                ],
                strings: vec![map_get("Acme.Api.Items.Parts.GetPart.Map", constant("/{id}"), 6)],
                ..file("Items/Parts/GetPart.cs")
            },
        ],
        ..Facts::default()
    };

    assert_eq!(
        read(
            &facts,
            &json!({
                "kind": "httpRoute",
                "calls": [{ "name": "MapGet", "method": "GET", "argument": 0 }],
                "groupTypes": [{ "implements": "IEndpointGroup", "member": "Prefix", "joins": "namespace" }]
            })
        ),
        vec![
            route(
                "Items/GetItem.cs",
                "Acme.Api.Items.GetItem.Map",
                8,
                get(),
                Some("items/{id}")
            ),
            route(
                "Items/Parts/GetPart.cs",
                "Acme.Api.Items.Parts.GetPart.Map",
                6,
                get(),
                Some("{id}")
            ),
        ]
    );
}

#[test]
fn joins_a_group_types_prefix_to_the_routes_mapped_in_types_nested_in_it() {
    let facts = Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Api", "Catalog", 3),
                    declared(SymbolKind::Member, "Acme.Api.Catalog", "Path", 4),
                    declared(SymbolKind::Type, "Acme.Api.Catalog", "Books", 6),
                    declared(SymbolKind::Member, "Acme.Api.Catalog.Books", "Map", 8),
                ],
                relations: vec![implementing("Acme.Api.Catalog", "IArea")],
                strings: vec![
                    prefix("Acme.Api.Catalog", "Path", constant("catalog"), 4),
                    map_get("Acme.Api.Catalog.Books.Map", constant("books"), 9),
                ],
                ..file("Catalog.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api", "CatalogNotes", 3),
                    declared(SymbolKind::Member, "Acme.Api.CatalogNotes", "Map", 5),
                ],
                strings: vec![map_get("Acme.Api.CatalogNotes.Map", constant("notes"), 6)],
                ..file("CatalogNotes.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api", "Shelf", 3),
                    declared(SymbolKind::Member, "Acme.Api.Shelf", "Path", 4),
                    declared(SymbolKind::Type, "Acme.Api.Shelf", "Rows", 6),
                    declared(SymbolKind::Member, "Acme.Api.Shelf.Rows", "Map", 8),
                ],
                relations: vec![implementing("Acme.Api.Shelf", "IArea")],
                strings: vec![
                    prefix("Acme.Api.Shelf", "Path", Value::Unknown, 4),
                    map_get("Acme.Api.Shelf.Rows.Map", constant("rows"), 9),
                ],
                ..file("Shelf.cs")
            },
        ],
        ..Facts::default()
    };

    assert_eq!(
        read(
            &facts,
            &json!({
                "kind": "httpRoute",
                "calls": [{ "name": "MapGet", "method": "GET", "argument": 0 }],
                "groupTypes": [{ "implements": "IArea", "member": "Path", "joins": "nested" }]
            })
        ),
        vec![
            route(
                "Catalog.cs",
                "Acme.Api.Catalog.Books.Map",
                9,
                get(),
                Some("catalog/books")
            ),
            route("CatalogNotes.cs", "Acme.Api.CatalogNotes.Map", 6, get(), Some("notes")),
            route("Shelf.cs", "Acme.Api.Shelf.Rows.Map", 9, get(), None),
        ]
    );
}

#[test]
fn joins_the_prefixes_of_the_group_calls_along_the_receiver_chain_outermost_first() {
    let chained = |version: Value, line: u32| {
        string(
            "Acme.Api.Routes.Map",
            constant("/{id}"),
            Site::Argument(Argument {
                call: unresolved("MapGet", &[]),
                position: Position::Index(0),
                receiver: Some(on(
                    "MapGroup",
                    vec![given(0, constant("/items"))],
                    Some(on(
                        "WithOpenApi",
                        Vec::new(),
                        Some(on("MapGroup", vec![given(0, version)], None)),
                    )),
                )),
            }),
            line,
        )
    };
    let facts = Facts {
        files: vec![File {
            declarations: vec![
                top_type("Acme.Api", "Routes", 2),
                declared(SymbolKind::Member, "Acme.Api.Routes", "Map", 4),
            ],
            strings: vec![chained(constant("/v1"), 6), chained(Value::Unknown, 7)],
            ..file("Routes.cs")
        }],
        ..Facts::default()
    };

    assert_eq!(
        read(
            &facts,
            &json!({
                "kind": "httpRoute",
                "calls": [{ "name": "MapGet", "method": "GET", "argument": 0 }],
                "groupCalls": [{ "name": "MapGroup", "argument": 0 }]
            })
        ),
        vec![
            route("Routes.cs", "Acme.Api.Routes.Map", 6, get(), Some("v1/items/{id}")),
            route("Routes.cs", "Acme.Api.Routes.Map", 7, get(), None),
        ]
    );
}

#[test]
fn maps_a_methods_attribute_under_its_types_attribute_and_none_for_the_type_itself() {
    let facts = Facts {
        files: vec![File {
            declarations: vec![
                top_type("Acme.Web", "ItemsController", 4),
                declared(SymbolKind::Member, "Acme.Web.ItemsController", "Get", 8),
                declared(SymbolKind::Member, "Acme.Web.ItemsController", "List", 12),
            ],
            strings: vec![
                string("Acme.Web.ItemsController", constant("api/items"), attribute("Route"), 3),
                string(
                    "Acme.Web.ItemsController.Get",
                    constant("{id}"),
                    attribute("HttpGet"),
                    7,
                ),
                string("Acme.Web.ItemsController.List", constant("all"), attribute("Route"), 11),
            ],
            ..file("ItemsController.cs")
        }],
        ..Facts::default()
    };

    assert_eq!(
        read(
            &facts,
            &json!({
                "kind": "httpRoute",
                "attributes": [
                    { "name": "HttpGet", "method": "GET", "argument": 0 },
                    { "name": "Route", "argument": 0 }
                ],
                "groupAttributes": [{ "name": "Route", "argument": 0 }]
            })
        ),
        vec![
            route(
                "ItemsController.cs",
                "Acme.Web.ItemsController.Get",
                7,
                get(),
                Some("api/items/{id}")
            ),
            route(
                "ItemsController.cs",
                "Acme.Web.ItemsController.List",
                11,
                Method::Any,
                Some("api/items/all")
            ),
        ]
    );
}
```

```rust path=src/linking/calls/tests.rs
//! The call ends each source of request paths makes (yak-graph spec RULE-3, FACT-2, TEST-3).

use serde_json::{Value as Json, json};

use super::ends;
use crate::facts::{Facts, File, Site, StringUse, SymbolKind, Value};
use crate::hand_off::rules::{Kind, Method};
use crate::linking::paths::form;
use crate::linking::sample::{
    argument, constant, declared, export, file, place, project, rule, string, template, top_type, unresolved,
};
use crate::linking::{End, EndKind, Index};

/// The call ends the rule written makes of the facts of the project `acme/web`.
fn read(facts: &Facts, written: &Json) -> Vec<End> {
    let Kind::Call(call) = rule(written).kind else {
        panic!("the rule is a call rule");
    };
    let project = project("acme/web", &[], facts);

    ends(&Index::new(&project), &call)
}

/// A call end of `acme/web`, with its path as written, or none.
fn call(file: &str, symbol: &str, line: u32, method: Method, path: Option<&str>) -> End {
    End {
        place: place("acme/web", file, Some(symbol), line),
        kind: EndKind::Call {
            method,
            path: path.and_then(|written| form(&constant(written))),
        },
    }
}

/// A value of the symbol it is in, by its name.
fn value(within: &str, name: &str, value: Value, line: u32) -> StringUse {
    string(within, value, Site::Declared(name.to_owned()), line)
}

#[test]
fn takes_the_string_values_of_an_exports_object_with_any_method() {
    let facts = Facts {
        files: vec![File {
            declarations: vec![export("Uri", 1), export("Labels", 9)],
            strings: vec![
                value("Uri", "items.byId", constant("items/{0}"), 3),
                value("Uri", "items.list", constant("/items"), 4),
                value("Uri", "items.found", Value::Unknown, 5),
                value("Labels", "save", constant("Save"), 10),
            ],
            ..file("src/api/uri.ts")
        }],
        ..Facts::default()
    };

    assert_eq!(
        read(&facts, &json!({ "kind": "httpCall", "exports": [{ "name": "Uri" }] })),
        vec![
            call("src/api/uri.ts", "Uri", 3, Method::Any, Some("items/{0}")),
            call("src/api/uri.ts", "Uri", 4, Method::Any, Some("items")),
        ]
    );
}

#[test]
fn takes_the_string_values_of_a_types_members_with_the_rules_method() {
    let facts = Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Client", "Routes", 3),
                    declared(SymbolKind::Member, "Acme.Client.Routes", "Items", 5),
                ],
                strings: vec![value("Acme.Client.Routes.Items", "Items", constant("api/items"), 5)],
                ..file("Client/Routes.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Client", "Labels", 3),
                    declared(SymbolKind::Member, "Acme.Client.Labels", "Items", 5),
                ],
                strings: vec![value("Acme.Client.Labels.Items", "Items", constant("Items"), 5)],
                ..file("Client/Labels.cs")
            },
        ],
        ..Facts::default()
    };

    assert_eq!(
        read(
            &facts,
            &json!({ "kind": "httpCall", "types": [{ "name": "Routes", "method": "GET" }] })
        ),
        vec![call(
            "Client/Routes.cs",
            "Acme.Client.Routes.Items",
            5,
            Method::Named("GET".to_owned()),
            Some("api/items")
        )]
    );
}

#[test]
fn takes_the_constants_of_the_files_a_glob_matches() {
    let facts = Facts {
        files: vec![
            File {
                declarations: vec![export("ORDERS", 1)],
                strings: vec![value("ORDERS", "ORDERS", constant("/orders"), 1)],
                ..file("src/routes/orders.ts")
            },
            File {
                declarations: vec![export("TITLE", 1)],
                strings: vec![value("TITLE", "TITLE", constant("Orders"), 1)],
                ..file("src/labels.ts")
            },
        ],
        ..Facts::default()
    };

    assert_eq!(
        read(
            &facts,
            &json!({ "kind": "httpCall", "files": [{ "glob": "src/routes/*.ts", "method": "POST" }] })
        ),
        vec![call(
            "src/routes/orders.ts",
            "ORDERS",
            1,
            Method::Named("POST".to_owned()),
            Some("orders")
        )]
    );
}

#[test]
fn takes_a_calls_argument_and_marks_one_that_is_not_a_constant_unknown() {
    let get = || argument(unresolved("get", &[]), 0);
    let facts = Facts {
        files: vec![File {
            strings: vec![
                string("loadItem", constant("/items"), get(), 4),
                string("loadItem", template(&[Some("items/"), None]), get(), 5),
                string("loadItem", Value::Unknown, get(), 6),
                string("loadItem", template(&[None]), get(), 7),
                string("loadItem", constant("json"), argument(unresolved("get", &[]), 1), 8),
            ],
            ..file("src/client.ts")
        }],
        ..Facts::default()
    };
    let get = || Method::Named("GET".to_owned());

    assert_eq!(
        read(
            &facts,
            &json!({ "kind": "httpCall", "calls": [{ "name": "get", "method": "GET", "argument": 0 }] })
        ),
        vec![
            call("src/client.ts", "loadItem", 4, get(), Some("items")),
            call("src/client.ts", "loadItem", 5, get(), Some("items/{id}")),
            call("src/client.ts", "loadItem", 6, get(), None),
            call("src/client.ts", "loadItem", 7, get(), None),
        ]
    );
}
```

```rust path=src/linking/tests.rs
//! The links the core makes between ends, and what it says of an end that matched nothing (yak-graph
//! spec LINK-2, LINK-3, LINK-5, LINK-6, RULE-7, TEST-3).

use serde_json::json;

use super::paths::{Path, form};
use super::sample::{argument, constant, declared, file, place, project, rule, string, top_type, unresolved};
use super::{End, EndKind, Graph, Link, LinkKind, Place, Project, State, Unmatched, link};
use crate::facts::{Facts, File, SymbolKind, Value};
use crate::hand_off::rules::{Method, Rule};
use crate::hand_off::store::Supply;

/// The rule of an API that maps GET and DELETE routes.
fn api_rules() -> Vec<Rule> {
    vec![rule(&json!({
        "kind": "httpRoute",
        "calls": [
            { "name": "MapGet", "method": "GET", "argument": 0 },
            { "name": "MapDelete", "method": "DELETE", "argument": 0 }
        ]
    }))]
}

/// The rule of a front end that sends a request with any method, or a POST.
fn web_rules() -> Vec<Rule> {
    vec![rule(&json!({
        "kind": "httpCall",
        "calls": [{ "name": "request", "argument": 0 }, { "name": "post", "method": "POST", "argument": 0 }]
    }))]
}

/// An API whose one endpoint maps each route given: the call that maps it, its template and its line.
fn api(routes: &[(&str, &str, u32)]) -> Facts {
    Facts {
        files: vec![File {
            declarations: vec![
                top_type("Acme.Api", "Endpoints", 3),
                declared(SymbolKind::Member, "Acme.Api.Endpoints", "Map", 5),
            ],
            strings: routes
                .iter()
                .map(|(call, template, line)| {
                    string(
                        "Acme.Api.Endpoints.Map",
                        constant(template),
                        argument(unresolved(call, &[]), 0),
                        *line,
                    )
                })
                .collect(),
            ..file("Endpoints.cs")
        }],
        ..Facts::default()
    }
}

/// A front end whose `client` export sends each request given: the call, its path and its line.
fn web(calls: Vec<(&str, Value, u32)>) -> Facts {
    Facts {
        files: vec![File {
            strings: calls
                .into_iter()
                .map(|(call, path, line)| string("client", path, argument(unresolved(call, &[]), 0), line))
                .collect(),
            ..file("src/client.ts")
        }],
        ..Facts::default()
    }
}

/// The place of a route an API maps.
fn route_at(project: &str, line: u32) -> Place {
    place(project, "Endpoints.cs", Some("Acme.Api.Endpoints.Map"), line)
}

/// The place of a request the front end sends.
fn call_at(line: u32) -> Place {
    place("acme/web", "src/client.ts", Some("client"), line)
}

/// A path in the form it is compared in.
fn path(written: &str) -> Option<Path> {
    form(&constant(written))
}

/// The method of the name given.
fn method(name: &str) -> Method {
    Method::Named(name.to_owned())
}

/// A link of the kind given, exact.
fn exact(from: Place, to: Place, kind: LinkKind) -> Link {
    Link {
        from,
        to,
        kind,
        state: State::Exact,
    }
}

/// A link of the kind given, ambiguous among the other places given.
fn ambiguous(from: Place, to: Place, kind: LinkKind, others: Vec<Place>) -> Link {
    Link {
        from,
        to,
        kind,
        state: State::Ambiguous { others },
    }
}

#[test]
fn links_a_call_to_every_route_of_its_path_in_one_project_exactly() {
    let (api_rules, web_rules) = (api_rules(), web_rules());
    let api = api(&[("MapGet", "items/{id}", 6), ("MapDelete", "/items/{id:int}", 7)]);
    let web = web(vec![("request", constant("https://api.example.com/Items/{0}"), 3)]);

    // The projects are given out of the order of their ids, which is the order they are taken in.
    let graph = link(&[
        project("acme/web", &web_rules, &web),
        project("acme/api", &api_rules, &api),
    ]);

    assert_eq!(
        graph,
        Graph {
            ends: vec![
                End {
                    place: route_at("acme/api", 6),
                    kind: EndKind::Route {
                        method: method("GET"),
                        path: path("items/{id}"),
                    },
                },
                End {
                    place: route_at("acme/api", 7),
                    kind: EndKind::Route {
                        method: method("DELETE"),
                        path: path("items/{id}"),
                    },
                },
                End {
                    place: call_at(3),
                    kind: EndKind::Call {
                        method: Method::Any,
                        path: path("items/{id}"),
                    },
                },
            ],
            links: vec![
                exact(call_at(3), route_at("acme/api", 6), LinkKind::Http),
                exact(call_at(3), route_at("acme/api", 7), LinkKind::Http),
            ],
            unmatched: Vec::new(),
        }
    );
}

#[test]
fn marks_a_call_ambiguous_when_its_route_is_in_two_projects() {
    let (api_rules, web_rules) = (api_rules(), web_rules());
    let (first, next) = (api(&[("MapGet", "items/{id}", 6)]), api(&[("MapGet", "items/{id}", 6)]));
    let web = web(vec![("request", constant("items/{0}"), 3)]);
    let graph = link(&[
        project("acme/api", &api_rules, &first),
        project("acme/api-next", &api_rules, &next),
        project("acme/web", &web_rules, &web),
    ]);

    assert_eq!(
        graph.links,
        vec![
            ambiguous(
                call_at(3),
                route_at("acme/api", 6),
                LinkKind::Http,
                vec![route_at("acme/api-next", 6)]
            ),
            ambiguous(
                call_at(3),
                route_at("acme/api-next", 6),
                LinkKind::Http,
                vec![route_at("acme/api", 6)]
            ),
        ]
    );
}

#[test]
fn marks_a_call_ambiguous_when_one_project_maps_its_method_and_path_twice() {
    let (api_rules, web_rules) = (api_rules(), web_rules());
    let api = api(&[("MapGet", "items/{id}", 6), ("MapGet", "/Items/{itemId}", 9)]);
    let web = web(vec![("request", constant("items/{0}"), 3)]);
    let graph = link(&[
        project("acme/api", &api_rules, &api),
        project("acme/web", &web_rules, &web),
    ]);

    assert_eq!(
        graph.links,
        vec![
            ambiguous(
                call_at(3),
                route_at("acme/api", 6),
                LinkKind::Http,
                vec![route_at("acme/api", 9)]
            ),
            ambiguous(
                call_at(3),
                route_at("acme/api", 9),
                LinkKind::Http,
                vec![route_at("acme/api", 6)]
            ),
        ]
    );
}

#[test]
fn lists_a_call_that_matched_nothing_apart_and_links_none_made_at_run_time() {
    let (api_rules, web_rules) = (api_rules(), web_rules());
    let api = api(&[("MapGet", "items/{id}", 6)]);
    let web = web(vec![
        ("post", constant("items/{0}"), 3),
        ("request", Value::Unknown, 4),
        ("request", constant("orders"), 5),
    ]);
    let graph = link(&[
        project("acme/api", &api_rules, &api),
        project("acme/web", &web_rules, &web),
    ]);

    assert_eq!(graph.links, Vec::new());
    assert!(graph.ends.contains(&End {
        place: call_at(4),
        kind: EndKind::Call {
            method: Method::Any,
            path: None,
        },
    }));
    assert_eq!(
        graph.unmatched,
        vec![
            Unmatched {
                end: End {
                    place: call_at(3),
                    kind: EndKind::Call {
                        method: method("POST"),
                        path: path("items/{id}"),
                    },
                },
                unknown: Vec::new(),
            },
            Unmatched {
                end: End {
                    place: call_at(5),
                    kind: EndKind::Call {
                        method: Method::Any,
                        path: path("orders"),
                    },
                },
                unknown: Vec::new(),
            },
        ]
    );
}

#[test]
fn marks_a_call_that_matched_nothing_unknown_when_a_project_whose_routes_went_unread_could_hold_it() {
    let (api_rules, web_rules) = (api_rules(), web_rules());
    let api = api(&[]);
    let data = Facts::default();
    let web = web(vec![("request", constant("items/{0}"), 3)]);
    let graph = link(&[
        Project {
            id: "acme/api",
            rules: &api_rules,
            facts: &api,
            unread: &[Supply::Route, Supply::Package],
        },
        Project {
            id: "acme/data",
            rules: &[],
            facts: &data,
            unread: &[Supply::Procedure],
        },
        project("acme/web", &web_rules, &web),
    ]);

    assert_eq!(
        graph.unmatched,
        vec![Unmatched {
            end: End {
                place: call_at(3),
                kind: EndKind::Call {
                    method: Method::Any,
                    path: path("items/{id}"),
                },
            },
            unknown: vec!["acme/api".to_owned()],
        }]
    );
}

#[test]
fn applies_a_rule_only_to_the_projects_it_is_listed_under() {
    let api_rules = api_rules();
    let (listed, other) = (api(&[("MapGet", "items/{id}", 6)]), api(&[("MapGet", "items/{id}", 6)]));
    let graph = link(&[
        project("acme/api", &api_rules, &listed),
        project("acme/other", &[], &other),
    ]);

    assert_eq!(
        graph.ends,
        vec![End {
            place: route_at("acme/api", 6),
            kind: EndKind::Route {
                method: method("GET"),
                path: path("items/{id}"),
            },
        }]
    );
}
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --bins -- linking::routes:: linking::calls:: linking::tests:: 2>&1 | grep -q "test result: ok. [1-9]"
```

Expected: exit 1. No module declares the tests yet, so none runs.

- [ ] **Step 3: Write the code**

```rust edit path=src/linking.rs
<<<<<<< find
mod names;
mod paths;
#[cfg(test)]
mod sample;

use std::collections::BTreeMap;

use crate::facts::{Declaration, Facts, File, SymbolKind};
use crate::hand_off::rules::Rule;
use crate::hand_off::store::Supply;
=======
mod calls;
mod names;
mod paths;
mod routes;
#[cfg(test)]
mod sample;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use paths::Path;

use crate::facts::{Declaration, Facts, File, SymbolKind};
use crate::hand_off::rules::{Kind, Method, Rule};
use crate::hand_off::store::Supply;
>>>>>>> replace
<<<<<<< find
    /// The symbol's full name.
    pub symbol: Option<String>,
    /// The line.
    pub line: u32,
}
=======
    /// The symbol's full name.
    pub symbol: Option<String>,
    /// The line.
    pub line: u32,
}

/// A link end: a fact a rule gave a link meaning, at its place.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct End {
    /// Where it is.
    pub place: Place,
    /// What it means.
    pub kind: EndKind,
}

/// What a link end means.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EndKind {
    /// An HTTP route (yak-graph spec RULE-2).
    Route {
        /// The method it answers, or any.
        method: Method,
        /// Its path, with every prefix it is mapped under, or nothing when a part of it is not a
        /// constant.
        path: Option<Path>,
    },
    /// An HTTP call (yak-graph spec RULE-3).
    Call {
        /// The method it sends, or any.
        method: Method,
        /// Its path, or nothing when it is not a constant: a call made at run time.
        path: Option<Path>,
    },
}

/// A link the core made: from the place that depends to the place it depends on.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Link {
    /// The place that depends.
    pub from: Place,
    /// The place it depends on.
    pub to: Place,
    /// What made the link.
    pub kind: LinkKind,
    /// Whether it is the one match, or one of several.
    pub state: State,
}

/// What made a link.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LinkKind {
    /// An HTTP call matched to a route (yak-graph spec LINK-2).
    Http,
}

/// Whether a link is the one match, or one of several (yak-graph spec LINK-5).
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    /// Every match is in one target.
    Exact,
    /// The matches lie in more than one target, and none is chosen.
    Ambiguous {
        /// The other candidates.
        others: Vec<Place>,
    },
}

/// An end with a constant path or name that matched nothing (yak-graph spec LINK-5, LINK-6).
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unmatched {
    /// The end.
    pub end: End,
    /// The projects that could hold its match, whose files that supply it were not read; with none, it
    /// matches nothing.
    pub unknown: Vec<String>,
}

/// What the rules made of every project's facts, and what was matched.
#[derive(Debug, PartialEq)]
pub struct Graph {
    /// Every link end, in the order of their places.
    pub ends: Vec<End>,
    /// Every link the core made, in the order of their places.
    pub links: Vec<Link>,
    /// The ends with a constant path or name that matched nothing.
    pub unmatched: Vec<Unmatched>,
}

/// Makes the link ends of each project's facts by the rules listed under it, and matches the ends into
/// links.
pub fn link(projects: &[Project<'_>]) -> Graph {
    let mut ordered: Vec<&Project<'_>> = projects.iter().collect();

    // Projects are taken in the order of their ids, so the same projects always give the same links
    // (yak-graph spec CMD-4).
    ordered.sort_by_key(|project| project.id);

    let indexes: Vec<Index<'_>> = ordered.iter().map(|project| Index::new(project)).collect();
    let mut ends = Vec::new();
    let mut links = Vec::new();

    for index in &indexes {
        // A rule applies to the facts of the projects it is listed under, and to no others (yak-graph
        // spec RULE-7).
        for rule in index.project.rules {
            match &rule.kind {
                Kind::Route(route) => ends.extend(routes::ends(index, route)),
                Kind::Call(call) => ends.extend(calls::ends(index, call)),
                Kind::Dispatch(_) | Kind::Procedure(_) => {}
            }
        }
    }

    ends.sort();
    ends.dedup();

    let (http, unmatched) = http_calls(&ends);

    links.extend(http);
    links.sort();
    links.dedup();

    let mut unmatched: Vec<Unmatched> = unmatched.into_iter().map(|end| judged(end, &ordered)).collect();

    unmatched.sort();
    unmatched.dedup();

    Graph { ends, links, unmatched }
}

/// Matches each call end with a path to every route end of the same path whose method agrees, and
/// gives the call ends that matched none (yak-graph spec LINK-2, LINK-5).
fn http_calls(ends: &[End]) -> (Vec<Link>, Vec<End>) {
    let routes: Vec<(&Place, &Method, &Path)> = ends
        .iter()
        .filter_map(|end| {
            if let EndKind::Route {
                method,
                path: Some(path),
            } = &end.kind
            {
                Some((&end.place, method, path))
            } else {
                None
            }
        })
        .collect();
    let mut links = Vec::new();
    let mut unmatched = Vec::new();

    for end in ends {
        let EndKind::Call {
            method,
            path: Some(path),
        } = &end.kind
        else {
            continue;
        };
        let matched: Vec<&(&Place, &Method, &Path)> = routes
            .iter()
            .filter(|(_, route, at)| agree(method, route) && *at == path)
            .collect();

        if matched.is_empty() {
            unmatched.push(end.clone());
            continue;
        }

        // Two routes of one project whose methods agree are one method and path declared twice.
        let twice = matched.iter().enumerate().any(|(position, (place, route, _))| {
            matched[position + 1..]
                .iter()
                .any(|(other, again, _)| other.project == place.project && agree(route, again))
        });
        let targets: Vec<(Place, LinkKind)> = matched
            .iter()
            .map(|(place, _, _)| ((*place).clone(), LinkKind::Http))
            .collect();
        let ambiguous = twice || projects(targets.iter().map(|(place, _)| place)) > 1;

        links.extend(linked(&end.place, targets, ambiguous));
    }

    (links, unmatched)
}

/// Whether two methods agree: they are the same, or either is any.
fn agree(one: &Method, other: &Method) -> bool {
    matches!(one, Method::Any) || matches!(other, Method::Any) || one == other
}

/// A link from a place to each target, each naming the others when the match is ambiguous.
fn linked(from: &Place, targets: Vec<(Place, LinkKind)>, ambiguous: bool) -> Vec<Link> {
    let places: Vec<Place> = targets.iter().map(|(place, _)| place.clone()).collect();

    targets
        .into_iter()
        .map(|(to, kind)| {
            let state = if ambiguous {
                State::Ambiguous {
                    others: places.iter().filter(|other| **other != to).cloned().collect(),
                }
            } else {
                State::Exact
            };

            Link {
                from: from.clone(),
                to,
                kind,
                state,
            }
        })
        .collect()
}

/// How many projects the places lie in.
fn projects<'p>(places: impl IntoIterator<Item = &'p Place>) -> usize {
    places
        .into_iter()
        .map(|place| place.project.as_str())
        .collect::<BTreeSet<_>>()
        .len()
}

/// An end that matched nothing, with the projects that could hold its match but whose files that supply
/// its kind of match were not read (yak-graph spec LINK-6).
fn judged(end: End, projects: &[&Project<'_>]) -> Unmatched {
    let supply = match &end.kind {
        EndKind::Call { .. } => Some(Supply::Route),
        EndKind::Route { .. } => None,
    };
    // A dependency is matched only in other projects, so its own project never holds its match.
    let own = matches!(end.kind, EndKind::Dependency { .. }).then_some(end.place.project.as_str());
    let unknown = projects
        .iter()
        .filter(|project| Some(project.id) != own)
        .filter(|project| supply.is_some_and(|supply| project.unread.contains(&supply)))
        .map(|project| project.id.to_owned())
        .collect();

    Unmatched { end, unknown }
}
>>>>>>> replace
```

```rust path=src/linking/routes.rs
//! The route ends an HTTP route rule makes: each string the rule says is a route template, with the
//! prefixes of the groups it is mapped under, outermost first: a group type's, then each group call's
//! along the receiver chain from the outermost call in, or an attribute's on the type before one on the
//! method (yak-graph spec RULE-2).
//!
//! A route whose template or one of whose prefixes is not a constant, whose group type's prefix cannot
//! be read, or whose group call does not give the argument the rule names, is an end with no path,
//! which matches nothing.

#[cfg(test)]
mod tests;

use super::names::names;
use super::paths::joined;
use super::{End, EndKind, Index};
use crate::facts::{Receiver, Site, SymbolKind, Value};
use crate::hand_off::rules::{self, GroupType, Joins, Route};

/// A type that supplies a prefix to the routes it groups.
struct Group<'a> {
    /// The group type's full name.
    name: String,
    /// Which routes its prefix joins.
    joins: &'a Joins,
    /// Its prefix, or nothing when the member that holds it has no constant value.
    prefix: Option<&'a Value>,
}

/// The route ends the rule makes of the project's facts.
pub fn ends(index: &Index<'_>, rule: &Route) -> Vec<End> {
    let groups = groups(index, &rule.group_types);
    let mut ends = Vec::new();

    for file in index.files() {
        for string in &file.strings {
            if matches!(string.value, Value::Unknown) {
                continue;
            }

            let within = string.within.as_deref();
            let owner = within.and_then(|symbol| index.type_of(symbol));
            let on_method = within
                .and_then(|symbol| index.declaration(symbol))
                .is_some_and(|declaration| declaration.kind != SymbolKind::Type);
            let (mapped, inner) = match &string.site {
                Site::Argument(argument) => (
                    rule.calls
                        .iter()
                        .find(|mapped| names(&mapped.name, &argument.call) && mapped.argument == argument.position),
                    called(&rule.group_calls, argument.receiver.as_deref()),
                ),
                // An attribute on a method maps a route; one on a type only supplies a prefix.
                Site::Attribute { name, position } if on_method => (
                    rule.attributes
                        .iter()
                        .find(|mapped| names(&mapped.name, name) && mapped.argument == *position),
                    Some(
                        owner
                            .as_deref()
                            .map_or_else(Vec::new, |owner| attributed(index, &rule.group_attributes, owner)),
                    ),
                ),
                _ => continue,
            };
            let Some(mapped) = mapped else {
                continue;
            };
            let outer = owner
                .as_deref()
                .map_or_else(|| Some(Vec::new()), |owner| grouped(index, &groups, owner));
            let path = outer
                .zip(inner)
                .and_then(|(outer, inner)| joined(outer.into_iter().chain(inner).chain([&string.value])));

            ends.push(End {
                place: index.place(&file.path, within, string.line),
                kind: EndKind::Route {
                    method: mapped.method.clone(),
                    path,
                },
            });
        }
    }

    ends
}

/// The types that supply a prefix: each type that implements or extends a group type rule's type, with
/// the value of its member the rule names, outermost first.
fn groups<'a>(index: &Index<'a>, group_types: &'a [GroupType]) -> Vec<Group<'a>> {
    let mut groups = Vec::new();

    for group_type in group_types {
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
fn called<'a>(group_calls: &[rules::Argument], receiver: Option<&'a Receiver>) -> Option<Vec<&'a Value>> {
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

/// The prefixes the attributes on a type supply to the routes of its methods.
fn attributed<'a>(index: &Index<'a>, group_attributes: &[rules::Argument], owner: &str) -> Vec<&'a Value> {
    index
        .files()
        .iter()
        .flat_map(|file| &file.strings)
        .filter(|string| {
            string.within.as_deref() == Some(owner)
                && matches!(&string.site, Site::Attribute { name, position } if group_attributes
                    .iter()
                    .any(|attribute| names(&attribute.name, name) && attribute.argument == *position))
        })
        .map(|string| &string.value)
        .collect()
}
```

```rust path=src/linking/calls.rs
//! The call ends an HTTP call rule makes: the string values of an export's object, of a type's members
//! and of the constants in some files, and the strings passed to some calls, each a request path with
//! the HTTP method the rule gives it, or any (yak-graph spec RULE-3).
//!
//! A path passed to a call that is not a constant, or a template that could be any path, gives a call
//! end with no path: a call made at run time, which matches nothing. A value an export, a type or a file
//! holds that is not a constant gives no end.

#[cfg(test)]
mod tests;

use super::names::{declares, names};
use super::paths::form;
use super::{End, EndKind, Index};
use crate::facts::{Site, Value};
use crate::glob::Glob;
use crate::hand_off::rules::{Call, Method};

/// The call ends the rule makes of the project's facts.
pub fn ends(index: &Index<'_>, rule: &Call) -> Vec<End> {
    // A rule's globs were checked when the hand-off file was read (yak-graph spec HO-3).
    let globs: Vec<(Glob, &Method)> = rule
        .files
        .iter()
        .filter_map(|files| Glob::new(&files.glob).ok().map(|glob| (glob, &files.method)))
        .collect();
    let mut ends = Vec::new();

    for file in index.files() {
        for string in &file.strings {
            let method = match &string.site {
                Site::Argument(argument) => rule
                    .calls
                    .iter()
                    .find(|mapped| names(&mapped.name, &argument.call) && mapped.argument == argument.position)
                    .map(|mapped| &mapped.method),
                Site::Declared(_) if !matches!(string.value, Value::Unknown) => {
                    held(index, rule, &globs, &file.path, string.within.as_deref())
                }
                Site::Attribute { .. } | Site::Assigned(_) | Site::Declared(_) => None,
            };

            if let Some(method) = method {
                ends.push(End {
                    place: index.place(&file.path, string.within.as_deref(), string.line),
                    kind: EndKind::Call {
                        method: method.clone(),
                        path: form(&string.value),
                    },
                });
            }
        }
    }

    ends
}

/// The method of a value the rule says is a path: one an export's object holds, a type's member's, or
/// a constant's in a file a glob matches.
fn held<'r>(
    index: &Index<'_>,
    rule: &'r Call,
    globs: &[(Glob, &'r Method)],
    path: &str,
    within: Option<&str>,
) -> Option<&'r Method> {
    let holder = within.and_then(|symbol| index.declaration(symbol));
    let owner = within
        .and_then(|symbol| index.type_of(symbol))
        .and_then(|owner| index.declaration(&owner));

    rule.exports
        .iter()
        .find(|export| holder.is_some_and(|holder| declares(&export.name, holder)))
        .or_else(|| {
            rule.types
                .iter()
                .find(|valued| owner.is_some_and(|owner| declares(&valued.name, owner)))
        })
        .map(|valued| &valued.method)
        .or_else(|| {
            globs
                .iter()
                .find(|(glob, _)| glob.matches(path))
                .map(|(_, method)| *method)
        })
}
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --bins -- linking::routes:: linking::calls:: linking::tests::
```

Expected: the four tests in `linking::routes::tests`, the four in `linking::calls::tests` and the six
in `linking::tests` pass.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo test --release --locked
git add src/linking.rs src/linking
git commit -m "feat(graph): link HTTP calls to the routes they reach"
```

Expected: `yak stack format` changes nothing or only formatting, which is committed with the work;
`yak stack check` reports no problem in the files committed; the commit is made on
`feat/yak-graph-core`.

### Task 4: Procedure calls, procedures and a mediator's dispatch

**Implements:** RULE-4, RULE-5, LINK-3, LINK-5, LINK-6, TEST-3

**Test:** `cargo test --release --locked --bins -- linking::procedures:: linking::dispatch:: linking::tests:: 2>&1 | grep -q "test result: ok. [1-9]"`

**Files:**
- Create: `src/linking/procedures.rs`, `src/linking/procedures/tests.rs`, `src/linking/dispatch.rs`,
  `src/linking/dispatch/tests.rs`
- Modify: `src/linking.rs`, `src/linking/tests.rs`

**Interfaces:**
- Consumes: `linking::{Index, End, EndKind, Link, LinkKind, State, linked, projects}`;
  `linking::names::names`; `hand_off::rules::{Procedure, Dispatch, Name}`.
- Produces: `EndKind::{ProcedureCall, Procedure}`, `LinkKind::{Dispatch, Procedure}`;
  `linking::procedures::{ObjectName, ends, declared}`, with `ObjectName::parse`;
  `linking::dispatch::links`.

- [ ] **Step 1: Write the failing tests**

```rust path=src/linking/procedures/tests.rs
//! The procedure-call ends each form of a procedure rule makes, and the procedures a script declares
//! (yak-graph spec RULE-5, SQL-2, TEST-3).

use serde_json::{Value as Json, json};

use super::{ObjectName, declared as procedures, ends};
use crate::facts::{Declaration, Facts, File, Reference, Site, SymbolKind, Value};
use crate::hand_off::rules::Kind;
use crate::linking::sample::{
    argument, constant, declared, file, place, procedure, project, rule, string, template, top_type, unresolved,
};
use crate::linking::{End, EndKind, Index};

/// The procedure-call ends the rule written makes of the repository below.
fn read(written: &Json) -> Vec<End> {
    let Kind::Procedure(rule) = rule(written).kind else {
        panic!("the rule is a procedure rule");
    };
    let facts = repository();
    let project = project("acme/data", &[], &facts);

    ends(&Index::new(&project), &rule)
}

/// A repository whose methods name procedures in each way a rule may read.
fn repository() -> Facts {
    let method = |name: &str| format!("Acme.Data.ItemRepository.{name}");
    let marker = |name: &str, line: u32| Reference {
        within: Some(method(name)),
        to: unresolved("CommandType.StoredProcedure", &["System", "System.Data"]),
        call: None,
        line,
    };
    let run = |value: Value, line: u32| {
        string(
            &method("Run"),
            value,
            argument(unresolved("ExecuteProcedure", &[]), 0),
            line,
        )
    };

    Facts {
        files: vec![File {
            declarations: vec![
                top_type("Acme.Data", "ItemRepository", 5),
                declared(SymbolKind::Member, "Acme.Data.ItemRepository", "Get", 8),
                declared(SymbolKind::Member, "Acme.Data.ItemRepository", "Find", 15),
                declared(SymbolKind::Member, "Acme.Data.ItemRepository", "Save", 22),
                declared(SymbolKind::Member, "Acme.Data.ItemRepository", "Run", 30),
            ],
            references: vec![marker("Get", 10), marker("Save", 24)],
            strings: vec![
                string(
                    &method("Get"),
                    constant("[bp].[get_item]"),
                    Site::Assigned("CommandText".to_owned()),
                    9,
                ),
                string(
                    &method("Get"),
                    constant("@id"),
                    argument(unresolved("AddParameter", &[]), 0),
                    11,
                ),
                string(
                    &method("Find"),
                    constant("bp.find_item"),
                    Site::Assigned("CommandText".to_owned()),
                    16,
                ),
                string(
                    &method("Save"),
                    constant("bp.save_item"),
                    argument(unresolved("QueryAsync", &[]), 0),
                    23,
                ),
                string(
                    &method("Save"),
                    constant("Saved an item"),
                    argument(unresolved("Log", &[]), 0),
                    25,
                ),
                run(constant("bp.run_job"), 31),
                run(Value::Unknown, 32),
                run(template(&[Some("bp."), None]), 33),
                run(constant("SELECT * FROM items"), 34),
            ],
            ..file("Data/ItemRepository.cs")
        }],
        ..Facts::default()
    }
}

/// A procedure-call end of the repository, with the procedure's schema and name, or none.
fn call(method: &str, line: u32, name: Option<(&str, &str)>) -> End {
    End {
        place: place(
            "acme/data",
            "Data/ItemRepository.cs",
            Some(&format!("Acme.Data.ItemRepository.{method}")),
            line,
        ),
        kind: EndKind::ProcedureCall {
            name: name.map(|(schema, name)| ObjectName {
                schema: schema.to_owned(),
                name: name.to_owned(),
            }),
        },
    }
}

#[test]
fn reads_a_name_shaped_like_a_schema_objects_without_brackets_and_in_lower_case() {
    let named = |schema: &str, name: &str| {
        Some(ObjectName {
            schema: schema.to_owned(),
            name: name.to_owned(),
        })
    };

    assert_eq!(ObjectName::parse("[bp].[Get_Item]"), named("bp", "get_item"));
    assert_eq!(ObjectName::parse("Sales.get_item"), named("sales", "get_item"));
    assert_eq!(ObjectName::parse("get_item"), named("dbo", "get_item"));
    assert_eq!(ObjectName::parse("[bp].get$item#2"), named("bp", "get$item#2"));

    for written in [
        "",
        "a.b.c",
        "@id",
        "#temp",
        "get item",
        "[get item]",
        "[]",
        "[bp]x",
        "bp.",
        "SELECT * FROM items",
    ] {
        assert_eq!(ObjectName::parse(written), None, "{written}");
    }
}

#[test]
fn takes_a_calls_argument_and_marks_one_that_is_not_a_constant_unknown() {
    assert_eq!(
        read(&json!({ "kind": "procedure", "calls": [{ "name": "ExecuteProcedure", "argument": 0 }] })),
        vec![
            call("Run", 31, Some(("bp", "run_job"))),
            call("Run", 32, None),
            call("Run", 33, None),
        ]
    );
}

#[test]
fn takes_a_value_assigned_to_a_member_in_a_method_that_references_the_marker() {
    assert_eq!(
        read(&json!({
            "kind": "procedure",
            "members": [{ "member": "CommandText", "marker": "System.Data.CommandType.StoredProcedure" }]
        })),
        vec![call("Get", 9, Some(("bp", "get_item")))]
    );
}

#[test]
fn takes_each_constant_shaped_like_a_name_in_a_method_that_references_the_marker() {
    assert_eq!(
        read(&json!({ "kind": "procedure", "constants": [{ "marker": "CommandType.StoredProcedure" }] })),
        vec![
            call("Get", 9, Some(("bp", "get_item"))),
            call("Save", 23, Some(("bp", "save_item"))),
        ]
    );
}

#[test]
fn declares_each_procedure_a_script_creates_or_alters_and_no_other_object() {
    let table = Declaration {
        kind: SymbolKind::Object,
        ..procedure("bp", "items")
    };
    let facts = Facts {
        files: vec![
            File {
                declarations: vec![procedure("bp", "Get_Item")],
                ..file("bp/get_item.sql")
            },
            File {
                declarations: vec![table],
                ..file("bp/items.sql")
            },
        ],
        ..Facts::default()
    };
    let project = project("acme/db", &[], &facts);

    assert_eq!(
        procedures(&Index::new(&project)),
        vec![End {
            place: place("acme/db", "bp/get_item.sql", Some("bp.Get_Item"), 1),
            kind: EndKind::Procedure {
                name: ObjectName {
                    schema: "bp".to_owned(),
                    name: "get_item".to_owned(),
                },
            },
        }]
    );
}
```

```rust path=src/linking/dispatch/tests.rs
//! The links a mediator's dispatch makes, from the places that send a message to its handler (yak-graph
//! spec RULE-4, CS-4, TEST-3).

use serde_json::{Value as Json, json};

use super::links;
use crate::facts::{Argument, Facts, File, Reference, Relation, SymbolKind};
use crate::hand_off::rules::{Kind, Position};
use crate::linking::sample::{declared, file, place, project, resolved, rule, top_type, unresolved};
use crate::linking::{Index, Link, LinkKind, Place, State};

/// The links the rule written makes of the API below.
fn read(written: &Json) -> Vec<Link> {
    let Kind::Dispatch(rule) = rule(written).kind else {
        panic!("the rule is a dispatch rule");
    };
    let facts = api();
    let project = project("acme/api", &[], &facts);

    links(&Index::new(&project), &rule)
}

/// An API whose endpoint sends a query through a mediator to its handler, and whose test only builds
/// the query.
fn api() -> Facts {
    let mut handler = unresolved("IRequestHandler", &["Acme.Mediator"]);
    let query = || resolved("GetItem", "Acme.Api.Items.GetItem");

    handler.arity = 2;

    Facts {
        files: vec![
            File {
                declarations: vec![top_type("Acme.Api.Items", "GetItem", 3)],
                ..file("Items/GetItem.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "GetItemHandler", 5),
                    declared(SymbolKind::Member, "Acme.Api.Items.GetItemHandler", "Handle", 9),
                ],
                relations: vec![Relation {
                    from: "Acme.Api.Items.GetItemHandler".to_owned(),
                    to: handler,
                    arguments: vec![query(), resolved("Item", "Acme.Api.Items.Item")],
                }],
                ..file("Items/GetItemHandler.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "GetItemEndpoint", 4),
                    declared(SymbolKind::Member, "Acme.Api.Items.GetItemEndpoint", "Map", 6),
                ],
                references: vec![Reference {
                    within: Some("Acme.Api.Items.GetItemEndpoint.Map".to_owned()),
                    to: query(),
                    call: Some(Argument {
                        call: unresolved("Send", &["Acme.Mediator"]),
                        position: Position::Index(0),
                        receiver: None,
                    }),
                    line: 8,
                }],
                ..file("Items/GetItemEndpoint.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Tests", "GetItemTests", 3),
                    declared(SymbolKind::Member, "Acme.Api.Tests.GetItemTests", "Builds", 6),
                ],
                references: vec![Reference {
                    within: Some("Acme.Api.Tests.GetItemTests.Builds".to_owned()),
                    to: query(),
                    call: None,
                    line: 12,
                }],
                ..file("Tests/GetItemTests.cs")
            },
        ],
        ..Facts::default()
    }
}

/// The handler type's place.
fn handler() -> Place {
    place(
        "acme/api",
        "Items/GetItemHandler.cs",
        Some("Acme.Api.Items.GetItemHandler"),
        5,
    )
}

/// The handling method's place.
fn handle() -> Place {
    place(
        "acme/api",
        "Items/GetItemHandler.cs",
        Some("Acme.Api.Items.GetItemHandler.Handle"),
        9,
    )
}

/// A dispatch link, exact.
fn dispatched(from: Place, to: Place) -> Link {
    Link {
        from,
        to,
        kind: LinkKind::Dispatch,
        state: State::Exact,
    }
}

#[test]
fn links_a_place_that_sends_the_message_to_its_handler_and_its_handling_members() {
    let map = place(
        "acme/api",
        "Items/GetItemEndpoint.cs",
        Some("Acme.Api.Items.GetItemEndpoint.Map"),
        8,
    );

    assert_eq!(
        read(&json!({
            "kind": "dispatch",
            "handler": "IRequestHandler`2",
            "message": 0,
            "sends": ["Send"],
            "handles": ["Handle", "HandleAsync"]
        })),
        vec![dispatched(map.clone(), handler()), dispatched(map, handle())]
    );
}

#[test]
fn links_every_place_that_references_the_message_when_the_rule_names_no_call() {
    let map = place(
        "acme/api",
        "Items/GetItemEndpoint.cs",
        Some("Acme.Api.Items.GetItemEndpoint.Map"),
        8,
    );
    let builds = place(
        "acme/api",
        "Tests/GetItemTests.cs",
        Some("Acme.Api.Tests.GetItemTests.Builds"),
        12,
    );

    assert_eq!(
        read(&json!({ "kind": "dispatch", "handler": "IRequestHandler", "message": 0, "handles": ["Handle"] })),
        vec![
            dispatched(map.clone(), handler()),
            dispatched(map, handle()),
            dispatched(builds.clone(), handler()),
            dispatched(builds, handle()),
        ]
    );
}

#[test]
fn makes_no_link_for_another_handler_type_or_arity() {
    for handler in ["INotificationHandler", "IRequestHandler`1"] {
        assert_eq!(
            read(&json!({ "kind": "dispatch", "handler": handler, "message": 0, "handles": ["Handle"] })),
            Vec::new(),
            "{handler}"
        );
    }
}
```

```rust edit path=src/linking/tests.rs
<<<<<<< find
use super::paths::{Path, form};
use super::sample::{argument, constant, declared, file, place, project, rule, string, top_type, unresolved};
use super::{End, EndKind, Graph, Link, LinkKind, Place, Project, State, Unmatched, link};
use crate::facts::{Facts, File, SymbolKind, Value};
=======
use super::paths::{Path, form};
use super::procedures::ObjectName;
use super::sample::{
    argument, constant, declared, file, place, procedure, project, rule, string, top_type, unresolved,
};
use super::{End, EndKind, Graph, Link, LinkKind, Place, Project, State, Unmatched, link};
use crate::facts::{Facts, File, SymbolKind, Value};
>>>>>>> replace
<<<<<<< find
    assert_eq!(
        graph.ends,
        vec![End {
            place: route_at("acme/api", 6),
            kind: EndKind::Route {
                method: method("GET"),
                path: path("items/{id}"),
            },
        }]
    );
}
=======
    assert_eq!(
        graph.ends,
        vec![End {
            place: route_at("acme/api", 6),
            kind: EndKind::Route {
                method: method("GET"),
                path: path("items/{id}"),
            },
        }]
    );
}

/// The rule of a data layer that runs a procedure by the name passed to `ExecuteProcedure`.
fn data_rules() -> Vec<Rule> {
    vec![rule(&json!({
        "kind": "procedure",
        "calls": [{ "name": "ExecuteProcedure", "argument": 0 }]
    }))]
}

/// A data layer whose repository runs each procedure given: its name and its line.
fn data(calls: &[(&str, u32)]) -> Facts {
    Facts {
        files: vec![File {
            strings: calls
                .iter()
                .map(|(name, line)| {
                    string(
                        "Acme.Data.ItemRepository.Get",
                        constant(name),
                        argument(unresolved("ExecuteProcedure", &[]), 0),
                        *line,
                    )
                })
                .collect(),
            ..file("Data/ItemRepository.cs")
        }],
        ..Facts::default()
    }
}

/// A database project of the scripts given: each script's path, and the schema and name of the
/// procedure it creates or alters.
fn database(scripts: &[(&str, &str, &str)]) -> Facts {
    Facts {
        files: scripts
            .iter()
            .map(|(path, schema, name)| File {
                declarations: vec![procedure(schema, name)],
                ..file(path)
            })
            .collect(),
        ..Facts::default()
    }
}

/// The place of a procedure call the data layer makes.
fn run_at(line: u32) -> Place {
    place(
        "acme/data",
        "Data/ItemRepository.cs",
        Some("Acme.Data.ItemRepository.Get"),
        line,
    )
}

/// A procedure's name, as it is compared.
fn object(schema: &str, name: &str) -> ObjectName {
    ObjectName {
        schema: schema.to_owned(),
        name: name.to_owned(),
    }
}

#[test]
fn links_a_procedure_call_to_every_script_of_its_procedure_in_one_project_exactly() {
    let data_rules = data_rules();
    let data = data(&[("bp.get_item", 31), ("bp.missing", 32)]);
    let database = database(&[
        ("bp/get_item.sql", "bp", "get_item"),
        ("bp/alter_get_item.sql", "BP", "GET_ITEM"),
    ]);
    let graph = link(&[
        project("acme/data", &data_rules, &data),
        project("acme/db", &[], &database),
    ]);

    assert_eq!(
        graph.links,
        vec![
            exact(
                run_at(31),
                place("acme/db", "bp/alter_get_item.sql", Some("BP.GET_ITEM"), 1),
                LinkKind::Procedure
            ),
            exact(
                run_at(31),
                place("acme/db", "bp/get_item.sql", Some("bp.get_item"), 1),
                LinkKind::Procedure
            ),
        ]
    );
    assert_eq!(
        graph.unmatched,
        vec![Unmatched {
            end: End {
                place: run_at(32),
                kind: EndKind::ProcedureCall {
                    name: Some(object("bp", "missing")),
                },
            },
            unknown: Vec::new(),
        }]
    );
}

#[test]
fn marks_a_procedure_call_ambiguous_when_two_projects_declare_its_procedure() {
    let data_rules = data_rules();
    let data = data(&[("[bp].[get_item]", 31)]);
    let (database, copy) = (
        database(&[("bp/get_item.sql", "bp", "get_item")]),
        database(&[("bp/get_item.sql", "bp", "get_item")]),
    );
    let graph = link(&[
        project("acme/data", &data_rules, &data),
        project("acme/db", &[], &database),
        project("acme/db-copy", &[], &copy),
    ]);
    let original = place("acme/db", "bp/get_item.sql", Some("bp.get_item"), 1);
    let copied = place("acme/db-copy", "bp/get_item.sql", Some("bp.get_item"), 1);

    assert_eq!(
        graph.links,
        vec![
            ambiguous(run_at(31), original.clone(), LinkKind::Procedure, vec![copied.clone()]),
            ambiguous(run_at(31), copied, LinkKind::Procedure, vec![original]),
        ]
    );
}

#[test]
fn marks_a_procedure_call_that_matched_nothing_unknown_when_a_projects_scripts_went_unread() {
    let data_rules = data_rules();
    let data = data(&[("bp.get_item", 31)]);
    let web = Facts::default();
    let database = Facts::default();
    let graph = link(&[
        project("acme/data", &data_rules, &data),
        Project {
            id: "acme/db",
            rules: &[],
            facts: &database,
            unread: &[Supply::Procedure],
        },
        Project {
            id: "acme/web",
            rules: &[],
            facts: &web,
            unread: &[Supply::Route],
        },
    ]);

    assert_eq!(
        graph.unmatched,
        vec![Unmatched {
            end: End {
                place: run_at(31),
                kind: EndKind::ProcedureCall {
                    name: Some(object("bp", "get_item")),
                },
            },
            unknown: vec!["acme/db".to_owned()],
        }]
    );
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --bins -- linking::procedures:: linking::dispatch:: linking::tests:: 2>&1 | grep -q "test result: ok. [1-9]"
```

Expected: exit 1. `linking::tests` no longer builds, since `EndKind::ProcedureCall`, `LinkKind::Procedure`
and `procedures::ObjectName` do not exist yet.

- [ ] **Step 3: Write the code**

```rust edit path=src/linking.rs
<<<<<<< find
mod calls;
mod names;
mod paths;
mod routes;
=======
mod calls;
mod dispatch;
mod names;
mod paths;
mod procedures;
mod routes;
>>>>>>> replace
<<<<<<< find
use paths::Path;
=======
use paths::Path;
use procedures::ObjectName;
>>>>>>> replace
<<<<<<< find
        /// Its path, or nothing when it is not a constant: a call made at run time.
        path: Option<Path>,
    },
}
=======
        /// Its path, or nothing when it is not a constant: a call made at run time.
        path: Option<Path>,
    },
    /// A procedure call (yak-graph spec RULE-5).
    ProcedureCall {
        /// The procedure's name, or nothing when it is not a constant: a call made at run time.
        name: Option<ObjectName>,
    },
    /// A procedure a script creates or alters, which needs no rule (yak-graph spec RULE-5).
    Procedure {
        /// The procedure's name.
        name: ObjectName,
    },
}
>>>>>>> replace
<<<<<<< find
    /// An HTTP call matched to a route (yak-graph spec LINK-2).
    Http,
}
=======
    /// An HTTP call matched to a route (yak-graph spec LINK-2).
    Http,
    /// A place that sends a message, linked to the message's handler (yak-graph spec RULE-4).
    Dispatch,
    /// A procedure call matched to the procedure (yak-graph spec LINK-3).
    Procedure,
}
>>>>>>> replace
<<<<<<< find
                Kind::Dispatch(_) | Kind::Procedure(_) => {}
            }
        }
    }
=======
                Kind::Procedure(procedure) => ends.extend(procedures::ends(index, procedure)),
                Kind::Dispatch(dispatch) => links.extend(dispatch::links(index, dispatch)),
            }
        }

        // A procedure's ends on the declaring side need no rule (yak-graph spec RULE-5).
        ends.extend(procedures::declared(index));
    }
>>>>>>> replace
<<<<<<< find
    let (http, unmatched) = http_calls(&ends);

    links.extend(http);
=======
    let (http, mut unmatched) = http_calls(&ends);
    let (procedure, missed) = procedure_calls(&ends);

    unmatched.extend(missed);
    links.extend(http);
    links.extend(procedure);
>>>>>>> replace
<<<<<<< find
/// Whether two methods agree: they are the same, or either is any.
=======
/// Matches each procedure call with a name to every declaration of that procedure, and gives the calls
/// that matched none (yak-graph spec LINK-3, LINK-5).
fn procedure_calls(ends: &[End]) -> (Vec<Link>, Vec<End>) {
    let declared: Vec<(&Place, &ObjectName)> = ends
        .iter()
        .filter_map(|end| {
            if let EndKind::Procedure { name } = &end.kind {
                Some((&end.place, name))
            } else {
                None
            }
        })
        .collect();
    let mut links = Vec::new();
    let mut unmatched = Vec::new();

    for end in ends {
        let EndKind::ProcedureCall { name: Some(name) } = &end.kind else {
            continue;
        };
        let targets: Vec<(Place, LinkKind)> = declared
            .iter()
            .filter(|(_, declared)| *declared == name)
            .map(|(place, _)| ((*place).clone(), LinkKind::Procedure))
            .collect();

        if targets.is_empty() {
            unmatched.push(end.clone());
            continue;
        }

        // A script that creates the procedure and others that alter it are one object.
        let ambiguous = projects(targets.iter().map(|(place, _)| place)) > 1;

        links.extend(linked(&end.place, targets, ambiguous));
    }

    (links, unmatched)
}

/// Whether two methods agree: they are the same, or either is any.
>>>>>>> replace
<<<<<<< find
        EndKind::Call { .. } => Some(Supply::Route),
        EndKind::Route { .. } => None,
=======
        EndKind::Call { .. } => Some(Supply::Route),
        EndKind::ProcedureCall { .. } => Some(Supply::Procedure),
        EndKind::Route { .. } | EndKind::Procedure { .. } => None,
>>>>>>> replace
```

```rust path=src/linking/procedures.rs
//! The procedure-call ends a procedure rule makes, and the procedures the SQL reader declares, which
//! need no rule (yak-graph spec RULE-5, LINK-3).
//!
//! A rule names a procedure by the argument of some calls, by the value assigned to a member in a
//! method that references a marker, or by any constant in such a method. In each form only a constant
//! shaped like a schema object's name counts, so a method's messages, its parameters' names and a
//! query's text are not taken for procedures; and only the calls' form gives an unknown procedure call,
//! for an argument that is not a constant.

#[cfg(test)]
mod tests;

use super::names::names;
use super::{End, EndKind, Index};
use crate::facts::{File, Site, SymbolKind, Value};
use crate::hand_off::rules::{Name, Procedure};

/// The schema SQL Server puts an object in when a script names none.
const DEFAULT_SCHEMA: &str = "dbo";

/// A schema object's name as SQL Server compares it by default: its schema and its name, without
/// brackets and without regard to letter case (yak-graph spec SQL-2).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ObjectName {
    /// The schema, in lower case.
    pub schema: String,
    /// The name, in lower case.
    pub name: String,
}

impl ObjectName {
    /// A name in the form it is compared in.
    fn new(schema: &str, name: &str) -> Self {
        Self {
            schema: schema.to_lowercase(),
            name: name.to_lowercase(),
        }
    }

    /// Reads a procedure's name as code writes it: one or two SQL identifiers joined by a dot, bracketed
    /// or not, with no spaces; a name with no schema is in `dbo` (yak-graph spec RULE-5, LINK-3).
    pub fn parse(text: &str) -> Option<Self> {
        let (first, after) = identifier(text)?;

        match after.strip_prefix('.') {
            Some(rest) => {
                let (second, after) = identifier(rest)?;

                after.is_empty().then(|| Self::new(first, second))
            }
            None => after.is_empty().then(|| Self::new(DEFAULT_SCHEMA, first)),
        }
    }
}

/// The procedure-call ends the rule makes of the project's facts.
pub fn ends(index: &Index<'_>, rule: &Procedure) -> Vec<End> {
    let mut ends = Vec::new();

    for file in index.files() {
        for string in &file.strings {
            let called = matches!(&string.site, Site::Argument(argument) if rule
                .calls
                .iter()
                .any(|call| names(&call.name, &argument.call) && call.argument == argument.position));
            let name = if called {
                match &string.value {
                    Value::Constant(text) => ObjectName::parse(text).map(Some),
                    // An argument a rule names that is not a constant is a procedure call made at run time.
                    Value::Template(_) | Value::Unknown => Some(None),
                }
            } else if marked(file, string.within.as_deref(), &string.site, rule) {
                if let Value::Constant(text) = &string.value {
                    ObjectName::parse(text).map(Some)
                } else {
                    None
                }
            } else {
                None
            };

            if let Some(name) = name {
                ends.push(End {
                    place: index.place(&file.path, string.within.as_deref(), string.line),
                    kind: EndKind::ProcedureCall { name },
                });
            }
        }
    }

    ends
}

/// The procedures the project's scripts create or alter.
pub fn declared(index: &Index<'_>) -> Vec<End> {
    index
        .files()
        .iter()
        .flat_map(|file| {
            file.declarations
                .iter()
                .filter(|declaration| declaration.kind == SymbolKind::Procedure)
                .map(move |declaration| End {
                    place: index.place(&file.path, Some(&declaration.full_name()), declaration.line),
                    kind: EndKind::Procedure {
                        name: ObjectName::new(
                            declaration.namespace.as_deref().unwrap_or(DEFAULT_SCHEMA),
                            &declaration.name,
                        ),
                    },
                })
        })
        .collect()
}

/// Whether a string is assigned to a member the rule names, or is any constant, in a method whose
/// references include the marker the rule gives with it.
fn marked(file: &File, within: Option<&str>, site: &Site, rule: &Procedure) -> bool {
    let Some(within) = within else {
        return false;
    };
    let refers = |marker: &Name| {
        file.references
            .iter()
            .any(|reference| reference.within.as_deref() == Some(within) && names(marker, &reference.to))
    };

    rule.members
        .iter()
        .any(|member| matches!(site, Site::Assigned(assigned) if *assigned == member.member) && refers(&member.marker))
        || rule.constants.iter().any(&refers)
}

/// A SQL identifier at the start of text, bracketed or not, with no spaces, and the text after it. One
/// that is not bracketed begins with a letter or `_`, so a variable such as `@id` is not one.
fn identifier(text: &str) -> Option<(&str, &str)> {
    if let Some(inner) = text.strip_prefix('[') {
        let (name, after) = inner.split_once(']')?;

        (!name.is_empty() && !name.chars().any(char::is_whitespace)).then_some((name, after))
    } else {
        let (name, after) = text.split_at(text.find('.').unwrap_or(text.len()));
        let mut characters = name.chars();
        let regular = characters
            .next()
            .is_some_and(|first| first.is_alphabetic() || first == '_')
            && characters.all(|character| character.is_alphanumeric() || matches!(character, '_' | '@' | '#' | '$'));

        regular.then_some((name, after))
    }
}
```

```rust path=src/linking/dispatch.rs
//! The links a mediator makes: a type that implements a dispatch rule's generic handler type handles
//! the message type at the rule's position among its type arguments, and every place that references
//! the message type, through one of the rule's calls when it names any, reaches the handler type and
//! its handling members, those with the names the rule gives (yak-graph spec RULE-4).
//!
//! The handling members are found by name, since the handler type is often a package's, which a
//! source-only reader leaves unresolved, so no interface member can be seen. A message with several
//! handlers reaches each of them, each link exact.

#[cfg(test)]
mod tests;

use super::names::names;
use super::{Index, Link, LinkKind, State};
use crate::facts::{SymbolKind, Target};
use crate::hand_off::rules::Dispatch;

/// The dispatch links the rule makes in the project.
pub fn links(index: &Index<'_>, rule: &Dispatch) -> Vec<Link> {
    let Ok(position) = usize::try_from(rule.message) else {
        return Vec::new();
    };
    let mut links = Vec::new();

    for file in index.files() {
        for relation in &file.relations {
            let Some(message) = relation.arguments.get(position) else {
                continue;
            };
            let Some((path, handler)) = index
                .find(&relation.from)
                .filter(|(_, declaration)| declaration.kind == SymbolKind::Type)
            else {
                continue;
            };

            if !names(&rule.handler, &relation.to) {
                continue;
            }

            let mut handling = vec![index.place(path, Some(&relation.from), handler.line)];

            for method in &rule.handles {
                let member = format!("{}.{method}", relation.from);

                if let Some((path, declaration)) = index.find(&member) {
                    handling.push(index.place(path, Some(&member), declaration.line));
                }
            }

            for sender in index.files() {
                for reference in &sender.references {
                    let sent = rule.sends.is_empty()
                        || reference
                            .call
                            .as_ref()
                            .is_some_and(|argument| rule.sends.iter().any(|send| names(send, &argument.call)));

                    if sent && same(&reference.to, message) {
                        let from = index.place(&sender.path, reference.within.as_deref(), reference.line);

                        links.extend(handling.iter().map(|to| Link {
                            from: from.clone(),
                            to: to.clone(),
                            kind: LinkKind::Dispatch,
                            state: State::Exact,
                        }));
                    }
                }
            }
        }
    }

    links
}

/// Whether two uses name one symbol: by their full names when the reader resolved both, and as written
/// when it resolved neither.
fn same(one: &Target, other: &Target) -> bool {
    match (&one.full, &other.full) {
        (Some(one), Some(other)) => one == other,
        (None, None) => one.name == other.name,
        _ => false,
    }
}
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --bins -- linking::procedures:: linking::dispatch:: linking::tests::
```

Expected: the five tests in `linking::procedures::tests`, the three in `linking::dispatch::tests` and
the nine in `linking::tests` pass.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo test --release --locked
git add src/linking.rs src/linking
git commit -m "feat(graph): link procedure calls and a mediator's dispatch"
```

Expected: `yak stack format` changes nothing or only formatting, which is committed with the work;
`yak stack check` reports no problem in the files committed; the commit is made on
`feat/yak-graph-core`.

### Task 5: Package links

**Implements:** RULE-6, LINK-4, LINK-5, LINK-6, TEST-3

**Test:** `cargo test --release --locked --bins -- linking::packages:: 2>&1 | grep -q "test result: ok. [1-9]"`

**Files:**
- Create: `src/linking/packages.rs`, `src/linking/packages/tests.rs`
- Modify: `src/linking.rs`

**Interfaces:**
- Consumes: `facts::{Published, Dependency, Ecosystem}`; `linking::{Index, End, EndKind, Link, LinkKind,
  Place, linked, projects}`.
- Produces: `EndKind::{Dependency, Publication}`, `LinkKind::Package` (`range`, `version`);
  `linking::packages::{ends, links}`.

- [ ] **Step 1: Write the failing tests**

```rust path=src/linking/packages/tests.rs
//! The package links between the projects of one store, and where a reference into a package lands
//! (yak-graph spec RULE-6, LINK-4, LINK-5, LINK-6, TEST-3).

use crate::facts::{Dependency, Ecosystem, Facts, File, Published, Reference, Target};
use crate::hand_off::store::Supply;
use crate::linking::sample::{file, place, project, top_type, unresolved};
use crate::linking::{End, EndKind, Link, LinkKind, Place, Project, State, Unmatched, link};

/// A package a project publishes from its file and line.
fn published(ecosystem: Ecosystem, name: &str, version: &str, file: &str, line: u32) -> Published {
    Published {
        ecosystem,
        name: name.to_owned(),
        version: Some(version.to_owned()),
        file: file.to_owned(),
        line,
    }
}

/// A package a project depends on, from its file and line.
fn dependency(ecosystem: Ecosystem, name: &str, range: &str, file: &str, line: u32) -> Dependency {
    Dependency {
        ecosystem,
        name: name.to_owned(),
        range: Some(range.to_owned()),
        file: file.to_owned(),
        line,
    }
}

/// A package link with the range asked for and the version published.
fn package(range: &str, version: &str) -> LinkKind {
    LinkKind::Package {
        range: Some(range.to_owned()),
        version: Some(version.to_owned()),
    }
}

/// A front end that depends on the shared interface package and on a package from outside the store.
fn web() -> Facts {
    Facts {
        dependencies: vec![
            dependency(Ecosystem::Npm, "@acme/ui", "^1.2.0", "package.json", 12),
            dependency(Ecosystem::Npm, "react", "^19.0.0", "package.json", 13),
        ],
        ..Facts::default()
    }
}

/// A project that publishes the shared interface package.
fn ui(version: &str) -> Facts {
    Facts {
        published: vec![published(Ecosystem::Npm, "@acme/ui", version, "package.json", 2)],
        ..Facts::default()
    }
}

/// The place of a package a project's `package.json` names on the line given.
fn manifest(project: &str, line: u32) -> Place {
    place(project, "package.json", None, line)
}

#[test]
fn links_a_dependency_to_the_project_that_publishes_it_with_both_versions() {
    let (web, ui) = (web(), ui("1.4.0"));
    let graph = link(&[project("acme/web", &[], &web), project("acme/ui", &[], &ui)]);

    assert_eq!(
        graph.ends,
        vec![
            End {
                place: manifest("acme/ui", 2),
                kind: EndKind::Publication {
                    ecosystem: Ecosystem::Npm,
                    name: "@acme/ui".to_owned(),
                    version: Some("1.4.0".to_owned()),
                },
            },
            End {
                place: manifest("acme/web", 12),
                kind: EndKind::Dependency {
                    ecosystem: Ecosystem::Npm,
                    name: "@acme/ui".to_owned(),
                    range: Some("^1.2.0".to_owned()),
                },
            },
            End {
                place: manifest("acme/web", 13),
                kind: EndKind::Dependency {
                    ecosystem: Ecosystem::Npm,
                    name: "react".to_owned(),
                    range: Some("^19.0.0".to_owned()),
                },
            },
        ]
    );
    assert_eq!(
        graph.links,
        vec![Link {
            from: manifest("acme/web", 12),
            to: manifest("acme/ui", 2),
            kind: package("^1.2.0", "1.4.0"),
            state: State::Exact,
        }]
    );
    assert_eq!(
        graph.unmatched,
        vec![Unmatched {
            end: graph.ends[2].clone(),
            unknown: Vec::new(),
        }]
    );
}

#[test]
fn marks_a_dependency_ambiguous_when_two_projects_publish_its_name() {
    let (web, ui, next) = (web(), ui("1.4.0"), ui("2.0.0"));
    let graph = link(&[
        project("acme/web", &[], &web),
        project("acme/ui", &[], &ui),
        project("acme/ui-next", &[], &next),
    ]);

    assert_eq!(
        graph.links,
        vec![
            Link {
                from: manifest("acme/web", 12),
                to: manifest("acme/ui", 2),
                kind: package("^1.2.0", "1.4.0"),
                state: State::Ambiguous {
                    others: vec![manifest("acme/ui-next", 2)],
                },
            },
            Link {
                from: manifest("acme/web", 12),
                to: manifest("acme/ui-next", 2),
                kind: package("^1.2.0", "2.0.0"),
                state: State::Ambiguous {
                    others: vec![manifest("acme/ui", 2)],
                },
            },
        ]
    );
}

#[test]
fn lands_a_reference_into_a_package_on_the_symbol_of_its_name_or_on_the_package() {
    let reference = |name: &str, line: u32| Reference {
        within: Some("Acme.Client.Loader.Load".to_owned()),
        to: Target {
            package: Some("acme.sdk".to_owned()),
            ..unresolved(name, &["Acme.Sdk", "System"])
        },
        call: None,
        line,
    };
    let client = Facts {
        files: vec![File {
            references: vec![reference("ItemClient", 14), reference("Missing", 15)],
            ..file("Client/Loader.cs")
        }],
        dependencies: vec![dependency(
            Ecosystem::NuGet,
            "acme.sdk",
            "2.0.0",
            "Client/Client.csproj",
            9,
        )],
        ..Facts::default()
    };
    let sdk = Facts {
        files: vec![File {
            declarations: vec![top_type("Acme.Sdk", "ItemClient", 6)],
            ..file("Sdk/ItemClient.cs")
        }],
        published: vec![published(Ecosystem::NuGet, "Acme.Sdk", "2.1.0", "Sdk/Sdk.csproj", 4)],
        ..Facts::default()
    };
    let graph = link(&[project("acme/client", &[], &client), project("acme/sdk", &[], &sdk)]);
    let load = |line: u32| place("acme/client", "Client/Loader.cs", Some("Acme.Client.Loader.Load"), line);
    let exact = |from: Place, to: Place| Link {
        from,
        to,
        kind: package("2.0.0", "2.1.0"),
        state: State::Exact,
    };

    assert_eq!(
        graph.links,
        vec![
            exact(
                place("acme/client", "Client/Client.csproj", None, 9),
                place("acme/sdk", "Sdk/Sdk.csproj", None, 4)
            ),
            exact(
                load(14),
                place("acme/sdk", "Sdk/ItemClient.cs", Some("Acme.Sdk.ItemClient"), 6)
            ),
            exact(load(15), place("acme/sdk", "Sdk/Sdk.csproj", None, 4)),
        ]
    );
}

#[test]
fn marks_a_dependency_that_matched_nothing_unknown_when_another_projects_packages_went_unread() {
    let web = Facts {
        dependencies: vec![
            dependency(Ecosystem::Npm, "@acme/ui", "^1.2.0", "package.json", 12),
            dependency(Ecosystem::Npm, "@acme/web-kit", "^1.0.0", "package.json", 14),
        ],
        published: vec![published(
            Ecosystem::Npm,
            "@acme/web-kit",
            "1.0.0",
            "packages/kit/package.json",
            2,
        )],
        ..Facts::default()
    };
    let ui = Facts::default();
    let graph = link(&[
        Project {
            id: "acme/ui",
            rules: &[],
            facts: &ui,
            unread: &[Supply::Package],
        },
        // The front end's own packages went unread in part too, which never makes it hold its own match.
        Project {
            id: "acme/web",
            rules: &[],
            facts: &web,
            unread: &[Supply::Package],
        },
    ]);

    // A dependency on a package the front end publishes itself is neither linked nor unmatched.
    assert_eq!(graph.links, Vec::new());

    assert_eq!(
        graph.unmatched,
        vec![Unmatched {
            end: End {
                place: manifest("acme/web", 12),
                kind: EndKind::Dependency {
                    ecosystem: Ecosystem::Npm,
                    name: "@acme/ui".to_owned(),
                    range: Some("^1.2.0".to_owned()),
                },
            },
            unknown: vec!["acme/ui".to_owned()],
        }]
    );
}
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --bins -- linking::packages:: 2>&1 | grep -q "test result: ok. [1-9]"
```

Expected: exit 1. No module declares the tests yet, so none runs.

- [ ] **Step 3: Write the code**

```rust edit path=src/linking.rs
<<<<<<< find
mod names;
mod paths;
mod procedures;
=======
mod names;
mod packages;
mod paths;
mod procedures;
>>>>>>> replace
<<<<<<< find
use crate::facts::{Declaration, Facts, File, SymbolKind};
=======
use crate::facts::{Declaration, Ecosystem, Facts, File, SymbolKind};
>>>>>>> replace
<<<<<<< find
    /// A procedure a script creates or alters, which needs no rule (yak-graph spec RULE-5).
    Procedure {
        /// The procedure's name.
        name: ObjectName,
    },
}
=======
    /// A procedure a script creates or alters, which needs no rule (yak-graph spec RULE-5).
    Procedure {
        /// The procedure's name.
        name: ObjectName,
    },
    /// A package the project depends on, which needs no rule (yak-graph spec RULE-6).
    Dependency {
        /// The package's ecosystem.
        ecosystem: Ecosystem,
        /// The package's name.
        name: String,
        /// The range of versions the project asks for.
        range: Option<String>,
    },
    /// A package the project publishes, which needs no rule (yak-graph spec RULE-6).
    Publication {
        /// The package's ecosystem.
        ecosystem: Ecosystem,
        /// The package's name.
        name: String,
        /// The version the project's source states.
        version: Option<String>,
    },
}
>>>>>>> replace
<<<<<<< find
    /// A procedure call matched to the procedure (yak-graph spec LINK-3).
    Procedure,
}
=======
    /// A procedure call matched to the procedure (yak-graph spec LINK-3).
    Procedure,
    /// A dependency, or a reference into a package, linked to the project that publishes the package
    /// (yak-graph spec LINK-4).
    Package {
        /// The range of versions the depending project asks for.
        range: Option<String>,
        /// The version the publishing project's source states.
        version: Option<String>,
    },
}
>>>>>>> replace
<<<<<<< find
        // A procedure's ends on the declaring side need no rule (yak-graph spec RULE-5).
        ends.extend(procedures::declared(index));
    }
=======
        // A procedure's ends on the declaring side, and a project's packages, need no rule (yak-graph
        // spec RULE-5, RULE-6).
        ends.extend(procedures::declared(index));
        ends.extend(packages::ends(index));
    }
>>>>>>> replace
<<<<<<< find
    let (procedure, missed) = procedure_calls(&ends);

    unmatched.extend(missed);
    links.extend(http);
    links.extend(procedure);
=======
    let (procedure, missed) = procedure_calls(&ends);
    let (package, unpublished) = packages::links(&indexes);

    unmatched.extend(missed);
    unmatched.extend(unpublished);
    links.extend(http);
    links.extend(procedure);
    links.extend(package);
>>>>>>> replace
<<<<<<< find
        EndKind::ProcedureCall { .. } => Some(Supply::Procedure),
        EndKind::Route { .. } | EndKind::Procedure { .. } => None,
=======
        EndKind::ProcedureCall { .. } => Some(Supply::Procedure),
        EndKind::Dependency { .. } => Some(Supply::Package),
        EndKind::Route { .. } | EndKind::Procedure { .. } | EndKind::Publication { .. } => None,
>>>>>>> replace
```

```rust path=src/linking/packages.rs
//! The package links: a project that depends on a package another project of the graph publishes links
//! to it, with the range it asks for and the version the publisher's source states, and each of its
//! references into the package lands on the symbol of that name in the publisher's source, or on the
//! package as a whole (yak-graph spec RULE-6, LINK-4).
//!
//! Two projects that publish one name make the link ambiguous, both listed. A package's name compares
//! as its ecosystem compares it: npm's exactly, `NuGet`'s without regard to letter case. A project's
//! dependency on a package it publishes itself is not a package link: inside one project, the reader's
//! own reference is the link (yak-graph spec LINK-1).

#[cfg(test)]
mod tests;

use super::{End, EndKind, Index, Link, LinkKind, Place, linked, projects};
use crate::facts::{Dependency, Ecosystem, Published};

/// The packages the project depends on and those it publishes, as link ends.
pub fn ends(index: &Index<'_>) -> Vec<End> {
    let facts = index.project.facts;

    facts
        .dependencies
        .iter()
        .map(|dependency| dependency_end(index, dependency))
        .chain(facts.published.iter().map(|published| End {
            place: index.place(&published.file, None, published.line),
            kind: EndKind::Publication {
                ecosystem: published.ecosystem,
                name: published.name.clone(),
                version: published.version.clone(),
            },
        }))
        .collect()
}

/// Links each dependency to the other projects that publish its package, with the references into the
/// package, and gives the dependencies no project publishes; a dependency on a package the project
/// publishes itself is neither.
pub fn links(indexes: &[Index<'_>]) -> (Vec<Link>, Vec<End>) {
    let mut links = Vec::new();
    let mut unmatched = Vec::new();

    for index in indexes {
        for dependency in &index.project.facts.dependencies {
            // A package the project publishes itself is reached by the reader's own references (yak-graph
            // spec LINK-1).
            if index
                .project
                .facts
                .published
                .iter()
                .any(|published| same_package(published, dependency))
            {
                continue;
            }

            let publishers: Vec<(&Index<'_>, &Published)> = indexes
                .iter()
                .filter(|other| other.project.id != index.project.id)
                .flat_map(|other| {
                    other
                        .project
                        .facts
                        .published
                        .iter()
                        .filter(|published| same_package(published, dependency))
                        .map(move |published| (other, published))
                })
                .collect();
            let end = dependency_end(index, dependency);

            if publishers.is_empty() {
                unmatched.push(end);
                continue;
            }

            let targets: Vec<(Place, LinkKind)> = publishers
                .iter()
                .map(|(other, published)| {
                    (
                        other.place(&published.file, None, published.line),
                        package(dependency, published),
                    )
                })
                .collect();
            let ambiguous = projects(targets.iter().map(|(place, _)| place)) > 1;

            links.extend(linked(&end.place, targets, ambiguous));
            links.extend(landed(index, dependency, &publishers));
        }
    }

    (links, unmatched)
}

/// Where each of the depending project's references into the package lands: the symbol of the name it
/// is written as, in full, under each namespace it may be in, or as written, in each publisher's
/// source; or each publisher's package as a whole when none declares one. One landing is exact, several
/// ambiguous (yak-graph spec LINK-4, CS-3).
fn landed(index: &Index<'_>, dependency: &Dependency, publishers: &[(&Index<'_>, &Published)]) -> Vec<Link> {
    let mut links = Vec::new();

    for file in index.files() {
        for reference in &file.references {
            let to = &reference.to;
            let Some(holder) = &to.package else {
                continue;
            };

            if !same_name(dependency.ecosystem, holder, &dependency.name) {
                continue;
            }

            let written: Vec<String> = to
                .full
                .iter()
                .cloned()
                .chain(to.namespaces.iter().map(|namespace| format!("{namespace}.{}", to.name)))
                .chain([to.name.clone()])
                .collect();
            let mut targets: Vec<(Place, LinkKind)> = publishers
                .iter()
                .flat_map(|(other, published)| {
                    written
                        .iter()
                        .filter_map(|name| {
                            other.find(name).map(|(path, declaration)| {
                                (
                                    other.place(path, Some(name), declaration.line),
                                    package(dependency, published),
                                )
                            })
                        })
                        .collect::<Vec<_>>()
                })
                .collect();

            if targets.is_empty() {
                targets = publishers
                    .iter()
                    .map(|(other, published)| {
                        (
                            other.place(&published.file, None, published.line),
                            package(dependency, published),
                        )
                    })
                    .collect();
            }

            targets.sort();
            targets.dedup();

            let ambiguous = targets.len() > 1;

            links.extend(linked(
                &index.place(&file.path, reference.within.as_deref(), reference.line),
                targets,
                ambiguous,
            ));
        }
    }

    links
}

/// The package link from a dependency to one of its publishers, with the range asked for and the
/// version published.
fn package(dependency: &Dependency, published: &Published) -> LinkKind {
    LinkKind::Package {
        range: dependency.range.clone(),
        version: published.version.clone(),
    }
}

/// A dependency as a link end.
fn dependency_end(index: &Index<'_>, dependency: &Dependency) -> End {
    End {
        place: index.place(&dependency.file, None, dependency.line),
        kind: EndKind::Dependency {
            ecosystem: dependency.ecosystem,
            name: dependency.name.clone(),
            range: dependency.range.clone(),
        },
    }
}

/// Whether a project publishes the package a dependency names.
fn same_package(published: &Published, dependency: &Dependency) -> bool {
    published.ecosystem == dependency.ecosystem && same_name(dependency.ecosystem, &published.name, &dependency.name)
}

/// Whether two package names are one, as the ecosystem compares them.
fn same_name(ecosystem: Ecosystem, one: &str, other: &str) -> bool {
    match ecosystem {
        Ecosystem::Npm => one == other,
        Ecosystem::NuGet => one.eq_ignore_ascii_case(other),
    }
}
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --bins -- linking::
```

Expected: every test under `linking` passes, the four in `linking::packages::tests` among them.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
git add src/linking.rs src/linking
git commit -m "feat(graph): link a dependency to the project that publishes it"
```

Expected: `yak stack format` changes nothing or only formatting, which is committed with the work;
`yak stack check` reports no problem; the four gates pass; the commit is made on
`feat/yak-graph-core`.
