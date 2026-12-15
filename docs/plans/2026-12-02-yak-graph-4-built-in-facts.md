# yak-graph 4: the built-in reader's facts: implementation plan

**Goal:** the analyzer's existing TypeScript and JavaScript reading becomes a built-in reader that, given
a project of the store and its file list, reports the facts every reader reports: each file's exports,
each use from the export that holds it to where it lands, each string the code uses with its value and
where, the files that did not parse, and the packages the project publishes and depends on.

**Architecture:** `src/readers.rs` is the readers' interface, `Reader`, `Request` and `Outcome`, which
plan 5's external readers and runner implement too; `src/readers/built_in.rs` is its first reader. It
runs the existing reading (`reading::store`, a new entry beside `reading::read`) in a store's mode, in
which a file that does not parse is kept apart rather than stopping, and in which `imports::read` also
records each place a script names a binding or one of its own exports (`imports::Refer`) and each string
it uses (`strings::find`), with the exports whose declaration holds it. The built-in reader turns that
reading into `facts::Facts`, landing each use of an import where the existing reading passes it on to
(`uses::Landing`), and turns `packages::Package`, which gains `version`, `private` and the line of each
key, into the published packages and dependencies. No command reads a store yet, so the readers are
marked as not used outside their tests until the last plan. This is plan 4 of 7, its own pull request
stacked on plan 3's.

**Spec:** docs/specs/2026-11-30-yak-graph-first-slice-design.md

**Implements:** READ-3, FACT-1, FACT-2, FACT-3, FACT-4, FACT-5, FACT-6, FACT-7

## Global constraints

- The existing TypeScript and JavaScript reading is a built-in reader: it produces the same facts, in the
  same shape, through the same interface inside the analyzer, without a process (READ-3).
- A reader reports, for each file it was given, its declarations at the reader's level of detail; each
  use of a symbol from the symbol it is in, or the file outside any symbol, to the symbol it names; each
  string constant the code uses, with its value, where it is used (a call's argument with the call's name,
  the argument's position and the call's receiver chain through calls made directly or through a local
  assigned once in the same function; an attribute's argument; a value assigned to a member, in an
  assignment or an object literal; the value of a declared constant, local assigned once, property or
  object member) and the symbol it is in; and its type relations (FACT-1).
- TypeScript and JavaScript report files and their exports, with every string use FACT-1 lists; a member
  value of an exported object is a string use of that export (FACT-2).
- A reference the reader cannot resolve is reported with the name it was written as; one that belongs to
  a package the project's `package.json` lists names that package; third-party code is never read
  (FACT-3).
- A string built from constants is reported with its value when the reader can work it out, and as not
  constant otherwise; one built from constant text and run-time values is a template, its constant parts
  with a hole for each run-time part; a call argument that is neither is a string use with no value
  (FACT-4).
- A file that does not parse or cannot be read is a fact with the reader's reason, and never stops the
  run; a `package.json`, workspace list or tsconfig that cannot be read or holds a field of the wrong form
  (RUN-4 items 8 to 11) skips the project's TypeScript and JavaScript files with RUN-4's line as the
  reason (FACT-5).
- The packages a project publishes (name and version) and depends on (name and range) come from each
  `package.json`, read as text, never evaluated; `private` marks a package not published (FACT-6).
- An attribute given no positional argument is a string use of the empty constant `""` at the first
  position, with the attribute's name and the symbol it is on (FACT-7).
- Nothing here changes what `graph`, `audit`, `complexity` or `duplication` report: they read in the
  checkout's mode, which reads no references or strings and stops on a broken file as before.

## The decisions this plan makes

1. **The readers' interface is made here, and plan 5 builds against it.** `readers::Reader::read` takes
   a `Request`, one project of the store with its git file list, and gives `Outcome::Read(Facts)` or
   `Outcome::Skipped(reason)`. Plan 5's external readers, the runner that lists each project's files,
   gives each reader the files it takes and turns a skip into SKIP-1's line, all implement or call this
   one trait; the built-in reader takes every file of the list that the existing reading takes.
