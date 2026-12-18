# duplicates at fallow's time, plan 1: a lists-only reading and parsing on threads: implementation plan

**Goal:** `duplicates` (the command `duplication` and the MCP tool) reads only what its groups need,
through a lists-only reading, and every reading parses its scripts and stylesheets on several threads;
then both are checked on Linux against today's output and timed beside fallow.

**Architecture:** A parse takes a `Depth` (lists only, whole, or whole with the graph's facts), so the
full parse and the lists-only parse are one function with the statement lists read before everything
else (ONLY-4). The pre-read's `ahead` becomes the one helper every pass on threads runs through, with
`STACK` on each thread and a panic kept in its item's place; `scripts::read` and `styles::read` each
read their files' bytes, then parse them on threads, then take the results in list order (THR-1 to
THR-5). `reading::lists` is a reading of its own that runs only the marks, the scripts in a fourth
mode (`Mode::Lists`) and the stylesheets, and `duplication::document` calls it (ONLY-1).

**Spec:** docs/specs/2026-12-15-duplicates-at-fallow-time-design.md

**Implements:** ONLY-1 to ONLY-6, THR-1 to THR-7, PR-1

## Global constraints

- `duplicates`' groups, `settings` and the notices of the stages it still runs stay byte for byte; only
  the notices and stops ONLY-3 names leave its output (ONLY-3).
- Every other command's output and exit are unchanged, whatever the number of threads: findings,
  notices and their order, the `gone` set, which broken file's line stops a run (anti-goals).
- The number of threads is `available_parallelism()`, or 1, never more than the items; no setting for
  it (THR-2, anti-goals).
- Every thread the helper starts has `STACK` (THR-3).
- The timing keys `scriptsRead` and `scriptsParse` keep their names; `scriptsParse` is the wall-clock
  time of the parse on threads (THR-6).
- Times and private repository names go in the item's report folder, never in the repository (MEET-4;
  CONTRIBUTING.md).
- clippy pedantic with `-D warnings`; no `unwrap` outside tests (CONTRIBUTING.md).

## The decisions this plan makes

1. **The depth of a parse is an enum that replaces the `facts` flag** of `imports::read`,
   `imports::read_block` and `pages::vue`: `Depth::Lists`, `Depth::Whole` and `Depth::Facts`. One
   `parse` reads the statement lists right after its check, and under `Depth::Lists` returns them
   alone; the retry as a script (`imports::read_as`) is shared as it is. A Vue component under
   `Depth::Lists` runs `pages::vue` unchanged: its script blocks give only lists, so the rest of the
   function works on empty lists, which costs a scan of the template and nothing else (ONLY-2, ONLY-4).
2. **A panic is kept by a thread-local flag the panic hook reads.** While the helper works on an item
   it sets `KEEPING`; the hook in `main` asks `scripts::kept(&line)`, which keeps the hook's line for
   that item instead of writing it. The panic is caught (`catch_unwind`) and kept in the item's slot
   with its line; `scripts::taken` writes the line and passes the panic on (`resume_unwind`) when the
   loop reaches the item. So a run prints and exits as when the files were parsed one after another:
   a stop on an earlier file wins, and a panic the loop reaches prints the line the hook printed
   before, with its location (THR-2).
3. **The bytes are read by one function both passes share,** `scripts::bytes`: on the working tree
   through `ahead`, at the base one after another through its git, in list order (THR-4). The
   stylesheets use it too (THR-5).
4. **The lists-only reading leaves the stylesheets as `styles::read` reads them**, their digests
   included, and keeps no Vue text digest (ONLY-1).
5. **ONLY-5's test** is a unit test in `src/reading/tests.rs` over one project that holds a copy of
   each kind the duplication fixtures cover: statements, properties, markup and rules, in scripts,
   Vue components and stylesheets, with a generated file, a data file, a type declaration file, an
   unreported file and a stale accepted entry. The fixtures under `tests/` each build their project
   inline and run the binary, which after this change reads only the lists-only way, so a unit test
   can't read each of them both ways; their written-down outputs, which the full reading produced, are
   what hold "the same groups" on each fixture, and this test holds the two readings together for
   later changes.
6. **The Linux check and timing are a live check (Task 4),** as the MCP server item's timing was: they
   need fallow, the six roots and the owner's machine.

## Review focus

- **A panic on a parsing thread.** No fixture makes oxc panic; Task 2's unit tests pin that a panic is
  kept in its item's place, that `taken` passes it on, and that `kept` keeps a line only inside a pass.
- **`audit --base`'s two readings at once.** Each starts its own passes; `tests/markup-base.rs` and
  `tests/rules-base.rs` run unchanged and pin its output.
- **A store's reading.** It parses on threads with `Depth::Facts`; `tests/store.rs` runs unchanged.
- **The order of the notices of a Vue component.** The loop gives them in list order as before;
  `tests/templates.rs` and `tests/style-blocks.rs` run unchanged.

### Task 1: The depth of a parse

**Implements:** ONLY-2, ONLY-4

**Test:** `cargo test --release --locked --bin yak-analyzer imports::tests::a_lists_only`

**Files:**
- Modify: `src/imports.rs`
- Modify: `src/pages.rs`
- Modify: `src/scripts.rs`
- Modify: `src/strings/tests.rs`
- Test: `src/imports/tests.rs`

**Interfaces:**
- Consumes: `forms::lists`, `imports::read_as`, `imports::parse`.
- Produces: `imports::Depth { Lists, Whole, Facts }`; `imports::read(path: &str, text: &str, lens:
  Option<&Lens>, depth: Depth) -> Result<Read, Broken>`; `imports::read_block(text: &str, lang:
  Option<&str>, lens: Option<&Lens>, depth: Depth) -> Option<Result<Read, Broken>>`;
  `pages::vue(text: &str, lens: Option<&Lens>, depth: Depth) -> Result<(Read, Vec<Skipped>), Broken>`.

- [ ] **Step 1: Write the failing test**

```rust edit path=src/imports/tests.rs
<<<<<<< find
use super::{Member, Named, Refer, read};
use crate::facts::{Argument, Target};
use crate::hand_off::rules::Position;
use crate::pages;

/// The places a script names things, read as the graph reads it.
fn refers(path: &str, text: &str) -> Vec<Refer> {
    read(path, text, None, true).expect("the script parses").refers
}
=======
use super::{Depth, Member, Named, Refer, read};
use crate::duplication::Lens;
use crate::facts::{Argument, Target};
use crate::hand_off::rules::Position;
use crate::pages;

/// The places a script names things, read as the graph reads it.
fn refers(path: &str, text: &str) -> Vec<Refer> {
    read(path, text, None, Depth::Facts).expect("the script parses").refers
}

#[test]
fn a_lists_only_parse_reads_the_same_lists_as_a_whole_one_and_nothing_else() {
    let lens = Lens::default();
    let script = "import { a } from './a';
export function one(items: number[]) {
  const total = items.length;
  return { width: total, height: total * 2 };
}
";
    let whole = read("src/one.ts", script, Some(&lens), Depth::Whole).expect("the script parses");
    let lists = read("src/one.ts", script, Some(&lens), Depth::Lists).expect("the script parses");

    // The statement lists are read the same way (duplicates at fallow's time spec ONLY-2, ONLY-4).
    assert_ne!(whole.lists.len(), 0);
    assert_eq!(lists.lists, whole.lists);
    assert!(lists.imports.is_empty() && lists.exports.is_empty() && lists.units.is_empty());
}

#[test]
fn a_lists_only_parse_retries_as_a_script_and_fails_as_a_whole_one_does() {
    let lens = Lens::default();
    // `with` is not allowed in a module, so this parses only as a script.
    let script = "with (scope) { total = 1; }\n";

    assert_eq!(
        read("src/old.js", script, Some(&lens), Depth::Lists)
            .expect("the script parses as a script")
            .lists,
        read("src/old.js", script, Some(&lens), Depth::Whole)
            .expect("the script parses as a script")
            .lists
    );

    let broken = |depth| {
        read("src/broken.ts", "const = ;\n", Some(&lens), depth)
            .map(|_| ())
            .map_err(|broken| (broken.line, broken.message))
    };

    assert!(broken(Depth::Lists).is_err());
    assert_eq!(broken(Depth::Lists), broken(Depth::Whole));
}

#[test]
fn a_lists_only_parse_of_a_vue_component_reads_its_blocks_lists() {
    let lens = Lens::default();
    let component = "<template>\n  <div><p>one</p><p>two</p></div>\n</template>
<script lang=\"ts\">
export function one(items: number[]) {
  return items.length;
}
</script>
<script lang=\"coffee\">
x = 1
</script>
";
    let (whole, whole_skipped) = pages::vue(component, Some(&lens), Depth::Whole).expect("the component parses");
    let (lists, lists_skipped) = pages::vue(component, Some(&lens), Depth::Lists).expect("the component parses");

    assert_ne!(whole.lists.len(), 0);
    assert_eq!(lists.lists, whole.lists);
    assert_eq!(lists_skipped, whole_skipped);
    assert!(lists.exports.is_empty() && lists.units.is_empty());
}
>>>>>>> replace
```

