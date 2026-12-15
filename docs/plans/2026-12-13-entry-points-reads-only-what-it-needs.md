# entry_points reads only what it needs: implementation plan

**Goal:** `entry-points` and the MCP `entry_points` tool read only what their answer needs: no script,
Vue component or MDX document is parsed, no import other than an HTML page's is resolved, and no use is
found; then the cut is timed on Linux beside fallow.

**Architecture:** A third `scripts::Mode`, `Entries`, beside `Checkout` and `Store`, so the order of
the stages stays written once, in `reading::read_as`. Under it the scripts stage reads the HTML pages
alone, the resolver (built as today) resolves only their imports, and the uses stage is skipped.
`reading::entries` runs that mode, and `entry_points::document`, which the command and the tool share,
calls it in place of `reading::read`.

**Spec:** docs/specs/2026-12-13-entry-points-at-fallow-time-design.md

**Implements:** CUT-1 to CUT-5, PR-1

## Global constraints

- `entries` and `entryFaults` are the same as `graph` prints, on every project (CUT-2).
- The notices that leave `entry_points`' output are only those of the stages it skips: `file-gone` for
  scripts, Vue components and MDX documents, `untracked-file-skipped`, the skip notice at a base,
  `vue-block-not-read`, `mdx-line-not-read` and `duplication-block-not-read`. A `file-gone` for an HTML
  page stays, and every other notice stays word for word (CUT-3).
- `audit`, `graph`, `complexity`, `duplication` and the store's reading are unchanged: their mode and
  their stages stay as they are (spec's non-goals).
- The interface version stays 1; a notice's kind is outside it (CONTRIBUTING.md).
- Times and private repository names go in the item's report folder, never in the repository (BAR-5;
  CONTRIBUTING.md).
- clippy pedantic with `-D warnings`; no `unwrap` outside tests (CONTRIBUTING.md).

## The decisions this plan makes

1. **The pages are chosen in `scripts::read`, not in `wanted`.** `wanted` keeps its signature and its
   unit tests; `read` keeps only `Kind::Page` from it under `Mode::Entries`. An HTML page never fails
   to parse (`scripts::one`), so under that mode no file stops the run and no `untracked-file-skipped`
   is given, and a page gone from disk still gives `file-gone`.
2. **The stylesheets need no change.** `styles::read` reads nothing without a lens, and the lens is
   already given only under `Mode::Checkout`, so `Entries` gets empty `Sheets` and no
   `duplication-block-not-read`, as `entry_points` did before.
3. **The uses stage is skipped** under `Mode::Entries`, leaving `Uses::default()`; nothing of
   `entry_points`' answer reads it. The resolver is still built in full, since the entries stage asks
   it for packages' targets (CUT-1).
4. **`reading::entries` takes no `Stages`.** `entry_points::document` timed nothing before
   (`Stages::new(false)`); the new function keeps that inside, as `reading::store` does.
5. **One test, in `tests/entries.test.rs`,** holds CUT-2, CUT-3 and CUT-5 together: a project with a
   page, a package entry, a Vue block in another language, an MDX line that reads as text and an
   untracked script that does not parse; then the same script committed, which stops `graph` and
   `audit` and not `entry-points`. The MCP tool calls the same `entry_points::document`, so the
   command's test covers it.
6. **The Linux timing is a live check (Task 2),** checked by hand, as the MCP server item's timing was:
   it needs fallow, the six roots and the owner's machine.

## Review focus

- **A page whose `<script src>` names a Vue component or an MDX document.** The entry comes from the
  resolution, not from reading the target, so the target need not be read; the existing test
  `a_tsconfigs_files_and_a_pages_scripts_are_entry_points` and Task 1's test pin a page's entry, and
  CUT-2's comparison with `graph` holds the rest.
- **A store's reading or a checkout's reading picking up the new mode by mistake.** Only
  `reading::entries` passes `Mode::Entries`; the existing tests of `graph`, `audit` and the store
  (`tests/store.rs`) run unchanged and pin their outputs.

### Task 1: The entries reading

**Implements:** CUT-1, CUT-2, CUT-3, CUT-4, CUT-5

**Test:** `cargo test --release --locked --test entries the_entry_points_command_reads_no_script`

**Files:**
- Modify: `src/scripts.rs`
- Modify: `src/reading.rs`
- Modify: `src/entry_points.rs`
- Modify: `CONTRIBUTING.md`
- Test: `tests/entries.test.rs`

**Interfaces:**
- Consumes: `reading::read_as`, `scripts::read`, `entry_points::document`.
- Produces: `scripts::Mode::Entries`; `reading::entries(handed: Option<&HandOff>, tree: &Tree,
  listing: Listing, notices: Vec<Notice>) -> Result<Reading, Stop>`.

- [ ] **Step 1: Write the failing test**

