# Record a TypeScript re-export statement as a use of what it re-exports: implementation plan

**Goal:** the built-in reader records each re-export statement that passes a name on as a use of what the
name lands on, held by the re-exporting file as a whole, and `impact --direct` stops saying it leaves
re-exports out.

**Architecture:** the reading keeps the line of each name an `export` statement passes on, beside the
name (`Name.lines` in `src/imports.rs`, moved to the whole file's numbering in `src/pages.rs`). The
built-in reader's `file()` turns each such name into a reference with no holder, through a new
`passed_on()` that follows `Landing::of` as `targets()` does but drops a landing on a whole file and on
the file itself. `--direct`'s note goes from the text and the JSON, and `Report::short` stops counting
`--direct`.

**Spec:** docs/specs/2026-12-12-reader-reexport-statement-reference-design.md

**Implements:** REX-1, REX-1a, REX-2, REX-2a, REX-3, REX-4, REX-5, OUT-1, OUT-2, PROOF-1 to PROOF-5

## Global constraints

- The JSON document keeps every key it has: `notListed` stays, present only with `--direct`, and holds
  `[]` (OUT-1; VERS-1 of the first slice).
- Dead-code findings and the uses list do not change: nothing in `Read::refers`, `exporting()` or
  `src/uses.rs` changes, and `Name.exported` keeps every name it holds today (REX-4).
- A re-export use's reference has `within: None`, never the file's `*` (REX-2).
- The fact's line is the line of the specifier's exported name, counted from the top of the whole file
  (REX-2a).
- Gates run on the pinned toolchain, 1.100.0 (`rust-toolchain.toml`).

## The decisions this plan makes

1. **Two tasks.** Task 1 is the reader (REX-*), with its reader, dispatch and package-link tests; Task 2
   is `--direct`'s output (OUT-*), with the three tests PROOF-3 names and the end-to-end PROOF-2 test,
   which asserts `notListed: []` and so fails until Task 2. Each task's recorded red run fails on its
   own new tests.
2. **The line rides on `Name`, as `lines: Vec<usize>`,** parallel to `exported`, one line for each name
   there. `Name` is built in two places in `src/imports.rs` and nowhere else, and `graph` prints its keys
   by name (`src/graph.rs`), so neither the `graph` document nor any test changes.
3. **`brings()` takes `exported: Option<(String, Span)>`,** and works out the line itself; `offered()`
   pushes the line from the span it already has. The line is the exported name's: `specifier.exported`
   for `export … from` and `export { X as Y }`, the declaration's span for `export default X` (REX-2a,
   "either name's span gives it").
4. **`moved()` in `src/pages.rs` adds the lines above the block to each name's lines,** as it does to the
   import's own line and its uses'. It is the one place both a Vue component's scripts and an MDX
   document's statements pass through (REX-2a).
5. **`References::add` takes `within: Option<&str>`;** the four calls that have a holder pass
   `Some(…)`. `Seen`'s first field becomes `Option<String>`. The self-use guard applies only when there is
   a holder; a re-export's self-use is dropped by `passed_on()` instead (REX-2).