```rust edit path=src/imports/tests.rs
<<<<<<< find
    let (read, _) = pages::vue(component, None, true).expect("the component parses");
=======
    let (read, _) = pages::vue(component, None, Depth::Facts).expect("the component parses");
>>>>>>> replace
<<<<<<< find
    let read = read("src/api.ts", script, None, true).expect("the script parses");
=======
    let read = read("src/api.ts", script, None, Depth::Facts).expect("the script parses");
>>>>>>> replace
```

```rust edit path=src/strings/tests.rs
<<<<<<< find
    imports::read(path, text, None, true)
=======
    imports::read(path, text, None, imports::Depth::Facts)
>>>>>>> replace
```

- [ ] **Step 2: Run the test to see it fail**

```bash
cargo test --release --locked --bin yak-analyzer imports::tests::a_lists_only
```

Expected: the build fails: `Depth` is not found in `imports`.

- [ ] **Step 3: Write the code**

```rust edit path=src/imports.rs
<<<<<<< find
/// The name of a file's default export.
pub const DEFAULT: &str = "default";
=======
/// The name of a file's default export.
pub const DEFAULT: &str = "default";

/// How much a parse reads beyond its check (duplicates at fallow's time spec ONLY-2, ONLY-4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    /// The statement lists through the lens alone, for duplication's own reading.
    Lists,
    /// The imports, the exports, the uses, the functions, and the statement lists where a lens is given.
    Whole,
    /// All `Whole` reads, and where its code names things and the strings it uses, for the graph
    /// (yak-graph spec FACT-1).
    Facts,
}
>>>>>>> replace
<<<<<<< find
/// Parses a script, as a module first and then as a script, and finds its imports and its names (spec
/// PARSE-1), its statement lists through the lens where one is given (duplication spec COPY-5), and, when
/// `facts` says so, where its code names things and the strings it uses (yak-graph spec FACT-1).
pub fn read(path: &str, text: &str, lens: Option<&Lens>, facts: bool) -> Result<Read, Broken> {
    read_as(text, source_type(path), false, lens, facts)
}

/// Parses a Vue component's script block in the language its `lang` names: `ts`, `tsx`, `js` or
/// `jsx`, and JavaScript when it names none; nothing for a block in any other language (spec PARSE-3).
pub fn read_block(text: &str, lang: Option<&str>, lens: Option<&Lens>, facts: bool) -> Option<Result<Read, Broken>> {
=======
/// Parses a script, as a module first and then as a script, and finds, as deep as the depth given says,
/// its imports and its names (spec PARSE-1), its statement lists through the lens where one is given
/// (duplication spec COPY-5), and where its code names things and the strings it uses (yak-graph spec
/// FACT-1).
pub fn read(path: &str, text: &str, lens: Option<&Lens>, depth: Depth) -> Result<Read, Broken> {
    read_as(text, source_type(path), false, lens, depth)
}

/// Parses a Vue component's script block in the language its `lang` names: `ts`, `tsx`, `js` or
/// `jsx`, and JavaScript when it names none; nothing for a block in any other language (spec PARSE-3).
pub fn read_block(text: &str, lang: Option<&str>, lens: Option<&Lens>, depth: Depth) -> Option<Result<Read, Broken>> {
>>>>>>> replace
<<<<<<< find
    Some(read_as(text, source_type, true, lens, facts))
}
=======
    Some(read_as(text, source_type, true, lens, depth))
}
>>>>>>> replace
<<<<<<< find
    parse(text, SourceType::jsx().with_module(true), false, None, false).map(|read| {
=======
    parse(text, SourceType::jsx().with_module(true), false, None, Depth::Whole).map(|read| {
>>>>>>> replace
<<<<<<< find
    component: bool,
    lens: Option<&Lens>,
    facts: bool,
) -> Result<Read, Broken> {
    let module = source_type.with_module(true);

    match parse(text, module, component, lens, facts) {
        Ok(read) => Ok(read),
        Err(broken) => parse(text, module.with_script(true), component, lens, facts).map_err(|_| broken),
    }
}
=======
    component: bool,
    lens: Option<&Lens>,
    depth: Depth,
) -> Result<Read, Broken> {
    let module = source_type.with_module(true);

    match parse(text, module, component, lens, depth) {
        Ok(read) => Ok(read),
        Err(broken) => parse(text, module.with_script(true), component, lens, depth).map_err(|_| broken),
    }
}
>>>>>>> replace
<<<<<<< find
/// Parses once with the source type given. In a Vue component's block, the default export is the
/// component itself, so what it names is used and not passed on (spec USE-4). With a lens, the parser
/// keeps its tokens, and the statement lists are read too (duplication spec COPY-5). With `facts`, the
/// places its code names things and the strings it uses are read too (yak-graph spec FACT-1).
fn parse(
    text: &str,
    source_type: SourceType,
    component: bool,
    lens: Option<&Lens>,
    facts: bool,
) -> Result<Read, Broken> {
=======
/// Parses once with the source type given. With a lens, the parser keeps its tokens, and the statement
/// lists are read first (duplication spec COPY-5); at `Depth::Lists` nothing else is (duplicates at
/// fallow's time spec ONLY-2, ONLY-4). In a Vue component's block, the default export is the component
/// itself, so what it names is used and not passed on (spec USE-4). At `Depth::Facts`, the places its
/// code names things and the strings it uses are read too (yak-graph spec FACT-1).
fn parse(
    text: &str,
    source_type: SourceType,
    component: bool,
    lens: Option<&Lens>,
    depth: Depth,
) -> Result<Read, Broken> {
>>>>>>> replace
<<<<<<< find
    // The binding analysis is oxc's: each reference tied to the binding it names (spec USE-1).
    let semantic = SemanticBuilder::new()
=======
    let lists = lens.map_or_default(|lens| forms::lists(&parsed.program, &parsed.tokens, text, &lines, lens));

    if depth == Depth::Lists {
        return Ok(Read {
            lists,
            ..Read::default()
        });
    }

    // The binding analysis is oxc's: each reference tied to the binding it names (spec USE-1).
    let semantic = SemanticBuilder::new()
>>>>>>> replace
<<<<<<< find
    let (refers, strings, members) = if facts {
=======
    let (refers, strings, members) = if depth == Depth::Facts {
>>>>>>> replace
<<<<<<< find
    // The functions are found and scored in the same parse (complexity spec FN-3), and the statements
    // read (duplication spec COPY-5).
    let units = functions::units(&parsed.program, &semantic, &lines);
    let lists = lens.map_or_default(|lens| forms::lists(&parsed.program, &parsed.tokens, text, &lines, lens));
=======
    // The functions are found and scored in the same parse (complexity spec FN-3).
    let units = functions::units(&parsed.program, &semantic, &lines);
>>>>>>> replace
```