2. **A TypeScript export's full name is the file's path, then its name** (namespace = the path), so two
   files' exports of one name, most often `default`, are two symbols and a use of one never reaches the
   other. A question about an export still finds it, since IMP-2 matches a full name that ends with `.`
   and the name (plan 3's decision 5); plan 3's rule for a shared export name in several files no longer
   arises for TypeScript. **Owner, please look:** this is the shape every TypeScript fact and link takes.
3. **Each file also declares `*`, its own code outside every export's declaration.** Each export depends
   on `*`, since that code (a helper, a module-level statement) may run for any of them; a use outside
   every export's declaration is `*`'s; a use of every export at once (a namespace import used whole, a
   side-effect import) references the file's `*` and each of its exports. It over-reports a change to a
   helper only one export calls, which the spec's Risks prefer to a missing link. **Owner, please look.**
4. **A use belongs to each export whose declaration holds it,** a declaration being the export's symbol's
   declaration node (a class's with its decorators); `export { helper as four }` makes `helper`'s code
   `four`'s. Every place a binding is named is a reference, at its own line, recorded when the file is
   read (`imports::Refer`), not only the first use as the existing reading keeps for `audit`.
5. **A use of an import lands where the existing reading passes it on to** (`uses::Landing`, made from
   `uses::find`'s own pass-on walk): through re-exports to the declaring file's export; on that file's `*`
   when the file declares no export of the name (a Vue component's default export, a name the file only
   passes on).
6. **What a use outside the project names (FACT-3):** a package that a `package.json` above the file lists
   gives a reference named as written with that package; a module built into Node gives no reference,
   since nothing in the store can declare it; anything else unresolved gives the name as written, `*` for
   a use of every export, with no package.
7. **A call's name is as written, unresolved:** the dotted chain of names before the call (`api.items.get`),
   leaving out a part that is not a name; a receiver is reported only when the call's object is another
   call's result directly or a `const` bound once to one in the same function, followed at most 32 steps.
   TypeScript has no named arguments, so every position is an index.
8. **A value is worked out within its own file only:** a `const`, or a `let` never written again, bound to
   a constant, a template, a `+` of them or a member of an object literal of them. A value imported from
   another file is unknown. FACT-4's "the project's own code" would follow imports too; that is left to a
   later work item, since route constants in another file match by template only after it. **Owner,
   please look.**
9. **Which expressions are string uses:** a call's or `new`'s argument is one unless it is plainly not a
   string (a number, a boolean, `null`, `undefined`, a function, an object or array literal, JSX), and is
   unknown when it may be one but cannot be worked out; a spread ends the positions. A declaration, a
   member assignment or an object literal's member is one only when its value is a constant or a
   template. An object literal outside a declaration gives each member as assigned to that member's name.
10. **A decorator is TypeScript's attribute:** each argument a string use at its position, and the empty
    string at position 0 for a decorator called with no arguments or not called (FACT-7).
11. **TypeScript gives no type relations.** FACT-2's level is exports, and a class's `extends` and
    `implements` names are already uses of the exports they name.
12. **A file that does not parse is a new list on the facts,** `Facts::unparsed` (path and reason), which
    changes `src/facts.rs`. The reason is the audit's own text without its fix, as `the file does not
    parse (line 1: Unexpected token)`. A store's reading (`scripts::Mode::Store`) keeps such a file apart
    and reads the rest; any other fault that stops the existing reading skips the reader's files with
    the stop's line and its fix (RUN-4 items 8 to 11, and git faults met while resolving). The git listing
    (items 7 and 7a) is the runner's, in plan 5; the hand-off file's faults (items 1 to 6) are plan 1's.
13. **The package facts come from `packages::Package`,** which gains `version` (kept only when it is text),
    `private` (only `true` counts) and the line each key of its `package.json` first stands on. Neither
    field is checked for its form, so an audit never stops on them. A package with a name and not private
    is published, at its `name` key's line; each of the four dependency lists' entries is a dependency, at
    its own key's line.
14. **LINK-4's narrowing of a package import to the file the publisher's build serves is the last plan's.**
    It needs the subpath the import names, which a fact's reference does not carry, and every project's
    facts at once. **Owner, please look:** until then a use of a package's export lands on the package.
15. **The graph's facts are read only in a store's reading.** `imports::read` takes `facts`, so `graph`,
    `audit`, `complexity` and `duplication` do no new work; a store's reading reads no duplication lens
    and gives no notices.
16. **`Clone` is derived on the fact types a use copies** (`Target`, `Argument`, `Receiver`, `Given`,
    `Value`, `Piece`, `Site`, `Position`) and on `Stack`, `File` and `Listing`, which a reader's request
    copies into its reading.
17. **The readers are marked as not used outside their tests,** as `facts`, `linking` and `impact` are,
    until the last plan's commands call them. Unit tests sit one file per module; as in plans 2 and 3, each
    task's Test line is the plain filtered `cargo test` and the tasks are applied whole.

## Review focus

- **A file whose exports and helpers call each other.** Decision 3 makes every export depend on `*`,
  which holds every helper; `reports_each_use_from_the_export_that_holds_it_to_where_it_lands` pins the
  shape, and the over-report is the accepted cost.
- **Names bound to each other in a circle** (`const a = b; const b = a;`, a receiver bound to a call on
  itself): `strings::DEPTH` ends both walks; no test writes one, and the bound is read in review.
- **A Vue component or MDX document.** Their block's lines and import indexes are moved to the file's
  (`pages::placed`); a template's use of a setup import is a use of its default export, outside every
  export. The tests pin one component and one document; a component with two script blocks is read in
  review.
- **A `package.json` with a key that appears more than once,** or a dependency named like a top-level key:
  `key_lines` keeps the first line a key stands on, so a dependency named `name` would take the `name`
  key's line. A wrong line is shown, never a wrong link.
- **A project whose tsconfig or workspace list is broken.** It is skipped whole for this reader with the
  audit's line (`skips_the_files_it_takes_when_a_package_json_cannot_be_read`); a git fault met while
  resolving takes the same path, and no test makes one.

### Task 1: What a script names, and the strings it uses

**Implements:** FACT-1, FACT-2, FACT-4, FACT-7

**Test:** `cargo test --release --locked --bins -- strings::tests:: imports::tests::`

**Files:**
- Create: `src/strings.rs`, `src/strings/tests.rs`, `src/imports/tests.rs`
- Modify: `src/main.rs`, `src/facts.rs`, `src/hand_off/rules.rs`, `src/imports.rs`, `src/pages.rs`,
  `src/scripts.rs`

**Interfaces:**
- Consumes: oxc's `Semantic` and `Visit`; `imports::Lines`; `facts::{Argument, Given, Piece, Receiver,
  Site, Target, Value}`; `hand_off::rules::Position`.
- Produces: `strings::{Text, find}`; `imports::{Refer, Named, Holders, outside}`; `imports::Read`'s
  `refers` and `strings`; `imports::read(path, text, lens, facts)`, `imports::read_block(.., facts)` and
  `pages::vue(text, lens, facts)`; `Clone` on the fact types and `Position`.

- [ ] **Step 1: Write the failing tests**

```rust path=src/imports/tests.rs
//! Each place a script's code names an import's binding or one of its own exports, and the exports whose
//! declaration holds it (yak-graph spec FACT-1).

use super::{Named, Refer, read};
use crate::pages;

/// The places a script names things, read as the graph reads it.
fn refers(path: &str, text: &str) -> Vec<Refer> {
    read(path, text, None, true).expect("the script parses").refers
}

/// A place that names an export of an import's target, or every export of it.
fn import(import: usize, name: Option<&str>, line: usize, within: &[&str]) -> Refer {
    Refer {
        to: Named::Import {
            import,
            name: name.map(str::to_owned),
        },
        line,
        within: within.iter().map(|name| (*name).to_owned()).collect(),
    }
}

/// A place that names one of the script's own exports.
fn own(name: &str, line: usize, within: &[&str]) -> Refer {
    Refer {
        to: Named::Own(name.to_owned()),
        line,
        within: within.iter().map(|name| (*name).to_owned()).collect(),
    }
}

#[test]
fn records_every_place_a_binding_is_named_with_the_export_that_holds_it() {
    let script = "\
import { get } from './http';
import * as routes from './routes';
import './polyfill';
export function one() { return get(routes.item); }
export function two() { return get(routes.list); }
function helper() { return get(routes); }
export const three = () => helper() + one();
export { helper as four };
";

    assert_eq!(
        refers("src/api.ts", script),
        vec![
            import(2, None, 3, &[]),
            own("one", 7, &["three"]),
            own("four", 7, &["three"]),
            import(0, Some("get"), 4, &["one"]),
            import(0, Some("get"), 5, &["two"]),
            import(0, Some("get"), 6, &["four"]),
            import(1, Some("item"), 4, &["one"]),
            import(1, Some("list"), 5, &["two"]),
            import(1, None, 6, &["four"]),
        ]
    );
}

#[test]
fn records_the_places_of_a_vue_components_blocks_and_template_counted_in_the_file() {
    let component = "\
<template>
  <Card :title=\"title\" />
</template>
<script src=\"./setup.ts\"></script>
<script setup lang=\"ts\">
import Card from './Card.vue';
export const title = 'Items';
</script>
";
    let (read, _) = pages::vue(component, None, true).expect("the component parses");

    assert_eq!(
        read.refers,
        vec![
            import(0, None, 4, &[]),
            import(1, Some("default"), 2, &[]),
            own("title", 2, &[]),
        ]
    );
}

#[test]
fn records_the_uses_of_an_mdx_documents_imports_outside_every_export() {
    let document = "\
import { Chart } from './chart';
import './styles.css';

<Chart />
";

    assert_eq!(
        pages::mdx(document).0.refers,
        vec![import(0, Some("Chart"), 4, &[]), import(1, None, 2, &[])]
    );
}
```

```rust path=src/strings/tests.rs
//! The strings a script uses, where, and with what value (yak-graph spec FACT-1, FACT-2, FACT-4, FACT-7).

use super::Text;
use crate::facts::{Argument, Given, Piece, Receiver, Site, Target, Value};
use crate::hand_off::rules::Position;
use crate::imports;

/// The strings of a script, read as the graph reads it.
fn strings(path: &str, text: &str) -> Vec<Text> {
    imports::read(path, text, None, true)
        .expect("the script parses")
        .strings
}

/// A call's name as the script writes it.
fn named(name: &str) -> Target {
    Target {
        name: name.to_owned(),
        full: None,
        namespaces: Vec::new(),
        arity: 0,
        package: None,
    }
}

/// An argument at a position of a call made on no other call's result.
fn argument(call: &str, position: u32) -> Site {
    Site::Argument(Argument {
        call: named(call),
        position: Position::Index(position),
        receiver: None,
    })
}

/// A string on a line, in the exports given.
fn text(value: Value, site: Site, line: usize, within: &[&str]) -> Text {
    Text {
        value,
        site,
        line,
        within: within.iter().map(|name| (*name).to_owned()).collect(),
    }
}

/// A constant.
fn constant(text: &str) -> Value {
    Value::Constant(text.to_owned())
}

/// A template: each part constant text, or a hole where it is none.
fn template(pieces: &[Option<&str>]) -> Value {
    Value::Template(
        pieces
            .iter()
            .map(|piece| piece.map_or(Piece::Hole, |text| Piece::Literal(text.to_owned())))
            .collect(),
    )
}

#[test]
fn reports_a_calls_arguments_that_may_be_strings_each_with_its_value_and_position() {
    let script = "\
import { get } from './http';
export function load(id: string) {
  get('/items', 3, () => id);
  get(`items/${id}`);
  get(id);
  api.items.get(undefined, 'json', ...rest, 'after');
}
";

    assert_eq!(
        strings("src/load.ts", script),
        vec![
            text(constant("/items"), argument("get", 0), 3, &["load"]),
            text(template(&[Some("items/"), None]), argument("get", 0), 4, &["load"]),
            text(Value::Unknown, argument("get", 0), 5, &["load"]),
            text(constant("json"), argument("api.items.get", 1), 6, &["load"]),
        ]
    );
}

#[test]
fn works_out_a_value_from_the_files_own_constants_and_leaves_the_rest_to_run_time() {
    let script = "\
const base = 'api';
const items = `${base}/items`;
const routes = { byId: items + '/' + 1, list: items };
let moved = 'old';
moved = 'new';
import { remote } from './remote';
export const load = () => {
  fetch(routes.byId);
  fetch(routes.list + '?all');
  fetch(moved);
  fetch(remote);
  fetch(routes.missing);
};
";

    let found: Vec<Text> = strings("src/load.ts", script)
        .into_iter()
        .filter(|found| matches!(&found.site, Site::Argument(_)))
        .collect();

    assert_eq!(
        found,
        vec![
            text(
                template(&[Some("api/items/"), None]),
                argument("fetch", 0),
                8,
                &["load"]
            ),
            text(constant("api/items?all"), argument("fetch", 0), 9, &["load"]),
            text(Value::Unknown, argument("fetch", 0), 10, &["load"]),
            text(Value::Unknown, argument("fetch", 0), 11, &["load"]),
            text(Value::Unknown, argument("fetch", 0), 12, &["load"]),
        ]
    );
}

#[test]
fn reports_declared_values_and_an_objects_members_by_their_path() {
    let script = "\
export const Uri = {
  items: { byId: 'items/{0}', list: '/items' },
  count: 3,
} as const;
export const ORDERS = '/orders';
let once = 'kept';
export class Client {
  base = 'api/v1';
}
";

    assert_eq!(
        strings("src/uri.ts", script),
        vec![
            text(
                constant("items/{0}"),
                Site::Declared("items.byId".to_owned()),
                2,
                &["Uri"]
            ),
            text(constant("/items"), Site::Declared("items.list".to_owned()), 2, &["Uri"]),
            text(constant("/orders"), Site::Declared("ORDERS".to_owned()), 5, &["ORDERS"]),
            text(constant("kept"), Site::Declared("once".to_owned()), 6, &[]),
            text(constant("api/v1"), Site::Declared("base".to_owned()), 8, &["Client"]),
        ]
    );
}

#[test]
fn reports_values_assigned_to_members_and_given_to_an_object_outside_a_declaration() {
    let script = "\
export function send(command: { text: string }) {
  command.text = 'get_item';
  run({ text: 'list_items', retries: 2 });
}
";

    assert_eq!(
        strings("src/send.ts", script),
        vec![
            text(constant("get_item"), Site::Assigned("text".to_owned()), 2, &["send"]),
            text(constant("list_items"), Site::Assigned("text".to_owned()), 3, &["send"]),
        ]
    );
}

#[test]
fn reports_a_decorators_arguments_and_the_empty_string_for_one_given_none() {
    let script = "\
@Controller('items')
export class Items {
  @Get()
  list() {}
  @Get(':id')
  one() {}
  @Injectable
  other() {}
}
";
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
}

#[test]
fn gives_a_calls_receiver_chain_through_calls_and_names_bound_once_in_the_same_function() {
    let script = "\
const outer = app.group('/top');
export function routes(app: App) {
  app.group('/v1').group('/items').get('/{id}');
  const items = app.group('/orders');
  items.get('/{id}');
  outer.get('/x');
}
";
    let group = |prefix: &str, outer: Option<Box<Receiver>>| {
        Some(Box::new(Receiver {
            call: named("app.group"),
            strings: vec![Given {
                position: Position::Index(0),
                value: constant(prefix),
            }],
            outer,
        }))
    };
    let get = |receiver: Option<Box<Receiver>>| {
        Site::Argument(Argument {
            call: named("get"),
            position: Position::Index(0),
            receiver,
        })
    };
    let found: Vec<Text> = strings("src/routes.ts", script)
        .into_iter()
        .filter(|found| matches!(&found.site, Site::Argument(argument) if argument.call.name.ends_with("get")))
        .collect();

    assert_eq!(
        found,
        vec![
            text(
                constant("/{id}"),
                get(Some(Box::new(Receiver {
                    call: named("group"),
                    strings: vec![Given {
                        position: Position::Index(0),
                        value: constant("/items"),
                    }],
                    outer: group("/v1", None),
                }))),
                3,
                &["routes"]
            ),
            text(
                constant("/{id}"),
                Site::Argument(Argument {
                    call: named("items.get"),
                    position: Position::Index(0),
                    receiver: group("/orders", None),
                }),
                5,
                &["routes"]
            ),
            text(
                constant("/x"),
                Site::Argument(Argument {
                    call: named("outer.get"),
                    position: Position::Index(0),
                    receiver: None,
                }),
                6,
                &["routes"]
            ),
        ]
    );
}
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --bins -- strings::tests:: imports::tests::
```

Expected: no test runs, since no module declares the test files yet: the output ends `test result: ok. 0
passed`. The tasks are applied whole (decision 17).

- [ ] **Step 3: Write the code**

```rust edit path=src/facts.rs
<<<<<<< find
/// A symbol as a use names it, resolved where the reader could resolve it (yak-graph spec FACT-3).
#[derive(Debug, PartialEq)]
=======
/// A symbol as a use names it, resolved where the reader could resolve it (yak-graph spec FACT-3).
#[derive(Clone, Debug, PartialEq)]
>>>>>>> replace
<<<<<<< find
/// The call a string or a reference is an argument of.
#[derive(Debug, PartialEq)]
=======
/// The call a string or a reference is an argument of.
#[derive(Clone, Debug, PartialEq)]
>>>>>>> replace
<<<<<<< find
/// `app.MapGroup("/v1").MapGroup("/items")`.
#[derive(Debug, PartialEq)]
=======
/// `app.MapGroup("/v1").MapGroup("/items")`.
#[derive(Clone, Debug, PartialEq)]
>>>>>>> replace
<<<<<<< find
/// A string argument of a receiver's call.
#[derive(Debug, PartialEq)]
=======
/// A string argument of a receiver's call.
#[derive(Clone, Debug, PartialEq)]
>>>>>>> replace
<<<<<<< find
/// A string's value (yak-graph spec FACT-4).
#[derive(Debug, PartialEq)]
=======
/// A string's value (yak-graph spec FACT-4).
#[derive(Clone, Debug, PartialEq)]
>>>>>>> replace
<<<<<<< find
/// A part of a template.
#[derive(Debug, PartialEq)]
=======
/// A part of a template.
#[derive(Clone, Debug, PartialEq)]
>>>>>>> replace
<<<<<<< find
/// How a string is used (yak-graph spec FACT-1).
#[derive(Debug, PartialEq)]
=======
/// How a string is used (yak-graph spec FACT-1).
#[derive(Clone, Debug, PartialEq)]
>>>>>>> replace
```

```rust edit path=src/hand_off/rules.rs
<<<<<<< find
/// Which argument of a call or attribute.
#[derive(Debug, PartialEq)]
=======
/// Which argument of a call or attribute.
#[derive(Clone, Debug, PartialEq)]
>>>>>>> replace
```

```rust edit path=src/imports.rs
<<<<<<< find
//! PARSE-1 to PARSE-4, IMP-1 to IMP-4, USE-1, USE-2; comparison spec DYN-1 to DYN-3).
=======
//! PARSE-1 to PARSE-4, IMP-1 to IMP-4, USE-1, USE-2; comparison spec DYN-1 to DYN-3); and, for the
//! graph, each place its code names an import's binding or one of its own exports (yak-graph spec
//! FACT-1).

#[cfg(test)]
mod tests;
>>>>>>> replace
<<<<<<< find
use crate::functions::{self, Unit};
=======
use crate::functions::{self, Unit};
use crate::strings::{self, Text};
>>>>>>> replace
<<<<<<< find
    pub lists: Vec<List>,
=======
    pub lists: Vec<List>,
    /// Each place its code names an import's binding or one of its own exports, where its facts are read
    /// (yak-graph spec FACT-1).
    pub refers: Vec<Refer>,
    /// The strings its code uses, and where, where its facts are read (yak-graph spec FACT-1, FACT-4).
    pub strings: Vec<Text>,
}

/// One place a script's code names an import's binding, or one of the script's own exports (yak-graph
/// spec FACT-1).
#[derive(Debug, PartialEq, Eq)]
pub struct Refer {
    /// What it names.
    pub to: Named,
    /// The line it is on, counted from one.
    pub line: usize,
    /// The script's own exports whose declaration holds it; none when it lies outside every one.
    pub within: Vec<String>,
}