6. **`passed_on()` is its own function and does not reuse `targets()`.** `targets()` merges a landing on
   a whole file (the target's `*` and each of its exports) with single exports, so REX-3 could not be
   told apart from its output. `passed_on()` reads `Landing::of` itself: for each landing it keeps only
   `(file, Some(export))`, made a target by `refined(file, read, export, &[])` as `targets()` does, which
   gives the `*` of a file the name only passes through. When a start file has no landing at all, it
   falls back to that file's `*`, as `targets()` does (REX-1a). A listed package gives the same target
   `targets()` gives; every other outcome gives none (REX-1a).
7. **Only names other than `*` are passed to `passed_on()`.** `Name.name` is `*` for `export * from`,
   `export * as ns from`, a namespace import and `import X = require()`, so filtering on it is REX-3's
   syntax half; the landing filter in decision 6 is its other half.
8. **The re-export uses are added after the refers,** so a file's references keep today's order and the
   new ones come last.
9. **The tests' expected facts were read from the code.** Every test in this plan was run in a scratch
   copy of the branch with the plan's code: the reader's, dispatch and store tests pass with it; with
   today's code the three reader tests and the package-link test fail, as do the three PROOF-3 tests and
   the PROOF-2 test. A re-export from a missing relative file is tested in the store test, not the
   reader's, because the reader asks git whether such a path is ignored, and the reader tests' folder is
   not a git repository.
10. **PROOF-5's package link is shown end to end in `tests/store.rs`,** with two TypeScript projects and
    no C# reader, and the dispatch sender in `src/linking/dispatch/tests.rs` with a holderless reference
    added to that file's API facts.
11. **The three PROOF-3 tests are renamed** to say what they now show:
    `the_direct_uses_are_counted_leave_nothing_out_and_never_point_to_direct`,
    `says_nothing_else_depends_on_a_place_for_the_direct_uses_when_nothing_was_missed` and
    `says_the_direct_uses_were_asked_for_and_that_they_leave_nothing_out`.

## Review focus

- **A `--direct` answer about a project an external reader read** now says "Nothing else depends on it"
  when its list is empty (OUT-2, the accepted Python risk). No test reads a Python project with
  `--direct`; `says_nothing_else_depends_on_a_place_for_the_direct_uses_when_nothing_was_missed` pins the
  rule itself, whatever the reader.
- **A Vue component's `export default` of an imported binding** stays the component's own export, since
  `offered()` does not pass it on; no new test writes it, and
  `lands_a_use_of_a_vue_components_default_export_on_the_components_star` keeps the existing behaviour.
- **A specifier split across lines** (`export {\n  A,\n} from './a'`): the line is the name's, which
  `src/again.ts` in the first reader test shows for an imported binding exported again.
- **The order of references in a file** with both refers and re-exports: refers first, then re-exports,
  as `src/both.ts` in the second reader test shows.

### Task 1: Record each name a file passes on as a use held by the file

**Implements:** REX-1, REX-1a, REX-2, REX-2a, REX-3, REX-4, REX-5, PROOF-1, PROOF-4, PROOF-5

**Test:** `cargo test --locked --bin yak-analyzer --test store -- readers::built_in:: linking::dispatch:: a_file_that_re_exports_a_name_from_another_projects_package`

**Files:**
- Modify: `src/imports.rs`
- Modify: `src/pages.rs`
- Modify: `src/readers/built_in.rs`
- Modify: `src/readers/built_in/tests.rs`
- Modify: `src/linking/dispatch/tests.rs`
- Modify: `tests/store.rs`

**Interfaces:**
- Consumes: `Landing::of` in `src/uses.rs`; `Led::Files`, `Place::Package` and `resolve::subpath` in
  `src/resolve.rs`; `refined`, `resolved`, `unresolved` and `line` in `src/readers/built_in.rs`; `read`,
  `read_scripts`, `reference`, `resolved` and `file_of` in `src/readers/built_in/tests.rs`; `api`, `rule`,
  `dispatched`, `handler`, `file`, `place`, `project`, `resolved` in `src/linking/dispatch/tests.rs`;
  `Project`, `store`, `member`, `run`, `printed` and `places` in `tests/store.rs`.
- Produces: the public field `lines: Vec<usize>` on `Name` in `src/imports.rs`; the private
  `passed_on()` in `src/readers/built_in.rs`; `References::add` takes `within: Option<&str>`; the test
  helpers `re_export` in `src/readers/built_in/tests.rs` and `affected_in` in `tests/store.rs`.

- [ ] **Step 1: Write the failing tests**

A helper for a use held by the file as a whole:

```rust edit path=src/readers/built_in/tests.rs
<<<<<<< find
/// A use as given, as the argument at the position given of a call of the name given.
=======
/// A use from the file as a whole, as a re-export statement makes, at a line (re-export spec REX-2).
fn re_export(to: Target, line: u32) -> Reference {
    Reference {
        within: None,
        ..reference("", to, line)
    }
}

/// A use as given, as the argument at the position given of a call of the name given.
>>>>>>> replace
```

The three reader tests (PROOF-1), after the file's last test:

```rust edit path=src/readers/built_in/tests.rs
<<<<<<< find
    assert_eq!(values(&facts, "src/e.ts"), cut("eabababababababababababababababab"));
}
=======
    assert_eq!(values(&facts, "src/e.ts"), cut("eabababababababababababababababab"));
}

#[test]
fn reports_each_name_a_file_passes_on_as_a_use_held_by_the_file_on_the_line_it_is_written() {
    let facts = read_scripts(
        "re-exports",
        &[
            ("src/a.ts", "export const A = 1;\nexport default function main() {}\n"),
            ("src/types.ts", "export type T = string;\n"),
            (
                "src/index.ts",
                "export { A } from './a';\nexport { A as Alias } from './a';\nexport type { T } from './types';\n\
                 export { default as main } from './a';\nexport * from './a';\nexport * as everything from './a';\n",
            ),
            (
                "src/again.ts",
                "import { A } from './a';\nimport main from './a';\nimport * as ns from './a';\n\
                 import whole = require('./a');\n\nexport {\n  A,\n  ns,\n  whole,\n};\nexport default main;\n",
            ),
        ],
    );

    // Each name passed on is a use of the export it lands on, from the file as a whole, on the line the
    // name is written; a statement that passes a whole module on is none (REX-1 to REX-3).
    assert_eq!(
        file_of(&facts, "src/index.ts").references,
        [
            re_export(resolved("A", "src/a.ts.A"), 1),
            re_export(resolved("A", "src/a.ts.A"), 2),
            re_export(resolved("T", "src/types.ts.T"), 3),
            re_export(resolved("default", "src/a.ts.default"), 4),
        ]
    );
    assert_eq!(
        file_of(&facts, "src/again.ts").references,
        [
            re_export(resolved("A", "src/a.ts.A"), 7),
            re_export(resolved("default", "src/a.ts.default"), 11),
        ]
    );
}

#[test]
fn follows_a_name_passed_on_through_a_chain_and_reports_none_it_cannot_name() {
    let facts = read_scripts(
        "re-export-chain",
        &[
            ("src/a.ts", "export const A = 1;\n"),
            (
                "src/b.ts",
                "export { A as B } from './a';\nexport * as ns from './a';\n",
            ),
            ("src/c.ts", "export { B } from './b';\nexport { ns } from './b';\n"),
            ("src/loop.ts", "export { L } from './loop';\n"),
            (
                "src/outside.ts",
                "export { Y } from 'not-listed';\nexport { readFile } from 'node:fs';\n",
            ),
            (
                "src/both.ts",
                "import { A } from './a';\n\nconst seen = A;\n\nexport { A };\n",
            ),
        ],
    );

    // A rename followed through the chain lands on `a.ts`'s export, and each file it passes through on
    // the way is a use of that file's `*`; a namespace passed on further down is no use of every export
    // (REX-1, REX-3).
    assert_eq!(
        file_of(&facts, "src/c.ts").references,
        [
            re_export(resolved("A", "src/a.ts.A"), 1),
            re_export(resolved("B", "src/b.ts.*"), 1),
            re_export(resolved("ns", "src/b.ts.*"), 2),
        ]
    );
    // A file never uses itself, and a name from nowhere the reader can name is no use (REX-1a, REX-2).
    assert_eq!(file_of(&facts, "src/loop.ts").references, []);
    assert_eq!(file_of(&facts, "src/outside.ts").references, []);
    // A binding the file reads and passes on is a use of its `*` and a use of the file as a whole (REX-2).
    assert_eq!(
        file_of(&facts, "src/both.ts").references,
        [
            reference("src/both.ts.*", resolved("A", "src/a.ts.A"), 3),
            re_export(resolved("A", "src/a.ts.A"), 5),
        ]
    );
}

#[test]
fn counts_a_name_passed_on_in_a_vue_component_or_an_mdx_document_from_the_top_of_its_file() {
    let outcome = read(
        "re-export-pages",
        &[
            ("src/a.ts", Kind::Script, "export const A = 1;\n"),
            (
                "src/Panel.vue",
                Kind::Vue,
                "<template>\n  <div />\n</template>\n\n<script lang=\"ts\">\nexport { A } from './a';\n</script>\n",
            ),
            ("docs/page.mdx", Kind::Mdx, "# Title\n\nexport { A } from '../src/a';\n"),
        ],
    );
    let Outcome::Read(facts) = outcome else {
        panic!("the project is read: {outcome:?}");
    };

    // The line of the name in the whole file, not in its script (REX-2a).
    assert_eq!(
        file_of(&facts, "src/Panel.vue").references,
        [re_export(resolved("A", "src/a.ts.A"), 6)]
    );
    assert_eq!(
        file_of(&facts, "docs/page.mdx").references,
        [re_export(resolved("A", "src/a.ts.A"), 3)]
    );
}
>>>>>>> replace
```

The dispatch sender REX-5 accepts (PROOF-5), after the test of a rule that names no call:

```rust edit path=src/linking/dispatch/tests.rs
<<<<<<< find
#[test]
fn makes_no_link_for_another_handler_type_or_arity() {
=======
#[test]
fn links_a_file_that_passes_the_message_on_when_the_rule_names_no_call() {
    let Kind::Dispatch(rule) =
        rule(&json!({ "kind": "dispatch", "handler": "IRequestHandler", "message": 0, "handles": ["Handle"] })).kind
    else {
        panic!("the rule is a dispatch rule");
    };
    let mut facts = api();

    // A re-export statement's use, held by its file as a whole (re-export spec REX-2, REX-5).
    facts.files.push(File {
        references: vec![Reference {
            within: None,
            to: resolved("GetItem", "Acme.Api.Items.GetItem"),
            call: None,
            line: 2,
            candidates: Vec::new(),
        }],
        ..file("src/index.ts")
    });

    let project = project("acme/api", &[], &facts);

    assert!(
        links(&Index::new(&project), &rule)
            .contains(&dispatched(place("acme/api", "src/index.ts", None, 2), handler())),
        "the file is a sender"
    );
}

#[test]
fn makes_no_link_for_another_handler_type_or_arity() {
>>>>>>> replace
```

The package link (PROOF-5), with the helper Task 2's test also uses, after the file's last test:

```rust edit path=tests/store.rs
<<<<<<< find
            .any(|symbol| symbol.starts_with("apps/web/src/other.ts")),
        "{document}"
    );
}
=======
            .any(|symbol| symbol.starts_with("apps/web/src/other.ts")),
        "{document}"
    );
}

/// The places of an answer's affected places in the project given, each as its file and its symbol.
fn affected_in(document: &Value, project: &str) -> Vec<(String, Value)> {
    places(&document["affected"])
        .into_iter()
        .filter(|(at, ..)| at == project)
        .map(|(_, file, symbol)| (file, symbol))
        .collect()
}

#[test]
fn a_file_that_re_exports_a_name_from_another_projects_package_is_reached_through_the_package_link() {
    let ui = Project::new("store-re-export-ui");

    ui.write(
        "package.json",
        "{ \"name\": \"@acme/ui\", \"version\": \"1.0.0\", \"main\": \"src/index.ts\" }\n",
    )
    .write("src/index.ts", "export const Button = 'button';\n")
    .commit();

    let web = Project::new("store-re-export-web");

    web.write(
        "package.json",
        "{ \"name\": \"@acme/web\", \"private\": true, \"dependencies\": { \"@acme/ui\": \"^1.0.0\" } }\n",
    )
    .write("src/controls.ts", "export { Button } from '@acme/ui';\n")
    .commit();

    let hand_off = store(
        &web.home,
        &[member("acme/web", &web, &json!([])), member("acme/ui", &ui, &json!([]))],
        &[],
    );
    let document = printed(&run(
        &web,
        "impact",
        &hand_off,
        &[
            "--project",
            "acme/ui",
            "--path",
            "src/index.ts",
            "--symbol",
            "src/index.ts.Button",
            "--json",
        ],
    ));

    // The re-export of the package's export links the file to it (re-export spec REX-5, PROOF-5).
    assert!(
        affected_in(&document, "acme/web").contains(&("src/controls.ts".to_owned(), json!(null))),
        "{document}"
    );
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
cargo test --locked --bin yak-analyzer --test store -- readers::built_in:: linking::dispatch:: a_file_that_re_exports_a_name_from_another_projects_package
```

Expected: FAIL. The three new reader tests fail, each file's references missing its re-export uses
(`src/index.ts`'s are empty); the package-link test fails, `src/controls.ts` not affected. The new dispatch
test and every existing reader and dispatch test pass.

- [ ] **Step 3: Write the code**

The reading keeps the line of each name an `export` statement passes on (REX-2a):

```rust edit path=src/imports.rs
<<<<<<< find
    /// The names the importing file offers it under again, each of which passes a use on to the target
    /// (spec USE-2, USE-2a).
    pub exported: Vec<String>,
}
=======
    /// The names the importing file offers it under again, each of which passes a use on to the target
    /// (spec USE-2, USE-2a).
    pub exported: Vec<String>,
    /// The line each name of `exported` is written on in its `export` statement, in the same order,
    /// counted from one (re-export spec REX-2a).
    pub lines: Vec<usize>,
}
>>>>>>> replace
<<<<<<< find
    /// Records a name the import at the place given brings in, with the binding it makes, or the
    /// name an `export … from` offers it under.
    fn brings(&mut self, import: usize, name: String, local: Option<&BindingIdentifier<'a>>, exported: Option<String>) {
        let names = &mut self.imports[import].names;
=======
    /// Records a name the import at the place given brings in, with the binding it makes, or the
    /// name an `export … from` offers it under and where that name is written.
    fn brings(
        &mut self,
        import: usize,
        name: String,
        local: Option<&BindingIdentifier<'a>>,
        exported: Option<(String, Span)>,
    ) {
        let (exported, lines) = exported
            .map(|(name, span)| (name, self.lines.at(span.start)))
            .into_iter()
            .unzip();
        let names = &mut self.imports[import].names;
>>>>>>> replace
<<<<<<< find
            local: local.map(|local| local.name.to_string()),
            exported: exported.into_iter().collect(),
        });
=======
            local: local.map(|local| local.name.to_string()),
            exported,
            lines,
        });
>>>>>>> replace
<<<<<<< find
        if let Some((import, bound)) = passed {
            self.imports[import].names[bound].exported.push(name);
=======
        if let Some((import, bound)) = passed {
            let line = self.lines.at(span.start);
            let passing = &mut self.imports[import].names[bound];

            passing.exported.push(name);
            passing.lines.push(line);
>>>>>>> replace
<<<<<<< find
                    local: Some(binding),
                    exported: Vec::new(),
                });
=======
                    local: Some(binding),
                    exported: Vec::new(),
                    lines: Vec::new(),
                });
>>>>>>> replace
<<<<<<< find
                Some(Self::written(&specifier.exported)),
            );
=======
                Some((Self::written(&specifier.exported), specifier.exported.span())),
            );
>>>>>>> replace
<<<<<<< find
            declaration.exported.as_ref().map(Self::written),
=======
            declaration
                .exported
                .as_ref()
                .map(|exported| (Self::written(exported), exported.span())),
>>>>>>> replace
```

A Vue component's or an MDX document's names are counted from the top of the file (REX-2a):

```rust edit path=src/pages.rs
<<<<<<< find
fn moved(import: Import, above: usize) -> Import {
    Import {
        line: import.line + above,
=======
fn moved(import: Import, above: usize) -> Import {
    Import {
        line: import.line + above,
        names: import
            .names
            .into_iter()
            .map(|name| Name {
                lines: name.lines.into_iter().map(|line| line + above).collect(),
                ..name
            })
            .collect(),
>>>>>>> replace
```

The reader records each name passed on as a use held by the file (REX-1 to REX-3):

```rust edit path=src/readers/built_in.rs
<<<<<<< find
//! that is the whole string takes each value a conditional there gives it, one use for each (yak-graph
//! spec FACT-12).

#[cfg(test)]
=======
//! that is the whole string takes each value a conditional there gives it, one use for each (yak-graph
//! spec FACT-12).
//!
//! A re-export statement that passes a name on, as `export { A } from './a'` or an imported binding
//! exported again, is a use of what the name lands on, held by the file as a whole and on the line the
//! name is written; one that passes a whole module on is none (re-export spec REX-1 to REX-3).

#[cfg(test)]
>>>>>>> replace
<<<<<<< find
        references.add(
            &full(path, &each.name),
=======
        references.add(
            Some(&full(path, &each.name)),
>>>>>>> replace
<<<<<<< find
        references.add(&full(path, &each.name), resolved(path, read, EVERY), None, at);
        references.add(&full(path, object), resolved(path, read, &each.name), None, at);
=======
        references.add(Some(&full(path, &each.name)), resolved(path, read, EVERY), None, at);
        references.add(Some(&full(path, object)), resolved(path, read, &each.name), None, at);
>>>>>>> replace
<<<<<<< find
                references.add(&within, target.clone(), refer.call.as_ref(), line(refer.line));
            }
        }
    }
=======
                references.add(Some(&within), target.clone(), refer.call.as_ref(), line(refer.line));
            }
        }
    }

    // A re-export statement is a use of what each name it passes on lands on, held by the file as a whole
    // (re-export spec REX-1 to REX-3).
    for (index, import) in read.imports.iter().enumerate() {
        for name in import.names.iter().filter(|name| name.name != EVERY) {
            for at in &name.lines {
                for target in passed_on(reading, landing, path, read, index, &name.name) {
                    references.add(None, target, None, line(*at));
                }
            }
        }
    }
>>>>>>> replace
<<<<<<< find
/// What tells two references apart: the symbol each is in, the name and full name it names, its package
/// and the entry point of it, the call it is an argument of, by its name and the argument's position, and
/// its line.
type Seen = (
    String,
=======
/// What tells two references apart: the symbol each is in, none for the file as a whole, the name and
/// full name it names, its package and the entry point of it, the call it is an argument of, by its name
/// and the argument's position, and its line.
type Seen = (
    Option<String>,
>>>>>>> replace
<<<<<<< find
    /// Adds a use, from the symbol of the full name given, with the call it is an argument of, unless it
    /// names that symbol itself or was added already.
    fn add(&mut self, within: &str, to: Target, call: Option<&Argument>, line: u32) {
        if to.full.as_deref() == Some(within) {
            return;
        }

        let key = (
            within.to_owned(),
=======
    /// Adds a use, from the symbol of the full name given, or from the file as a whole for none, with the
    /// call it is an argument of, unless it names that symbol itself or was added already.
    fn add(&mut self, within: Option<&str>, to: Target, call: Option<&Argument>, line: u32) {
        if within.is_some() && to.full.as_deref() == within {
            return;
        }

        let key = (
            within.map(str::to_owned),
>>>>>>> replace
<<<<<<< find
            self.list.push(Reference {
                within: Some(within.to_owned()),
=======
            self.list.push(Reference {
                within: within.map(str::to_owned),
>>>>>>> replace
<<<<<<< find
/// A use the reader resolved to an export of a file it read: that export, or `*` when the file declares
=======
/// What a name a file passes on through the import at the place given is a use of: each single export a
/// use of the name lands on, with the `*` of each file it passes through on the way, or the export of a
/// package the project lists. A landing on a whole file, as a namespace passed on is, or on the file
/// itself, is none, and so is an import that leads nowhere the reader can name (re-export spec REX-1,
/// REX-1a, REX-2, REX-3).
fn passed_on<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
    path: &'s str,
    read: &'s Read,
    index: usize,
    name: &'s str,
) -> Vec<Target> {
    match reading
        .resolved
        .get(path)
        .and_then(|imports| imports.get(index))
        .map(|resolution| &resolution.outcome)
    {
        Some(Led::Files(_)) => landing
            .of(path, index, &read.imports[index], Some(name))
            .into_iter()
            .filter(|(start, _)| *start != path)
            .flat_map(|(start, reached)| {
                if reached.is_empty() {
                    // A name the file the import leads to neither declares nor passes on lands on its `*`,
                    // as a use of it does.
                    return reading
                        .scripts
                        .read
                        .get(start)
                        .map(|target| resolved(start, target, name))
                        .into_iter()
                        .collect();
                }

                reached
                    .into_iter()
                    .filter(|(file, _)| file != path)
                    .filter_map(|(file, export)| {
                        let target = reading.scripts.read.get(&file)?;

                        Some(refined(&file, target, &export?, &[]))
                    })
                    .collect::<Vec<_>>()
            })
            .collect(),
        Some(Led::Outside(Place::Package {
            name: package,
            listed: true,
        })) => {
            let mut target = unresolved(name, Some(package.clone()));

            target.subpath = Some(resolve::subpath(&read.imports[index].specifier));

            vec![target]
        }
        _ => Vec::new(),
    }
}

/// A use the reader resolved to an export of a file it read: that export, or `*` when the file declares
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```sh
cargo test --locked --bin yak-analyzer --test store -- readers::built_in:: linking::dispatch:: a_file_that_re_exports_a_name_from_another_projects_package
```

Expected: PASS: the three new reader tests, the dispatch test, the package-link test, and every
existing reader and dispatch test.

- [ ] **Step 5: Run the gates and commit**

```sh
yak stack format && yak stack check
cargo test --locked
git add -A && git commit -m "feat(yak-graph): record a re-export statement as a use"
```

Expected: no formatting change and no problem; every test passes, the `--direct` output tests unchanged
since Task 2 has not yet changed them, but for the proof tests that need the C# and Python readers built,
which Task 2's gates run; one commit.

### Task 2: Stop `--direct` saying it leaves re-exports out

**Implements:** OUT-1, OUT-2, PROOF-2, PROOF-3

**Test:** `cargo test --locked --bin yak-analyzer --test store -- impact_command:: a_renames_direct_uses`

**Files:**
- Modify: `src/impact_command.rs`
- Modify: `src/impact_command/text.rs`
- Modify: `src/impact_command/document.rs`
- Modify: `src/impact_command/text/tests.rs`
- Modify: `src/impact_command/document/tests.rs`
- Modify: `tests/store.rs`

**Interfaces:**
- Consumes: `Report`, `Question`, `answer`, `checkout`, `report` and `seen` in `src/impact_command`'s
  tests; `affected_in` (Task 1), `Project`, `store`, `member`, `run` and `printed` in `tests/store.rs`;
  the reader's re-export uses (Task 1).
- Produces: `Report::short` no longer reads `question.direct`; the text prints no line about re-exports;
  `notListed` holds `[]`. No public item's signature changes.

- [ ] **Step 1: Write the failing tests**

The three tests PROOF-3 names, renamed to what they now show:

```rust edit path=src/impact_command/text/tests.rs
<<<<<<< find
//! and the way to every direct use (yak-graph spec CMD-1, IMP-5; impact closeness spec TOTAL-1, TOTAL-2,
//! DIRECT-4, LATER-2, PROOF-3, PROOF-6, PROOF-7).
=======
//! and the way to every direct use (yak-graph spec CMD-1, IMP-5; impact closeness spec TOTAL-1, TOTAL-2,
//! DIRECT-4, PROOF-3, PROOF-6; re-export spec OUT-1, OUT-2, PROOF-3).
>>>>>>> replace
<<<<<<< find
fn the_direct_uses_are_counted_say_what_they_leave_out_and_never_point_to_direct() {
=======
fn the_direct_uses_are_counted_leave_nothing_out_and_never_point_to_direct() {
>>>>>>> replace
<<<<<<< find
    assert!(
        text.contains(
            "\nDirect uses: 1\n  Re-export statements (`export ... from`, `export * from`, an import exported again) \
             are not listed; an edit such as a rename may need them too.\n"
        ),
        "{text}"
    );
    assert!(!text.contains("`--direct` lists"), "{text}");
=======
    assert!(text.contains("\nDirect uses: 1\n  acme/api\n"), "{text}");
    assert!(!text.contains("Re-export statements"), "{text}");
    assert!(!text.contains("`--direct` lists"), "{text}");
>>>>>>> replace
<<<<<<< find
fn never_says_nothing_else_depends_on_a_place_for_the_direct_uses() {
=======
fn says_nothing_else_depends_on_a_place_for_the_direct_uses_when_nothing_was_missed() {
>>>>>>> replace
<<<<<<< find
        ..report(&answer, vec![seen(&checkout)], Unmatched::default())
    });

    assert!(!text.contains("Nothing else depends on it."), "{text}");
}
=======
        ..report(&answer, vec![seen(&checkout)], Unmatched::default())
    });

    assert!(
        text.contains("\nDirect uses: 0\n  Nothing else depends on it.\n"),
        "{text}"
    );
}
>>>>>>> replace
```

```rust edit path=src/impact_command/document/tests.rs
<<<<<<< find
//! TOTAL-2, DIRECT-4, LATER-2, PROOF-3, PROOF-5, PROOF-7).
=======
//! TOTAL-2, DIRECT-4, PROOF-3, PROOF-5; re-export spec OUT-1, PROOF-3).
>>>>>>> replace
<<<<<<< find
fn says_the_direct_uses_were_asked_for_and_what_they_leave_out() {
=======
fn says_the_direct_uses_were_asked_for_and_that_they_leave_nothing_out() {
>>>>>>> replace
<<<<<<< find
    assert_eq!(document["notListed"], json!(["reExports"]));
=======
    assert_eq!(document["notListed"], json!([]));
>>>>>>> replace
```

The end-to-end test (PROOF-2), after the package-link test:

```rust edit path=tests/store.rs
<<<<<<< find
    // The re-export of the package's export links the file to it (re-export spec REX-5, PROOF-5).
    assert!(
        affected_in(&document, "acme/web").contains(&("src/controls.ts".to_owned(), json!(null))),
        "{document}"
    );
}
=======
    // The re-export of the package's export links the file to it (re-export spec REX-5, PROOF-5).
    assert!(
        affected_in(&document, "acme/web").contains(&("src/controls.ts".to_owned(), json!(null))),
        "{document}"
    );
}