```rust edit path=src/pages.rs
<<<<<<< find
use crate::imports::{self, Broken, DEFAULT, EVERY, Form, Import, Name, Named, Read, Refer, Used};
=======
use crate::imports::{self, Broken, DEFAULT, Depth, EVERY, Form, Import, Name, Named, Read, Refer, Used};
>>>>>>> replace
<<<<<<< find
/// With `facts`, the places its blocks name things and the strings they use are read too, each counted in
/// the file, and its template and each `src` are places outside every export (yak-graph spec FACT-1).
=======
/// Its script blocks are read as deep as the depth given says: at `Depth::Lists`, their statement lists
/// alone (duplicates at fallow's time spec ONLY-2). At `Depth::Facts`, the places its blocks name things
/// and the strings they use are read too, each counted in the file, and its template and each `src` are
/// places outside every export (yak-graph spec FACT-1).
>>>>>>> replace
<<<<<<< find
pub fn vue(text: &str, lens: Option<&Lens>, facts: bool) -> Result<(Read, Vec<Skipped>), Broken> {
=======
pub fn vue(text: &str, lens: Option<&Lens>, depth: Depth) -> Result<(Read, Vec<Skipped>), Broken> {
>>>>>>> replace
<<<<<<< find
        match imports::read_block(&text[block.content.clone()], lang, lens, facts) {
=======
        match imports::read_block(&text[block.content.clone()], lang, lens, depth) {
>>>>>>> replace
```

```rust edit path=src/scripts.rs
<<<<<<< find
use crate::imports::{self, Broken, Read};
=======
use crate::imports::{self, Broken, Depth, Read};
>>>>>>> replace
<<<<<<< find
    // An MDX document and an HTML page hold nothing that fails to parse (spec PARSE-2).
    match file.kind {
        Kind::Vue => pages::vue(text, lens, facts).map_err(broken),
        Kind::Mdx => Ok(pages::mdx(text)),
        Kind::Page => Ok((pages::html(text), Vec::new())),
        _ => imports::read(path, text, lens.filter(|_| matches!(file.kind, Kind::Script)), facts)
=======
    let depth = if facts { Depth::Facts } else { Depth::Whole };

    // An MDX document and an HTML page hold nothing that fails to parse (spec PARSE-2).
    match file.kind {
        Kind::Vue => pages::vue(text, lens, depth).map_err(broken),
        Kind::Mdx => Ok(pages::mdx(text)),
        Kind::Page => Ok((pages::html(text), Vec::new())),
        _ => imports::read(path, text, lens.filter(|_| matches!(file.kind, Kind::Script)), depth)
>>>>>>> replace
```

- [ ] **Step 4: Run the test to see it pass**

```bash
cargo test --release --locked --bin yak-analyzer imports::tests::a_lists_only
```

Expected: 3 passed.

- [ ] **Step 5: Commit**

```bash
yak stack format && yak stack check && git add -A && git commit -m "refactor(reading): give a parse the depth it reads to"
```

Expected: the commit is made; the check reports nothing.

### Task 2: Parsing on threads

**Implements:** THR-1, THR-2, THR-3, THR-4, THR-5, THR-6, THR-7

**Test:** `cargo test --release --locked --bin yak-analyzer scripts::tests`

**Files:**
- Modify: `src/scripts.rs`
- Modify: `src/styles.rs`
- Modify: `src/main.rs`
- Test: `src/scripts/tests.rs`

**Interfaces:**
- Consumes: `crate::STACK`, `Tree::read`, `scripts::one`, `styles::lists`.
- Produces: `scripts::ahead<I: Sync, T: Send>(items: &[I], threads: usize, may_start: impl Fn(usize) ->
  bool, each: impl Fn(&I) -> T + Sync) -> Vec<Slot<T>>`; `scripts::Slot<T> = Option<Result<T, Kept>>`;
  `scripts::taken<T>(slot: Slot<T>) -> Option<T>`; `scripts::kept(line: &str) -> bool`;
  `scripts::bytes(tree: &Tree, files: &[&File], count: usize) -> Vec<io::Result<Vec<u8>>>`;
  `scripts::threads` made public; `scripts::one(file: &File, bytes: &io::Result<Vec<u8>>, lens:
  Option<&Lens>, facts: bool)`.

- [ ] **Step 1: Write the failing test**

```rust edit path=src/scripts/tests.rs
<<<<<<< find
//! The pre-read: which files it reads, that its results don't depend on the number of threads or on
//! threads that could not start, and how many threads it takes (parallel reading spec PTEST-1,
//! PTEST-1a, PTEST-1b).

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, ErrorKind};
use std::num::NonZeroUsize;
use std::path::PathBuf;

use super::{ahead, threads, wanted};
use crate::files::{File, Kind};
use crate::tree::Tree;
use crate::work_tree::WorkTree;
=======
//! The passes on threads: which files the pre-read reads, that the results of the pre-read and of the
//! parse don't depend on the number of threads or on threads that could not start, that a panic is kept
//! in its item's place, and how many threads they take (parallel reading spec PTEST-1, PTEST-1a,
//! PTEST-1b; duplicates at fallow's time spec THR-2, THR-7).

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, ErrorKind};
use std::num::NonZeroUsize;
use std::panic;
use std::path::PathBuf;

use super::{ahead, bytes, kept, one, taken, threads, wanted};
use crate::duplication::Lens;
use crate::files::{File, Kind};
use crate::tree::Tree;
use crate::work_tree::WorkTree;
>>>>>>> replace
<<<<<<< find
/// What the pre-read gave, as it can be compared.
fn seen(results: Vec<Option<io::Result<Vec<u8>>>>) -> Vec<Seen> {
    results
        .into_iter()
        .map(|result| result.map(|bytes| bytes.map_err(|error| error.kind())))
        .collect()
}
=======
/// What the pre-read gave, as it can be compared.
fn seen(results: Vec<super::Slot<io::Result<Vec<u8>>>>) -> Vec<Seen> {
    results
        .into_iter()
        .map(|result| taken(result).map(|bytes| bytes.map_err(|error| error.kind())))
        .collect()
}

/// Reads ahead on the number of threads given, starting those `may_start` lets start, as the pre-read
/// does.
fn read_ahead(
    tree: &Tree,
    files: &[&File],
    count: usize,
    may_start: fn(usize) -> bool,
) -> Vec<super::Slot<io::Result<Vec<u8>>>> {
    ahead(files, count, may_start, |file| tree.read(&file.path))
}
>>>>>>> replace
<<<<<<< find
        assert_eq!(
            seen(ahead(&tree, &wanted, count, |_| true)),
            expected,
            "{count} threads"
        );
=======
        assert_eq!(
            seen(read_ahead(&tree, &wanted, count, |_| true)),
            expected,
            "{count} threads"
        );
>>>>>>> replace
<<<<<<< find
        assert_eq!(seen(ahead(&tree, &wanted, 4, may_start)), expected, "{refused} refused");
    }
}
=======
        assert_eq!(
            seen(read_ahead(&tree, &wanted, 4, may_start)),
            expected,
            "{refused} refused"
        );
    }
}

#[test]
fn parses_to_the_same_results_in_the_same_places_whatever_the_number_of_threads() {
    let folder = Folder::new("parse");
    let mut files = project(&folder);

    folder.write("src/broken.ts", "const = ;\n");
    folder.write(
        "src/Panel.vue",
        "<template><p>one</p></template>\n<script lang=\"ts\">\nexport const a = 1;\n</script>\n",
    );
    files.push(listed("src/broken.ts", Kind::Script));
    files.push(listed("src/Panel.vue", Kind::Vue));
    files.sort_by(|one, other| one.path.cmp(&other.path));

    let data = data();
    let wanted = wanted(&files, &data);
    let tree = Tree::working(WorkTree::open(folder.0.clone(), &mut Vec::new()));
    let read = bytes(&tree, &wanted, 1);
    let pairs: Vec<(&File, io::Result<Vec<u8>>)> = wanted.iter().copied().zip(read).collect();
    let lens = Lens::default();
    let parse = |(file, bytes): &(&File, io::Result<Vec<u8>>)| format!("{:?}", one(file, bytes, Some(&lens), false));
    // Parsing each file one after another, as the loop did before the parse on threads.
    let expected: Vec<String> = pairs.iter().map(parse).collect();

    assert!(
        expected.iter().any(|shown| shown.starts_with("Err(Broken")),
        "{expected:?}"
    );
    assert!(
        expected.iter().any(|shown| shown.starts_with("Err(Gone")),
        "{expected:?}"
    );

    for count in [1, 2, 3, 8] {
        let parsed: Vec<Option<String>> = ahead(&pairs, count, |_| true, parse).into_iter().map(taken).collect();

        assert_eq!(
            parsed,
            expected.iter().cloned().map(Some).collect::<Vec<_>>(),
            "{count} threads"
        );
    }
}

#[test]
fn keeps_a_panic_in_its_items_place_and_passes_it_on_when_the_item_is_taken() {
    let items: Vec<usize> = (0..6).collect();
    let slots = ahead(
        &items,
        3,
        |_| true,
        |&item| {
            assert_ne!(item, 2, "the item that panics");

            item * 10
        },
    );
    let mut slots = slots.into_iter();

    // The items before and after the panic keep their results.
    assert_eq!(taken(slots.next().flatten()), Some(0));

    let rest: Vec<_> = slots.collect();
    let passed_on = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        rest.into_iter().map(taken).collect::<Vec<Option<usize>>>()
    }));

    assert!(passed_on.is_err(), "taking the item that panicked passes the panic on");
}

#[test]
fn keeps_a_panics_line_only_while_working_on_an_item_of_a_pass() {
    assert!(!kept("a line outside every pass"));

    let inside: Vec<Option<bool>> = ahead(&[1, 2, 3], 2, |_| true, |_| kept("a line inside a pass"))
        .into_iter()
        .map(taken)
        .collect();

    assert_eq!(inside, [Some(true), Some(true), Some(true)]);
    assert!(!kept("a line after the pass"));
}
>>>>>>> replace
```