/// What a place in a script's code names.
#[derive(Debug, PartialEq, Eq)]
pub enum Named {
    /// An export of what the import at this place in the list leads to, by its name, or none for every
    /// export.
    Import {
        /// The import's place in the list of imports.
        import: usize,
        /// The export's name, or none for every export.
        name: Option<String>,
    },
    /// The script's own export of this name.
    Own(String),
}

/// The script's own exports, each with the code of its declaration.
#[derive(Debug, Default)]
pub struct Holders(Vec<(Span, String)>);

impl Holders {
    /// The names of the exports whose declaration holds the offset given, each once, in the order of the
    /// exports.
    pub fn of(&self, offset: u32) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();

        for (span, name) in &self.0 {
            if span.start <= offset && offset < span.end && !names.contains(name) {
                names.push(name.clone());
            }
        }

        names
    }
>>>>>>> replace
<<<<<<< find
/// PARSE-1), and its statement lists through the lens where one is given (duplication spec COPY-5).
pub fn read(path: &str, text: &str, lens: Option<&Lens>) -> Result<Read, Broken> {
    read_as(text, source_type(path), false, lens)
=======
/// PARSE-1), its statement lists through the lens where one is given (duplication spec COPY-5), and, when
/// `facts` says so, where its code names things and the strings it uses (yak-graph spec FACT-1).
pub fn read(path: &str, text: &str, lens: Option<&Lens>, facts: bool) -> Result<Read, Broken> {
    read_as(text, source_type(path), false, lens, facts)
>>>>>>> replace
<<<<<<< find
pub fn read_block(text: &str, lang: Option<&str>, lens: Option<&Lens>) -> Option<Result<Read, Broken>> {
=======
pub fn read_block(text: &str, lang: Option<&str>, lens: Option<&Lens>, facts: bool) -> Option<Result<Read, Broken>> {
>>>>>>> replace
<<<<<<< find
    Some(read_as(text, source_type, true, lens))
=======
    Some(read_as(text, source_type, true, lens, facts))
}

/// The places each import given is used, as its uses say, each outside every export, with an import that
/// brings in no name using all of its target: for a file whose code is not parsed whole, as an MDX
/// document's or an HTML page's (yak-graph spec FACT-1).
pub fn outside(imports: &[Import]) -> Vec<Refer> {
    let mut refers = Vec::new();

    for (index, import) in imports.iter().enumerate() {
        let every = import.names.is_empty() && import.uses.is_empty();

        refers.extend(
            import
                .uses
                .iter()
                .map(|used| (used.name.clone(), used.line))
                .chain(every.then_some((None, import.line)))
                .map(|(name, line)| Refer {
                    to: Named::Import { import: index, name },
                    line,
                    within: Vec::new(),
                }),
        );
    }

    refers
>>>>>>> replace
<<<<<<< find
    parse(text, SourceType::jsx().with_module(true), false, None).map(|read| {
=======
    parse(text, SourceType::jsx().with_module(true), false, None, false).map(|read| {
>>>>>>> replace
<<<<<<< find
fn read_as(text: &str, source_type: SourceType, component: bool, lens: Option<&Lens>) -> Result<Read, Broken> {
    let module = source_type.with_module(true);

    match parse(text, module, component, lens) {
        Ok(read) => Ok(read),
        Err(broken) => parse(text, module.with_script(true), component, lens).map_err(|_| broken),
=======
fn read_as(
    text: &str,
    source_type: SourceType,
    component: bool,
    lens: Option<&Lens>,
    facts: bool,
) -> Result<Read, Broken> {
    let module = source_type.with_module(true);

    match parse(text, module, component, lens, facts) {
        Ok(read) => Ok(read),
        Err(broken) => parse(text, module.with_script(true), component, lens, facts).map_err(|_| broken),
>>>>>>> replace
<<<<<<< find
/// keeps its tokens, and the statement lists are read too (duplication spec COPY-5).
fn parse(text: &str, source_type: SourceType, component: bool, lens: Option<&Lens>) -> Result<Read, Broken> {
=======
/// keeps its tokens, and the statement lists are read too (duplication spec COPY-5). With `facts`, the
/// places its code names things and the strings it uses are read too (yak-graph spec FACT-1).
fn parse(
    text: &str,
    source_type: SourceType,
    component: bool,
    lens: Option<&Lens>,
    facts: bool,
) -> Result<Read, Broken> {
>>>>>>> replace
<<<<<<< find
        loads: Vec::new(),
=======
        loads: Vec::new(),
        holders: Vec::new(),
        named: Vec::new(),
>>>>>>> replace
<<<<<<< find
    finder.used();

    // The functions are found and scored in the same parse (complexity spec FN-3), and the statements
=======
    finder.used();

    let holders = Holders(std::mem::take(&mut finder.holders));
    let (refers, strings) = if facts {
        let refers = std::mem::take(&mut finder.named)
            .into_iter()
            .map(|(to, offset)| Refer {
                to,
                line: lines.at(offset),
                within: holders.of(offset),
            })
            .collect();

        (refers, strings::find(&parsed.program, &semantic, &lines, &holders))
    } else {
        (Vec::new(), Vec::new())
    };

    // The functions are found and scored in the same parse (complexity spec FN-3), and the statements
>>>>>>> replace
<<<<<<< find
        lists,
=======
        lists,
        refers,
        strings,
>>>>>>> replace
<<<<<<< find
    loads: Vec<(usize, NodeId, bool)>,
=======
    loads: Vec<(usize, NodeId, bool)>,
    /// The code of each of the script's own exports' declarations, with the export's name (yak-graph spec
    /// FACT-1).
    holders: Vec<(Span, String)>,
    /// Each place the code names an import's binding or an own export, by its offset (yak-graph spec
    /// FACT-1).
    named: Vec<(Named, u32)>,
>>>>>>> replace
<<<<<<< find
        let scoping = self.semantic.scoping();
        let is_type = symbol.is_some_and(|symbol| !scoping.symbol_flags(symbol).is_value());
=======
        let scoping = self.semantic.scoping();
        let nodes = self.semantic.nodes();
        let is_type = symbol.is_some_and(|symbol| !scoping.symbol_flags(symbol).is_value());
>>>>>>> replace
<<<<<<< find
        });

        if let Some(export) = found.iter_mut().find(|export| export.name == name) {
=======
        });

        // The export's declaration holds the code it is made of, and each other place that names it is a
        // place the file uses it (yak-graph spec FACT-1).
        // A class's decorators, written before it, are part of its declaration.
        let holder = symbol.map_or(span, |symbol| match nodes.kind(scoping.symbol_declaration(symbol)) {
            AstKind::Class(class) => Span::new(
                class
                    .decorators
                    .iter()
                    .map(|decorator| decorator.span.start)
                    .fold(class.span.start, u32::min),
                class.span.end,
            ),
            declaration => declaration.span(),
        });

        self.holders.push((holder, name.clone()));

        for reference in symbol
            .into_iter()
            .flat_map(|symbol| scoping.get_resolved_references(symbol))
        {
            if !self.exporting(reference.node_id()) {
                self.named
                    .push((Named::Own(name.clone()), nodes.kind(reference.node_id()).span().start));
            }
        }

        if let Some(export) = found.iter_mut().find(|export| export.name == name) {
>>>>>>> replace
<<<<<<< find
                };

                if uses.iter().all(|earlier| earlier.name != used_name) {
=======
                };

                self.named.push((
                    Named::Import {
                        import,
                        name: used_name.clone(),
                    },
                    nodes.kind(node).span().start,
                ));

                if uses.iter().all(|earlier| earlier.name != used_name) {
>>>>>>> replace
<<<<<<< find
                self.uses_every(import);
=======
                self.uses_every(import);
                self.named.push((
                    Named::Import { import, name: None },
                    self.semantic.nodes().kind(node).span().start,
                ));
>>>>>>> replace
<<<<<<< find
                let line = self.lines.at(offset);
=======
                let line = self.lines.at(offset);

                self.named.push((
                    Named::Import {
                        import,
                        name: Some(name.clone()),
                    },
                    offset,
                ));

>>>>>>> replace
<<<<<<< find
        );

        for specifier in declaration.specifiers.iter().flatten() {
=======
        );

        // An import that brings in no name loads its target for what running it does, which uses all of it.
        if declaration.specifiers.is_none() {
            self.named
                .push((Named::Import { import, name: None }, declaration.span.start));
        }

        for specifier in declaration.specifiers.iter().flatten() {
>>>>>>> replace
<<<<<<< find
        }

        match qualifier {
=======
        }

        // The place names what it reads off the file, or all of the file (yak-graph spec FACT-1).
        let read = if let Some(TSImportTypeQualifier::Identifier(identifier)) = qualifier {
            Some(identifier.name.to_string())
        } else {
            None
        };

        self.named.push((
            Named::Import {
                import: found,
                name: read,
            },
            import.span.start,
        ));

        match qualifier {
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
mod stop;
=======
mod stop;
mod strings;
>>>>>>> replace
```

```rust edit path=src/pages.rs
<<<<<<< find
use crate::imports::{self, Broken, DEFAULT, EVERY, Form, Import, Name, Read, Used};
=======
use crate::imports::{self, Broken, DEFAULT, EVERY, Form, Import, Name, Named, Read, Refer, Used};
use crate::strings::Text;
>>>>>>> replace
<<<<<<< find
pub fn vue(text: &str, lens: Option<&Lens>) -> Result<(Read, Vec<Skipped>), Broken> {
=======
///
/// With `facts`, the places its blocks name things and the strings they use are read too, each counted in
/// the file, and its template and each `src` are places outside every export (yak-graph spec FACT-1).
pub fn vue(text: &str, lens: Option<&Lens>, facts: bool) -> Result<(Read, Vec<Skipped>), Broken> {
>>>>>>> replace
<<<<<<< find
            read.imports.push(source(src, line));
=======
            read.imports.push(source(src, line));
            read.refers.push(Refer {
                to: Named::Import {
                    import: read.imports.len() - 1,
                    name: None,
                },
                line,
                within: Vec::new(),
            });
>>>>>>> replace
<<<<<<< find
        match imports::read_block(&text[block.content.clone()], lang, lens) {
=======
        match imports::read_block(&text[block.content.clone()], lang, lens, facts) {
>>>>>>> replace
<<<<<<< find
                let setup = block.tag.attribute("setup").is_some();

                read.imports.extend(found.imports.into_iter().map(|import| {
=======
                let setup = block.tag.attribute("setup").is_some();
                let before = read.imports.len();

                placed(&mut read, found.refers, found.strings, before, above);

                for import in found.imports {
>>>>>>> replace
<<<<<<< find
                    }

                    import
                }));
=======
                        read.refers.extend(templated(&import, read.imports.len(), &named));
                    }

                    read.imports.push(import);
                }
>>>>>>> replace
<<<<<<< find
        .collect();

    Ok((read, skipped))
=======
        .collect();
    // The template is the component's own code, outside every export.
    read.refers.extend(read.named.iter().filter_map(|used| {
        used.name.clone().map(|name| Refer {
            to: Named::Own(name),
            line: used.line,
            within: Vec::new(),
        })
    }));

    Ok((read, skipped))
}

/// Adds a block's places that name things and its strings to the component's, with their lines and their
/// imports' places counted in the file: `before` imports and `above` lines come before the block's
/// (yak-graph spec FACT-1).
fn placed(read: &mut Read, refers: Vec<Refer>, strings: Vec<Text>, before: usize, above: usize) {
    read.refers.extend(refers.into_iter().map(|refer| Refer {
        to: match refer.to {
            Named::Import { import, name } => Named::Import {
                import: import + before,
                name,
            },
            own @ Named::Own(_) => own,
        },
        line: refer.line + above,
        within: refer.within,
    }));
    read.strings.extend(strings.into_iter().map(|mut string| {
        string.line += above;
        string
    }));
}

/// The places a component's template names the bindings of a `<script setup>` block's import, at the
/// place given in the component's list, each outside every export (yak-graph spec FACT-1).
fn templated(import: &Import, index: usize, named: &BTreeMap<String, usize>) -> Vec<Refer> {
    import
        .names
        .iter()
        .filter_map(|Name { name, local, .. }| {
            let line = local.as_ref().and_then(|local| named.get(local))?;

            Some(Refer {
                to: Named::Import {
                    import: index,
                    name: (name != EVERY).then(|| name.clone()),
                },
                line: *line,
                within: Vec::new(),
            })
        })
        .collect()
>>>>>>> replace
<<<<<<< find
        Read {
=======
        Read {
            refers: imports::outside(&imports),
>>>>>>> replace
<<<<<<< find
    Read {
        imports,
=======
    Read {
        refers: imports::outside(&imports),
        imports,
>>>>>>> replace
```

```rust edit path=src/scripts.rs
<<<<<<< find
        match stages.time("scriptsParse", || one(file, bytes, lens)) {
=======
        match stages.time("scriptsParse", || one(file, bytes, lens, false)) {
>>>>>>> replace
<<<<<<< find
/// file's (duplication spec COPY-4).
fn one(file: &File, bytes: io::Result<Vec<u8>>, lens: Option<&Lens>) -> Result<(Read, Vec<Skipped>), Unread> {
=======
/// file's (duplication spec COPY-4); with `facts`, the places its code names things and the strings it
/// uses (yak-graph spec FACT-1).
fn one(
    file: &File,
    bytes: io::Result<Vec<u8>>,
    lens: Option<&Lens>,
    facts: bool,
) -> Result<(Read, Vec<Skipped>), Unread> {
>>>>>>> replace
<<<<<<< find
        Kind::Vue => pages::vue(text, lens).map_err(broken),
        Kind::Mdx => Ok(pages::mdx(text)),
        Kind::Page => Ok((pages::html(text), Vec::new())),
        _ => imports::read(path, text, lens.filter(|_| matches!(file.kind, Kind::Script)))
=======
        Kind::Vue => pages::vue(text, lens, facts).map_err(broken),
        Kind::Mdx => Ok(pages::mdx(text)),
        Kind::Page => Ok((pages::html(text), Vec::new())),
        _ => imports::read(path, text, lens.filter(|_| matches!(file.kind, Kind::Script)), facts)
>>>>>>> replace
```

```rust path=src/strings.rs
//! The string constants a script uses, and where: as a call's argument, as a decorator's, as the value
//! assigned to a member, or as the value of a declared constant, local, property or object member; each
//! with its value worked out from the file's own constants where it can be, as a template where it holds
//! parts known only at run time, and as unknown otherwise (yak-graph spec FACT-1, FACT-2, FACT-4, FACT-7).
//!
//! A value is worked out within its file only: a name bound once in the file to a value that can be
//! worked out stands for that value, and a name imported from another file, a parameter or anything
//! else is known only at run time.

#[cfg(test)]
mod tests;

use oxc_ast::AstKind;
use oxc_ast::ast::{
    Argument as Passed, AssignmentExpression, AssignmentOperator, AssignmentTarget, BinaryExpression, BinaryOperator,
    CallExpression, Decorator, Expression, IdentifierReference, NewExpression, ObjectExpression, ObjectPropertyKind,
    Program, PropertyDefinition, PropertyKind, StaticMemberExpression, TemplateLiteral, VariableDeclarator,
};
use oxc_ast_visit::{Visit, walk};
use oxc_semantic::{AstNode, NodeId, Reference, Semantic, SymbolId};
use oxc_span::{GetSpan, Span};

use crate::facts::{Argument, Given, Piece, Receiver, Site, Target, Value};
use crate::hand_off::rules::Position;
use crate::imports::{Holders, Lines};

/// How many names or calls deep a value or a receiver is followed before it is taken as known only at
/// run time, so that names bound to each other in a circle end.
const DEPTH: usize = 32;

/// One string a script uses, and where.
#[derive(Debug, PartialEq)]
pub struct Text {
    /// Its value.
    pub value: Value,
    /// How it is used.
    pub site: Site,
    /// The line it is on, counted from one.
    pub line: usize,
    /// The file's own exports whose declaration holds it; none when it lies outside every one.
    pub within: Vec<String>,
}

/// The strings a parsed script uses, in the order of the code.
pub fn find<'a>(program: &Program<'a>, semantic: &Semantic<'a>, lines: &Lines<'_>, holders: &Holders) -> Vec<Text> {
    let mut finder = Finder {
        semantic,
        lines,
        holders,
        declared: Vec::new(),
        found: Vec::new(),
    };

    finder.visit_program(program);

    finder.found
}

/// Walks a program and collects its strings.
struct Finder<'s, 'a> {
    semantic: &'s Semantic<'a>,
    lines: &'s Lines<'s>,
    holders: &'s Holders,
    /// The object literals a declaration's value holds, whose members are declared rather than assigned.
    declared: Vec<Span>,
    found: Vec<Text>,
}

impl<'a> Finder<'_, 'a> {
    /// Records a string at the offset given.
    fn found(&mut self, value: Value, site: Site, offset: u32) {
        self.found.push(Text {
            value,
            site,
            line: self.lines.at(offset),
            within: self.holders.of(offset),
        });
    }

    /// Records each argument of a call that may be a string, up to the first spread, which leaves the
    /// positions after it unknown.
    fn called(&mut self, callee: &Expression<'a>, arguments: &[Passed<'a>]) {
        let Some(name) = written(callee) else {
            return;
        };
        let receiver = self.receiver(callee, 0);

        for (position, argument) in (0..).zip(arguments) {
            let Some(expression) = argument.as_expression() else {
                break;
            };

            if let Some(value) = self.value(expression, 0) {
                let site = Site::Argument(Argument {
                    call: target(name.clone()),
                    position: Position::Index(position),
                    receiver: receiver.clone(),
                });

                self.found(value, site, expression.span().start);
            }
        }
    }

    /// The call whose result a call is made on, in turn, when its callee is a member of one: directly, or
    /// through a name bound once, in the same function, to its result.
    fn receiver(&self, callee: &Expression<'a>, depth: usize) -> Option<Box<Receiver>> {
        let Expression::StaticMemberExpression(member) = callee.get_inner_expression() else {
            return None;
        };
        let call = self.made_by(&member.object, depth)?;

        Some(Box::new(Receiver {
            call: target(written(&call.callee)?),
            strings: self.given(&call.arguments),
            outer: self.receiver(&call.callee, depth + 1),
        }))
    }

    /// The call an expression is the result of: the call itself, or the call a name is bound to once, in
    /// the same function as the expression.
    fn made_by(&self, object: &'a Expression<'a>, depth: usize) -> Option<&'a CallExpression<'a>> {
        if depth > DEPTH {
            return None;
        }

        match object.get_inner_expression() {
            Expression::CallExpression(call) => Some(call),
            Expression::Identifier(identifier) => {
                let declarator = self.bound_once(identifier)?;
                let same = self.function_of(identifier.node_id.get()) == self.function_of(declarator.node_id.get());

                match declarator.init.as_ref().map(Expression::get_inner_expression) {
                    Some(Expression::CallExpression(call)) if same => Some(call),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The node of the function or arrow function that holds a node, or none at the top of the script.
    fn function_of(&self, node: NodeId) -> Option<NodeId> {
        self.semantic
            .nodes()
            .ancestors(node)
            .find(|ancestor| {
                matches!(
                    ancestor.kind(),
                    AstKind::Function(_) | AstKind::ArrowFunctionExpression(_)
                )
            })
            .map(AstNode::id)
    }

    /// The arguments of a receiver's call that may be strings, each with its position.
    fn given(&self, arguments: &[Passed<'a>]) -> Vec<Given> {
        let mut given = Vec::new();

        for (position, argument) in (0..).zip(arguments) {
            let Some(expression) = argument.as_expression() else {
                break;
            };

            if let Some(value) = self.value(expression, 0) {
                given.push(Given {
                    position: Position::Index(position),
                    value,
                });
            }
        }

        given
    }

    /// The declarator that binds a name, when the name is bound by one and never assigned again.
    fn bound_once(&self, identifier: &IdentifierReference<'a>) -> Option<&'a VariableDeclarator<'a>> {
        let scoping = self.semantic.scoping();
        let symbol: SymbolId = scoping.get_reference(identifier.reference_id()).symbol_id()?;

        if scoping.get_resolved_references(symbol).any(Reference::is_write) {
            return None;
        }

        match self.semantic.nodes().kind(scoping.symbol_declaration(symbol)) {
            AstKind::VariableDeclarator(declarator) => Some(declarator),
            _ => None,
        }
    }

    /// The value of an expression that may be a string: a constant, a template, or unknown; none for one
    /// that is never a string, as a number, a function or an object.
    fn value(&self, expression: &Expression<'a>, depth: usize) -> Option<Value> {
        if depth > DEPTH {
            return Some(Value::Unknown);
        }

        match expression.get_inner_expression() {
            Expression::StringLiteral(literal) => Some(Value::Constant(literal.value.display().to_string())),
            Expression::TemplateLiteral(template) => Some(self.template(template, depth)),
            Expression::BinaryExpression(sum) if sum.operator == BinaryOperator::Addition => self.sum(sum, depth),
            Expression::Identifier(identifier) => self.named(identifier, depth),
            Expression::StaticMemberExpression(member) => Some(self.member(member, depth).unwrap_or(Value::Unknown)),
            Expression::NumericLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::BigIntLiteral(_)
            | Expression::RegExpLiteral(_)
            | Expression::ObjectExpression(_)
            | Expression::ArrayExpression(_)
            | Expression::ArrowFunctionExpression(_)
            | Expression::FunctionExpression(_)
            | Expression::ClassExpression(_)
            | Expression::JSXElement(_)
            | Expression::JSXFragment(_) => None,
            _ => Some(Value::Unknown),
        }
    }

    /// The value of a name: the value it is bound to once, where it is bound to one in the file; none for
    /// `undefined`; unknown otherwise.
    fn named(&self, identifier: &IdentifierReference<'a>, depth: usize) -> Option<Value> {
        let scoping = self.semantic.scoping();

        if scoping.get_reference(identifier.reference_id()).symbol_id().is_none() && identifier.name == "undefined" {
            return None;
        }

        match self
            .bound_once(identifier)
            .and_then(|declarator| declarator.init.as_ref())
        {
            Some(init) => self.value(init, depth + 1),
            None => Some(Value::Unknown),
        }
    }

    /// The value of a member read by its name off an object literal a name is bound to once.
    fn member(&self, member: &StaticMemberExpression<'a>, depth: usize) -> Option<Value> {
        let object = self.object_of(&member.object, depth + 1)?;

        self.value(property(object, &member.property.name)?, depth + 1)
    }

    /// The object literal an expression stands for: one a name is bound to once, or a member of one.
    fn object_of(&self, expression: &Expression<'a>, depth: usize) -> Option<&'a ObjectExpression<'a>> {
        if depth > DEPTH {
            return None;
        }

        let value = match expression.get_inner_expression() {
            Expression::Identifier(identifier) => self.bound_once(identifier)?.init.as_ref()?,
            Expression::StaticMemberExpression(member) => {
                property(self.object_of(&member.object, depth + 1)?, &member.property.name)?
            }
            _ => return None,
        };

        match value.get_inner_expression() {
            Expression::ObjectExpression(object) => Some(object),
            _ => None,
        }
    }

    /// A template literal's value: its text, with each part worked out where it can be and a hole where
    /// it cannot.
    fn template(&self, template: &TemplateLiteral<'a>, depth: usize) -> Value {
        let mut pieces = Vec::new();

        for (index, quasi) in template.quasis.iter().enumerate() {
            let text = quasi
                .value
                .cooked
                .map_or_else(|| quasi.value.raw.to_string(), |cooked| cooked.display().to_string());

            pieces.push(Piece::Literal(text));

            if let Some(expression) = template.expressions.get(index) {
                pieces.extend(self.pieces(expression, depth));
            }
        }

        joined(pieces)
    }

    /// The value of `+` when either side may be a string: its sides joined, each a hole where it is known
    /// only at run time; none when neither side is ever a string.
    fn sum(&self, sum: &BinaryExpression<'a>, depth: usize) -> Option<Value> {
        let left = self.value(&sum.left, depth + 1);
        let right = self.value(&sum.right, depth + 1);
        let text = |value: &Option<Value>| matches!(value, Some(Value::Constant(_) | Value::Template(_)));

        if !text(&left) && !text(&right) {
            return left.or(right).map(|_| Value::Unknown);
        }

        let mut pieces = parts(left);

        pieces.extend(parts(right));

        Some(joined(pieces))
    }

    /// The pieces an expression in a template stands for.
    fn pieces(&self, expression: &Expression<'a>, depth: usize) -> Vec<Piece> {
        parts(self.value(expression, depth + 1))
    }

    /// Records the members of an object literal a declaration's value holds, each named by its path from
    /// the object, as `items.byId`; an object it holds is followed in turn.
    fn members(&mut self, object: &ObjectExpression<'a>, path: &str) {
        self.declared.push(object.span);

        for property in &object.properties {
            let ObjectPropertyKind::ObjectProperty(property) = property else {
                continue;
            };
            let Some(key) = property
                .key
                .static_name()
                .filter(|_| property.kind == PropertyKind::Init)
            else {
                continue;
            };
            let named = if path.is_empty() {
                key.display().to_string()
            } else {
                format!("{path}.{}", key.display())
            };

            match property.value.get_inner_expression() {
                Expression::ObjectExpression(inner) => self.members(inner, &named),
                value => {
                    if let Some(value) = textual(self.value(value, 0)) {
                        self.found(value, Site::Declared(named), property.value.span().start);
                    }
                }
            }
        }
    }

    /// Records the value a declaration gives a name: an object literal's members, or a string.
    fn declares(&mut self, name: String, value: &Expression<'a>) {
        match value.get_inner_expression() {
            Expression::ObjectExpression(object) => self.members(object, ""),
            inner => {
                if let Some(value) = textual(self.value(inner, 0)) {
                    self.found(value, Site::Declared(name), inner.span().start);
                }
            }
        }
    }
}

impl<'a> Visit<'a> for Finder<'_, 'a> {
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        self.called(&call.callee, &call.arguments);

        walk::walk_call_expression(self, call);
    }

    fn visit_new_expression(&mut self, call: &NewExpression<'a>) {
        self.called(&call.callee, &call.arguments);

        walk::walk_new_expression(self, call);
    }

    fn visit_decorator(&mut self, decorator: &Decorator<'a>) {
        let (callee, arguments) = match decorator.expression.get_inner_expression() {
            Expression::CallExpression(call) => (&call.callee, Some(&call.arguments)),
            callee => (callee, None),
        };
        let Some(name) = written(callee) else {
            walk::walk_decorator(self, decorator);
            return;
        };
        let attribute = |position| Site::Attribute {
            name: target(name.clone()),
            position: Position::Index(position),
        };

        match arguments {
            // A decorator given no argument is a use of the empty string as its first (yak-graph spec
            // FACT-7).
            None => self.found(Value::Constant(String::new()), attribute(0), decorator.span.start),
            Some(arguments) if arguments.is_empty() => {
                self.found(Value::Constant(String::new()), attribute(0), decorator.span.start);
            }
            Some(arguments) => {
                for (position, argument) in (0..).zip(arguments.iter()) {
                    let Some(expression) = argument.as_expression() else {
                        break;
                    };

                    if let Some(value) = self.value(expression, 0) {
                        self.found(value, attribute(position), expression.span().start);
                    }
                }

                for argument in arguments {
                    self.visit_argument(argument);
                }
            }
        }
    }

    fn visit_variable_declarator(&mut self, declarator: &VariableDeclarator<'a>) {
        if let (Some(identifier), Some(init)) = (declarator.id.get_binding_identifier(), &declarator.init) {
            let once = !self
                .semantic
                .scoping()
                .get_resolved_references(identifier.symbol_id())
                .any(Reference::is_write);

            if once {
                self.declares(identifier.name.to_string(), init);
            }
        }

        walk::walk_variable_declarator(self, declarator);
    }

    fn visit_property_definition(&mut self, property: &PropertyDefinition<'a>) {
        if let (Some(name), Some(value)) = (property.key.static_name(), &property.value) {
            self.declares(name.display().to_string(), value);
        }

        walk::walk_property_definition(self, property);
    }

    fn visit_object_expression(&mut self, object: &ObjectExpression<'a>) {
        // The members of an object a declaration holds are declared, and found with it.
        if !self.declared.contains(&object.span) {
            for property in &object.properties {
                if let ObjectPropertyKind::ObjectProperty(property) = property
                    && property.kind == PropertyKind::Init
                    && let Some(key) = property.key.static_name()
                    && let Some(value) = textual(self.value(&property.value, 0))
                {
                    self.found(
                        value,
                        Site::Assigned(key.display().to_string()),
                        property.value.span().start,
                    );
                }
            }
        }

        walk::walk_object_expression(self, object);
    }

    fn visit_assignment_expression(&mut self, assignment: &AssignmentExpression<'a>) {
        if assignment.operator == AssignmentOperator::Assign
            && let AssignmentTarget::StaticMemberExpression(member) = &assignment.left
            && let Some(value) = textual(self.value(&assignment.right, 0))
        {
            self.found(
                value,
                Site::Assigned(member.property.name.to_string()),
                assignment.right.span().start,
            );
        }

        walk::walk_assignment_expression(self, assignment);
    }
}

/// The name a callee is written as: a name, or members read by name off one, as `api.items.get`; only
/// the names after anything else, as `get` in `client().get`; none for any other callee.
fn written(callee: &Expression<'_>) -> Option<String> {
    match callee.get_inner_expression() {
        Expression::Identifier(identifier) => Some(identifier.name.to_string()),
        Expression::StaticMemberExpression(member) => Some(match written(&member.object) {
            Some(before) => format!("{before}.{}", member.property.name),
            None => member.property.name.to_string(),
        }),
        _ => None,
    }
}

/// The value an object literal gives the member of the name given: the last it writes, as JavaScript
/// keeps it.
fn property<'a>(object: &'a ObjectExpression<'a>, name: &str) -> Option<&'a Expression<'a>> {
    object.properties.iter().rev().find_map(|property| match property {
        ObjectPropertyKind::ObjectProperty(property)
            if property.kind == PropertyKind::Init
                && property
                    .key
                    .static_name()
                    .is_some_and(|key| key.display().to_string() == name) =>
        {
            Some(&property.value)
        }
        _ => None,
    })
}

/// A call's name as the script writes it, which the reader does not resolve.
fn target(name: String) -> Target {
    Target {
        name,
        full: None,
        namespaces: Vec::new(),
        arity: 0,
        package: None,
    }
}

/// A value that is a constant or a template; none for one known only at run time, or never a string.
fn textual(value: Option<Value>) -> Option<Value> {
    value.filter(|value| !matches!(value, Value::Unknown))
}

/// The pieces a value stands for in a template: its text, its own pieces, or a hole.
fn parts(value: Option<Value>) -> Vec<Piece> {
    match value {
        Some(Value::Constant(text)) => vec![Piece::Literal(text)],
        Some(Value::Template(pieces)) => pieces,
        Some(Value::Unknown) | None => vec![Piece::Hole],
    }
}

/// Pieces joined into a value: their text, when no hole is among them; a template otherwise, with text
/// that is side by side joined and empty text left out.
fn joined(pieces: Vec<Piece>) -> Value {
    let mut joined: Vec<Piece> = Vec::new();

    for piece in pieces {
        match (joined.last_mut(), piece) {
            (_, Piece::Literal(text)) if text.is_empty() => {}
            (Some(Piece::Literal(before)), Piece::Literal(text)) => before.push_str(&text),
            (_, piece) => joined.push(piece),
        }
    }

    if joined.iter().any(|piece| matches!(piece, Piece::Hole)) {
        Value::Template(joined)
    } else {
        Value::Constant(
            joined
                .into_iter()
                .map(|piece| match piece {
                    Piece::Literal(text) => text,
                    Piece::Hole => String::new(),
                })
                .collect(),
        )
    }
}
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --bins -- strings::tests:: imports::tests::
```

Expected: the six tests in `strings::tests` and the three in `imports::tests` pass.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
git add src/strings.rs src/strings src/imports src/main.rs src/facts.rs src/hand_off/rules.rs src/imports.rs src/pages.rs src/scripts.rs
git commit -m "feat(graph): record each place a script names a binding and each string it uses"
```

Expected: every gate passes with no warning, clippy's included; the commit is made on
`feat/yak-graph-built-in-facts`.

### Task 2: The built-in reader, through the readers' interface

**Implements:** READ-3, FACT-1, FACT-2, FACT-3, FACT-5

**Test:** `cargo test --release --locked --bins -- readers::`

**Files:**
- Create: `src/readers.rs`, `src/readers/built_in.rs`, `src/readers/built_in/tests.rs`
- Modify: `src/main.rs`, `src/facts.rs`, `src/files.rs`, `src/hand_off.rs`, `src/reading.rs`,
  `src/scripts.rs`, `src/stop.rs`, `src/uses.rs`

**Interfaces:**
- Consumes: Task 1's `imports::{Read, Refer, Named, EVERY}` and `strings::Text`; `hand_off::{HandOff,
  store::Project}`; `files::Listing`; `resolve::{Outcome, Place}`; `facts::*`.
- Produces: `readers::{Reader, Request, Outcome}`; `readers::built_in::BuiltIn`; `facts::Unparsed` and
  `Facts::unparsed`; `scripts::Mode` and `Scripts::unparsed`; `reading::store(handed, listing)`;
  `uses::Landing::{new, of}`; `Stop::text`.

- [ ] **Step 1: Write the failing tests**

```rust path=src/readers/built_in/tests.rs
//! The built-in reader's facts of a made-up project, through the readers' interface (yak-graph spec
//! READ-3, FACT-1 to FACT-6).

use std::fs;
use std::path::PathBuf;

use super::BuiltIn;
use crate::facts::{Argument, Facts, Reference, Site, StringUse, Target, Unparsed, Value};
use crate::files::{File, Kind, Listing};
use crate::hand_off::rules::Position;
use crate::hand_off::store::Project;
use crate::readers::{Outcome, Reader, Request};

/// A folder of the test's own under the system's temporary folder, removed when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// A new folder named for the test and this process, holding the files given.
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let path = std::env::temp_dir().join(format!("yak-analyzer-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);

        for (file, content) in files {
            let full = path.join(file);

            fs::create_dir_all(full.parent().expect("a file has a folder")).expect("the folders can be made");
            fs::write(full, content).expect("the file can be written");
        }

        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// What the built-in reader makes of the files given, each listed as git tracks it, as the project
/// `acme/web`.
fn read(name: &str, files: &[(&str, Kind, &str)]) -> Outcome {
    let written: Vec<(&str, &str)> = files.iter().map(|(path, _, content)| (*path, *content)).collect();
    let folder = Folder::new(name, &written);
    let mut listed: Vec<File> = files
        .iter()
        .map(|(path, kind, _)| File {
            path: (*path).to_owned(),
            kind: *kind,
            tracked: true,
        })
        .collect();

    listed.sort_by(|a, b| a.path.cmp(&b.path));

    let project = Project {
        id: "acme/web".to_owned(),
        root: folder.0.clone(),
        folders: vec![".".to_owned()],
        truncated: false,
        stacks: Vec::new(),
        rules: Vec::new(),
    };
    let listing = Listing {
        files: listed,
        ..Listing::default()
    };

    BuiltIn.read(&Request {
        project: &project,
        listing: &listing,
    })
}

/// The facts of a front end, written in a folder of the name given: a file of routes, a file of calls
/// that uses them, a package and a module built into Node, a file that uses all of the calls' file, and a
/// file that does not parse.
fn front_end(name: &str) -> Facts {
    let manifest = r#"{
  "name": "@acme/web",
  "version": "2.0.0",
  "dependencies": {
    "@acme/ui": "^1.2.0"
  }
}
"#;
    let routes = "export const Uri = { items: { byId: 'items/{0}' } };\nexport const BASE = '/api';\n";
    let api = "\
import { Uri } from './routes';
import { Button } from '@acme/ui';
import { readFile } from 'node:fs';
import { thing } from 'unlisted';
export function load() { return get(Uri.items.byId, '/local', readFile, thing); }
function helper() { return Button; }
export const other = () => helper();
";
    let outcome = read(
        name,
        &[
            ("package.json", Kind::Manifest, manifest),
            ("src/routes.ts", Kind::Script, routes),
            ("src/api.ts", Kind::Script, api),
            (
                "src/index.ts",
                Kind::Script,
                "import * as api from './api';\nconsole.log(api);\n",
            ),
            ("src/broken.ts", Kind::Script, "export const = ;\n"),
        ],
    );

    match outcome {
        Outcome::Read(facts) => facts,
        Outcome::Skipped(why) => panic!("the project is read: {why}"),
    }
}

/// A use from a symbol of the file, at a line.
fn reference(within: &str, to: Target, line: u32) -> Reference {
    Reference {
        within: Some(within.to_owned()),
        to,
        call: None,
        line,
    }
}

/// A use of a symbol the reader resolved.
fn resolved(name: &str, full: &str) -> Target {
    Target {
        name: name.to_owned(),
        full: Some(full.to_owned()),
        namespaces: Vec::new(),
        arity: 0,
        package: None,
    }
}

/// A use the reader could not resolve, with the package that holds it where one is known.
fn unresolved(name: &str, package: Option<&str>) -> Target {
    Target {
        name: name.to_owned(),
        full: None,
        namespaces: Vec::new(),
        arity: 0,
        package: package.map(str::to_owned),
    }
}

#[test]
fn reports_each_file_and_its_exports_with_star_for_the_files_own_code() {
    let facts = front_end("built-in-declarations");
    let declared: Vec<(&str, Vec<String>)> = facts
        .files
        .iter()
        .map(|file| {
            (
                file.path.as_str(),
                file.declarations
                    .iter()
                    .map(|each| format!("{}@{}", each.full_name(), each.line))
                    .collect(),
            )
        })
        .collect();

    assert_eq!(
        declared,
        vec![
            (
                "src/api.ts",
                vec![
                    "src/api.ts.*@1".to_owned(),
                    "src/api.ts.load@5".to_owned(),
                    "src/api.ts.other@7".to_owned(),
                ]
            ),
            ("src/index.ts", vec!["src/index.ts.*@1".to_owned()]),
            (
                "src/routes.ts",
                vec![
                    "src/routes.ts.*@1".to_owned(),
                    "src/routes.ts.Uri@1".to_owned(),
                    "src/routes.ts.BASE@2".to_owned(),
                ]
            ),
        ]
    );
    assert_eq!(
        facts.unparsed,
        vec![Unparsed {
            path: "src/broken.ts".to_owned(),
            reason: "the file does not parse (line 1: Unexpected token)".to_owned(),
        }]
    );
}

#[test]
fn reports_each_use_from_the_export_that_holds_it_to_where_it_lands() {
    let facts = front_end("built-in-references");
    let api = facts
        .files
        .iter()
        .find(|file| file.path == "src/api.ts")
        .expect("the file was read");
    let index = facts
        .files
        .iter()
        .find(|file| file.path == "src/index.ts")
        .expect("the file was read");

    assert_eq!(
        api.references,
        vec![
            reference("src/api.ts.load", resolved("*", "src/api.ts.*"), 5),
            reference("src/api.ts.other", resolved("*", "src/api.ts.*"), 7),
            reference("src/api.ts.load", resolved("Uri", "src/routes.ts.Uri"), 5),
            reference("src/api.ts.*", unresolved("Button", Some("@acme/ui")), 6),
            reference("src/api.ts.load", unresolved("thing", None), 5),
        ]
    );
    assert_eq!(
        index.references,
        vec![
            reference("src/index.ts.*", resolved("*", "src/api.ts.*"), 2),
            reference("src/index.ts.*", resolved("load", "src/api.ts.load"), 2),
            reference("src/index.ts.*", resolved("other", "src/api.ts.other"), 2),
        ]
    );
}

#[test]
fn reports_the_strings_each_export_uses() {
    let facts = front_end("built-in-strings");
    let api = facts
        .files
        .iter()
        .find(|file| file.path == "src/api.ts")
        .expect("the file was read");
    let routes = facts
        .files
        .iter()
        .find(|file| file.path == "src/routes.ts")
        .expect("the file was read");

    let get = |position| {
        Site::Argument(Argument {
            call: unresolved("get", None),
            position: Position::Index(position),
            receiver: None,
        })
    };
    let used = |within: &str, value: Value, site: Site, line: u32| StringUse {
        within: Some(within.to_owned()),
        value,
        site,
        line,
    };

    assert_eq!(
        api.strings,
        vec![
            used("src/api.ts.load", Value::Unknown, get(0), 5),
            used("src/api.ts.load", Value::Constant("/local".to_owned()), get(1), 5),
            used("src/api.ts.load", Value::Unknown, get(2), 5),
            used("src/api.ts.load", Value::Unknown, get(3), 5),
        ]
    );
    assert_eq!(
        routes.strings,
        vec![
            used(
                "src/routes.ts.Uri",
                Value::Constant("items/{0}".to_owned()),
                Site::Declared("items.byId".to_owned()),
                1
            ),
            used(
                "src/routes.ts.BASE",
                Value::Constant("/api".to_owned()),
                Site::Declared("BASE".to_owned()),
                2
            ),
        ]
    );
}

#[test]
fn skips_the_files_it_takes_when_a_package_json_cannot_be_read() {
    assert_eq!(
        read(
            "built-in-skipped",
            &[
                ("package.json", Kind::Manifest, "{ \"name\": "),
                ("src/index.ts", Kind::Script, "export const one = 1;\n"),
            ],
        ),
        Outcome::Skipped(
            "the package.json package.json cannot be read as a JSON object (line 1, column 10); fix it, or declare it \
             as data if it is broken on purpose"
                .to_owned()
        )
    );
}
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --bins -- readers::
```

Expected: no test runs, since no module declares the test file yet: the output ends `test result: ok. 0
passed`. The tasks are applied whole (decision 17).

- [ ] **Step 3: Write the code**

```rust edit path=src/facts.rs
<<<<<<< find
    pub dependencies: Vec<Dependency>,
=======
    pub dependencies: Vec<Dependency>,
    /// The files given that did not parse or could not be read, which are not among the files read
    /// (yak-graph spec FACT-5).
    pub unparsed: Vec<Unparsed>,
}

/// A file a reader was given and could not read: it does not parse, or cannot be read (yak-graph spec
/// FACT-5).
#[derive(Debug, PartialEq)]
pub struct Unparsed {
    /// The file's path from the project's root, with `/` between folders.
    pub path: String,
    /// Why, as the reader says it.
    pub reason: String,
>>>>>>> replace
```

```rust edit path=src/files.rs
<<<<<<< find
#[derive(Debug)]
=======
#[derive(Clone, Debug)]
>>>>>>> replace
<<<<<<< find
#[derive(Debug, Default)]
=======
#[derive(Clone, Debug, Default)]
>>>>>>> replace
```

```rust edit path=src/hand_off.rs
<<<<<<< find
#[derive(Debug, PartialEq)]
=======
#[derive(Clone, Debug, PartialEq)]
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
mod pages;
=======
mod pages;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the commands that read a store's file, `impact` and `links`, come with yak-graph's last plan"
    )
)]
mod readers;
>>>>>>> replace
```

```rust path=src/readers.rs
//! The readers: each reads one language's files in one project and reports facts, through one interface,
//! whether it is a program of its own or the analyzer's built-in reader (yak-graph spec READ-1 to READ-4).
//!
//! A reader reports what is in the code and nothing about what a link means. It is given a project and
//! the project's file list, and reads only the files it takes, from the project's root.

pub mod built_in;

use crate::facts::Facts;
use crate::files::Listing;
use crate::hand_off::store::Project;

/// What a reader is asked to read: one project of the store, with its file list.
pub struct Request<'a> {
    /// The project, with its root, the folders yak's detection looked in and its declarations.
    pub project: &'a Project,
    /// The project's file list, as git lists it (yak-graph spec READ-4).
    pub listing: &'a Listing,
}

/// What reading one project gave.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// The facts of the files the reader takes, those it could not read among them (yak-graph spec
    /// FACT-5).
    Read(Facts),
    /// The reader's files of the project were not read, with why and the fix, so the project is skipped
    /// in part (yak-graph spec SKIP-1).
    Skipped(String),
}

/// A reader: a program of its own, or the analyzer's built-in reader (yak-graph spec READ-3).
pub trait Reader {
    /// Reads the files of the project asked for that the reader takes.
    fn read(&mut self, request: &Request<'_>) -> Outcome;
}
```

```rust path=src/readers/built_in.rs
//! The built-in reader: the analyzer's own reading of a project's TypeScript and JavaScript, made the
//! facts every reader reports, through the readers' interface and with no process (yak-graph spec READ-3,
//! FACT-1 to FACT-6).
//!
//! It reports files and their exports (yak-graph spec FACT-2). Each file it read declares its exports and
//! `*`, the file's own code outside every export's declaration; each export's full name is the file's
//! path, then its name, so two files' exports of one name are two symbols. Each export depends on `*`,
//! since that code may run for any of them; a use inside an export's declaration is that export's, and
//! one outside every export's is `*`'s. A use of an import lands where the existing reading passes it on
//! to, the declaring file's export, or all of that file for a use of every export; a use of a package
//! names the package where a `package.json` above the file lists it (yak-graph spec FACT-3).

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use super::{Outcome, Reader, Request};
use crate::facts::{Declaration, Facts, File, Reference, StringUse, SymbolKind, Target, Unparsed};
use crate::hand_off::HandOff;
use crate::imports::{EVERY, Named, Read};
use crate::reading::{self, Reading};
use crate::resolve::{Outcome as Led, Place};
use crate::uses::Landing;

/// The analyzer's own reader of TypeScript and JavaScript.
pub struct BuiltIn;

impl Reader for BuiltIn {
    /// Reads the project's scripts, type declaration files, Vue components, MDX documents and HTML pages,
    /// with its `package.json` files, tsconfig files and workspace list. A file that cannot be read or
    /// does not parse is a fact of its own; any other fault that stops an audit's reading skips the
    /// files this reader takes, with the fault's line and its fix (yak-graph spec FACT-5).
    fn read(&mut self, request: &Request<'_>) -> Outcome {
        let project = request.project;
        let handed = HandOff {
            root: project.root.clone(),
            folders: project.folders.clone(),
            truncated: project.truncated,
            stacks: project.stacks.clone(),
        };

        match reading::store(&handed, request.listing.clone()) {
            Ok(reading) => Outcome::Read(facts(&reading)),
            Err(stop) => Outcome::Skipped(stop.text().to_owned()),
        }
    }
}

/// The facts of a store's reading of one project.
fn facts(reading: &Reading) -> Facts {
    let landing = Landing::new(&reading.scripts, &reading.resolved);
    let files = reading
        .scripts
        .read
        .iter()
        .map(|(path, read)| file(reading, &landing, path, read))
        .collect();

    Facts {
        files,
        published: Vec::new(),
        dependencies: Vec::new(),
        unparsed: reading
            .scripts
            .unparsed
            .iter()
            .map(|(path, reason)| Unparsed {
                path: path.clone(),
                reason: reason.clone(),
            })
            .collect(),
    }
}

/// The facts of one file that was read.
fn file<'s>(reading: &'s Reading, landing: &Landing<'s>, path: &'s str, read: &'s Read) -> File {
    let mut declarations = vec![export(path, EVERY, 1)];
    let mut references = References::default();

    for each in &read.exports {
        declarations.push(export(path, &each.name, line(each.line)));
        // An export depends on the file's own code outside every export.
        references.add(&full(path, &each.name), resolved(path, read, EVERY), line(each.line));
    }

    for refer in &read.refers {
        let targets = match &refer.to {
            Named::Own(name) => vec![resolved(path, read, name)],
            Named::Import { import, name } => targets(reading, landing, path, read, *import, name.as_deref()),
        };

        for within in holders(path, read, &refer.within) {
            for target in &targets {
                references.add(&within, target.clone(), line(refer.line));
            }
        }
    }

    let strings = read
        .strings
        .iter()
        .flat_map(|text| {
            holders(path, read, &text.within).into_iter().map(|within| StringUse {
                within: Some(within),
                value: text.value.clone(),
                site: text.site.clone(),
                line: line(text.line),
            })
        })
        .collect();

    File {
        path: path.to_owned(),
        declarations,
        references: references.list,
        strings,
        relations: Vec::new(),
    }
}

/// What tells two references apart: the symbol each is in, the name and full name it names, its package
/// and its line.
type Seen = (String, String, Option<String>, Option<String>, u32);

/// The references of one file, each once.
#[derive(Default)]
struct References {
    list: Vec<Reference>,
    seen: BTreeSet<Seen>,
}

impl References {
    /// Adds a use, from the symbol of the full name given, unless it names that symbol itself or was added
    /// already.
    fn add(&mut self, within: &str, to: Target, line: u32) {
        if to.full.as_deref() == Some(within) {
            return;
        }

        let key = (
            within.to_owned(),
            to.name.clone(),
            to.full.clone(),
            to.package.clone(),
            line,
        );

        if self.seen.insert(key) {
            self.list.push(Reference {
                within: Some(within.to_owned()),
                to,
                call: None,
                line,
            });
        }
    }
}

/// What a use of an import of a file names: the export it lands on in each file it is passed on to, or
/// all of a file for a use of every export; a package's export by its name, with the package where a
/// `package.json` lists it; nothing for a module built into Node; and otherwise the name as written,
/// unresolved (yak-graph spec FACT-3).
fn targets<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
    path: &'s str,
    read: &'s Read,
    index: usize,
    name: Option<&'s str>,
) -> Vec<Target> {
    let written = name.unwrap_or(EVERY);

    match reading
        .resolved
        .get(path)
        .and_then(|imports| imports.get(index))
        .map(|resolution| &resolution.outcome)
    {
        Some(Led::Files(_)) => landing
            .of(path, index, &read.imports[index], name)
            .into_iter()
            .flat_map(|(file, export)| {
                let Some(target) = reading.scripts.read.get(&file) else {
                    return Vec::new();
                };

                match export {
                    Some(export) => vec![resolved(&file, target, &export)],
                    None => std::iter::once(EVERY)
                        .chain(target.exports.iter().map(|each| each.name.as_str()))
                        .map(|each| resolved(&file, target, each))
                        .collect(),
                }
            })
            .collect(),
        Some(Led::Outside(Place::Builtin)) => Vec::new(),
        Some(Led::Outside(Place::Package { name: package, listed })) => {
            vec![unresolved(written, listed.then(|| package.clone()))]
        }
        _ => vec![unresolved(written, None)],
    }
}

/// A use the reader resolved to an export of a file it read: that export, or `*` when the file declares
/// no export of that name, as a Vue component's default export or a name the file only passes on.
fn resolved(path: &str, read: &Read, name: &str) -> Target {
    Target {
        name: name.to_owned(),
        full: Some(symbol(path, read, name)),
        namespaces: Vec::new(),
        arity: 0,
        package: None,
    }
}

/// A use the reader could not resolve, by the name it is written as.
fn unresolved(name: &str, package: Option<String>) -> Target {
    Target {
        name: name.to_owned(),
        full: None,
        namespaces: Vec::new(),
        arity: 0,
        package,
    }
}

/// The full names of the symbols a use is in: each export whose declaration holds it, or `*` outside
/// every one.
fn holders(path: &str, read: &Read, within: &[String]) -> Vec<String> {
    if within.is_empty() {
        vec![full(path, EVERY)]
    } else {
        within.iter().map(|name| symbol(path, read, name)).collect()
    }
}

/// The full name of a file's export: the file's path, then its name, or `*` when the file declares no
/// export of that name.
fn symbol(path: &str, read: &Read, name: &str) -> String {
    if read.exports.iter().any(|each| each.name == name) {
        full(path, name)
    } else {
        full(path, EVERY)
    }
}

/// The full name of a symbol of a file.
fn full(path: &str, name: &str) -> String {
    format!("{path}.{name}")
}

/// A file's export, or its `*`, as a declaration.
fn export(path: &str, name: &str, line: u32) -> Declaration {
    Declaration {
        kind: SymbolKind::Export,
        name: name.to_owned(),
        namespace: Some(path.to_owned()),
        within: None,
        arity: 0,
        line,
    }
}

/// A line counted from one, as the facts hold it.
fn line(line: usize) -> u32 {
    u32::try_from(line).unwrap_or(u32::MAX)
}
```

```rust edit path=src/reading.rs
<<<<<<< find
use crate::scripts::{self, Scripts};
=======
use crate::scripts::{self, Mode, Scripts};
>>>>>>> replace
<<<<<<< find
    mut notices: Vec<Notice>,
    stages: &mut Stages,
=======
    notices: Vec<Notice>,
    stages: &mut Stages,
) -> Result<Reading, Stop> {
    read_as(handed, tree, listing, notices, stages, Mode::Checkout)
}

/// Reads one project of a store's hand-off file from its working tree and its file list, for the graph:
/// a file that cannot be read or does not parse is kept apart, the places each script's code names
/// things and the strings it uses are read, and no statement list is (yak-graph spec FACT-1, FACT-5).
/// The faults that stop an audit's reading stop this one too, and a store's reading skips with them.
pub fn store(handed: &HandOff, listing: Listing) -> Result<Reading, Stop> {
    read_as(
        Some(handed),
        &Tree::working(handed.root.clone()),
        listing,
        Vec::new(),
        &mut Stages::new(false),
        Mode::Store,
    )
}

/// Reads a project for what the mode given says.
fn read_as(
    handed: Option<&HandOff>,
    tree: &Tree,
    listing: Listing,
    mut notices: Vec<Notice>,
    stages: &mut Stages,
    mode: Mode,
>>>>>>> replace
<<<<<<< find
    let scripts = scripts::read(tree, files, &marks.data, duplication.lens(), &mut notices, stages)?;
=======
    // A store's reading looks for no duplication (yak-graph spec HO-2).
    let lens = duplication.lens().filter(|_| mode == Mode::Checkout);
    let scripts = scripts::read(tree, files, &marks.data, lens, mode, &mut notices, stages)?;
>>>>>>> replace
```

```rust edit path=src/scripts.rs
<<<<<<< find
    pub gone: BTreeSet<String>,
=======
    pub gone: BTreeSet<String>,
    /// Under a store's reading, each file that could not be read or does not parse, by its path, with
    /// why (yak-graph spec FACT-5).
    pub unparsed: BTreeMap<String, String>,
}

/// What a reading is for, which decides what a file that does not parse does and whether the facts the
/// graph needs are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// One checkout's reading, for `graph`, `audit`, `complexity` and `duplication`: a tracked file
    /// that cannot be read or does not parse stops the run (spec PARSE-2).
    Checkout,
    /// A store's reading, for the graph: such a file is kept apart with why, the rest of the project
    /// is read, and each script's references and strings are read too (yak-graph spec FACT-1, FACT-5).
    Store,
>>>>>>> replace
<<<<<<< find
/// COPY-4, COPY-5).
=======
/// COPY-4, COPY-5). Under a store's reading, a file that cannot be read or does not parse is kept apart
/// instead (yak-graph spec FACT-5).
>>>>>>> replace
<<<<<<< find
    lens: Option<&Lens>,
    notices: &mut Vec<Notice>,
=======
    lens: Option<&Lens>,
    mode: Mode,
    notices: &mut Vec<Notice>,
>>>>>>> replace
<<<<<<< find
        match stages.time("scriptsParse", || one(file, bytes, lens, false)) {
=======
        match stages.time("scriptsParse", || one(file, bytes, lens, mode == Mode::Store)) {
>>>>>>> replace
<<<<<<< find
                scripts.gone.insert(file.path.clone());
=======
                scripts.gone.insert(file.path.clone());
            }
            Err(Unread::Broken(why)) if mode == Mode::Store => {
                scripts.unparsed.insert(file.path.clone(), format!("the file {why}"));
>>>>>>> replace
```

```rust edit path=src/stop.rs
<<<<<<< find
        line(&self.0)
=======
        line(&self.0)
    }

    /// What failed and what fixes it, without the program's name: where a store's reading skips a
    /// project's files rather than stopping (yak-graph spec FACT-5, SKIP-1).
    pub fn text(&self) -> &str {
        &self.0
>>>>>>> replace
```

```rust edit path=src/uses.rs
<<<<<<< find
use crate::imports::{DEFAULT, EVERY, Form, Read};
=======
use crate::imports::{DEFAULT, EVERY, Form, Import, Read};
>>>>>>> replace
<<<<<<< find
    let offers: BTreeMap<&str, Offer<'_>> = scripts
=======
    let offers = offers(scripts);
    let (origins, work) = begun(scripts, resolved, entries);

    passed(&offers, resolved, work)
        .into_iter()
        .map(|(file, name, origin)| Use {
            file: file.to_owned(),
            name: name.map(str::to_owned),
            origin: origins[origin].clone(),
        })
        .collect()
}

/// What each file that was read offers.
fn offers(scripts: &Scripts) -> BTreeMap<&str, Offer<'_>> {
    scripts
>>>>>>> replace
<<<<<<< find
        .collect();
    let (origins, mut work) = begun(scripts, resolved, entries);
=======
        .collect()
}

/// Where each place in a script's code that names an import's target lands: the files, and the export
/// of each, that the use is passed on to (yak-graph spec FACT-1).
pub struct Landing<'s> {
    /// What each file that was read offers.
    offers: BTreeMap<&'s str, Offer<'s>>,
    /// Where each import of each file leads.
    resolved: &'s BTreeMap<String, Vec<Resolution>>,
}

impl<'s> Landing<'s> {
    /// The landing of the uses in the scripts read, whose imports lead where they were resolved to.
    pub fn new(scripts: &'s Scripts, resolved: &'s BTreeMap<String, Vec<Resolution>>) -> Self {
        Self {
            offers: offers(scripts),
            resolved,
        }
    }

    /// Each file a use of an import of the file given reaches, with the export it uses there, or none for
    /// every export, passed on as a use is (spec USE-2, USE-2a, USE-6). `index` is the import's place in
    /// its file's list, and `name` the export used, or none for every export.
    pub fn of(
        &self,
        file: &str,
        index: usize,
        import: &Import,
        name: Option<&'s str>,
    ) -> Vec<(String, Option<String>)> {
        // A file imported with a query is read as text, which uses all of it and passes nothing on (spec
        // USE-6).
        let text = import.has_query();
        let wanted = if text { Wanted::Every } else { Wanted::through(name) };
        let work = targets(self.resolved, file, index)
            .iter()
            .map(|target| Pending {
                file: target,
                wanted,
                origin: 0,
                text,
            })
            .collect();

        passed(&self.offers, self.resolved, work)
            .into_iter()
            .map(|(file, name, _)| (file.to_owned(), name.map(str::to_owned)))
            .collect()
    }
}

/// Follows each use given, passing it on to the file that declares the name, and gives each file and
/// name it counted, with where the use counts from by its place in the list of origins.
fn passed<'s>(
    offers: &BTreeMap<&'s str, Offer<'s>>,
    resolved: &'s BTreeMap<String, Vec<Resolution>>,
    mut work: Vec<Pending<'s>>,
) -> BTreeSet<(&'s str, Option<&'s str>, usize)> {
>>>>>>> replace
<<<<<<< find
    counted
        .into_iter()
        .map(|(file, name, origin)| Use {
            file: file.to_owned(),
            name: name.map(str::to_owned),
            origin: origins[origin].clone(),
        })
        .collect()
=======
    counted
>>>>>>> replace
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --bins -- readers::
```

Expected: the four tests in `readers::built_in::tests` pass.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
git add src/readers.rs src/readers src/main.rs src/facts.rs src/files.rs src/hand_off.rs src/reading.rs src/scripts.rs src/stop.rs src/uses.rs
git commit -m "feat(graph): report a project's TypeScript and JavaScript facts through a built-in reader"
```

Expected: every gate passes with no warning, clippy's included; the commit is made on
`feat/yak-graph-built-in-facts`.

### Task 3: The packages a project publishes and depends on

**Implements:** FACT-6

**Test:** `cargo test --release --locked --bins -- packages::tests:: --skip linking::`

**Files:**
- Create: `src/packages/tests.rs`
- Modify: `src/packages.rs`, `src/readers/built_in.rs`, `src/readers/built_in/tests.rs`

**Interfaces:**
- Consumes: Task 2's `readers::built_in`; `facts::{Published, Dependency, Ecosystem}`.
- Produces: `packages::Package`'s `version`, `private` and `lines`; `packages::manifest_path`, now
  public; the built-in reader's published packages and dependencies.

- [ ] **Step 1: Write the failing tests**

```rust path=src/packages/tests.rs
//! What a `package.json` gives the graph: the version it states, whether it is private, and the line each
//! key stands on (yak-graph spec FACT-6).

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::{fields, key_lines};

/// The fields of a `package.json` written as JSON.
fn read(written: &Value) -> super::Fields {
    let Some(object) = written.as_object() else {
        panic!("a package.json is an object");
    };

    fields(object, "package.json").expect("the fields have their forms")
}

#[test]
fn keeps_a_version_given_as_text_and_private_only_when_it_is_true() {
    let published = read(&json!({ "name": "@acme/ui", "version": "1.4.0", "private": false }));
    let private = read(&json!({ "name": "@acme/web", "private": true }));
    let loose = read(&json!({ "name": "@acme/tools", "version": 2, "private": "yes" }));

    assert_eq!(
        (published.version.as_deref(), published.private),
        (Some("1.4.0"), false)
    );
    assert_eq!((private.version.as_deref(), private.private), (None, true));
    assert_eq!((loose.version.as_deref(), loose.private), (None, false));
}

#[test]
fn finds_the_line_each_key_first_stands_on() {
    let text = r#"{
  "name": "@acme/web",
  "version": "1.0.0",
  "dependencies": {
    "@acme/ui":
      "^1.2.0",
    "say \"hi\"": "1.0.0"
  },
  "author": { "name": "Acme" }
}
"#;
    let expected: BTreeMap<String, u32> = [
        ("name", 2),
        ("version", 3),
        ("dependencies", 4),
        ("@acme/ui", 5),
        ("say \"hi\"", 7),
        ("author", 9),
    ]
    .into_iter()
    .map(|(key, line)| (key.to_owned(), line))
    .collect();

    assert_eq!(key_lines(text), expected);
}
```

```rust edit path=src/readers/built_in/tests.rs
<<<<<<< find
use crate::facts::{Argument, Facts, Reference, Site, StringUse, Target, Unparsed, Value};
=======
use crate::facts::{
    Argument, Dependency, Ecosystem, Facts, Published, Reference, Site, StringUse, Target, Unparsed, Value,
};
>>>>>>> replace
<<<<<<< find
#[test]
fn skips_the_files_it_takes_when_a_package_json_cannot_be_read() {
=======
#[test]
fn reports_the_packages_published_and_those_depended_on() {
    let facts = front_end("built-in-packages");

    assert_eq!(
        facts.published,
        vec![Published {
            ecosystem: Ecosystem::Npm,
            name: "@acme/web".to_owned(),
            version: Some("2.0.0".to_owned()),
            file: "package.json".to_owned(),
            line: 2,
        }]
    );
    assert_eq!(
        facts.dependencies,
        vec![Dependency {
            ecosystem: Ecosystem::Npm,
            name: "@acme/ui".to_owned(),
            range: Some("^1.2.0".to_owned()),
            file: "package.json".to_owned(),
            line: 5,
        }]
    );
}

#[test]
fn skips_the_files_it_takes_when_a_package_json_cannot_be_read() {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --bins -- packages::tests:: --skip linking::
```

Expected: no test runs, since no module declares the test file yet: the output ends `test result: ok. 0
passed`. The tasks are applied whole (decision 17).

- [ ] **Step 3: Write the code**

```rust edit path=src/packages.rs
<<<<<<< find
//! package each file belongs to (spec PACK-1 to PACK-6).
=======
//! package each file belongs to (spec PACK-1 to PACK-6); and, for the graph, the version each states and
//! whether it is private (yak-graph spec FACT-6).

#[cfg(test)]
mod tests;
>>>>>>> replace
<<<<<<< find
    pub scripts: Vec<String>,
}
=======
    pub scripts: Vec<String>,
    /// The `version` its `package.json` states, where it states one as text (yak-graph spec FACT-6).
    pub version: Option<String>,
    /// Whether its `package.json` sets `private` to `true`, so it is not published (yak-graph spec
    /// FACT-6).
    pub private: bool,
    /// The line each key of its `package.json` first stands on, counted from one, by the key.
    pub lines: KeyLines,
}

/// The line each key of a `package.json` first stands on, counted from one, by the key.
type KeyLines = BTreeMap<String, u32>;

/// A `package.json` read: the folder it lies in, its fields, and the line each of its keys first stands
/// on.
type Manifest = (String, Map<String, Value>, KeyLines);
>>>>>>> replace
<<<<<<< find
    name: Option<String>,
=======
    name: Option<String>,
    version: Option<String>,
    private: bool,
>>>>>>> replace
<<<<<<< find
    /// Each `package.json` by the folder it lies in, in the order of the list.
    read: Vec<(String, Map<String, Value>)>,
=======
    /// Each `package.json` by the folder it lies in, in the order of the list, with the line each of its
    /// keys first stands on.
    read: Vec<Manifest>,
>>>>>>> replace
<<<<<<< find
    let mut read: Vec<(String, Map<String, Value>)> = Vec::with_capacity(manifests.len());

    for manifest in &manifests {
        if let Some(fields) = kept(tree, &manifest.path, object(tree, &manifest.path), notices)? {
            read.push((folder_of(&manifest.path), fields));
=======
    let mut read: Vec<Manifest> = Vec::with_capacity(manifests.len());

    for manifest in &manifests {
        if let Some((fields, lines)) = kept(tree, &manifest.path, object(tree, &manifest.path), notices)? {
            read.push((folder_of(&manifest.path), fields, lines));
>>>>>>> replace
<<<<<<< find
        let mut names: BTreeMap<&str, Fields> = BTreeMap::new();
=======
        let mut names: BTreeMap<&str, (Fields, &KeyLines)> = BTreeMap::new();
>>>>>>> replace
<<<<<<< find
        for (folder, fields) in &self.read {
=======
        for (folder, fields, lines) in &self.read {
>>>>>>> replace
<<<<<<< find
                    names.insert(folder, read);
=======
                    names.insert(folder, (read, lines));
>>>>>>> replace
<<<<<<< find
        if let Some((_, fields)) = self.read.iter().find(|(folder, _)| folder == ".") {
=======
        if let Some((_, fields, _)) = self.read.iter().find(|(folder, _, _)| folder == ".") {
>>>>>>> replace
<<<<<<< find
            .map(|(folder, fields)| {
=======
            .map(|(folder, (fields, lines))| {
>>>>>>> replace
<<<<<<< find
                    scripts: fields.scripts,
=======
                    scripts: fields.scripts,
                    version: fields.version,
                    private: fields.private,
                    lines: lines.clone(),
>>>>>>> replace
<<<<<<< find
        name: name(fields, file)?,
=======
        name: name(fields, file)?,
        // Read as text and never checked for their form, so a value the analyzer only passes on cannot
        // stop a run (yak-graph spec FACT-6).
        version: fields.get("version").and_then(Value::as_str).map(str::to_owned),
        private: fields.get("private") == Some(&Value::Bool(true)),
>>>>>>> replace
<<<<<<< find
fn manifest_path(folder: &str) -> String {
=======
pub fn manifest_path(folder: &str) -> String {
>>>>>>> replace
<<<<<<< find
/// A `package.json` read as a JSON object (spec PACK-2).
fn object(tree: &Tree, path: &str) -> Result<Map<String, Value>, Stop> {
=======
/// A `package.json` read as a JSON object (spec PACK-2), with the line each of its keys first stands on.
fn object(tree: &Tree, path: &str) -> Result<(Map<String, Value>, KeyLines), Stop> {
>>>>>>> replace
<<<<<<< find
        Ok(Value::Object(fields)) => Ok(fields),
=======
        Ok(Value::Object(fields)) => Ok((fields, key_lines(&content))),
>>>>>>> replace
<<<<<<< find
        Err(error) => Err(refused(format!("line {}, column {}", error.line(), error.column()))),
    }
}
=======
        Err(error) => Err(refused(format!("line {}, column {}", error.line(), error.column()))),
    }
}

/// The line each key of a JSON text first stands on, counted from one: each string followed by a `:`,
/// at any depth, read as written with each escaped character taken as itself.
fn key_lines(text: &str) -> KeyLines {
    let mut lines = BTreeMap::new();
    let mut line = 1_u32;
    let mut characters = text.chars().peekable();

    while let Some(character) = characters.next() {
        match character {
            '\n' => line += 1,
            '"' => {
                let start = line;
                let mut key = String::new();

                while let Some(inner) = characters.next() {
                    match inner {
                        '"' => break,
                        '\\' => key.extend(characters.next()),
                        '\n' => {
                            line += 1;
                            key.push(inner);
                        }
                        _ => key.push(inner),
                    }
                }

                while let Some(space) = characters.next_if(|next| next.is_whitespace()) {
                    if space == '\n' {
                        line += 1;
                    }
                }

                if characters.peek() == Some(&':') {
                    lines.entry(key).or_insert(start);
                }
            }
            _ => {}
        }
    }

    lines
}
>>>>>>> replace
```

```rust edit path=src/readers/built_in.rs
<<<<<<< find
use crate::facts::{Declaration, Facts, File, Reference, StringUse, SymbolKind, Target, Unparsed};
use crate::hand_off::HandOff;
use crate::imports::{EVERY, Named, Read};
=======
use crate::facts::{
    Declaration, Dependency, Ecosystem, Facts, File, Published, Reference, StringUse, SymbolKind, Target, Unparsed,
};
use crate::hand_off::HandOff;
use crate::imports::{EVERY, Named, Read};
use crate::packages::{self, Packages};
>>>>>>> replace
<<<<<<< find
        .map(|(path, read)| file(reading, &landing, path, read))
        .collect();

    Facts {
=======
        .map(|(path, read)| file(reading, &landing, path, read))
        .collect();
    let (published, dependencies) = packaged(&reading.packages);

    Facts {
>>>>>>> replace
<<<<<<< find
        published: Vec::new(),
        dependencies: Vec::new(),
=======
        published,
        dependencies,
>>>>>>> replace
<<<<<<< find
    u32::try_from(line).unwrap_or(u32::MAX)
}
=======
    u32::try_from(line).unwrap_or(u32::MAX)
}

/// The packages the project's `package.json` files publish, each that has a name and is not private, and
/// those they depend on, with the range each asks for (yak-graph spec FACT-6).
fn packaged(packages: &Packages) -> (Vec<Published>, Vec<Dependency>) {
    let mut published = Vec::new();
    let mut dependencies = Vec::new();

    for package in &packages.list {
        let file = packages::manifest_path(&package.folder);
        let at = |key: &str| package.lines.get(key).copied().unwrap_or(1);

        if let Some(name) = package.name.as_ref().filter(|_| !package.private) {
            published.push(Published {
                ecosystem: Ecosystem::Npm,
                name: name.clone(),
                version: package.version.clone(),
                file: file.clone(),
                line: at("name"),
            });
        }

        dependencies.extend(package.dependencies.iter().map(|(name, range)| Dependency {
            ecosystem: Ecosystem::Npm,
            name: name.clone(),
            range: Some(range.clone()),
            file: file.clone(),
            line: at(name),
        }));
    }

    (published, dependencies)
}
>>>>>>> replace
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --bins -- packages::tests:: readers::
```

Expected: the two tests in `packages::tests` and the five in `readers::built_in::tests` pass.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
git add src/packages.rs src/packages src/readers
git commit -m "feat(graph): report the packages a project publishes and depends on"
```

Expected: every gate passes with no warning, clippy's included; the commit is made on
`feat/yak-graph-built-in-facts`.