#[test]
fn a_renames_direct_uses_list_the_file_that_re_exports_the_name_and_not_one_that_passes_every_name_on() {
    let web = Project::new("store-re-exports");

    web.write(
        "src/flags.ts",
        "export const FLAG = 'on';\nexport const OTHER = 'off';\n",
    )
    .write(
        "src/index.ts",
        "export { FLAG } from './flags';\nexport { FLAG as SHOWN } from './flags';\nexport { GONE } from './missing';\n\
         export const LOCAL = 1;\n",
    )
    .write("src/star.ts", "export * from './flags';\n")
    .write(
        "src/banner.ts",
        "import { FLAG } from './index';\n\nexport const banner = () => FLAG;\n",
    )
    .write(
        "src/footer.ts",
        "import { LOCAL } from './index';\n\nexport const footer = () => LOCAL;\n",
    )
    .commit();

    let hand_off = store(&web.home, &[member("acme/web", &web, &json!([]))], &[]);
    let impact = |more: &[&str]| {
        let mut args = vec![
            "--project",
            "acme/web",
            "--path",
            "src/flags.ts",
            "--symbol",
            "src/flags.ts.FLAG",
            "--json",
        ];

        args.extend_from_slice(more);
        printed(&run(&web, "impact", &hand_off, &args))
    };
    let direct = impact(&["--direct"]);
    let whole = impact(&[]);
    let expected = [
        ("src/banner.ts".to_owned(), json!("src/banner.ts.banner")),
        ("src/index.ts".to_owned(), json!(null)),
    ];

    // The file that names the export in two re-export statements is listed once, as a whole, and the
    // file that uses it at its symbol; neither the file that passes every name on nor a user of the
    // index's own export is listed, and the unresolved re-export counts nothing against the reading
    // (re-export spec REX-1a, REX-2, REX-3, OUT-1, PROOF-2).
    assert_eq!(affected_in(&direct, "acme/web"), expected, "{direct}");
    assert_eq!(direct["notListed"], json!([]), "{direct}");
    assert_eq!(direct["projects"][0]["unresolved"], 0, "{direct}");
    assert_eq!(affected_in(&whole, "acme/web"), expected, "{whole}");
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
cargo test --locked --bin yak-analyzer --test store -- impact_command:: a_renames_direct_uses
```

Expected: FAIL. `the_direct_uses_are_counted_leave_nothing_out_and_never_point_to_direct` finds the
re-export line under `Direct uses: 1`;
`says_nothing_else_depends_on_a_place_for_the_direct_uses_when_nothing_was_missed` finds "Nothing else was
found to depend on it"; `says_the_direct_uses_were_asked_for_and_that_they_leave_nothing_out` and the
store test find `["reExports"]`. Every other `impact_command` test passes.

- [ ] **Step 3: Write the code**

`--direct` no longer makes an answer short (OUT-2):

```rust edit path=src/impact_command.rs
<<<<<<< find
    /// Whether the answer is short of the whole truth: a project's reading missed something, a call end
    /// matched nothing, a call site may reach a changed place, the answer was cut, or it lists the direct
    /// uses, which leave out re-export statements. Such an answer never says that nothing else is affected
    /// (yak-graph spec IMP-5; impact closeness spec LATER-2).
    pub fn short(&self) -> bool {
        self.seen.iter().any(Seen::missed)
            || self.unmatched.any()
            || !self.answer.possible.is_empty()
            || self.answer.cut.is_some()
            || self.question.direct
    }
=======
    /// Whether the answer is short of the whole truth: a project's reading missed something, a call end
    /// matched nothing, a call site may reach a changed place, or the answer was cut. Such an answer never
    /// says that nothing else is affected (yak-graph spec IMP-5); one that lists the direct uses may, since
    /// they include re-export statements (re-export spec OUT-2).
    pub fn short(&self) -> bool {
        self.seen.iter().any(Seen::missed)
            || self.unmatched.any()
            || !self.answer.possible.is_empty()
            || self.answer.cut.is_some()
    }
>>>>>>> replace
```

The text's line goes (OUT-1):

```rust edit path=src/impact_command/text.rs
<<<<<<< find
//! when nothing was missed (yak-graph spec IMP-5; impact closeness spec TOTAL-1, TOTAL-2, DIRECT-4,
//! LATER-2).
=======
//! when nothing was missed (yak-graph spec IMP-5; impact closeness spec TOTAL-1, TOTAL-2, DIRECT-4;
//! re-export spec OUT-2).
>>>>>>> replace
<<<<<<< find
    // The direct uses leave out re-export statements, which an edit may need too (impact closeness spec
    // LATER-2).
    if question.direct {
        lines.push(
            "  Re-export statements (`export ... from`, `export * from`, an import exported again) are not listed; \
             an edit such as a rename may need them too."
                .to_owned(),
        );
    }

=======
>>>>>>> replace
```

`notListed` holds `[]` (OUT-1):

```rust edit path=src/impact_command/document.rs
<<<<<<< find
    // Only an answer asked for with `--direct` has these keys, so any other keeps its shape (impact
    // closeness spec DIRECT-4, LATER-2).
    if report.question.direct {
        document["question"]["direct"] = json!(true);
        document["notListed"] = json!(["reExports"]);
    }
=======
    // Only an answer asked for with `--direct` has these keys, so any other keeps its shape; it lists every
    // re-export statement too, so it names nothing it leaves out (impact closeness spec DIRECT-4, LATER-2;
    // re-export spec OUT-1).
    if report.question.direct {
        document["question"]["direct"] = json!(true);
        document["notListed"] = json!([]);
    }
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```sh
cargo test --locked --bin yak-analyzer --test store -- impact_command:: a_renames_direct_uses
```

Expected: PASS: the three renamed tests, the store test and every other `impact_command` test.

- [ ] **Step 5: Run the gates and commit**

```sh
yak stack format && yak stack check
dotnet build readers/dotnet/Readers.slnx
uv run --no-project --python 3.11 cargo test --locked
git add -A && git commit -m "feat(impact): stop saying direct uses leave out re-exports"
```

Expected: no formatting change and no problem; the readers build; every test passes, the proof tests
with the C# and Python readers included; one commit.