- [ ] **Step 2: Run the test to see it fail**

```bash
cargo test --release --locked --bin yak-analyzer scripts::tests
```

Expected: the build fails: `bytes`, `kept`, `taken` and `Slot` are not found in `scripts`, and `ahead`
takes a tree.

- [ ] **Step 3: Write the code**

```rust edit path=src/scripts.rs
<<<<<<< find
//! The working copy's files are read ahead on several threads before they are parsed one after
//! another, so the first opening of each, which Windows Defender scans, overlaps with the others
//! (parallel reading spec PAR-1 to PAR-7).

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, ErrorKind};
use std::num::NonZeroUsize;
use std::panic;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
=======
//! The working copy's files are read ahead on several threads, so the first opening of each, which
//! Windows Defender scans, overlaps with the others; then every file is parsed on several threads, and
//! the results are taken in the list's order (parallel reading spec PAR-1 to PAR-7; duplicates at
//! fallow's time spec THR-1 to THR-6).

use std::any::Any;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, ErrorKind};
use std::num::NonZeroUsize;
use std::panic::{self, AssertUnwindSafe};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use crate::STACK;
>>>>>>> replace
<<<<<<< find
/// Why a file was not read.
enum Unread {
=======
thread_local! {
    /// Whether this thread is working on an item of a pass on threads, so that a panic's line is kept with
    /// the item rather than written at once (duplicates at fallow's time spec THR-2).
    static KEEPING: Cell<bool> = const { Cell::new(false) };
    /// The line of the panic this thread kept, until the pass takes it.
    static KEPT: Cell<Option<String>> = const { Cell::new(None) };
}

/// A panic while working on an item of a pass on threads, kept in the item's place: the line the panic
/// hook would have written, and the panic itself (duplicates at fallow's time spec THR-2).
pub struct Kept {
    /// The line the panic hook kept, where one was set.
    line: Option<String>,
    /// The panic.
    payload: Box<dyn Any + Send>,
}

/// What working on one item of a pass on threads gave: its result, or the panic it raised; none where
/// no thread worked on it.
pub type Slot<T> = Option<Result<T, Kept>>;

/// Why a file was not read.
#[derive(Debug)]
enum Unread {
>>>>>>> replace
<<<<<<< find
/// On the working copy, every file is read ahead on several threads before the loop; the base's files
/// are read one at a time in the loop, through its one git (parallel reading spec PAR-1, PAR-2). The
/// time spent reading goes into `scriptsRead`: on the working copy the wall-clock time of the pre-read,
/// on the base each file's read, summed. The time spent parsing goes into `scriptsParse`, summed over
/// the files (spec TIME-2, TIME-2b; parallel reading spec CLOCK-1).
=======
/// On the working copy, every file is read ahead on several threads; the base's files are read one at a
/// time, through its one git, in the list's order. Then every file is parsed on several threads, and the
/// loop takes each result in the list's order (parallel reading spec PAR-1, PAR-2; duplicates at
/// fallow's time spec THR-1, THR-4). The time spent reading goes into `scriptsRead`, and the time spent
/// parsing into `scriptsParse`, each the wall-clock time of its pass (spec TIME-2, TIME-2b; parallel
/// reading spec CLOCK-1; duplicates at fallow's time spec THR-6).
>>>>>>> replace
<<<<<<< find
    let mut scripts = Scripts::default();
    // The entry points' reading reads the HTML pages alone (entry points at fallow's time spec CUT-1).
    let wanted: Vec<&File> = wanted(files, data)
        .into_iter()
        .filter(|file| mode != Mode::Entries || matches!(file.kind, Kind::Page))
        .collect();
    let read_ahead = if tree.is_base() {
        Vec::new()
    } else {
        stages.time("scriptsRead", || {
            let count = threads(thread::available_parallelism(), wanted.len());

            ahead(tree, &wanted, count, |_| true)
        })
    };
    let mut read_ahead = read_ahead.into_iter();

    for file in wanted {
        // A file the pre-read holds no result for, every file at the base, is read here (parallel
        // reading spec PAR-3).
        let bytes = match read_ahead.next().flatten() {
            Some(bytes) => bytes,
            None => stages.time("scriptsRead", || tree.read(&file.path)),
        };

        let looking = lens.is_some() && !generated.contains(&file.path);

        if looking
            && matches!(file.kind, Kind::Vue)
            && let Ok(bytes) = &bytes
        {
            let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);

            scripts.texts.insert(file.path.clone(), forms::text_digest(text));
        }

        match stages.time("scriptsParse", || one(file, bytes, lens, mode == Mode::Store)) {
=======
    let mut scripts = Scripts::default();
    // The entry points' reading reads the HTML pages alone (entry points at fallow's time spec CUT-1).
    let wanted: Vec<&File> = wanted(files, data)
        .into_iter()
        .filter(|file| mode != Mode::Entries || matches!(file.kind, Kind::Page))
        .collect();
    let count = threads(thread::available_parallelism(), wanted.len());
    let read = stages.time("scriptsRead", || bytes(tree, &wanted, count));

    for (file, bytes) in wanted.iter().zip(&read) {
        if lens.is_some()
            && !generated.contains(&file.path)
            && matches!(file.kind, Kind::Vue)
            && let Ok(bytes) = bytes
        {
            let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);

            scripts.texts.insert(file.path.clone(), forms::text_digest(text));
        }
    }

    let read: Vec<(&File, io::Result<Vec<u8>>)> = wanted.into_iter().zip(read).collect();
    let parse = |(file, bytes): &(&File, io::Result<Vec<u8>>)| one(file, bytes, lens, mode == Mode::Store);
    let parsed = stages.time("scriptsParse", || ahead(&read, count, |_| true, parse));

    for (pair, slot) in read.iter().zip(parsed) {
        let file = pair.0;
        let looking = lens.is_some() && !generated.contains(&file.path);

        // A file no thread parsed is parsed here (parallel reading spec PAR-3).
        match taken(slot).unwrap_or_else(|| parse(pair)) {
>>>>>>> replace
<<<<<<< find
/// How many threads read ahead, the reading's own included: the machine's parallelism, or 1 when it
/// cannot be told, and never more than the files to read, so 0 when there are none (parallel reading
/// spec PAR-4).
fn threads(parallelism: io::Result<NonZeroUsize>, files: usize) -> usize {
    parallelism.map_or(1, NonZeroUsize::get).min(files)
}

/// Reads every file given from the tree, on the number of threads given, the calling thread included,
/// and returns each file's result in its place. Each thread takes the next file nobody has taken until
/// none is left, so the files of a thread that could not start, or that `may_start` refuses, are read
/// by the others. A thread that panics passes its panic on, once every thread is joined (parallel
/// reading spec PAR-1, PAR-3, PAR-5).
fn ahead(
    tree: &Tree,
    files: &[&File],
    threads: usize,
    may_start: impl Fn(usize) -> bool,
) -> Vec<Option<io::Result<Vec<u8>>>> {
    let next = AtomicUsize::new(0);
    let slots: Vec<Mutex<Option<io::Result<Vec<u8>>>>> = files.iter().map(|_| Mutex::new(None)).collect();
    let work = || {
        let mut index = next.fetch_add(1, Ordering::Relaxed);

        while let Some(file) = files.get(index) {
            let bytes = tree.read(&file.path);

            if let Ok(mut slot) = slots[index].lock() {
                *slot = Some(bytes);
            }

            index = next.fetch_add(1, Ordering::Relaxed);
        }
    };

    thread::scope(|scope| {
        let started: Vec<_> = (1..threads)
            .filter(|&number| may_start(number))
            .filter_map(|_| thread::Builder::new().spawn_scoped(scope, work).ok())
            .collect();
=======
/// How many threads a pass runs on, the reading's own included: the machine's parallelism, or 1 when it
/// cannot be told, and never more than the items, so 0 when there are none (parallel reading spec
/// PAR-4; duplicates at fallow's time spec THR-2).
pub fn threads(parallelism: io::Result<NonZeroUsize>, files: usize) -> usize {
    parallelism.map_or(1, NonZeroUsize::get).min(files)
}

/// The bytes of each file given, in its place: on the working copy read ahead on the number of threads
/// given, a file the pre-read holds no result for read again; at the base one after another, through its
/// one git, in the list's order (parallel reading spec PAR-1 to PAR-3; duplicates at fallow's time spec
/// THR-4, THR-5).
pub fn bytes(tree: &Tree, files: &[&File], count: usize) -> Vec<io::Result<Vec<u8>>> {
    if tree.is_base() {
        return files.iter().map(|file| tree.read(&file.path)).collect();
    }

    ahead(files, count, |_| true, |file| tree.read(&file.path))
        .into_iter()
        .zip(files)
        .map(|(slot, file)| taken(slot).unwrap_or_else(|| tree.read(&file.path)))
        .collect()
}

/// Works on every item given, on the number of threads given, the calling thread included, each started
/// with `STACK`, and returns each item's result in its place. Each thread takes the next item nobody has
/// taken until none is left, so the items of a thread that could not start, or that `may_start` refuses,
/// are worked on by the others. A panic while working on an item is kept in its place, with the line the
/// panic hook kept for it, for `taken` to pass on (parallel reading spec PAR-1, PAR-3, PAR-5; duplicates
/// at fallow's time spec THR-1 to THR-3).
pub fn ahead<I: Sync, T: Send>(
    items: &[I],
    threads: usize,
    may_start: impl Fn(usize) -> bool,
    each: impl Fn(&I) -> T + Sync,
) -> Vec<Slot<T>> {
    let next = AtomicUsize::new(0);
    let slots: Vec<Mutex<Slot<T>>> = items.iter().map(|_| Mutex::new(None)).collect();
    let work = || {
        let mut index = next.fetch_add(1, Ordering::Relaxed);

        while let Some(item) = items.get(index) {
            let keeping = KEEPING.replace(true);
            let done = panic::catch_unwind(AssertUnwindSafe(|| each(item))).map_err(|payload| Kept {
                line: KEPT.take(),
                payload,
            });

            KEEPING.set(keeping);

            if let Ok(mut slot) = slots[index].lock() {
                *slot = Some(done);
            }

            index = next.fetch_add(1, Ordering::Relaxed);
        }
    };

    thread::scope(|scope| {
        let started: Vec<_> = (1..threads)
            .filter(|&number| may_start(number))
            .filter_map(|_| thread::Builder::new().stack_size(STACK).spawn_scoped(scope, work).ok())
            .collect();
>>>>>>> replace
<<<<<<< find
    slots.into_iter().map(|slot| slot.into_inner().ok().flatten()).collect()
}
=======
    slots.into_iter().map(|slot| slot.into_inner().ok().flatten()).collect()
}

/// What working on an item gave, from its slot. A panic kept there is told and passed on now, as the
/// panic hook would have told it at the time, so a run stops as it did when its items were worked on one
/// after another (duplicates at fallow's time spec THR-2).
pub fn taken<T>(slot: Slot<T>) -> Option<T> {
    slot.map(|done| {
        done.unwrap_or_else(|Kept { line, payload }| {
            if let Some(line) = line {
                eprintln!("{line}");
            }

            panic::resume_unwind(payload)
        })
    })
}

/// Keeps the line given for the item this thread is working on, when it is working on an item of a pass
/// on threads, and says whether it kept it; the panic hook writes the line only when it was not kept
/// (duplicates at fallow's time spec THR-2).
pub fn kept(line: &str) -> bool {
    let keeping = KEEPING.get();

    if keeping {
        KEPT.set(Some(line.to_owned()));
    }

    keeping
}
>>>>>>> replace
<<<<<<< find
fn one(
    file: &File,
    bytes: io::Result<Vec<u8>>,
    lens: Option<&Lens>,
    facts: bool,
) -> Result<(Read, Vec<Skipped>), Unread> {
    let path = file.path.as_str();
    let bytes = bytes.map_err(|error| match error.kind() {
        ErrorKind::NotFound => Unread::Gone,
        _ => Unread::Broken(format!("cannot be read ({error})")),
    })?;
    // A byte-order mark at the start of a file is passed over (spec PARSE-1).
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
=======
fn one(
    file: &File,
    bytes: &io::Result<Vec<u8>>,
    lens: Option<&Lens>,
    facts: bool,
) -> Result<(Read, Vec<Skipped>), Unread> {
    let path = file.path.as_str();
    let bytes = match bytes {
        Ok(bytes) => bytes.as_slice(),
        Err(error) if error.kind() == ErrorKind::NotFound => return Err(Unread::Gone),
        Err(error) => return Err(Unread::Broken(format!("cannot be read ({error})"))),
    };
    // A byte-order mark at the start of a file is passed over (spec PARSE-1).
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
>>>>>>> replace
```