```rust edit path=tests/entries.test.rs
<<<<<<< find
    assert!(line.contains("leaves the root"), "{line}");
}
=======
    assert!(line.contains("leaves the root"), "{line}");
}

#[test]
fn the_entry_points_command_reads_no_script_so_one_that_does_not_parse_stops_only_graph_and_audit() {
    let project = Project::new("entries-cut");

    project
        .write("package.json", r#"{ "name": "app", "main": "./src/index.ts" }"#)
        .write(
            "public/admin.html",
            r#"<script type="module" src="../src/main.ts"></script>"#,
        )
        .write("src/index.ts", "export const a = 1;\n")
        .write("src/main.ts", "")
        .write(
            "src/Coffee.vue",
            "<template><p /></template>\n<script lang=\"coffee\">\nimport x from './x'\n</script>\n",
        )
        .write(
            "docs/intro.mdx",
            "Some prose.\n\nimport the right tools before you start.\n",
        )
        .commit()
        // An untracked script that does not parse is skipped by `graph`, with a notice.
        .write("src/scratch.ts", "const = ;\n");

    let listed = || printed(&project.start("entry-points", |_| {}));
    let graph = project.graph();
    let before = listed();

    // The entry points `graph` finds, from a reading that parses no script (spec CUT-1, CUT-2).
    assert_eq!(before["entries"], graph["entries"]);
    assert_eq!(before["entryFaults"], graph["entryFaults"]);
    assert_eq!(
        entries(&before),
        [
            ("src/index.ts", vec![named("main", "package.json")]),
            ("src/main.ts", vec![named("page", "public/admin.html")]),
        ]
    );

    // The notices only the skipped stages give leave its output, and `graph` still gives them (spec
    // CUT-3).
    for kind in ["vue-block-not-read", "mdx-line-not-read", "untracked-file-skipped"] {
        assert!(notices(&graph).contains(&kind), "{kind}");
    }
    assert_eq!(notices(&before), ["no-hand-off-file"]);

    // Once tracked, the script that does not parse stops `graph` and `audit`, and not `entry-points`
    // (spec CUT-3, CUT-5).
    project.commit();

    let after = listed();

    assert_eq!(after["entries"], before["entries"]);
    assert_eq!(notices(&after), ["no-hand-off-file"]);

    for command in ["graph", "audit"] {
        let line = stopped(&project.start(command, |_| {}));

        assert!(
            line.starts_with("yak-analyzer: the file src/scratch.ts does not parse"),
            "{command}: {line}"
        );
    }
}
>>>>>>> replace
```

- [ ] **Step 2: Run the test to see it fail**

```bash
cargo test --release --locked --test entries the_entry_points_command_reads_no_script
```

Expected: FAIL: `entry-points`' notices hold `vue-block-not-read`, `mdx-line-not-read` and
`untracked-file-skipped` beside `no-hand-off-file`.

- [ ] **Step 3: Add the mode and read only the pages under it**

```rust edit path=src/scripts.rs
<<<<<<< find
    /// A store's reading, for the graph: such a file is kept apart with why, the rest of the project
    /// is read, and each script's references and strings are read too (yak-graph spec FACT-1, FACT-5).
    Store,
}
=======
    /// A store's reading, for the graph: such a file is kept apart with why, the rest of the project
    /// is read, and each script's references and strings are read too (yak-graph spec FACT-1, FACT-5).
    Store,
    /// The entry points' reading, for `entry-points` and the `entry_points` tool: only the HTML pages
    /// are read, for where their scripts lead, and no script, Vue component or MDX document is, so
    /// none stops the run (entry points at fallow's time spec CUT-1, CUT-3).
    Entries,
}
>>>>>>> replace
<<<<<<< find
    let mut scripts = Scripts::default();
    let wanted = wanted(files, data);
=======
    let mut scripts = Scripts::default();
    // The entry points' reading reads the HTML pages alone (entry points at fallow's time spec CUT-1).
    let wanted: Vec<&File> = wanted(files, data)
        .into_iter()
        .filter(|file| mode != Mode::Entries || matches!(file.kind, Kind::Page))
        .collect();
>>>>>>> replace
```

- [ ] **Step 4: Add the entries reading, which finds no use**