```rust edit path=src/styles.rs
<<<<<<< find
use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
=======
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, ErrorKind};
use std::thread;
>>>>>>> replace
<<<<<<< find
use crate::notice::Notice;
use crate::tree::Tree;
=======
use crate::notice::Notice;
use crate::scripts;
use crate::tree::Tree;
>>>>>>> replace
<<<<<<< find
/// Reads every stylesheet of the list that is not data or generated, where duplication is looked for,
/// and none otherwise. A stylesheet that can't be read gets a notice and holds no copy; it never stops
/// the run, and stays in the file list (spec READ-1, READ-2, READ-4, READ-5).
=======
/// Reads every stylesheet of the list that is not data or generated, where duplication is looked for,
/// and none otherwise. A stylesheet that can't be read gets a notice and holds no copy; it never stops
/// the run, and stays in the file list (spec READ-1, READ-2, READ-4, READ-5). Their bytes are read as the
/// scripts' are, then they are read for their rule lists on several threads, and the results are taken
/// in the list's order (duplicates at fallow's time spec THR-5).
>>>>>>> replace
<<<<<<< find
    for file in files.iter().filter(|file| {
        matches!(file.kind, Kind::Style) && !data.contains(&file.path) && !generated.contains(&file.path)
    }) {
        let path = &file.path;
        let unread = |why: &str| {
            Notice::new(
                UNREADABLE,
                Some(path.clone()),
                format!("The stylesheet {why}, so it is not looked at for duplication."),
            )
        };
        let owned = match tree.read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                sheets.unread.push(unread("was gone by the time it was read"));

                continue;
            }
            Err(error) => {
                sheets.unread.push(unread(&format!("can't be read ({error})")));

                continue;
            }
        };
        // A byte-order mark at the start of a file is passed over, as a script's is.
        let bytes = owned.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&owned);

        sheets.texts.insert(path.clone(), forms::text_digest(bytes));

        let Ok(text) = std::str::from_utf8(bytes) else {
            sheets.unread.push(unread("is not valid UTF-8"));

            continue;
        };

        match lists(text) {
            Ok(lists) => {
                sheets.lists.insert(path.clone(), lists);
            }
            Err(Unreadable { line, why }) => {
                sheets.unread.push(unread(&format!(
                    "can't be read as plain CSS from line {line}, where {why}"
                )));
            }
        }
    }

    sheets
}
=======
    let wanted: Vec<&File> = files
        .iter()
        .filter(|file| {
            matches!(file.kind, Kind::Style) && !data.contains(&file.path) && !generated.contains(&file.path)
        })
        .collect();
    let count = scripts::threads(thread::available_parallelism(), wanted.len());
    let read = scripts::bytes(tree, &wanted, count);
    let done = scripts::ahead(&read, count, |_| true, sheet);

    for ((file, bytes), slot) in wanted.iter().zip(&read).zip(done) {
        // A stylesheet no thread read is read here (parallel reading spec PAR-3).
        let (digest, lists) = scripts::taken(slot).unwrap_or_else(|| sheet(bytes));

        if let Some(digest) = digest {
            sheets.texts.insert(file.path.clone(), digest);
        }

        match lists {
            Ok(lists) => {
                sheets.lists.insert(file.path.clone(), lists);
            }
            Err(why) => sheets.unread.push(Notice::new(
                UNREADABLE,
                Some(file.path.clone()),
                format!("The stylesheet {why}, so it is not looked at for duplication."),
            )),
        }
    }

    sheets
}

/// What reading one stylesheet's bytes gives: the digest of its text, where its bytes were read, and its
/// rule lists, or why it can't be read, as words that follow "The stylesheet" (spec READ-4, TELL-4).
fn sheet(bytes: &io::Result<Vec<u8>>) -> (Option<[u8; DIGEST]>, Result<Vec<List>, String>) {
    let owned = match bytes {
        Ok(owned) => owned,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return (None, Err("was gone by the time it was read".to_owned()));
        }
        Err(error) => return (None, Err(format!("can't be read ({error})"))),
    };
    // A byte-order mark at the start of a file is passed over, as a script's is.
    let bytes = owned.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(owned);
    let digest = forms::text_digest(bytes);
    let Ok(text) = std::str::from_utf8(bytes) else {
        return (Some(digest), Err("is not valid UTF-8".to_owned()));
    };

    (
        Some(digest),
        lists(text)
            .map_err(|Unreadable { line, why }| format!("can't be read as plain CSS from line {line}, where {why}")),
    )
}
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
    // A fault in the analyzer itself gets one line and its own exit code, never a stack trace (spec RUN-3).
    panic::set_hook(Box::new(|fault| {
        eprintln!(
            "{}",
            stop::line(&format!("a fault in the analyzer itself, not in the project: {fault}"))
        );
    }));
=======
    // A fault in the analyzer itself gets one line and its own exit code, never a stack trace (spec RUN-3).
    // A fault while a pass on threads works on an item is told when the reading reaches that item
    // (duplicates at fallow's time spec THR-2).
    panic::set_hook(Box::new(|fault| {
        let line = stop::line(&format!("a fault in the analyzer itself, not in the project: {fault}"));

        if !scripts::kept(&line) {
            eprintln!("{line}");
        }
    }));
>>>>>>> replace
```

- [ ] **Step 4: Run the test to see it pass**

```bash
cargo test --release --locked --bin yak-analyzer scripts::tests
```

Expected: 7 passed.

- [ ] **Step 5: Run every test**

```bash
cargo test --release --locked
```

Expected: every test passes, the existing ones unchanged: `tests/imports.test.rs`'s two broken scripts
stop on the first by path, and `tests/markup-base.rs`, `tests/rules-base.rs`, `tests/store.rs`,
`tests/templates.rs`, `tests/style-blocks.rs` and `tests/stylesheets.rs` print what they printed.

- [ ] **Step 6: Commit**

```bash
yak stack format && yak stack check && git add -A && git commit -m "perf(reading): parse scripts and stylesheets on several threads"
```

Expected: the commit is made; the check reports nothing.

### Task 3: The lists-only reading

**Implements:** ONLY-1, ONLY-3, ONLY-5, ONLY-6

**Test:** `cargo test --release --locked --bin yak-analyzer reading::tests && cargo test --release --locked --test duplication reports_only_about_duplication`

**Files:**
- Modify: `src/scripts.rs`
- Modify: `src/reading.rs`
- Modify: `src/duplication.rs`
- Test: `src/reading/tests.rs`
- Test: `tests/duplication.test.rs`

**Interfaces:**
- Consumes: `marks::apply`, `Settings::of`, `scripts::read`, `styles::read`, `duplication::groups`.
- Produces: `scripts::Mode::Lists`; `reading::lists(handed: Option<&HandOff>, tree: &Tree, listing:
  Listing, notices: Vec<Notice>) -> Result<Reading, Stop>`.

- [ ] **Step 1: Write the failing tests**