```rust edit path=src/reading.rs
<<<<<<< find
    /// What each file that was read holds.
    pub scripts: Scripts,
=======
    /// What each file that was read holds; in the entry points' reading, only the HTML pages.
    pub scripts: Scripts,
>>>>>>> replace
<<<<<<< find
    /// Every use of an export, and the files the entry points reach.
    pub uses: Uses,
=======
    /// Every use of an export, and the files the entry points reach; nothing in the entry points'
    /// reading.
    pub uses: Uses,
>>>>>>> replace
<<<<<<< find
/// Reads a project for what the mode given says.
=======
/// Reads the working tree for its entry points alone: the files, the marks, the packages, the tsconfig
/// files, the HTML pages and where their scripts lead, and the entries stage, with no script, Vue
/// component or MDX document read and no use found. A tracked script that does not parse does not stop
/// it (entry points at fallow's time spec CUT-1, CUT-3, CUT-4).
pub fn entries(handed: Option<&HandOff>, tree: &Tree, listing: Listing, notices: Vec<Notice>) -> Result<Reading, Stop> {
    read_as(handed, tree, listing, notices, &mut Stages::new(false), Mode::Entries)
}

/// Reads a project for what the mode given says.
>>>>>>> replace
<<<<<<< find
    let uses = stages.time("uses", || uses::find(&scripts, &resolutions, &entries));
=======
    // The entry points' reading finds no use (entry points at fallow's time spec CUT-1).
    let uses = if mode == Mode::Entries {
        Uses::default()
    } else {
        stages.time("uses", || uses::find(&scripts, &resolutions, &entries))
    };
>>>>>>> replace
```

- [ ] **Step 5: Read the entry points through it**

```rust edit path=src/entry_points.rs
<<<<<<< find
use crate::stop::Stop;
use crate::timings::Stages;
use crate::tree::Tree;

/// Reads the working tree as `audit` does, with the hand-off file given or with none, and returns the
/// document `entry-points` prints, with the entry points in the file or folder the narrowing keeps.
=======
use crate::stop::Stop;
use crate::tree::Tree;

/// Reads the working tree for its entry points, with the hand-off file given or with none, and returns
/// the document `entry-points` prints, with the entry points in the file or folder the narrowing keeps.
>>>>>>> replace
<<<<<<< find
/// Reads the working tree from the start given and returns the document: the entry points the
/// narrowing keeps, as `graph` prints them, the packages whose entry points could not all be found,
/// and the notices.
=======
/// Reads the working tree from the start given, for its entry points alone, and returns the document:
/// the entry points the narrowing keeps, as `graph` prints them, the packages whose entry points could
/// not all be found, and the notices (entry points at fallow's time spec CUT-1).
>>>>>>> replace
<<<<<<< find
    let reading = reading::read(
        handed.as_ref(),
        &Tree::working(root),
        listing,
        notices,
        &mut Stages::new(false),
    )?;
=======
    let reading = reading::entries(handed.as_ref(), &Tree::working(root), listing, notices)?;
>>>>>>> replace
```

- [ ] **Step 6: Say what the command reads**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
- `yak-analyzer entry-points` reads the project as `audit` does and prints one JSON document: the
  entry points, each with every source that made it one, as `graph` prints them, the packages whose
  entry points could not all be found, and the notices. `--hand-off <file>` reads with the hand-off
=======
- `yak-analyzer entry-points` reads only what the entry points need, parsing no script, so a script
  that does not parse does not stop it and gives no notice, and prints one JSON document: the entry
  points, each with every source that made it one, as `graph` prints them, the packages whose entry
  points could not all be found, and the notices. `--hand-off <file>` reads with the hand-off
>>>>>>> replace
```

- [ ] **Step 7: Run the test to see it pass, then every test**

```bash
cargo test --release --locked --test entries the_entry_points_command_reads_no_script
cargo test --release --locked
```

Expected: PASS, both.

- [ ] **Step 8: Format, check and commit**

```bash
yak stack format
yak stack check
git add src/scripts.rs src/reading.rs src/entry_points.rs CONTRIBUTING.md tests/entries.test.rs
git commit -m "perf(entry-points): read only what the entry points need"
```

Expected: no problem reported; one commit.

### Task 2: Time the cut on Linux beside fallow

**Implements:** PR-1

**Check:** On the owner's Linux machine, with a release build of Task 1's commit, `entry_points` is timed
beside fallow's `project_info` (with `entry_points: true`) as BAR-1 says: through both MCP servers over
stdio, the first call three times from a fresh server, the tools taking turns, then five warm calls,
medians counting, on the six roots and commits of the MCP server item's run, with fallow at the version
yakshaver's pack pins today. The times, the ratio to fallow's on each root, and the base build's times
from the MCP server item's `pace/judged-pace.md` go in
`<git common dir>/yak-reports/2026-12-12-mcp-entry-points-resident-cache/judged-pace.md`, never in the
repository (BAR-5). No bar is judged here: the bar is judged after the second pull request (BAR-2).

**Files:**
- None in the repository.

**Interfaces:**
- Consumes: Task 1's build; the MCP server item's timing method and roots.
- Produces: the judged list in the item's report folder.

- [ ] **Step 1: Build and time**

```bash
cargo build --release --locked
```

Expected: a release binary at `target/release/yak-analyzer`, then the timing run as the Check line says,
its times written in the judged list.