```rust path=src/reading/tests.rs
//! The lists-only reading gives the grouping step what the full reading gives it: the same groups, in
//! the same order, with the same notices (duplicates at fallow's time spec ONLY-5).

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use serde_json::json;

use super::{lists, read};
use crate::duplication;
use crate::files::{File, Kind, Listing};
use crate::forms::ListKind;
use crate::hand_off;
use crate::timings::Stages;
use crate::tree::Tree;
use crate::work_tree::WorkTree;

/// A folder of the test's own under the system's temporary folder, removed when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// A new, empty folder named for the test and this process.
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("yak-analyzer-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);

        fs::create_dir_all(&path).expect("the folder can be made");

        Self(path)
    }

    /// Writes a file at the path given, from the folder, making its folders.
    fn write(&self, path: &str, content: &str) {
        let full = self.0.join(path);

        fs::create_dir_all(full.parent().expect("a file has a folder")).expect("the folders can be made");
        fs::write(full, content).expect("the file can be written");
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A function whose body is long enough to be a copy.
const BODY: &str = "export function sum(items: number[]) {
  const total = items.length;
  if (total > 10) {
    return total * 2;
  }
  return { width: total, height: total * 2, depth: total * 3, label: 'box' };
}
";

/// A component whose template, style block and script are long enough to be copies.
const COMPONENT: &str = "<template>
  <ul>
    <li class=\"one\">one</li>
    <li class=\"two\">two</li>
    <li class=\"three\">three</li>
  </ul>
</template>
<script lang=\"ts\">
export const shape = { width: 1, height: 2, depth: 3, label: 'box' };
</script>
<style>
.panel { color: red; margin: 0 auto; padding: 4px; }
.card { color: blue; margin: 0; padding: 8px; }
</style>
";

/// A stylesheet long enough to be a copy.
const SHEET: &str = ".panel { color: red; margin: 0 auto; padding: 4px; }
.card { color: blue; margin: 0; padding: 8px; }
.list { display: flex; gap: 4px; }
";

/// The files the test's project lists, each with its kind, in path order.
fn listing() -> Listing {
    let files = [
        ("fixtures/copy.ts", Kind::Script),
        ("src/One.vue", Kind::Vue),
        ("src/Two.vue", Kind::Vue),
        ("src/a.ts", Kind::Script),
        ("src/b.ts", Kind::Script),
        ("src/gen.ts", Kind::Script),
        ("src/old/c.ts", Kind::Script),
        ("src/types.d.ts", Kind::Declaration),
        ("styles/a.css", Kind::Style),
        ("styles/b.css", Kind::Style),
    ]
    .into_iter()
    .map(|(path, kind)| File {
        path: path.to_owned(),
        kind,
        tracked: true,
    })
    .collect();

    Listing {
        files,
        elsewhere: BTreeSet::new(),
        links: BTreeSet::new(),
    }
}

#[test]
fn the_lists_only_reading_gives_the_groups_and_notices_the_full_reading_gives() {
    let folder = Folder::new("lists-only");
    let root = folder.0.join("root");
    let home = folder.0.join("hand-off");

    for path in ["fixtures/copy.ts", "src/a.ts", "src/gen.ts", "src/old/c.ts"] {
        folder.write(&format!("root/{path}"), BODY);
    }

    // The object of `sum`'s last statement, in a statement of another form: a group of properties.
    folder.write(
        "root/src/b.ts",
        &format!(
            "{BODY}export function draw(total: number) {{\n  paint({{ width: total, height: total * 2, depth: total * 3, label: 'box' }});\n}}\n"
        ),
    );

    folder.write(
        "root/src/types.d.ts",
        "export interface Shape { width: number; height: number; depth: number; label: string }\n",
    );
    folder.write("root/src/One.vue", COMPONENT);
    folder.write("root/src/Two.vue", COMPONENT);
    folder.write("root/styles/a.css", SHEET);
    folder.write("root/styles/b.css", SHEET);
    folder.write(
        "hand-off/hand-off.json",
        &json!({
            "formatVersion": 1,
            "root": root.to_str().expect("the folder is valid UTF-8"),
            "detection": { "folders": ["."], "truncated": false },
            "stacks": [{
                "name": "typescript",
                "interfaceVersion": 1,
                "pack": {
                    "duplicationMinimum": 5,
                    "data": ["fixtures/**"],
                    "generated": ["src/gen.ts"],
                    "duplicationAccepted": [format!("{}/2", "0".repeat(32))],
                },
                "project": { "unreported": ["src/old/**"] },
            }],
            "siblings": home.to_str().expect("the folder is valid UTF-8"),
        })
        .to_string(),
    );

    let handed = hand_off::read(&home.join("hand-off.json")).expect("the hand-off file is read");
    let tree = Tree::working(WorkTree::open(root, &mut Vec::new()));
    let full = read(Some(&handed), &tree, listing(), Vec::new(), &mut Stages::new(false)).expect("the full reading");
    let cut = lists(Some(&handed), &tree, listing(), Vec::new()).expect("the lists-only reading");
    let (full, cut) = (duplication::groups(&full), duplication::groups(&cut));
    let kinds: Vec<ListKind> = full.groups.iter().map(|group| group.kind).collect();

    // The project holds a group of each kind the duplication fixtures cover, and a stale accepted entry.
    for kind in [
        ListKind::Statements,
        ListKind::Properties,
        ListKind::Markup,
        ListKind::Rules,
    ] {
        assert!(kinds.contains(&kind), "{kind:?} in {kinds:?}");
    }
    assert_ne!(full.notices.len(), 0);

    assert_eq!(cut.groups, full.groups);
    assert_eq!(cut.notices, full.notices);
    assert_eq!(cut.left, full.left);
}
```

```rust edit path=tests/duplication.test.rs
<<<<<<< find
use project::{Project, notices, printed};
=======
use project::{Project, notices, printed, stopped};
>>>>>>> replace
<<<<<<< find
        let output = project.start("duplication", |binary| {
            binary.args(["--hand-off", &hand_off]).args(options);
        });
        let error = String::from_utf8_lossy(&output.stderr);

        assert_eq!(output.status.code(), Some(1), "{error}");
        assert!(error.contains(said), "{error}");
    }
}
=======
        let output = project.start("duplication", |binary| {
            binary.args(["--hand-off", &hand_off]).args(options);
        });
        let error = String::from_utf8_lossy(&output.stderr);

        assert_eq!(output.status.code(), Some(1), "{error}");
        assert!(error.contains(said), "{error}");
    }
}

#[test]
fn reports_only_about_duplication_so_a_broken_file_it_does_not_read_does_not_stop_it() {
    let project = Project::new("duplication-lists-only");

    project
        .write("src/a.ts", BODIES)
        .write("src/types.d.ts", "export interface = ;\n")
        .commit();

    let pack = json!({ "duplicationMinimum": 5, "generated": ["src/gen.ts"] });
    let hand_off = declaring(&project, &pack, &json!({}));
    let ran = |command: &str| {
        project.start(command, |binary| {
            binary.args(["--hand-off", &hand_off]);
        })
    };
    let found = || printed(&ran("duplication"));
    let both = [vec![("src/a.ts", 2, 6), ("src/a.ts", 9, 15)]];

    // A type declaration file that does not parse stops `graph` and `audit`, and not `duplication`
    // (duplicates at fallow's time spec ONLY-3, ONLY-6).
    assert_eq!(groups(&found()), both);
    for command in ["graph", "audit"] {
        assert!(stopped(&ran(command)).contains("src/types.d.ts"), "{command}");
    }

    // So does a `package.json` that does not parse.
    project
        .write("src/types.d.ts", "export interface Shape { width: number }\n")
        .write("package.json", "{\n")
        .commit();

    assert_eq!(groups(&found()), both);
    for command in ["graph", "audit"] {
        assert!(stopped(&ran(command)).contains("package.json"), "{command}");
    }

    // And a generated script that does not parse.
    project
        .write("package.json", "{ \"name\": \"app\" }\n")
        .write("src/gen.ts", "const = ;\n")
        .commit();

    assert_eq!(groups(&found()), both);
    for command in ["graph", "audit"] {
        assert!(stopped(&ran(command)).contains("src/gen.ts"), "{command}");
    }

    // With no `duplicationMinimum` declared, nothing is parsed, so no script stops it.
    let document = duplication(&project, &[]);

    assert_eq!(document["groups"], json!([]));
    assert_eq!(notices(&document), ["duplication-not-checked", "no-hand-off-file"]);
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
cargo test --release --locked --bin yak-analyzer reading::tests && cargo test --release --locked --test duplication reports_only_about_duplication
```

Expected: the build fails: `lists` is not found in `reading`.

- [ ] **Step 3: Write the code**

```rust edit path=src/scripts.rs
<<<<<<< find
    /// The entry points' reading, for `entry-points` and the `entry_points` tool: only the HTML pages
    /// are read, for where their scripts lead, and no script, Vue component or MDX document is, so
    /// none stops the run (entry points at fallow's time spec CUT-1, CUT-3).
    Entries,
}
=======
    /// The entry points' reading, for `entry-points` and the `entry_points` tool: only the HTML pages
    /// are read, for where their scripts lead, and no script, Vue component or MDX document is, so
    /// none stops the run (entry points at fallow's time spec CUT-1, CUT-3).
    Entries,
    /// The lists-only reading, for `duplication` and the `duplicates` tool: only the scripts and Vue
    /// components that are not generated are read, for their statement lists alone, and none where no
    /// lens is given; no Vue component's text is kept (duplicates at fallow's time spec ONLY-1, ONLY-2).
    Lists,
}
>>>>>>> replace
<<<<<<< find
    // The entry points' reading reads the HTML pages alone (entry points at fallow's time spec CUT-1).
    let wanted: Vec<&File> = wanted(files, data)
        .into_iter()
        .filter(|file| mode != Mode::Entries || matches!(file.kind, Kind::Page))
        .collect();
=======
    // The entry points' reading reads the HTML pages alone (entry points at fallow's time spec CUT-1),
    // and the lists-only reading the scripts and Vue components it looks for copies in (duplicates at
    // fallow's time spec ONLY-1).
    let wanted: Vec<&File> = wanted(files, data)
        .into_iter()
        .filter(|file| match mode {
            Mode::Entries => matches!(file.kind, Kind::Page),
            Mode::Lists => {
                lens.is_some() && matches!(file.kind, Kind::Script | Kind::Vue) && !generated.contains(&file.path)
            }
            Mode::Checkout | Mode::Store => true,
        })
        .collect();
>>>>>>> replace
<<<<<<< find
    for (file, bytes) in wanted.iter().zip(&read) {
        if lens.is_some()
=======
    for (file, bytes) in wanted.iter().zip(&read) {
        if mode != Mode::Lists
            && lens.is_some()
>>>>>>> replace
<<<<<<< find
    let parse = |(file, bytes): &(&File, io::Result<Vec<u8>>)| one(file, bytes, lens, mode == Mode::Store);
=======
    let depth = match mode {
        Mode::Store => Depth::Facts,
        Mode::Lists => Depth::Lists,
        Mode::Checkout | Mode::Entries => Depth::Whole,
    };
    let parse = |(file, bytes): &(&File, io::Result<Vec<u8>>)| one(file, bytes, lens, depth);
>>>>>>> replace
<<<<<<< find
/// Finds the imports of one file from what reading it from its tree gave, with what its reader passed
/// over. A script's and a Vue component's statement lists are read through the lens, and no other
/// file's (duplication spec COPY-4); with `facts`, the places its code names things and the strings it
/// uses (yak-graph spec FACT-1).
fn one(
    file: &File,
    bytes: &io::Result<Vec<u8>>,
    lens: Option<&Lens>,
    facts: bool,
) -> Result<(Read, Vec<Skipped>), Unread> {
=======
/// Finds the imports of one file from what reading it from its tree gave, with what its reader passed
/// over, as deep as the depth given says. A script's and a Vue component's statement lists are read
/// through the lens, and no other file's (duplication spec COPY-4); at `Depth::Facts`, the places its
/// code names things and the strings it uses (yak-graph spec FACT-1).
fn one(
    file: &File,
    bytes: &io::Result<Vec<u8>>,
    lens: Option<&Lens>,
    depth: Depth,
) -> Result<(Read, Vec<Skipped>), Unread> {
>>>>>>> replace
<<<<<<< find
    let depth = if facts { Depth::Facts } else { Depth::Whole };

    // An MDX document and an HTML page hold nothing that fails to parse (spec PARSE-2).
=======
    // An MDX document and an HTML page hold nothing that fails to parse (spec PARSE-2).
>>>>>>> replace
```

```rust edit path=src/scripts/tests.rs
<<<<<<< find
use super::{ahead, bytes, kept, one, taken, threads, wanted};
use crate::duplication::Lens;
use crate::files::{File, Kind};
=======
use super::{ahead, bytes, kept, one, taken, threads, wanted};
use crate::duplication::Lens;
use crate::files::{File, Kind};
use crate::imports::Depth;
>>>>>>> replace
<<<<<<< find
    let parse = |(file, bytes): &(&File, io::Result<Vec<u8>>)| format!("{:?}", one(file, bytes, Some(&lens), false));
=======
    let parse =
        |(file, bytes): &(&File, io::Result<Vec<u8>>)| format!("{:?}", one(file, bytes, Some(&lens), Depth::Whole));
>>>>>>> replace
```

```rust edit path=src/reading.rs
<<<<<<< find
use crate::complexity::Limits;
use crate::declarations;
use crate::duplication::Settings;
use crate::entries::{self, Entries};
use crate::files::{self, File, Listing};
use crate::hand_off::{self, HandOff};
use crate::marks::{self, Marks};
use crate::notice::Notice;
use crate::packages::{self, Packages};
=======
#[cfg(test)]
mod tests;

use crate::complexity::Limits;
use crate::declarations;
use crate::duplication::Settings;
use crate::entries::{self, Entries};
use crate::files::{self, File, Listing};
use crate::hand_off::{self, HandOff};
use crate::marks::{self, Marks};
use crate::notice::Notice;
use crate::packages::{self, Packages};
>>>>>>> replace
<<<<<<< find
/// Reads a project for what the mode given says.
=======
/// Reads the working tree for its statement lists alone, where duplication is looked for: the files,
/// the marks, the duplication settings, the scripts and Vue components that are neither data nor
/// generated, and the stylesheets. No `package.json`, tsconfig file, type declaration file, MDX document
/// or HTML page is read, no import is resolved and no entry point or use is found, so the notices and
/// stops of those stages are not given; the rest of the reading holds empty values (duplicates at
/// fallow's time spec ONLY-1, ONLY-3).
pub fn lists(
    handed: Option<&HandOff>,
    tree: &Tree,
    listing: Listing,
    mut notices: Vec<Notice>,
) -> Result<Reading, Stop> {
    let files = listing.files.as_slice();
    let marks = marks::apply(files, handed, &mut notices)?;
    let duplication = Settings::of(handed);
    let lens = duplication.lens();
    let scripts = scripts::read(
        tree,
        files,
        &marks.data,
        &marks.generated,
        lens,
        Mode::Lists,
        &mut notices,
        &mut Stages::new(false),
    )?;
    let sheets = styles::read(tree, files, &marks.data, &marks.generated, lens);

    Ok(Reading {
        handed: handed.is_some(),
        files: listing.files,
        marks,
        packages: Packages {
            list: Vec::new(),
            of_file: BTreeMap::new(),
        },
        scripts,
        sheets,
        resolved: BTreeMap::new(),
        entries: Entries::default(),
        uses: Uses::default(),
        notices,
        limits: Limits::of(handed),
        duplication,
        served: BTreeMap::new(),
    })
}

/// Reads a project for what the mode given says.
>>>>>>> replace
```

```rust edit path=src/duplication.rs
<<<<<<< find
/// Reads the working tree from the start given and returns `duplication`'s document, with the groups
/// that have a copy the narrowing keeps (MCP server spec TOOL-3).
=======
/// Reads the working tree from the start given, for its statement lists alone, and returns
/// `duplication`'s document, with the groups that have a copy the narrowing keeps (MCP server spec
/// TOOL-3; duplicates at fallow's time spec ONLY-1, ONLY-3).
>>>>>>> replace
<<<<<<< find
    let mut reading = reading::read(
        handed.as_ref(),
        &Tree::working(work),
        listing,
        notices,
        &mut Stages::new(false),
    )?;
=======
    let mut reading = reading::lists(handed.as_ref(), &Tree::working(work), listing, notices)?;
>>>>>>> replace
```

```rust edit path=src/duplication.rs fix=clippy
<<<<<<< find
use crate::stop::Stop;
use crate::timings::Stages;
use crate::tree::Tree;
=======
use crate::stop::Stop;
use crate::tree::Tree;
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
cargo test --release --locked --bin yak-analyzer reading::tests && cargo test --release --locked --test duplication reports_only_about_duplication
```

Expected: 1 passed, then 1 passed.

- [ ] **Step 5: Run every test**

```bash
cargo test --release --locked
```

Expected: every test passes, the duplication fixtures (`tests/duplication.test.rs`, `tests/pieces.rs`,
`tests/templates.rs`, `tests/style-blocks.rs`, `tests/stylesheets.rs`, `tests/unreported.rs`) with
their written-down output unchanged. A fixture whose output holds a notice ONLY-3 removes is changed
only by that notice, and named, with the notice, in the commit's body and the plan's record (ONLY-6).

- [ ] **Step 6: Commit**

```bash
yak stack format && yak stack check && git add -A && git commit -m "perf(duplication): read only the statement lists it groups"
```

Expected: the commit is made; the check reports nothing.

### Task 4: The Linux check and timing

**Implements:** PR-1

**Check:** On the owner's Linux machine, with a release build of this branch and one of `f85e12b`:
(1) MEET-7: `duplication` on each of the six roots, with the pace scripts' hand-off files, prints the
same `groups` and `settings` with both builds, and notices that differ only by those ONLY-3 names;
(2) MEET-1 on Linux: the pace scripts time the `duplicates` tool beside fallow's `find_dupes` on the six
roots, first call three times from a fresh server and five warm calls, medians; (3) MEET-5 on Linux: the
same sitting times the tools `audit`, `complexity`, `entry_points` and the explain tools with both
builds, and `links` on yakshaver's store hand-off file from outside, five runs, median, and no first-call
or warm median is slower with this branch by more than a tenth after a retime. Every time, comparison
and judgment goes in `judged-pace.md` in the item's report folder, never in the repository (MEET-4).

**Files:** none in the repository.

**Interfaces:**
- Consumes: the release builds; the pace scripts in the MCP server item's report folder.
- Produces: `judged-pace.md` in this item's report folder.
