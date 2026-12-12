# MCP server 1: the server and the four tools over what exists: implementation plan

**Goal:** `yak-analyzer serve` answers an agent over MCP with four tools, `audit`, `complexity`,
`duplicates` and `entry_points`, about any checkout of the repository, each narrowed, cut and refused as
the spec says, with each tool's command printing the same document.

**Architecture:** The commands' work moves into functions that take a `reading::Start` and return a JSON
value (`audit::report`, `complexity::document`, `duplication::document`, the new
`entry_points::document`), narrowed by one shared `Narrow`; the commands pretty-print what they return,
and the server builds a `Start` for the checkout a call names (`serve::checkout`), runs the function on a
thread of its own, adds `checkout`, `place` and `cut`, and answers compactly. The protocol is `rmcp`
3.13.0 on a one-thread tokio runtime; tool calls go through a queue to one worker thread, which runs them
one at a time within 120 seconds each.

**Spec:** docs/specs/2026-12-12-mcp-server-design.md

**Implements:** SRV-1, SRV-2, SRV-3, SRV-4, SRV-4a, SRV-5, SRV-6, SRV-6a, SRV-7, SRV-8, SRV-9, SRV-10, CHK-1 to CHK-5, ANS-1 to ANS-5, TOOL-1 to TOOL-4, CLI-1 to CLI-3, VER-1 to VER-3, PACE-1 to PACE-4

## Global constraints

- The analyzer only reads: no tool writes a file, and each declares `readOnlyHint` true (ANS-5;
  CONTRIBUTING.md "It only reads").
- `rmcp` is pinned `=3.13.0` with `default-features = false` and the features `server` and
  `transport-io`; tokio is pinned `=1.54.2`, the version `rmcp` 3.13.0 resolves to, with `rt`, `sync`
  and `time` (SRV-4). The pin moves only in a pull request of its own (SRV-4a).
- A call's time limit is 120 seconds (SRV-6a); a list is cut at 500 entries and the answer's text kept
  under 60,000 characters (ANS-3).
- Standard output carries protocol messages only; standard error carries only the fault line and the
  line after a second call over its time (SRV-9).
- The interface version stays 1 (VER-1); the documents are outside it (VER-2).
- Every dependency pinned with `=` and a comment above it; clippy pedantic with `-D warnings`; no
  `unwrap` outside tests (CONTRIBUTING.md).

## The decisions this plan makes

1. **Three code tasks and a live check.** The narrowing module goes in Task 1 with the commands that use
   it: a module's own `tests.rs` is not compiled until its `mod` line is, so a task holding the module's
   tests alone would pass its red run with no test run.
2. **One `Narrow` (`src/narrow.rs`)** holds `path`, `rule`, `startLine` and `endLine` for the commands and
   the tools. A path keeps itself and what is under it as a folder (`src/app` keeps `src/app/main.ts`, not
   `src/application.ts`); a trailing `/` is allowed. `Narrow::checked` refuses a path that leaves the root
   or holds a `\` (CHK-5), and a range with no path or with a folder's path (TOOL-3); both are stops, so
   the commands exit 1 on them, as on any other stop (CLI-3).
3. **The commands' work moves into value-returning functions** taking a `reading::Start`:
   `audit::report`, `complexity::document`, `duplication::document` and `entry_points::document`. Each
   command's `run` reads `reading::start(hand_off)`, checks the narrowing against its root, and
   pretty-prints, so a command's output is unchanged without the new options. The server calls the same
   functions with the `Start` its checkout gives (CLI-1).
4. **`audit` narrows after the comparison.** `printed` filters the findings after `inherit::mark`, so a
   finding kept is new or unchanged as it is in the whole report.
5. **`entry-points` uses `graph`'s own lists:** `graph::entry_points` becomes public, and the faults'
   mapping moves into a public `graph::entry_faults`, so the two commands print the same entries.
6. **`HandOff` keeps `siblings` and `base`,** which `hand_off::read` already checks. `siblings` is an
   `Option`, `None` for a project of a store, whose readers build a `HandOff` of their own.
7. **Three git questions in `src/git.rs`:** `top` (`rev-parse --show-toplevel`), `worktrees` (`worktree
   list --porcelain`, without `-z`, which git 2.36 brought and the analyzer works from 2.15), and
   `default_base` (the merge base of `HEAD` with `refs/remotes/origin/HEAD`, none without it).
8. **The base argument is checked as `--base` is,** by `cli::refuse_base`, moved out of `cli::audit`, so a
   base that begins with `-` never reaches git.
9. **The server states `ProtocolVersion::V_2026_07_28`** in its configuration, and keeps `rmcp`'s
   default list of versions. `rmcp` answers `initialize` with the client's version when it has a
   handshake and with `2025-11-25` otherwise, and serves `2026-07-28` requests that carry their version
   in `_meta` with no handshake (`rmcp` 3.13.0 `service/server.rs`, `negotiate_protocol_version`). Both
   are tested.
10. **`get_tool` stays `rmcp`'s default, `None`,** so `rmcp` does not check arguments against the schema;
    the server checks them itself, so a wrong one is a tool error naming it (ANS-4) and not a protocol
    error.
11. **The queue is a `std::sync::mpsc` channel to one worker thread,** held in a
    `Mutex<Option<Sender>>` that the server takes when standard input closes, so the worker's loop ends
    even if `rmcp` still holds the handler. Each call's answer comes back on a `tokio::sync::oneshot`. A
    cancelled call is seen through its `RequestContext`'s cancellation token, checked when its turn comes.
12. **The worker is tested apart from the protocol.** `worker::work` takes the limit and the function
    called after a second call over its time; the server passes 120 seconds and a function that writes
    the line and exits 1, and the unit tests pass 100 milliseconds and a counter.
13. **`rmcp` needs tokio's timers:** the runtime is built with `enable_time()`, or `rmcp`'s transport
    panics on the first message (found running the server in a scratch copy).
14. **The cut keeps 2,000 characters of room** for the fields the server adds after it (`checkout`,
    `place`, `cut`), so it measures the document before they are added. A checkout's path longer than
    about 1,800 characters could carry an answer over 60,000; none is near that.
15. **A checkout is named as `git worktree list` prints it,** forward slashes on Windows, and its place is
    `git rev-parse --show-prefix` without its trailing `/`, `.` at the top.
16. **The tools' descriptions** say what each answers, when to use it, and which arguments narrow it;
    their wording is the session's.
17. **`tests/support/project.rs` gains `Project::binary`,** the command `start` already built, so the
    server's tests can start it with pipes.

## Review focus

- **A cancel of the call running** (SRV-6): `rmcp` drops its answer and the worker runs on. No test sends
  `notifications/cancelled` to the binary; the worker's test pins the cancel of a waiting call
  (`runs_the_calls_one_at_a_time_in_their_order_and_drops_a_cancelled_one` in `src/serve/tests.rs`).
- **`ping` while a call runs** (SRV-6): `rmcp` runs each request in a task of its own, so `ping` is
  answered at once; no test holds a call open while it pings.
- **Standard input closing while a call runs** (SRV-10): the worker finishes it and the server exits 0;
  the binary's tests close it only after every answer
  (`a_call_still_waiting_when_the_server_ends_is_dropped` pins the drop of a waiting call).
- **Windows path forms** (CHK-2): short names and letter case are compared after
  `std::fs::canonicalize`; the tests name checkouts by the paths they made, not by other forms.
- **The second call over its time** ends the process (SRV-6a); the unit test
  `a_call_over_its_time_is_answered_and_left_and_a_second_while_it_runs_ends_the_server` checks the
  worker calls its end function, not the exit itself.

### Task 1: Narrow the commands, and add `entry-points`

**Implements:** CHK-5, TOOL-3, CLI-1, CLI-2, CLI-3

**Test:** `cargo test --release --locked --bins --test audit --test complexity --test duplication --test entries --test cli -- narrow`

**Files:**
- Create: `src/narrow/tests.rs`, `src/entry_points.rs`, `src/narrow.rs`
- Modify: `tests/audit.test.rs`, `tests/cli.test.rs`, `tests/complexity.test.rs`, `tests/duplication.test.rs`, `tests/entries.test.rs`, `src/audit.rs`, `src/cli.rs`, `src/complexity.rs`, `src/duplication.rs`, `src/graph.rs`, `src/main.rs`

**Interfaces:**
- Consumes: `reading::start`, `reading::read`, `reading::Start`, `files::list`, `Tree::working`,
  `Stages::new`, `notice::printed`, `hand_off::leaves_its_folder`, `findings::Rule::name`; the test
  helpers in `tests/support/project.rs`.
- Produces: `narrow::Narrow` (`path`, `rule`, `start_line`, `end_line`; `checked`, `holds`, `overlaps`,
  `takes_rule`) and `narrow::refuse_leaving`; `audit::report(Start, Option<&str>, &Narrow) ->
  Result<Value, Stop>`; `complexity::document(Start, bool, &Narrow)`; `duplication::document(Start, bool,
  &Narrow)`; `entry_points::run` and `entry_points::document(Start, &Narrow)`; `graph::entry_points`
  (now public) and `graph::entry_faults`; `cli::refuse_base`; `Command::EntryPoints`, and a `narrow`
  field on `Command::Audit`, `Command::Complexity` and `Command::Duplication`.

- [ ] **Step 1: Write the failing tests**

The narrowing's unit tests, and a test of each command's new options:

```rust path=src/narrow/tests.rs
//! What a narrowing keeps and what it refuses (MCP server spec TOOL-1 to TOOL-3, CHK-5).

use std::env;

use super::Narrow;

/// A narrowing to the path given, and nothing else.
fn to_path(path: &str) -> Narrow {
    Narrow {
        path: Some(path.to_owned()),
        ..Narrow::default()
    }
}

#[test]
fn a_path_keeps_its_file_and_what_is_under_its_folder_and_nothing_beside_it() {
    let folder = to_path("src/app");

    assert!(folder.holds("src/app"));
    assert!(folder.holds("src/app/main.ts"));
    assert!(folder.holds("src/app/deep/util.ts"));
    assert!(!folder.holds("src/application.ts"));
    assert!(!folder.holds("src/other/main.ts"));
    assert!(to_path("src/app/").holds("src/app/main.ts"));
    assert!(Narrow::default().holds("anything.ts"));
}

#[test]
fn a_range_keeps_the_runs_of_its_file_that_share_a_line_with_it() {
    let range = Narrow {
        path: Some("src/a.ts".to_owned()),
        start_line: Some(10),
        end_line: Some(20),
        ..Narrow::default()
    };

    assert!(range.overlaps("src/a.ts", 5, 10));
    assert!(range.overlaps("src/a.ts", 20, 30));
    assert!(range.overlaps("src/a.ts", 12, 14));
    assert!(!range.overlaps("src/a.ts", 1, 9));
    assert!(!range.overlaps("src/a.ts", 21, 25));
    assert!(!range.overlaps("src/b.ts", 12, 14));

    let from = Narrow {
        path: Some("src/a.ts".to_owned()),
        start_line: Some(10),
        ..Narrow::default()
    };

    assert!(from.overlaps("src/a.ts", 40, 50));
    assert!(!from.overlaps("src/a.ts", 1, 9));
    assert!(to_path("src").overlaps("src/a.ts", 1, 2));
}

#[test]
fn a_rule_keeps_its_own_findings() {
    let rule = Narrow {
        rule: Some("unused-file".to_owned()),
        ..Narrow::default()
    };

    assert!(rule.takes_rule("unused-file"));
    assert!(!rule.takes_rule("unused-export"));
    assert!(Narrow::default().takes_rule("complexity"));
}

#[test]
fn refuses_a_path_that_leaves_the_root_and_a_range_with_no_file() {
    let root = env::temp_dir();

    for leaving in [
        "../outside.ts",
        "/etc/passwd",
        "C:/Windows",
        "src\\..\\..\\x",
        "src/../../x",
    ] {
        let refused = to_path(leaving).checked(&root).unwrap_err();

        assert!(
            refused.text().contains("leaves the root"),
            "{leaving}: {}",
            refused.text()
        );
    }

    let no_file = Narrow {
        start_line: Some(3),
        ..Narrow::default()
    }
    .checked(&root)
    .unwrap_err();

    assert!(no_file.text().contains("needs the file"), "{}", no_file.text());

    let folder = Narrow {
        path: Some(".".to_owned()),
        end_line: Some(3),
        ..Narrow::default()
    }
    .checked(&root)
    .unwrap_err();

    assert!(folder.text().contains("is a folder"), "{}", folder.text());
    assert_eq!(to_path("src/a.ts").checked(&root).unwrap(), to_path("src/a.ts"));
}
```

```rust edit path=tests/audit.test.rs
<<<<<<< find
    assert!(!marked(&run).contains(&("duplication-not-compared", None, false)));
}

=======
    assert!(!marked(&run).contains(&("duplication-not-compared", None, false)));
}

#[test]
fn the_path_and_the_rule_narrow_the_report_after_it_is_compared_with_the_base() {
    let project = branched(
        "audit-narrowed",
        &[
            ("package.json", r#"{ "name": "app", "main": "./src/index.ts" }"#),
            (
                "src/index.ts",
                "import { a } from './lib/a';\nimport './missing';\na();\n",
            ),
            (
                "src/lib/a.ts",
                "export const a = (): void => {};\nexport const old = 1;\n",
            ),
        ],
    );

    project
        .write(
            "src/lib/a.ts",
            "export const a = (): void => {};\nexport const old = 1;\nexport const fresh = 2;\n",
        )
        .commit();

    // MCP server spec CLI-2: what is kept is marked as it is in the whole report.
    assert_eq!(
        states(&audited(&project, &["--base", "main", "--path", "src/lib"])),
        [
            ("unused-export", "src/lib/a.ts", Some(2), Some("unchanged")),
            ("unused-export", "src/lib/a.ts", Some(3), Some("new")),
        ]
    );
    assert_eq!(
        states(&audited(&project, &["--rule", "unresolved-import"])),
        [("unresolved-import", "src/index.ts", Some(2), None)]
    );
    assert_eq!(
        states(&audited(
            &project,
            &["--path", "src/index.ts", "--rule", "unused-export"]
        )),
        []
    );
}

>>>>>>> replace
```

```rust edit path=tests/cli.test.rs
<<<<<<< find
    assert!(error.contains("first\\nsecond"));
}

=======
    assert!(error.contains("first\\nsecond"));
}

#[test]
fn refuses_a_narrowing_option_a_command_does_not_take() {
    // A command that lists takes only its own options, each once, and a line number from one (MCP server
    // spec CLI-1 to CLI-3).
    let cases: [&[&str]; 9] = [
        &["audit", "--path"],
        &["audit", "--rule", "a", "--rule", "b"],
        &["audit", "--start-line", "3"],
        &["complexity", "--path", "a", "--path", "b"],
        &["complexity", "--start-line", "3"],
        &["duplication", "--start-line", "0"],
        &["duplication", "--end-line", "three"],
        &["entry-points", "extra"],
        &["entry-points", "--all"],
    ];

    for args in cases {
        let output = run(args);
        let error = String::from_utf8_lossy(&output.stderr);

        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert_eq!(error.lines().count(), 1, "{args:?}");
        assert!(error.starts_with("yak-analyzer: cannot do `"), "{args:?}");
        assert!(error.contains(ACCEPTED), "{args:?}");
        assert!(
            error.contains("entry-points [--hand-off <file>] [--path <path>]"),
            "{error}"
        );
    }
}

>>>>>>> replace
```

```rust edit path=tests/complexity.test.rs
<<<<<<< find
        [("caught".to_owned(), json!(["cognitive"]))]
    );
}

=======
        [("caught".to_owned(), json!(["cognitive"]))]
    );
}

#[test]
fn the_path_narrows_the_functions_to_a_file_or_folder() {
    let project = Project::new("complexity-narrowed");

    project
        .write("src/a/one.ts", "export function one(a) { if (a) {} }\n")
        .write("src/a/two.ts", "export function two(a) { if (a) {} }\n")
        .write("src/b.ts", "export function three(a) { if (a) {} }\n")
        .commit();

    let hand_off = declaring(&project, &json!({ "cyclomaticLimit": 1 }), &json!({}));
    let narrowed = |path: &str| {
        listed(&complexity(&project, &["--hand-off", &hand_off, "--path", path]))
            .into_iter()
            .map(|(file, name)| (file.to_owned(), name.to_owned()))
            .collect::<Vec<_>>()
    };

    // MCP server spec CLI-2.
    assert_eq!(
        narrowed("src/a"),
        [
            ("src/a/one.ts".to_owned(), "one".to_owned()),
            ("src/a/two.ts".to_owned(), "two".to_owned())
        ]
    );
    assert_eq!(narrowed("src/b.ts"), [("src/b.ts".to_owned(), "three".to_owned())]);
    assert_eq!(narrowed("src/a/one"), []);
    assert_eq!(listed(&complexity(&project, &["--hand-off", &hand_off])).len(), 3);
}

>>>>>>> replace
```

```rust edit path=tests/duplication.test.rs
<<<<<<< find
    assert_eq!(found(json!(["names"])), Vec::<Vec<(u64, u64)>>::new());
}

=======
    assert_eq!(found(json!(["names"])), Vec::<Vec<(u64, u64)>>::new());
}

#[test]
fn the_path_and_lines_narrow_the_groups_to_those_with_a_copy_there() {
    let project = Project::new("duplication-narrowed");

    project
        .write("src/a.ts", BODIES)
        .write("src/other.ts", "export const other = 1;\n")
        .commit();

    let hand_off = declaring(&project, &json!({ "duplicationMinimum": 20 }), &json!({}));
    let narrowed = |options: &[&str]| {
        let mut all = vec!["--hand-off", hand_off.as_str()];

        all.extend_from_slice(options);
        groups(&duplication(&project, &all)).len()
    };

    // MCP server spec CLI-2, TOOL-3.
    assert_eq!(narrowed(&[]), 1);
    assert_eq!(narrowed(&["--path", "src"]), 1);
    assert_eq!(narrowed(&["--path", "src/other.ts"]), 0);
    assert_eq!(
        narrowed(&["--path", "src/a.ts", "--start-line", "6", "--end-line", "9"]),
        1
    );
    assert_eq!(narrowed(&["--path", "src/a.ts", "--start-line", "16"]), 0);
    assert_eq!(narrowed(&["--path", "src/a.ts", "--end-line", "1"]), 0);

    // A range of lines with no file, or in a folder, stops the run (MCP server spec CLI-3).
    for (options, said) in [
        (&["--start-line", "3"][..], "needs the file"),
        (&["--path", "src", "--end-line", "3"][..], "is a folder"),
    ] {
        let output = project.start("duplication", |binary| {
            binary.args(["--hand-off", &hand_off]).args(options);
        });
        let error = String::from_utf8_lossy(&output.stderr);

        assert_eq!(output.status.code(), Some(1), "{error}");
        assert!(error.contains(said), "{error}");
    }
}

>>>>>>> replace
```

```rust edit path=tests/entries.test.rs
<<<<<<< find
    assert_eq!(uses("src/logic.ts"), [json!(["*", "src/App.vue", 1])]);
}

=======
    assert_eq!(uses("src/logic.ts"), [json!(["*", "src/App.vue", 1])]);
}

#[test]
fn the_entry_points_command_prints_graph_s_entry_points_narrowed_to_a_file_or_folder() {
    let project = Project::new("entries-narrowed");

    project
        .write(
            "package.json",
            r#"{ "name": "app", "main": "./src/index.ts", "bin": { "app": "./bin/cli.js" } }"#,
        )
        .write("src/index.ts", "export const a = 1;\n")
        .write("bin/cli.js", "console.log(1);\n")
        .commit();

    let graph = project.graph();
    let listed = |options: &[&str]| {
        printed(&project.start("entry-points", |binary| {
            binary.args(options);
        }))
    };
    let all = listed(&[]);

    // The entry points and their faults as `graph` prints them, with the notices (MCP server spec
    // TOOL-4, CLI-1).
    assert_eq!(all["entries"], graph["entries"]);
    assert_eq!(all["entryFaults"], graph["entryFaults"]);
    assert_eq!(all["interfaceVersion"], json!(1));
    assert_eq!(notices(&all), notices(&graph));
    assert_eq!(
        entries(&listed(&["--path", "src"])),
        [("src/index.ts", vec![named("main", "package.json")])]
    );
    assert_eq!(entries(&listed(&["--path", "bin/cli.js"])).len(), 1);
    assert_eq!(listed(&["--path", "lib"])["entries"], json!([]));

    // A path that leaves the root stops the run (MCP server spec CHK-5, CLI-3).
    let line = stopped(&project.start("entry-points", |binary| {
        binary.args(["--path", "../elsewhere"]);
    }));

    assert!(line.contains("leaves the root"), "{line}");
}

>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
cargo test --release --locked --bins --test audit --test complexity --test duplication --test entries --test cli -- narrow
```

Expected: FAIL. The narrowing's unit tests are not yet compiled; `entry-points` and the new options are
refused with exit 2, so the five command tests fail, and the refusal test fails on the list of commands.

- [ ] **Step 3: Write the code**

```rust edit path=src/audit.rs
<<<<<<< find
use crate::git;
use crate::inherit::{self, Base};
use crate::notice::{self, Notice};
use crate::reading::{self, Reading, Start};
=======
use crate::git;
use crate::inherit::{self, Base};
use crate::narrow::Narrow;
use crate::notice::{self, Notice};
use crate::reading::{self, Reading, Start};
>>>>>>> replace
<<<<<<< find

/// Reads the project, with the hand-off file given or with none, and with the base given the base
/// commit too, and returns the report (spec CMD-1, CMD-3). The stops come in RUN-4's order: the base is
/// asked about after the working tree's file list, as its steps 7b and 7c.
pub fn run(hand_off: Option<&Path>, base: Option<&str>) -> Result<String, Stop> {
    let Start {
        handed,
        root,
        mut notices,
    } = reading::start(hand_off)?;
    let listing = files::list(&root, &mut notices)?;
    let Some(base) = base else {
=======

/// Reads the project, with the hand-off file given or with none, and with the base given the base
/// commit too, and returns the report, narrowed as asked (spec CMD-1, CMD-3; MCP server spec CLI-2).
pub fn run(hand_off: Option<&Path>, base: Option<&str>, narrow: Narrow) -> Result<String, Stop> {
    let start = reading::start(hand_off)?;
    let narrow = narrow.checked(&start.root)?;

    report(start, base, &narrow).map(|document| format!("{document:#}"))
}

/// Reads the project from the start given, and with the base given the base commit too, and returns
/// the report with the findings the narrowing keeps (MCP server spec TOOL-1). The stops come in RUN-4's
/// order: the base is asked about after the working tree's file list, as its steps 7b and 7c.
pub fn report(start: Start, base: Option<&str>, narrow: &Narrow) -> Result<Value, Stop> {
    let Start {
        handed,
        root,
        mut notices,
    } = start;
    let listing = files::list(&root, &mut notices)?;
    let Some(base) = base else {
>>>>>>> replace
<<<<<<< find
            &mut Stages::new(false),
        )
        .map(|reading| printed(reading, None));
    };
    let commit = git::commit(&root, base)?;
=======
            &mut Stages::new(false),
        )
        .map(|reading| printed(reading, None, narrow));
    };
    let commit = git::commit(&root, base)?;
>>>>>>> replace
<<<<<<< find
    })?;

    Ok(printed(working, Some(base)))
}

/// The report `audit` prints for a reading, compared with the base's where there is one.
pub fn printed(mut reading: Reading, base: Option<Base>) -> String {
    let (mut found, notices) = findings::find(&reading);

=======
    })?;

    Ok(printed(working, Some(base), narrow))
}

/// The report `audit` prints for a reading, compared with the base's where there is one, with the
/// findings the narrowing keeps. The comparison is made before the narrowing, so a finding is new or
/// unchanged whatever is kept.
fn printed(mut reading: Reading, base: Option<Base>, narrow: &Narrow) -> Value {
    let (mut found, notices) = findings::find(&reading);

>>>>>>> replace
<<<<<<< find
        );
    }

    let mut document = json!({
=======
        );
    }

    found.retain(|finding| narrow.holds(&finding.location.path) && narrow.takes_rule(finding.rule.name()));

    let mut document = json!({
>>>>>>> replace
<<<<<<< find
    document.sort_all_objects();

    format!("{document:#}")
}

=======
    document.sort_all_objects();

    document
}

>>>>>>> replace
```

```rust edit path=src/cli.rs
<<<<<<< find
//! The command line: what the binary was asked to do (spec RUN-1, RUN-2; dead-code spec CMD-1, CMD-2;
//! yak-graph spec CMD-1, CMD-2).

use std::ffi::OsString;
use std::path::PathBuf;

/// The option that prints the version. yak runs it after an install to read the installed version.
=======
//! The command line: what the binary was asked to do (spec RUN-1, RUN-2; dead-code spec CMD-1, CMD-2;
//! yak-graph spec CMD-1, CMD-2; MCP server spec CLI-1 to CLI-3).

use std::ffi::OsString;
use std::path::PathBuf;

use crate::narrow::Narrow;

/// The option that prints the version. yak runs it after an install to read the installed version.
>>>>>>> replace
<<<<<<< find
const PROJECT_OPTION: &str = "--project";

/// The option of `impact` that names the file, by its path from the project's root.
const PATH_OPTION: &str = "--path";

=======
const PROJECT_OPTION: &str = "--project";

/// The option of `impact` that names the file, by its path from the project's root, and of `audit` and
/// the commands that list, which narrows what they print to a file or folder (MCP server spec CLI-2).
const PATH_OPTION: &str = "--path";

>>>>>>> replace
<<<<<<< find
const LINKS_COMMAND: &str = "links";

/// What the binary accepts, for the line that refuses anything else.
const ACCEPTED: &str = "--version, interface, graph [--hand-off <file>], audit [--hand-off <file>] \
                        [--base <commit>], complexity [--hand-off <file>] [--all], duplication \
                        [--hand-off <file>] [--all], impact --hand-off <file> --project <id> \
                        --path <path> [--symbol <name>] [--json], and links --hand-off <file>";

=======
const LINKS_COMMAND: &str = "links";

/// The command that reads a project and prints its entry points (MCP server spec CLI-1).
const ENTRY_POINTS_COMMAND: &str = "entry-points";

/// The option of `audit` that names the rule whose findings it prints (MCP server spec CLI-2).
const RULE_OPTION: &str = "--rule";

/// The option of `duplication` that names the first line of a range in the file `--path` names (MCP
/// server spec CLI-2).
const START_LINE_OPTION: &str = "--start-line";

/// The option of `duplication` that names the last line of that range.
const END_LINE_OPTION: &str = "--end-line";

/// What the binary accepts, for the line that refuses anything else.
const ACCEPTED: &str = "--version, interface, graph [--hand-off <file>], audit [--hand-off <file>] \
                        [--base <commit>] [--path <path>] [--rule <rule>], complexity [--hand-off <file>] \
                        [--all] [--path <path>], duplication [--hand-off <file>] [--all] [--path <path>] \
                        [--start-line <line>] [--end-line <line>], entry-points [--hand-off <file>] \
                        [--path <path>], impact --hand-off <file> --project <id> \
                        --path <path> [--symbol <name>] [--json], and links --hand-off <file>";

>>>>>>> replace
<<<<<<< find
    /// Read the project and print what was read, with a hand-off file or without one.
    Graph { hand_off: Option<PathBuf> },
    /// Read the project and print a report of what was found, with a hand-off file or without one, and
    /// compared with a base commit or with none.
    Audit {
        hand_off: Option<PathBuf>,
        base: Option<String>,
    },
    /// Read the project and print each function's complexity, with a hand-off file or without one: the
    /// functions over a limit, or with `all` every function (complexity spec SOLO-1).
    Complexity { hand_off: Option<PathBuf>, all: bool },
    /// Read the project and print its groups of copies, with a hand-off file or without one: those a
    /// person has not accepted, or with `all` every group (duplication spec SHOW-1).
    Duplication { hand_off: Option<PathBuf>, all: bool },
    /// Read the store a hand-off file describes and print what changing a project's file, or a symbol
    /// in it, affects: as text, or with `json` as one JSON document (yak-graph spec CMD-1).
=======
    /// Read the project and print what was read, with a hand-off file or without one.
    Graph { hand_off: Option<PathBuf> },
    /// Read the project and print a report of what was found, with a hand-off file or without one,
    /// compared with a base commit or with none, and narrowed to a file or folder and a rule (MCP server
    /// spec CLI-2).
    Audit {
        hand_off: Option<PathBuf>,
        base: Option<String>,
        narrow: Narrow,
    },
    /// Read the project and print each function's complexity, with a hand-off file or without one: the
    /// functions over a limit, or with `all` every function, in a file or folder (complexity spec
    /// SOLO-1; MCP server spec CLI-2).
    Complexity {
        hand_off: Option<PathBuf>,
        all: bool,
        narrow: Narrow,
    },
    /// Read the project and print its groups of copies, with a hand-off file or without one: those a
    /// person has not accepted, or with `all` every group, with a copy in a file or folder, or in a range
    /// of a file's lines (duplication spec SHOW-1; MCP server spec CLI-2).
    Duplication {
        hand_off: Option<PathBuf>,
        all: bool,
        narrow: Narrow,
    },
    /// Read the project and print its entry points, with a hand-off file or without one, in a file or
    /// folder (MCP server spec CLI-1).
    EntryPoints { hand_off: Option<PathBuf>, narrow: Narrow },
    /// Read the store a hand-off file describes and print what changing a project's file, or a symbol
    /// in it, affects: as text, or with `json` as one JSON document (yak-graph spec CMD-1).
>>>>>>> replace
<<<<<<< find
        }),
        [AUDIT_COMMAND, ..] => audit(args),
        [COMPLEXITY_COMMAND, ..] => listing(args).map(|(hand_off, all)| Command::Complexity { hand_off, all }),
        [DUPLICATION_COMMAND, ..] => listing(args).map(|(hand_off, all)| Command::Duplication { hand_off, all }),
        [IMPACT_COMMAND, ..] => impact(args),
        [LINKS_COMMAND, HAND_OFF_OPTION, _] => Ok(Command::Links {
=======
        }),
        [AUDIT_COMMAND, ..] => audit(args),
        [COMPLEXITY_COMMAND, ..] => listing(args, &[ALL_OPTION, PATH_OPTION]).map(|listed| Command::Complexity {
            hand_off: listed.hand_off,
            all: listed.all,
            narrow: listed.narrow,
        }),
        [DUPLICATION_COMMAND, ..] => {
            listing(args, &[ALL_OPTION, PATH_OPTION, START_LINE_OPTION, END_LINE_OPTION]).map(|listed| {
                Command::Duplication {
                    hand_off: listed.hand_off,
                    all: listed.all,
                    narrow: listed.narrow,
                }
            })
        }
        [ENTRY_POINTS_COMMAND, ..] => listing(args, &[PATH_OPTION]).map(|listed| Command::EntryPoints {
            hand_off: listed.hand_off,
            narrow: listed.narrow,
        }),
        [IMPACT_COMMAND, ..] => impact(args),
        [LINKS_COMMAND, HAND_OFF_OPTION, _] => Ok(Command::Links {
>>>>>>> replace
<<<<<<< find
}

/// `audit` and its options, each at most once, in either order. A base that begins with `-`, or holds
/// a control character, is refused before git sees it (dead-code spec CMD-2).
fn audit(args: &[OsString]) -> Result<Command, String> {
    let mut hand_off = None;
    let mut base = None;

    for pair in args[1..].chunks(2) {
=======
}

/// `audit` and its options, each at most once, in any order. A base that begins with `-`, or holds a
/// control character, is refused before git sees it (dead-code spec CMD-2).
fn audit(args: &[OsString]) -> Result<Command, String> {
    let mut hand_off = None;
    let mut base = None;
    let mut narrow = Narrow::default();

    for pair in args[1..].chunks(2) {
>>>>>>> replace
<<<<<<< find
                let named = value.to_string_lossy();

                if named.is_empty() || named.starts_with('-') || named.chars().any(char::is_control) {
                    return Err(format!(
                        "the base `{named}` cannot be a commit's name: it is empty, begins with `-` or holds a \
                         control character, which git would not read as a name; name the commit another way"
                    ));
                }

                base = Some(named.into_owned());
            }
            _ => return Err(refused(args)),
=======
                let named = value.to_string_lossy();

                refuse_base(&named)?;
                base = Some(named.into_owned());
            }
            Some(PATH_OPTION) if narrow.path.is_none() => narrow.path = Some(text(value, args)?),
            Some(RULE_OPTION) if narrow.rule.is_none() => narrow.rule = Some(text(value, args)?),
            _ => return Err(refused(args)),
        }
    }

    Ok(Command::Audit { hand_off, base, narrow })
}

/// Refuses a base that git would not read as a commit's name: an empty one, one that begins with `-`,
/// which git would read as an option, and one that holds a control character (dead-code spec CMD-2; MCP
/// server spec TOOL-1).
pub fn refuse_base(named: &str) -> Result<(), String> {
    if named.is_empty() || named.starts_with('-') || named.chars().any(char::is_control) {
        return Err(format!(
            "the base `{named}` cannot be a commit's name: it is empty, begins with `-` or holds a control \
             character, which git would not read as a name; name the commit another way"
        ));
    }

    Ok(())
}

/// What a command that lists takes: its hand-off file, whether to list everything, and what narrows
/// the list.
struct Listed {
    /// The hand-off file, where one was given.
    hand_off: Option<PathBuf>,
    /// Whether everything is listed.
    all: bool,
    /// What narrows the list.
    narrow: Narrow,
}

/// The options of a command that lists, each at most once, in any order: the hand-off file, and of the
/// others those the command takes (complexity spec SOLO-1; duplication spec SHOW-1; MCP server spec
/// CLI-1, CLI-2).
fn listing(args: &[OsString], takes: &[&str]) -> Result<Listed, String> {
    let mut listed = Listed {
        hand_off: None,
        all: false,
        narrow: Narrow::default(),
    };
    let mut words = args[1..].iter();

    while let Some(option) = words.next() {
        let option = option
            .to_str()
            .filter(|option| *option == HAND_OFF_OPTION || takes.contains(option));

        if option == Some(ALL_OPTION) && !listed.all {
            listed.all = true;
            continue;
        }

        let value = words.next().ok_or_else(|| refused(args))?;

        match option {
            Some(HAND_OFF_OPTION) if listed.hand_off.is_none() => listed.hand_off = Some(PathBuf::from(value)),
            Some(PATH_OPTION) if listed.narrow.path.is_none() => listed.narrow.path = Some(text(value, args)?),
            Some(START_LINE_OPTION) if listed.narrow.start_line.is_none() => {
                listed.narrow.start_line = Some(line(value, args)?);
            }
            Some(END_LINE_OPTION) if listed.narrow.end_line.is_none() => {
                listed.narrow.end_line = Some(line(value, args)?);
            }
            _ => return Err(refused(args)),
>>>>>>> replace
<<<<<<< find
    }

    Ok(Command::Audit { hand_off, base })
}

/// The options of `complexity` and of `duplication`, each at most once, in either order: the hand-off
/// file, and whether to list everything (complexity spec SOLO-1; duplication spec SHOW-1).
fn listing(args: &[OsString]) -> Result<(Option<PathBuf>, bool), String> {
    let mut hand_off = None;
    let mut all = false;
    let mut words = args[1..].iter();

    while let Some(option) = words.next() {
        match option.to_str() {
            Some(HAND_OFF_OPTION) if hand_off.is_none() => {
                let Some(value) = words.next() else {
                    return Err(refused(args));
                };

                hand_off = Some(PathBuf::from(value));
            }
            Some(ALL_OPTION) if !all => all = true,
            _ => return Err(refused(args)),
        }
    }

    Ok((hand_off, all))
}

=======
    }

    Ok(listed)
}

/// An option's value as a line number, counted from one, or the refusal of the command line.
fn line(value: &OsString, args: &[OsString]) -> Result<usize, String> {
    value
        .to_str()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|line| *line >= 1)
        .ok_or_else(|| refused(args))
}

>>>>>>> replace
```

```rust edit path=src/complexity.rs
<<<<<<< find
use crate::functions::{self, Function, Scored};
use crate::hand_off::{HandOff, Stack};
use crate::notice::{self, Notice};
use crate::reading::{self, Reading, Start};
=======
use crate::functions::{self, Function, Scored};
use crate::hand_off::{HandOff, Stack};
use crate::narrow::Narrow;
use crate::notice::{self, Notice};
use crate::reading::{self, Reading, Start};
>>>>>>> replace
<<<<<<< find
/// Reads the working tree as `audit` does, with the hand-off file given or with none, and returns the
/// document `complexity` prints: the limits, the functions over a limit, or with `all` every function,
/// and the notices (spec SOLO-1 to SOLO-3).
pub fn run(hand_off: Option<&Path>, all: bool) -> Result<String, Stop> {
    let Start {
        handed,
        root,
        mut notices,
    } = reading::start(hand_off)?;
    let listing = files::list(&root, &mut notices)?;
    let mut reading = reading::read(
=======
/// Reads the working tree as `audit` does, with the hand-off file given or with none, and returns the
/// document `complexity` prints: the limits, the functions over a limit, or with `all` every function,
/// in the file or folder the narrowing keeps, and the notices (spec SOLO-1 to SOLO-3; MCP server spec
/// CLI-2).
pub fn run(hand_off: Option<&Path>, all: bool, narrow: Narrow) -> Result<String, Stop> {
    let start = reading::start(hand_off)?;
    let narrow = narrow.checked(&start.root)?;

    document(start, all, &narrow).map(|document| format!("{document:#}"))
}

/// Reads the working tree from the start given and returns `complexity`'s document, with the functions
/// the narrowing keeps (MCP server spec TOOL-2).
pub fn document(start: Start, all: bool, narrow: &Narrow) -> Result<Value, Stop> {
    let Start {
        handed,
        root,
        mut notices,
    } = start;
    let listing = files::list(&root, &mut notices)?;
    let mut reading = reading::read(
>>>>>>> replace
<<<<<<< find
    let functions: Vec<Value> = measured(&reading, limits)
        .iter()
        .filter(|measured| all || !measured.over.is_empty())
        .map(entry)
        .collect();
=======
    let functions: Vec<Value> = measured(&reading, limits)
        .iter()
        .filter(|measured| (all || !measured.over.is_empty()) && narrow.holds(&measured.path))
        .map(entry)
        .collect();
>>>>>>> replace
<<<<<<< find
    document.sort_all_objects();

    Ok(format!("{document:#}"))
}

=======
    document.sort_all_objects();

    Ok(document)
}

>>>>>>> replace
```

```rust edit path=src/duplication.rs
<<<<<<< find
use crate::forms::{DIGEST, Item, List, ListKind};
use crate::hand_off::{HandOff, Stack};
use crate::notice::{self, Notice};
use crate::reading::{self, Reading, Start};
=======
use crate::forms::{DIGEST, Item, List, ListKind};
use crate::hand_off::{HandOff, Stack};
use crate::narrow::Narrow;
use crate::notice::{self, Notice};
use crate::reading::{self, Reading, Start};
>>>>>>> replace
<<<<<<< find
/// Reads the working tree as `audit` does, with the hand-off file given or with none, and returns the
/// document `duplication` prints: the settings, the groups a person has not accepted, or with `all`
/// every group, and the notices (spec SHOW-1 to SHOW-3).
pub fn run(hand_off: Option<&Path>, all: bool) -> Result<String, Stop> {
    let Start {
        handed,
        root,
        mut notices,
    } = reading::start(hand_off)?;
    let listing = files::list(&root, &mut notices)?;
    let mut reading = reading::read(
=======
/// Reads the working tree as `audit` does, with the hand-off file given or with none, and returns the
/// document `duplication` prints: the settings, the groups a person has not accepted, or with `all`
/// every group, with a copy where the narrowing keeps one, and the notices (spec SHOW-1 to SHOW-3; MCP
/// server spec CLI-2).
pub fn run(hand_off: Option<&Path>, all: bool, narrow: Narrow) -> Result<String, Stop> {
    let start = reading::start(hand_off)?;
    let narrow = narrow.checked(&start.root)?;

    document(start, all, &narrow).map(|document| format!("{document:#}"))
}

/// Reads the working tree from the start given and returns `duplication`'s document, with the groups
/// that have a copy the narrowing keeps (MCP server spec TOOL-3).
pub fn document(start: Start, all: bool, narrow: &Narrow) -> Result<Value, Stop> {
    let Start {
        handed,
        root,
        mut notices,
    } = start;
    let listing = files::list(&root, &mut notices)?;
    let mut reading = reading::read(
>>>>>>> replace
<<<<<<< find
        .groups
        .iter()
        .filter(|group| all || !group.accepted)
        .map(entry)
        .collect();
=======
        .groups
        .iter()
        .filter(|group| {
            (all || !group.accepted)
                && group
                    .copies
                    .iter()
                    .any(|copy| narrow.overlaps(&copy.path, copy.start_line, copy.end_line))
        })
        .map(entry)
        .collect();
>>>>>>> replace
<<<<<<< find
    document.sort_all_objects();

    Ok(format!("{document:#}"))
}

=======
    document.sort_all_objects();

    Ok(document)
}

>>>>>>> replace
```

```rust path=src/entry_points.rs
//! The `entry-points` command and the `entry_points` tool: a project's entry points, each with every
//! source that made it one (design spec ENT-1; MCP server spec TOOL-4, CLI-1).

use std::path::Path;

use serde_json::{Value, json};

use crate::INTERFACE_VERSION;
use crate::files;
use crate::graph;
use crate::narrow::Narrow;
use crate::notice;
use crate::reading::{self, Start};
use crate::stop::Stop;
use crate::timings::Stages;
use crate::tree::Tree;

/// Reads the working tree as `audit` does, with the hand-off file given or with none, and returns the
/// document `entry-points` prints, with the entry points in the file or folder the narrowing keeps.
pub fn run(hand_off: Option<&Path>, narrow: Narrow) -> Result<String, Stop> {
    let start = reading::start(hand_off)?;
    let narrow = narrow.checked(&start.root)?;

    document(start, &narrow).map(|document| format!("{document:#}"))
}

/// Reads the working tree from the start given and returns the document: the entry points the
/// narrowing keeps, as `graph` prints them, the packages whose entry points could not all be found,
/// and the notices.
pub fn document(start: Start, narrow: &Narrow) -> Result<Value, Stop> {
    let Start {
        handed,
        root,
        mut notices,
    } = start;
    let listing = files::list(&root, &mut notices)?;
    let reading = reading::read(
        handed.as_ref(),
        &Tree::working(root),
        listing,
        notices,
        &mut Stages::new(false),
    )?;
    let entries: Vec<Value> = graph::entry_points(&reading.entries)
        .into_iter()
        .filter(|entry| entry["path"].as_str().is_some_and(|path| narrow.holds(path)))
        .collect();
    let mut document = json!({
        "entries": entries,
        "entryFaults": graph::entry_faults(&reading.entries),
        "interfaceVersion": INTERFACE_VERSION,
        "notices": notice::printed(reading.notices),
    });

    // An object's keys in order, whatever order they were added in.
    document.sort_all_objects();

    Ok(document)
}
```

```rust edit path=src/graph.rs
<<<<<<< find
    let mut document = json!({
        "entries": entry_points(&entries),
        "entryFaults": entries
            .faults
            .iter()
            .map(|(folder, fault)| json!({ "fault": fault.name(), "package": folder }))
            .collect::<Vec<Value>>(),
        "files": files
            .iter()
=======
    let mut document = json!({
        "entries": entry_points(&entries),
        "entryFaults": entry_faults(&entries),
        "files": files
            .iter()
>>>>>>> replace
<<<<<<< find
/// The entry points as they are printed, by path, each with every source that made it one (spec
/// CMD-4).
fn entry_points(entries: &Entries) -> Vec<Value> {
    entries
        .points
=======
/// The entry points as they are printed, by path, each with every source that made it one (spec
/// CMD-4).
pub fn entry_points(entries: &Entries) -> Vec<Value> {
    entries
        .points
>>>>>>> replace
<<<<<<< find
            })
        })
        .collect()
}
=======
            })
        })
        .collect()
}

/// The packages whose entry points could not all be found, each with its fault, as they are printed.
pub fn entry_faults(entries: &Entries) -> Vec<Value> {
    entries
        .faults
        .iter()
        .map(|(folder, fault)| json!({ "fault": fault.name(), "package": folder }))
        .collect()
}
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
//! file is used. `graph` prints what was read, `audit` prints a report of the findings it shows,
//! compared with a base commit where it is given one, `complexity` prints the scores of each function,
//! `duplication` prints the groups of copies. `impact` and `links` read a store of projects: `impact`
//! prints what changing a file or a symbol affects across it, and `links` what links its projects.

mod audit;
=======
//! file is used. `graph` prints what was read, `audit` prints a report of the findings it shows,
//! compared with a base commit where it is given one, `complexity` prints the scores of each function,
//! `duplication` prints the groups of copies, `entry-points` the entry points. `impact` and `links` read
//! a store of projects: `impact` prints what changing a file or a symbol affects across it, and `links`
//! what links its projects.

mod audit;
>>>>>>> replace
<<<<<<< find
mod duplication;
mod entries;
mod facts;
mod files;
=======
mod duplication;
mod entries;
mod entry_points;
mod facts;
mod files;
>>>>>>> replace
<<<<<<< find
mod marks;
mod markup;
mod notice;
mod packages;
=======
mod marks;
mod markup;
mod narrow;
mod notice;
mod packages;
>>>>>>> replace
<<<<<<< find
            code
        }
        Ok(Command::Audit { hand_off, base }) => ended(audit::run(hand_off.as_deref(), base.as_deref())),
        Ok(Command::Complexity { hand_off, all }) => ended(complexity::run(hand_off.as_deref(), all)),
        Ok(Command::Duplication { hand_off, all }) => ended(duplication::run(hand_off.as_deref(), all)),
        Ok(Command::Impact {
            hand_off,
=======
            code
        }
        Ok(Command::Audit { hand_off, base, narrow }) => {
            ended(audit::run(hand_off.as_deref(), base.as_deref(), narrow))
        }
        Ok(Command::Complexity { hand_off, all, narrow }) => ended(complexity::run(hand_off.as_deref(), all, narrow)),
        Ok(Command::Duplication { hand_off, all, narrow }) => ended(duplication::run(hand_off.as_deref(), all, narrow)),
        Ok(Command::EntryPoints { hand_off, narrow }) => ended(entry_points::run(hand_off.as_deref(), narrow)),
        Ok(Command::Impact {
            hand_off,
>>>>>>> replace
```

```rust path=src/narrow.rs
//! What narrows a command's list or a tool's answer: a file or folder, a rule, and a range of lines in a
//! file (MCP server spec TOOL-1 to TOOL-4, CLI-1, CLI-2, CHK-5).

use std::path::Path;

use crate::hand_off;
use crate::stop::Stop;

/// What a question is narrowed to; nothing narrows it where nothing is given.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Narrow {
    /// A file or a folder, by its path from the root, with `/` between folders.
    pub path: Option<String>,
    /// A rule's name, as the report names it.
    pub rule: Option<String>,
    /// The first line of a range in the file `path` names.
    pub start_line: Option<usize>,
    /// The last line of that range.
    pub end_line: Option<usize>,
}

impl Narrow {
    /// Checks a narrowing against the root it is about: a path that leaves the root, or holds a `\`, is
    /// refused (spec CHK-5), and so is a range of lines without a path, or with a path that is a folder
    /// (spec TOOL-3).
    pub fn checked(self, root: &Path) -> Result<Self, Stop> {
        if let Some(path) = &self.path {
            refuse_leaving(path)?;
        }

        if self.start_line.is_some() || self.end_line.is_some() {
            let Some(path) = &self.path else {
                return Err(Stop::new(
                    "a range of lines needs the file it is in; name the file with the path",
                ));
            };

            if root.join(path).is_dir() {
                return Err(Stop::new(format!(
                    "`{path}` is a folder, and a range of lines is in a file; name a file, or leave the lines out"
                )));
            }
        }

        Ok(self)
    }

    /// Whether a path from the root is the narrowing's file, or under its folder; every path is, where
    /// no path narrows.
    pub fn holds(&self, path: &str) -> bool {
        self.path.as_deref().is_none_or(|narrowed| within(path, narrowed))
    }

    /// Whether a run of lines in a file is kept: in the narrowing's file or folder, and where a range is
    /// given, in its file with a line in the range (spec TOOL-3).
    pub fn overlaps(&self, path: &str, start_line: usize, end_line: usize) -> bool {
        if self.start_line.is_none() && self.end_line.is_none() {
            return self.holds(path);
        }

        self.path.as_deref() == Some(path)
            && self.start_line.is_none_or(|first| end_line >= first)
            && self.end_line.is_none_or(|last| start_line <= last)
    }

    /// Whether a rule's name is the narrowing's; every rule is, where no rule narrows.
    pub fn takes_rule(&self, rule: &str) -> bool {
        self.rule.as_deref().is_none_or(|narrowed| narrowed == rule)
    }
}

/// Refuses a path that leaves the root it is relative to: one that is absolute, names a drive or steps
/// out with `..`, and one that holds a `\`, which on Windows can do the same (spec CHK-5).
pub fn refuse_leaving(path: &str) -> Result<(), Stop> {
    if path.contains('\\') || hand_off::leaves_its_folder(path) {
        return Err(Stop::new(format!(
            "the path `{path}` leaves the root or holds a `\\`; give it from the root, with `/` between folders"
        )));
    }

    Ok(())
}

/// Whether a path is the one given or under it, as a folder.
fn within(path: &str, narrowed: &str) -> bool {
    let narrowed = narrowed.trim_end_matches('/');

    path == narrowed || path.strip_prefix(narrowed).is_some_and(|rest| rest.starts_with('/'))
}

#[cfg(test)]
mod tests;
```

- [ ] **Step 4: Run the tests to see them pass**

```sh
cargo test --release --locked --bins --test audit --test complexity --test duplication --test entries --test cli -- narrow
```

Expected: PASS: the four unit tests and the five command tests.

- [ ] **Step 5: Run the gates and commit**

```sh
yak stack format && yak stack check
cargo fmt --check && cargo clippy --release --all-targets --locked -- -D warnings && cargo test --release --locked
git add -A && git commit -m "feat: narrow audit, complexity and duplication, and add entry-points"
```

Expected: every gate passes, and one commit.

### Task 2: The server and its four tools

**Implements:** SRV-1, SRV-2, SRV-3, SRV-4, SRV-4a, SRV-5, SRV-6, SRV-6a, SRV-7, SRV-8, SRV-9, SRV-10, CHK-1 to CHK-5, ANS-1 to ANS-5, TOOL-1 to TOOL-4

**Test:** `cargo test --release --locked --bins --test serve --test cli`

**Files:**
- Create: `src/serve/cut/tests.rs`, `src/serve/tests.rs`, `tests/serve.test.rs`, `src/serve.rs`, `src/serve/checkout.rs`, `src/serve/cut.rs`, `src/serve/tools.rs`, `src/serve/worker.rs`
- Modify: `tests/cli.test.rs`, `tests/support/project.rs`, `Cargo.lock`, `Cargo.toml`, `src/cli.rs`, `src/git.rs`, `src/hand_off.rs`, `src/main.rs`, `src/readers/built_in.rs`, `src/readers/run.rs`

**Interfaces:**
- Consumes: Task 1's `Narrow`, `audit::report`, `complexity::document`, `duplication::document`,
  `entry_points::document` and `cli::refuse_base`; `reading::start`, `git::read`, `git::prefix`,
  `git::commit`, `stop::line`, `STACK`; `rmcp`'s `ServerHandler`, `serve_server`, `transport::stdio`,
  `ServerConfig`, `Tool`, `ToolAnnotations`, `CallToolResult`, `ContentBlock`, `ErrorData`.
- Produces: `serve::run(Option<PathBuf>) -> ExitCode`; `Command::Serve`; `HandOff.siblings:
  Option<PathBuf>` and `HandOff.base: Option<String>`; `git::top`, `git::worktrees`,
  `git::default_base`; `Project::binary` in `tests/support/project.rs`. Inside `serve`: `checkout::asked`
  and `Asked`, `cut::cut` and `cut::ENTRIES`, `tools::{listed, named, names, over_time, answer, Name}`,
  `worker::{work, Job}`.

- [ ] **Step 1: Write the failing tests**

The worker's and the cut's unit tests, the binary's tests over MCP, `serve`'s refusals, and the helper
that starts the binary with pipes:

```rust path=src/serve/cut/tests.rs
//! What a cut keeps, what it says it left out, and how it keeps an answer under its limit (MCP server
//! spec ANS-3).

use serde_json::{Value, json};

use super::{CHARACTERS, ENTRIES, cut};

/// A list of the number of entries given, each a small object.
fn entries(count: usize) -> Value {
    (0..count)
        .map(|index| json!({ "path": format!("src/{index}.ts") }))
        .collect()
}

#[test]
fn a_short_answer_is_not_cut() {
    let mut document = json!({ "functions": entries(3), "notices": [] });

    assert_eq!(
        cut(&mut document, &[("functions", "/functions")], "narrow it"),
        Value::Null
    );
    assert_eq!(document["functions"].as_array().map(Vec::len), Some(3));
}

#[test]
fn each_list_is_cut_at_its_limit_and_counted_apart() {
    let mut document = json!({ "importers": entries(ENTRIES + 7), "imports": entries(ENTRIES + 2) });
    let said = cut(
        &mut document,
        &[("importers", "/importers"), ("imports", "/imports")],
        "give a path",
    );

    assert_eq!(document["importers"].as_array().map(Vec::len), Some(ENTRIES));
    assert_eq!(document["imports"].as_array().map(Vec::len), Some(ENTRIES));
    assert_eq!(
        said,
        json!({ "left": { "importers": 7, "imports": 2 }, "narrow": "give a path" })
    );
}

#[test]
fn a_long_answer_is_kept_under_its_limit_of_characters_from_the_list_with_the_most_left() {
    let long = "x".repeat(400);
    let big: Value = (0..300).map(|index| json!({ "index": index, "text": long })).collect();
    let small: Value = (0..10).map(|index| json!({ "index": index, "text": long })).collect();
    let mut document = json!({ "big": big, "small": small, "notices": [] });
    let said = cut(&mut document, &[("big", "/big"), ("small", "/small")], "narrow it");

    assert!(
        document.to_string().len() <= CHARACTERS,
        "{}",
        document.to_string().len()
    );
    assert_eq!(document["small"].as_array().map(Vec::len), Some(10));

    let kept = document["big"].as_array().map_or(0, Vec::len);

    assert!(kept > 100 && kept < 300, "{kept}");
    assert_eq!(said["left"]["big"], json!(300 - kept));
    assert_eq!(document["big"][kept - 1]["index"], json!(kept - 1));
}

#[test]
fn an_answer_over_its_limit_with_no_entry_left_is_sent_as_it_is() {
    let mut document = json!({ "notices": "x".repeat(CHARACTERS * 2), "functions": entries(2) });
    let said = cut(&mut document, &[("functions", "/functions")], "narrow it");

    assert_eq!(document["functions"], json!([]));
    assert_eq!(said, json!({ "left": { "functions": 2 }, "narrow": "narrow it" }));
}
```

```rust path=src/serve/tests.rs
//! How the worker takes calls: one at a time in their order, a cancelled one dropped, a fault answered,
//! a call over its time answered and left, and a second over its time ending the server (MCP server spec
//! SRV-6, SRV-6a, SRV-8, SRV-10).

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use rmcp::model::{CallToolResult, ContentBlock};
use tokio::sync::oneshot;

use super::worker::{Job, work};

/// The calls to `overran` the tests made, which ends the process in the server.
static OVERRUNS: AtomicUsize = AtomicUsize::new(0);

/// Counts a second call over its time, where the server would end.
fn counted() {
    OVERRUNS.fetch_add(1, Ordering::SeqCst);
}

/// The one text item of an answer.
fn text(answer: &CallToolResult) -> &str {
    match &answer.content[..] {
        [content] => &content.as_text().expect("the answer's item is text").text,
        _ => panic!("the answer has one item"),
    }
}

/// A job that runs the call given, cancelled when `cancelled` is, and the answer's receiver.
fn job(
    call: impl FnOnce() -> CallToolResult + Send + 'static,
    cancelled: bool,
) -> (Job, oneshot::Receiver<CallToolResult>) {
    let (reply, answer) = oneshot::channel();

    (
        Job {
            call: Box::new(call),
            cancelled: Box::new(move || cancelled),
            over_time: "over its time; narrow it".to_owned(),
            reply,
        },
        answer,
    )
}

/// A worker on its own thread with the limit given, and the queue to send it jobs.
fn worker(limit: Duration) -> (Sender<Job>, thread::JoinHandle<()>) {
    let (sender, jobs) = mpsc::channel();
    let started = thread::spawn(move || work(&jobs, limit, &AtomicBool::new(false), counted));

    (sender, started)
}

#[test]
fn runs_the_calls_one_at_a_time_in_their_order_and_drops_a_cancelled_one() {
    let (sender, started) = worker(Duration::from_secs(30));
    let order = Arc::new(Mutex::new(Vec::new()));
    let mut answers = Vec::new();

    for (index, cancelled) in [(0, false), (1, true), (2, false)] {
        let order = Arc::clone(&order);
        let (queued, answer) = job(
            move || {
                order.lock().expect("no test thread panics holding it").push(index);
                thread::sleep(Duration::from_millis(50));
                CallToolResult::success(vec![ContentBlock::text(format!("call {index}"))])
            },
            cancelled,
        );

        sender.send(queued).expect("the worker takes calls");
        answers.push(answer);
    }

    drop(sender);
    started.join().expect("the worker ends when the queue closes");

    let said: Vec<Option<String>> = answers
        .into_iter()
        .map(|answer| answer.blocking_recv().ok().map(|answer| text(&answer).to_owned()))
        .collect();

    assert_eq!(said, [Some("call 0".to_owned()), None, Some("call 2".to_owned())]);
    assert_eq!(*order.lock().expect("no thread holds it"), [0, 2]);
}

#[test]
fn a_fault_in_a_call_is_its_answer_and_the_next_call_runs() {
    let (sender, started) = worker(Duration::from_secs(30));
    let (faulty, fault) = job(|| panic!("the reading broke"), false);
    let (next, answer) = job(|| CallToolResult::success(vec![ContentBlock::text("next")]), false);

    sender.send(faulty).expect("the worker takes calls");
    sender.send(next).expect("the worker takes calls");
    drop(sender);
    started.join().expect("the worker ends when the queue closes");

    let fault = fault.blocking_recv().expect("the faulty call is answered");

    assert_eq!(fault.is_error, Some(true));
    assert_eq!(
        text(&fault),
        "yak-analyzer: a fault in the analyzer itself, not in the project: the reading broke"
    );
    assert_eq!(
        text(&answer.blocking_recv().expect("the next call is answered")),
        "next"
    );
}

#[test]
fn a_call_over_its_time_is_answered_and_left_and_a_second_while_it_runs_ends_the_server() {
    let before = OVERRUNS.load(Ordering::SeqCst);
    let (sender, started) = worker(Duration::from_millis(100));
    let (slow, over) = job(
        || {
            thread::sleep(Duration::from_secs(2));
            CallToolResult::success(vec![ContentBlock::text("late")])
        },
        false,
    );
    let (quick, answer) = job(|| CallToolResult::success(vec![ContentBlock::text("quick")]), false);
    let (second, second_over) = job(
        || {
            thread::sleep(Duration::from_secs(2));
            CallToolResult::success(vec![ContentBlock::text("late too")])
        },
        false,
    );
    let begun = Instant::now();

    sender.send(slow).expect("the worker takes calls");
    sender.send(quick).expect("the worker takes calls");
    sender.send(second).expect("the worker takes calls");
    drop(sender);
    started.join().expect("the worker ends when the queue closes");

    let over = over.blocking_recv().expect("the slow call is answered");

    assert_eq!(over.is_error, Some(true));
    assert_eq!(text(&over), "yak-analyzer: over its time; narrow it");
    assert_eq!(
        text(&answer.blocking_recv().expect("the quick call is answered")),
        "quick"
    );
    assert_eq!(
        text(&second_over.blocking_recv().expect("the second slow call is answered")),
        "yak-analyzer: over its time; narrow it"
    );
    assert!(begun.elapsed() < Duration::from_secs(2), "{:?}", begun.elapsed());
    assert_eq!(OVERRUNS.load(Ordering::SeqCst), before + 1);
}

#[test]
fn a_call_still_waiting_when_the_server_ends_is_dropped() {
    let (sender, jobs) = mpsc::channel();
    let closing = AtomicBool::new(true);
    let (waiting, answer) = job(|| CallToolResult::success(vec![ContentBlock::text("ran")]), false);

    sender.send(waiting).expect("the queue is open");
    drop(sender);
    work(&jobs, Duration::from_secs(30), &closing, counted);

    assert!(answer.blocking_recv().is_err());
}
```

```rust edit path=tests/cli.test.rs
<<<<<<< find
#[test]
fn refuses_a_narrowing_option_a_command_does_not_take() {
    // A command that lists takes only its own options, each once, and a line number from one (MCP server
    // spec CLI-1 to CLI-3).
    let cases: [&[&str]; 9] = [
        &["audit", "--path"],
        &["audit", "--rule", "a", "--rule", "b"],
=======
#[test]
fn refuses_a_narrowing_option_a_command_does_not_take() {
    // A command that lists takes only its own options, each once, and a line number from one; `serve`
    // takes only its hand-off file (MCP server spec CLI-1 to CLI-3).
    let cases: [&[&str]; 12] = [
        &["audit", "--path"],
        &["audit", "--rule", "a", "--rule", "b"],
>>>>>>> replace
<<<<<<< find
        &["entry-points", "extra"],
        &["entry-points", "--all"],
    ];

=======
        &["entry-points", "extra"],
        &["entry-points", "--all"],
        &["serve", "extra"],
        &["serve", "--hand-off"],
        &["serve", "--hand-off", "a.json", "--hand-off", "b.json"],
    ];

>>>>>>> replace
<<<<<<< find
        assert!(error.contains(ACCEPTED), "{args:?}");
        assert!(
            error.contains("entry-points [--hand-off <file>] [--path <path>]"),
            "{error}"
        );
=======
        assert!(error.contains(ACCEPTED), "{args:?}");
        assert!(
            error.contains("entry-points [--hand-off <file>] [--path <path>], serve [--hand-off <file>]"),
            "{error}"
        );
>>>>>>> replace
```

```rust path=tests/serve.test.rs
//! Starts the built binary's `serve` on made-up projects, speaks MCP to it over its standard input and
//! output, and checks the handshake, the tools, the checkouts they answer about, how they are narrowed
//! and cut, and how the server refuses and ends (MCP server spec SRV-1 to SRV-10, CHK-1 to CHK-5, ANS-1
//! to ANS-5, TOOL-1 to TOOL-4, CLI-1, CLI-2).

#[expect(
    dead_code,
    reason = "the shared project helpers include running `graph` and reading a document's paths, which these tests do not need"
)]
#[path = "support/project.rs"]
mod project;

use std::fmt::Write as _;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, ExitStatus, Stdio};

use serde_json::{Value, json};

use project::{Project, notices, printed};

/// A server started in a project's checkout, and the lines it has written.
struct Session {
    /// The server.
    child: Child,
    /// Its standard input.
    input: ChildStdin,
    /// Its standard output, a line at a time.
    output: BufReader<ChildStdout>,
    /// The id of the next request.
    next: u64,
}

impl Session {
    /// Starts `serve` in the checkout, with the hand-off file given or with none, without the handshake.
    fn bare(project: &Project, hand_off: Option<&str>) -> Self {
        let mut binary = project.binary("serve");

        if let Some(file) = hand_off {
            binary.args(["--hand-off", file]);
        }

        let mut child = binary
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the binary starts");
        let input = child.stdin.take().expect("its standard input is piped");
        let output = BufReader::new(child.stdout.take().expect("its standard output is piped"));

        Self {
            child,
            input,
            output,
            next: 1,
        }
    }

    /// Starts `serve` in the checkout and makes the handshake, at the protocol version `2025-11-25`.
    fn start(project: &Project, hand_off: Option<&str>) -> Self {
        let mut session = Self::bare(project, hand_off);
        let answer = session.request(
            "initialize",
            &json!({
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": { "name": "test", "version": "1" }
            }),
        );

        assert_eq!(answer["result"]["protocolVersion"], json!("2025-11-25"), "{answer}");
        session.line(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }).to_string());
        session
    }

    /// Writes one line on the server's standard input.
    fn line(&mut self, text: &str) {
        writeln!(self.input, "{text}").expect("the server reads its standard input");
        self.input.flush().expect("the server reads its standard input");
    }

    /// Sends a request and returns the server's answer to it. Every line the server writes on standard
    /// output before it must be a JSON-RPC message (spec SRV-9).
    fn request(&mut self, method: &str, params: &Value) -> Value {
        let id = self.next;

        self.next += 1;
        self.line(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }).to_string());
        self.answer(id)
    }

    /// The server's answer to the request of the id given, past any other message it writes first.
    fn answer(&mut self, id: u64) -> Value {
        loop {
            let mut line = String::new();

            assert!(
                self.output.read_line(&mut line).expect("the server writes lines") > 0,
                "the server ended before it answered"
            );

            let message: Value = serde_json::from_str(&line).expect("every line on standard output is JSON");

            assert_eq!(message["jsonrpc"], json!("2.0"), "{line}");

            if message["id"] == json!(id) {
                return message;
            }
        }
    }

    /// Calls a tool and returns whether its answer is an error, and its one text item.
    fn call(&mut self, tool: &str, arguments: &Value) -> (bool, String) {
        let answer = self.request("tools/call", &json!({ "name": tool, "arguments": arguments }));
        let result = &answer["result"];
        let content = result["content"].as_array().expect("a tool result has content");

        assert_eq!(content.len(), 1, "{answer}");
        assert_eq!(content[0]["type"], json!("text"), "{answer}");

        (
            result["isError"] == json!(true),
            content[0]["text"].as_str().expect("a text item").to_owned(),
        )
    }

    /// Calls a tool that must answer, and returns its document, after checking that it is written
    /// compactly (spec ANS-1).
    fn document(&mut self, tool: &str, arguments: &Value) -> Value {
        let (refused, text) = self.call(tool, arguments);

        assert!(!refused, "{text}");
        assert!(!text.contains('\n'), "{text}");

        serde_json::from_str(&text).expect("a tool's text is one JSON document")
    }

    /// Calls a tool that must refuse, and returns its one line.
    fn refusal(&mut self, tool: &str, arguments: &Value) -> String {
        let (refused, text) = self.call(tool, arguments);

        assert!(refused, "{text}");
        assert_eq!(text.lines().count(), 1, "{text}");

        text
    }

    /// Closes the server's standard input and returns how it ended and what it wrote on standard error.
    fn end(mut self) -> (ExitStatus, String) {
        drop(self.input);

        let mut rest = String::new();

        while self.output.read_line(&mut rest).expect("the server writes lines") > 0 {}

        let ended = self.child.wait_with_output().expect("the server ends");

        (ended.status, String::from_utf8_lossy(&ended.stderr).into_owned())
    }
}

/// The checkout's top folder as git prints it, as an answer names it (spec CHK-4).
fn top(project: &Project) -> String {
    project.git(&["rev-parse", "--show-toplevel"]).trim().to_owned()
}

/// A path as text.
fn text(path: &Path) -> String {
    path.to_str().expect("the test's folder is valid UTF-8").to_owned()
}

/// A tool's document without the fields the server adds: its command's document (spec ANS-2).
fn command_s(mut document: Value) -> Value {
    if let Some(fields) = document.as_object_mut() {
        fields.remove("checkout");
        fields.remove("place");
        fields.remove("cut");
    }

    document
}

/// Two functions whose bodies are the same, in lines 1 to 7 and 9 to 15.
const COPIES: &str = r"export function first(items: number[]) {
  const total = items.length;
  if (total > 10) {
    return total * 2;
  }
  return total;
}

export function second(items: number[]) {
  const total = items.length;
  if (total > 10) {
    return total * 2;
  }
  return total;
}
";

/// A project of one package, its base the commit on `main` and the branch `branch` checked out, with a
/// new unused export on the branch beside one the base has, two copies of a body, and functions over
/// the cyclomatic limit the hand-off file gives; and that file's path.
fn made(name: &str) -> (Project, String) {
    let project = Project::new(name);

    project
        .write("package.json", r#"{ "name": "app", "main": "./src/index.ts" }"#)
        .write(
            "src/index.ts",
            "import { a } from './a';\nimport { first, second } from './b';\na(first, second);\n",
        )
        .write(
            "src/a.ts",
            "export const a = (..._: unknown[]): void => {};\nexport const old = 1;\n",
        )
        .write("src/b.ts", COPIES)
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project
        .write(
            "src/a.ts",
            "export const a = (..._: unknown[]): void => {};\nexport const old = 1;\nexport const fresh = 2;\n",
        )
        .commit();

    let hand_off = project.hand_off(
        &project.root,
        &["."],
        json!([{
            "name": "typescript",
            "interfaceVersion": 1,
            "pack": {},
            "project": { "cyclomaticLimit": 1, "duplicationMinimum": 20 }
        }]),
    );

    (project, hand_off)
}

#[test]
fn answers_the_handshake_and_lists_four_read_only_tools_without_reading_anything() {
    // The hand-off file is not there: the server starts and lists its tools without reading it (spec
    // SRV-5).
    let project = Project::new("serve-handshake");
    let mut session = Session::bare(&project, Some(&text(&project.home.join("missing.json"))));
    let answer = session.request(
        "initialize",
        &json!({ "protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": { "name": "test", "version": "1" } }),
    );
    let result = &answer["result"];

    assert_eq!(result["serverInfo"]["name"], json!("yak-analyzer"));
    assert_eq!(result["serverInfo"]["version"], json!(env!("CARGO_PKG_VERSION")));
    assert_eq!(
        result["capabilities"]
            .as_object()
            .map(|fields| fields.keys().collect::<Vec<_>>()),
        Some(vec![&"tools".to_owned()])
    );

    session.line(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }).to_string());

    let listed = session.request("tools/list", &json!({}));
    let tools = listed["result"]["tools"].as_array().expect("a list of tools");
    let names: Vec<&str> = tools
        .iter()
        .map(|tool| tool["name"].as_str().expect("a name"))
        .collect();

    assert_eq!(names, ["audit", "complexity", "duplicates", "entry_points"]);

    for tool in tools {
        assert_eq!(tool["annotations"]["readOnlyHint"], json!(true), "{tool}");
        assert_eq!(
            tool["inputSchema"]["properties"]["checkout"]["type"],
            json!("string"),
            "{tool}"
        );
        assert!(tool.get("outputSchema").is_none(), "{tool}");
    }

    let refused = session.refusal("complexity", &json!({}));

    assert!(refused.starts_with("yak-analyzer: the hand-off file "), "{refused}");

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn goes_on_past_a_line_that_is_not_a_message_and_refuses_a_tool_it_does_not_offer() {
    let (project, hand_off) = made("serve-lines");
    let mut session = Session::start(&project, Some(&hand_off));

    // A line that is not JSON, and one that is JSON but not a message, leave the server taking the next
    // one (spec SRV-2).
    session.line("this is not JSON");
    session.line(r#"{"hello":"world"}"#);

    let document = session.document("entry_points", &json!({}));

    assert_eq!(document["entries"][0]["path"], json!("src/index.ts"));

    let unknown = session.request("tools/call", &json!({ "name": "explain_everything", "arguments": {} }));

    assert_eq!(unknown["error"]["code"], json!(-32602), "{unknown}");

    // An argument of the wrong kind, and one the tool does not take, are refused, naming the argument
    // and what the tool takes (spec ANS-4).
    let wrong = session.refusal("complexity", &json!({ "all": "yes" }));

    assert!(
        wrong.contains("`all`") && wrong.contains("`path` (a string)"),
        "{wrong}"
    );

    let unknown_argument = session.refusal("entry_points", &json!({ "rule": "unused-file" }));

    assert!(unknown_argument.contains("`rule`"), "{unknown_argument}");

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn answers_a_request_of_the_newest_protocol_that_carries_its_version_in_place_of_a_handshake() {
    let (project, hand_off) = made("serve-newest");
    let mut session = Session::bare(&project, Some(&hand_off));
    let answer = session.request(
        "tools/call",
        &json!({
            "_meta": {
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientCapabilities": {}
            },
            "name": "entry_points",
            "arguments": {}
        }),
    );

    assert_eq!(answer["result"]["isError"], json!(false), "{answer}");

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn each_tool_answers_its_command_s_document_narrowed_with_its_checkout_and_place() {
    let (project, hand_off) = made("serve-tools");
    let mut session = Session::start(&project, Some(&hand_off));

    let complexity = session.document("complexity", &json!({ "path": "src/b.ts" }));

    assert_eq!(complexity["checkout"], json!(top(&project)));
    assert_eq!(complexity["place"], json!("."));
    assert_eq!(complexity["cut"], Value::Null);
    assert!(
        complexity["functions"]
            .as_array()
            .is_some_and(|functions| functions.len() == 2 && functions.iter().all(|f| f["path"] == json!("src/b.ts"))),
        "{complexity}"
    );
    // The command prints the same document, with the same narrowing (spec CLI-1, CLI-2).
    assert_eq!(
        command_s(complexity),
        printed(&project.start("complexity", |binary| {
            binary.args(["--hand-off", &hand_off, "--path", "src/b.ts"]);
        }))
    );

    let duplicates = session.document(
        "duplicates",
        &json!({ "path": "src/b.ts", "startLine": 9, "endLine": 10 }),
    );

    assert_eq!(duplicates["groups"].as_array().map(Vec::len), Some(1), "{duplicates}");
    assert_eq!(
        command_s(duplicates),
        printed(&project.start("duplication", |binary| {
            binary.args([
                "--hand-off",
                &hand_off,
                "--path",
                "src/b.ts",
                "--start-line",
                "9",
                "--end-line",
                "10",
            ]);
        }))
    );

    let outside = session.document("duplicates", &json!({ "path": "src/b.ts", "startLine": 16 }));

    assert_eq!(outside["groups"], json!([]));

    let entries = session.document("entry_points", &json!({ "path": "src" }));

    assert_eq!(entries["entries"].as_array().map(Vec::len), Some(1), "{entries}");
    assert_eq!(entries["entryFaults"], json!([]));
    assert_eq!(
        command_s(entries),
        printed(&project.start("entry-points", |binary| {
            binary.args(["--hand-off", &hand_off, "--path", "src"]);
        }))
    );
    assert_eq!(
        session.document("entry_points", &json!({ "path": "lib" }))["entries"],
        json!([])
    );

    // A path that leaves the root, or holds a `\`, and a range of lines with no file or in a folder, are
    // refused (spec CHK-5, TOOL-3).
    for (tool, arguments, said) in [
        ("complexity", json!({ "path": "../elsewhere" }), "leaves the root"),
        ("complexity", json!({ "path": "src\\b.ts" }), "leaves the root"),
        ("duplicates", json!({ "startLine": 3 }), "needs the file"),
        ("duplicates", json!({ "path": "src", "endLine": 3 }), "is a folder"),
    ] {
        let refused = session.refusal(tool, &arguments);

        assert!(refused.contains(said), "{arguments}: {refused}");
    }

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn audit_compares_with_the_base_it_is_given_yak_states_or_the_merge_base_and_puts_new_findings_first() {
    let (project, hand_off) = made("serve-audit");
    let main = project.git(&["rev-parse", "main"]).trim().to_owned();
    let mut session = Session::start(&project, Some(&hand_off));

    let given = session.document("audit", &json!({ "base": "main", "rule": "unused-export" }));

    assert_eq!(given["base"], json!({ "commit": main, "from": "argument" }));
    assert_eq!(given["checkout"], json!(top(&project)));

    let results = given["report"]["runs"][0]["results"]
        .as_array()
        .expect("a list of results");
    let marked: Vec<(&str, &str)> = results
        .iter()
        .map(|result| {
            (
                result["ruleId"].as_str().expect("a rule"),
                result["baselineState"].as_str().expect("a state"),
            )
        })
        .collect();

    assert_eq!(marked, [("unused-export", "new"), ("unused-export", "unchanged")]);

    // The command prints the report with the same narrowing, new and unchanged in its own order (spec
    // CLI-2).
    let command = printed(&project.start("audit", |binary| {
        binary.args(["--hand-off", &hand_off, "--base", "main", "--rule", "unused-export"]);
    }));

    assert_eq!(command["runs"][0]["results"].as_array().map(Vec::len), Some(2));

    let narrowed = session.document("audit", &json!({ "base": "main", "path": "src/a.ts" }));
    let uris: Vec<&str> = narrowed["report"]["runs"][0]["results"]
        .as_array()
        .expect("a list of results")
        .iter()
        .map(|result| {
            result["locations"][0]["physicalLocation"]["artifactLocation"]["uri"]
                .as_str()
                .expect("a file")
        })
        .collect();

    assert_eq!(uris, ["src/a.ts", "src/a.ts"]);

    // With no base and no origin/HEAD, the call asks for one; with origin/HEAD, it takes the merge base
    // (spec TOOL-1).
    let asked = session.refusal("audit", &json!({}));

    assert!(asked.contains("`base`"), "{asked}");

    project.git(&["update-ref", "refs/remotes/origin/main", "main"]);
    project.git(&["symbolic-ref", "refs/remotes/origin/HEAD", "refs/remotes/origin/main"]);

    assert_eq!(
        session.document("audit", &json!({}))["base"],
        json!({ "commit": main, "from": "merge-base" })
    );

    // A base the hand-off file states wins over the merge base, and the file is read afresh at each call
    // (spec SRV-7).
    let mut stated: Value =
        serde_json::from_str(&fs::read_to_string(&hand_off).expect("the file is there")).expect("the file is JSON");

    stated["base"] = json!(main);
    fs::write(&hand_off, stated.to_string()).expect("the file can be written");

    assert_eq!(
        session.document("audit", &json!({}))["base"],
        json!({ "commit": main, "from": "hand-off" })
    );

    let refused = session.refusal("audit", &json!({ "base": "--output=written.txt" }));

    assert!(refused.contains("name the commit another way"), "{refused}");

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn answers_about_another_checkout_of_the_repository_and_refuses_a_folder_that_is_not_one() {
    let (project, hand_off) = made("serve-checkouts");
    let linked = project.home.join("linked");

    project.git(&["worktree", "add", "--quiet", "-b", "linked", &text(&linked)]);

    let linked_top = String::from_utf8_lossy(
        &std::process::Command::new("git")
            .args(["rev-parse", "--show-toplevel"])
            .current_dir(&linked)
            .output()
            .expect("git starts")
            .stdout,
    )
    .trim()
    .to_owned();
    let mut session = Session::start(&project, Some(&hand_off));

    // With no hand-off file of its own, the checkout is read with the server's declarations, with a
    // notice (spec CHK-3).
    let borrowed = session.document("complexity", &json!({ "checkout": text(&linked) }));

    assert_eq!(borrowed["checkout"], json!(linked_top));
    assert_eq!(borrowed["place"], json!("."));
    assert!(notices(&borrowed).contains(&"no-hand-off-for-checkout"), "{borrowed}");
    assert_eq!(borrowed["functions"].as_array().map(Vec::len), Some(2), "{borrowed}");

    // With its own file in the siblings folder, it is read with that file's declarations: here no limit,
    // so no function is over one.
    let siblings = project.home.join("hand-off");
    let own = json!({
        "formatVersion": 1,
        "root": text(&linked),
        "detection": { "folders": ["."], "truncated": false },
        "stacks": [],
        "siblings": text(&siblings),
    });

    fs::write(siblings.join("linked.json"), own.to_string()).expect("the file can be written");
    fs::write(siblings.join("store.json"), r#"{ "formatVersion": 2 }"#).expect("the file can be written");
    fs::write(siblings.join("broken.json"), "not JSON").expect("the file can be written");

    let read = session.document("complexity", &json!({ "checkout": text(&linked) }));

    assert!(!notices(&read).contains(&"no-hand-off-for-checkout"), "{read}");
    assert_eq!(read["functions"], json!([]));

    // Two files for one checkout are refused, naming them.
    fs::write(siblings.join("linked-again.json"), own.to_string()).expect("the file can be written");

    let twice = session.refusal("complexity", &json!({ "checkout": text(&linked) }));

    assert!(
        twice.contains("more than one hand-off file") && twice.contains("linked-again.json"),
        "{twice}"
    );

    // A folder that is not one of the repository's checkouts is refused, listing those git names (spec
    // CHK-2).
    let elsewhere = session.refusal("complexity", &json!({ "checkout": text(&project.home) }));

    assert!(
        elsewhere.contains("is not one of this repository's checkouts"),
        "{elsewhere}"
    );
    assert!(elsewhere.contains(&linked_top), "{elsewhere}");

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn a_root_belongs_to_the_checkout_that_holds_it_most_closely() {
    let (project, made_for_main) = made("serve-nested");
    let nested = project.root.join(".worktrees").join("nested");
    let linked = project.home.join("linked");
    let siblings = project.home.join("hand-off");

    project.write(".gitignore", ".worktrees/\n").commit();
    project.git(&["worktree", "add", "--quiet", "-b", "nested", &text(&nested)]);
    project.git(&["worktree", "add", "--quiet", "-b", "linked", &text(&linked)]);
    fs::remove_file(&made_for_main).expect("the main checkout's file is there");

    let written = |name: &str, root: &Path| {
        let file = siblings.join(name);
        let document = json!({
            "formatVersion": 1,
            "root": text(root),
            "detection": { "folders": ["."], "truncated": false },
            "stacks": [],
            "siblings": text(&siblings),
        });

        fs::write(&file, document.to_string()).expect("the file can be written");
        text(&file)
    };
    let own = written("linked.json", &linked);

    written("nested.json", &nested);

    // The server runs in `linked`. The file whose root is in `nested` lies inside the main checkout too,
    // but belongs to `nested`, which holds it more closely: the main checkout has no file of its own
    // (spec CHK-3).
    let mut session = Session::start(&project, Some(&own));
    let main = session.document("entry_points", &json!({ "checkout": text(&project.root) }));

    assert_eq!(main["checkout"], json!(top(&project)));
    assert!(notices(&main).contains(&"no-hand-off-for-checkout"), "{main}");

    let inner = session.document("entry_points", &json!({ "checkout": text(&nested) }));

    assert!(!notices(&inner).contains(&"no-hand-off-for-checkout"), "{inner}");

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn a_long_answer_is_cut_under_its_limit_and_says_what_it_left_out_and_how_to_narrow_it() {
    let project = Project::new("serve-cut");
    let functions = (0..600).fold(String::new(), |mut written, index| {
        let _ = writeln!(
            written,
            "export function f{index}(a: boolean) {{ if (a) {{ return 1; }} return 0; }}"
        );

        written
    });

    project
        .write("package.json", r#"{ "name": "app", "main": "./src/index.ts" }"#)
        .write("src/index.ts", &functions);

    let hand_off = project.hand_off(
        &project.root,
        &["."],
        json!([{ "name": "typescript", "interfaceVersion": 1, "pack": {}, "project": { "cyclomaticLimit": 1 } }]),
    );
    let mut session = Session::start(&project, Some(&hand_off));
    let (refused, text) = session.call("complexity", &json!({}));

    assert!(!refused, "{text}");
    assert!(text.len() <= 60_000, "{}", text.len());

    let document: Value = serde_json::from_str(&text).expect("a tool's text is one JSON document");
    let kept = document["functions"].as_array().map_or(0, Vec::len);

    assert!(kept > 0 && kept < 500, "{kept}");
    assert_eq!(document["cut"]["left"]["functions"], json!(600 - kept));
    assert_eq!(
        document["cut"]["narrow"],
        json!("narrow it with `path`, or leave out `all`")
    );
    // The command never cuts (spec ANS-3).
    assert_eq!(
        printed(&project.start("complexity", |binary| {
            binary.args(["--hand-off", &hand_off]);
        }))["functions"]
            .as_array()
            .map(Vec::len),
        Some(600)
    );

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}
```

```rust edit path=tests/support/project.rs
<<<<<<< find
    }

    /// Runs a command of the binary in the checkout, after the change the test asks for, and returns
    /// how it ended.
    pub fn start(&self, command: &str, change: impl FnOnce(&mut Command)) -> Output {
        let mut binary = Command::new(env!("CARGO_BIN_EXE_yak-analyzer"));

        binary.arg(command).current_dir(&self.root);
        alone(&mut binary);
        change(&mut binary);

=======
    }

    /// A command of the binary, to run in the checkout with the machine's and the user's git settings
    /// shut out.
    pub fn binary(&self, command: &str) -> Command {
        let mut binary = Command::new(env!("CARGO_BIN_EXE_yak-analyzer"));

        binary.arg(command).current_dir(&self.root);
        alone(&mut binary);

        binary
    }

    /// Runs a command of the binary in the checkout, after the change the test asks for, and returns
    /// how it ended.
    pub fn start(&self, command: &str, change: impl FnOnce(&mut Command)) -> Output {
        let mut binary = self.binary(command);

        change(&mut binary);

>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
cargo test --release --locked --bins --test serve --test cli
```

Expected: FAIL: cargo has no test target `serve` until `Cargo.toml` lists it.

- [ ] **Step 3: Write the code**

The dependencies and the test target, with the lock file's new entries; the hand-off file's two fields;
git's three questions; `serve` on the command line; and the server:

```toml edit path=Cargo.lock
<<<<<<< find
dependencies = [
 "cfg-if",
 "getrandom",
 "once_cell",
 "serde",
=======
dependencies = [
 "cfg-if",
 "getrandom 0.3.4",
 "once_cell",
 "serde",
>>>>>>> replace
<<<<<<< find

[[package]]
name = "castaway"
version = "0.2.4"
=======

[[package]]
name = "bytes"
version = "1.12.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "776dfebd015e2d8732c684a2c71003674ccb49457b539b9e82151ba38e96dd7c"

[[package]]
name = "castaway"
version = "0.2.4"
>>>>>>> replace
<<<<<<< find
 "static_assertions",
 "zmij",
]

[[package]]
=======
 "static_assertions",
 "zmij",
]

[[package]]
name = "const-oid"
version = "0.10.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "be95d4a884358a21a199689323c29e9256b4a1b315e22f183d155422041d3a9a"

[[package]]
>>>>>>> replace
<<<<<<< find
dependencies = [
 "block-buffer",
 "crypto-common",
]
=======
dependencies = [
 "block-buffer",
 "const-oid",
 "crypto-common",
]
>>>>>>> replace
<<<<<<< find
checksum = "c6232dd377dcc64799954cbd3a9bb882e9cdc1308ccd87b1c098f1fb2eaf82a8"
dependencies = [
 "proc-macro2",
 "quote",
 "syn 3.0.10",
]

[[package]]
=======
checksum = "c6232dd377dcc64799954cbd3a9bb882e9cdc1308ccd87b1c098f1fb2eaf82a8"
dependencies = [
 "proc-macro2",
 "quote",
 "syn 3.0.10",
]

[[package]]
name = "dyn-clone"
version = "1.0.20"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d0881ea181b1df73ff77ffaaf9c7544ecc11e82fba9b5f27b262a3c73a332555"

[[package]]
>>>>>>> replace
<<<<<<< find

[[package]]
name = "getrandom"
version = "0.3.4"
=======

[[package]]
name = "futures"
version = "0.3.34"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9a31d2a3fbaaeb2af2368bbdd904aa8e812d3c04a1ee10d3171f52d556e5d0a3"
dependencies = [
 "futures-channel",
 "futures-core",
 "futures-executor",
 "futures-io",
 "futures-sink",
 "futures-task",
 "futures-util",
]

[[package]]
name = "futures-channel"
version = "0.3.34"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b1f9e3d69d39e4862ffed03ed071a76f9a13ba1d9109d355b0f0aa6b15e393c4"
dependencies = [
 "futures-core",
 "futures-sink",
]

[[package]]
name = "futures-core"
version = "0.3.34"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "92d699e522242e69e3003b94ecc1f960f3a5e015aa7c5d7486e65ad01dd94f5e"

[[package]]
name = "futures-executor"
version = "0.3.34"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "031b47cf1a3c6cc8bc2fc76cd437f521619387907d469316e7c0bc278f1f5432"
dependencies = [
 "futures-core",
 "futures-task",
 "futures-util",
]

[[package]]
name = "futures-io"
version = "0.3.34"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "53c0fa8157de1303bfffdaa1cc2a673bfffb60102f76b0ef4441659124373fed"

[[package]]
name = "futures-macro"
version = "0.3.34"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9fb9654ba8355388abeb8dcb4fc62f511300867002afc858860463bdd9fe0c44"
dependencies = [
 "proc-macro2",
 "quote",
 "syn 3.0.10",
]

[[package]]
name = "futures-sink"
version = "0.3.34"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "1944426bf7d03f1d14f708785e4b33efd750b36d48a157b836b3efc15ede8e1d"

[[package]]
name = "futures-task"
version = "0.3.34"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cd417de3d1d015fc3bfd2b1ea46dfc7bab72ef86f1cc7cc9c78e728b34a6d1fd"

[[package]]
name = "futures-util"
version = "0.3.34"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "0d50a92467f8ba5dd6e3ee5d4bd04d73ab2e4e1c44474a0674821dfce14b79bc"
dependencies = [
 "futures-channel",
 "futures-core",
 "futures-io",
 "futures-macro",
 "futures-sink",
 "futures-task",
 "memchr",
 "pin-project-lite",
 "slab",
]

[[package]]
name = "getrandom"
version = "0.3.4"
>>>>>>> replace
<<<<<<< find
 "js-sys",
 "libc",
 "r-efi",
 "wasip2",
 "wasm-bindgen",
]

=======
 "js-sys",
 "libc",
 "r-efi 5.3.0",
 "wasip2",
 "wasm-bindgen",
]

[[package]]
name = "getrandom"
version = "0.4.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5f75376cdd048a779756122d303fbc591883b726d51683b0d6f681990d188f3f"
dependencies = [
 "cfg-if",
 "libc",
 "r-efi 7.2.0",
]

>>>>>>> replace
<<<<<<< find

[[package]]
name = "js-sys"
version = "0.3.107"
=======

[[package]]
name = "jiff"
version = "1.1.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9d5393684dfd5427b4d4082e58d89fcbf1d7ed781ccb099fa4abd2274a77c2ec"
dependencies = [
 "jiff-core",
 "jiff-static",
 "log",
 "portable-atomic",
 "portable-atomic-util",
 "serde_core",
]

[[package]]
name = "jiff-core"
version = "1.1.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b1f918f02a7e79250969f68b51dd20caaf737427f9d48d66067690338cbce62c"
dependencies = [
 "log",
]

[[package]]
name = "jiff-static"
version = "1.1.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b59343d353d716f83000dd6cb7aad197cdb44001e4ada78d71f93d4e57bb851b"
dependencies = [
 "jiff-core",
 "proc-macro2",
 "quote",
 "syn 3.0.10",
]

[[package]]
name = "js-sys"
version = "0.3.107"
>>>>>>> replace
<<<<<<< find
dependencies = [
 "cfg-if",
 "wasm-bindgen",
]
=======
dependencies = [
 "cfg-if",
 "futures-util",
 "wasm-bindgen",
]
>>>>>>> replace
<<<<<<< find
 "fancy-regex",
 "fraction",
 "getrandom",
 "itoa",
 "jsonschema-regex",
=======
 "fancy-regex",
 "fraction",
 "getrandom 0.3.4",
 "itoa",
 "jsonschema-regex",
>>>>>>> replace
<<<<<<< find
 "bytecount",
 "fraction",
 "getrandom",
 "memchr",
 "num-cmp",
=======
 "bytecount",
 "fraction",
 "getrandom 0.3.4",
 "memchr",
 "num-cmp",
>>>>>>> replace
<<<<<<< find

[[package]]
name = "memchr"
version = "2.8.3"
=======

[[package]]
name = "log"
version = "0.4.35"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5d15f86d12da44cd8d4ec3c73984537eb7f4cadcb9776a575a0a8a05ca11005c"

[[package]]
name = "memchr"
version = "2.8.3"
>>>>>>> replace
<<<<<<< find
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "c2a86d3146ed3995b5913c414f6664344b9617457320782e64f0bb44afd49d74"

[[package]]
=======
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "c2a86d3146ed3995b5913c414f6664344b9617457320782e64f0bb44afd49d74"

[[package]]
name = "mio"
version = "1.2.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "2cdc282e00476816b4c0672d24e3cbf09caf9fef4916d8910fd9ffcefaebdc0b"
dependencies = [
 "libc",
 "wasi",
 "windows-sys",
]

[[package]]
>>>>>>> replace
<<<<<<< find

[[package]]
name = "percent-encoding"
version = "2.3.2"
=======

[[package]]
name = "pastey"
version = "0.2.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "2ee67f1008b1ba2321834326597b8e186293b049a023cdef258527550b9935b4"

[[package]]
name = "percent-encoding"
version = "2.3.2"
>>>>>>> replace
<<<<<<< find

[[package]]
name = "potential_utf"
version = "0.1.6"
=======

[[package]]
name = "portable-atomic"
version = "1.15.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "05c8b63e8d9609db387f0324918f81d68fe27748f084ef092fb35954d0539a85"

[[package]]
name = "portable-atomic-util"
version = "0.2.8"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "10ab3eb7f3becc3a1cbc4f2c6f20267996cfc1a6467a873763411b136a122715"
dependencies = [
 "portable-atomic",
]

[[package]]
name = "potential_utf"
version = "0.1.6"
>>>>>>> replace
<<<<<<< find
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "69cdb34c158ceb288df11e18b4bd39de994f6657d83847bdffdbd7f346754b0f"

[[package]]
=======
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "69cdb34c158ceb288df11e18b4bd39de994f6657d83847bdffdbd7f346754b0f"

[[package]]
name = "r-efi"
version = "7.2.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "985ede7b27e96936c369ba18787c9178af0ef38d130792fc88e936242a7071c4"

[[package]]
>>>>>>> replace
<<<<<<< find
 "ahash",
 "fluent-uri",
 "getrandom",
 "hashbrown 0.17.1",
 "itoa",
=======
 "ahash",
 "fluent-uri",
 "getrandom 0.3.4",
 "hashbrown 0.17.1",
 "itoa",
>>>>>>> replace
<<<<<<< find
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d902046e6a28a1e4c3cab97258a0ce11e994903f01c2d97a9447a0b3df85f4f6"

[[package]]
=======
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d902046e6a28a1e4c3cab97258a0ce11e994903f01c2d97a9447a0b3df85f4f6"

[[package]]
name = "rmcp"
version = "3.13.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3649431065fbd379791432dfdf5568c27223f07b1ee12f3f911242c8766f2fe7"
dependencies = [
 "futures",
 "indexmap",
 "jiff",
 "libc",
 "pastey",
 "percent-encoding",
 "pin-project-lite",
 "schemars",
 "serde",
 "serde_json",
 "sha2",
 "thiserror",
 "tokio",
 "tokio-util",
 "tracing",
 "unicode-general-category",
 "unicode-normalization",
 "uuid",
]

[[package]]
>>>>>>> replace
<<<<<<< find
dependencies = [
 "winapi-util",
]

=======
dependencies = [
 "winapi-util",
]

[[package]]
name = "schemars"
version = "1.2.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ab508826f74a77ca9d5aba6ff19b522583ee3eaf28a19384ff3d0e5835fadf6e"
dependencies = [
 "dyn-clone",
 "ref-cast",
 "schemars_derive",
 "serde",
 "serde_json",
]

[[package]]
name = "schemars_derive"
version = "1.2.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e1c3a92094fa7d61aa124645844facb6b554dfc797136d0f5fd1f890e2bffc69"
dependencies = [
 "proc-macro2",
 "quote",
 "serde_derive_internals",
 "syn 3.0.10",
]

>>>>>>> replace
<<<<<<< find
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e7a5d71263a5a7d47b41f6b3f06ba276f10cc18b0931f1799f710578e2309348"
dependencies = [
 "proc-macro2",
=======
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e7a5d71263a5a7d47b41f6b3f06ba276f10cc18b0931f1799f710578e2309348"
dependencies = [
 "proc-macro2",
 "quote",
 "syn 3.0.10",
]

[[package]]
name = "serde_derive_internals"
version = "0.30.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f852137cce035d6a4df67ccce505ff6b3e9fd3a10e3e52b24dc71e650bb1a9bd"
dependencies = [
 "proc-macro2",
>>>>>>> replace
<<<<<<< find

[[package]]
name = "smallvec"
version = "1.16.5"
=======

[[package]]
name = "slab"
version = "0.4.12"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "0c790de23124f9ab44544d7ac05d60440adc586479ce501c1d6d7da3cd8c9cf5"

[[package]]
name = "smallvec"
version = "1.16.5"
>>>>>>> replace
<<<<<<< find
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e8e2fb0f499abb4d162f2bedad68f5ef91a1682b5a03596ddb67efd37768d100"

[[package]]
=======
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e8e2fb0f499abb4d162f2bedad68f5ef91a1682b5a03596ddb67efd37768d100"

[[package]]
name = "socket2"
version = "0.6.7"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6c82ecb6d3ec0fdcb95f7888314ae961077031c05fb6977ed0f27dab5433f17b"
dependencies = [
 "libc",
 "windows-sys",
]

[[package]]
>>>>>>> replace
<<<<<<< find

[[package]]
name = "tracing"
version = "0.1.44"
=======

[[package]]
name = "tinyvec"
version = "1.13.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "fd3ca314f692efd6c868f8408f53fe444634a845f96c028b97d35f6a1f79f0ee"

[[package]]
name = "tokio"
version = "1.54.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f7702d3d4e86c25d85d951165f46c3ca888d603a63ed730268bec62f60d67312"
dependencies = [
 "bytes",
 "libc",
 "mio",
 "pin-project-lite",
 "socket2",
 "tokio-macros",
 "windows-sys",
]

[[package]]
name = "tokio-macros"
version = "2.7.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "78773a2a397f451582ce068015985c33193cf6dea8b74d2a639fe457b2f07b0e"
dependencies = [
 "proc-macro2",
 "quote",
 "syn 3.0.10",
]

[[package]]
name = "tokio-util"
version = "0.7.20"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e464cf451ba96ebfc6f9b6542f17ee8b8956e33f1e40d9690624e59d7a7f8a4b"
dependencies = [
 "bytes",
 "futures-core",
 "futures-sink",
 "libc",
 "pin-project-lite",
 "tokio",
]

[[package]]
name = "tracing"
version = "0.1.44"
>>>>>>> replace
<<<<<<< find

[[package]]
name = "unicode-segmentation"
version = "1.13.3"
=======

[[package]]
name = "unicode-normalization"
version = "0.1.26"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "75cd3fb03d5288b3ba9a1ee103ac7e9cbb59f0b03d64f8ddfcc04dd42758a85d"
dependencies = [
 "tinyvec",
]

[[package]]
name = "unicode-segmentation"
version = "1.13.3"
>>>>>>> replace
<<<<<<< find
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3a3b425286980a367278453f3b6d28cdcb134b574e5a35824a6ff5eebad50bb6"

[[package]]
=======
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3a3b425286980a367278453f3b6d28cdcb134b574e5a35824a6ff5eebad50bb6"

[[package]]
name = "uuid"
version = "1.29.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3c14b15dffa2f4bd712103e857140aa04a4f2ff6e955c77d7eb8e53ee02a3b64"
dependencies = [
 "getrandom 0.4.4",
 "js-sys",
 "wasm-bindgen",
]

[[package]]
>>>>>>> replace
<<<<<<< find
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5c3082ca00d5a5ef149bb8b555a72ae84c9c59f7250f013ac822ac2e49b19c64"

[[package]]
=======
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5c3082ca00d5a5ef149bb8b555a72ae84c9c59f7250f013ac822ac2e49b19c64"

[[package]]
name = "wasi"
version = "0.11.1+wasi-snapshot-preview1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ccf3ec651a847eb01de73ccad15eb7d99f80485de043efb2f370cd654f4ea44b"

[[package]]
>>>>>>> replace
<<<<<<< find
 "oxc_span",
 "regex",
 "same-file",
 "serde_json",
 "sha2",
 "yaml-rust2",
]
=======
 "oxc_span",
 "regex",
 "rmcp",
 "same-file",
 "serde_json",
 "sha2",
 "tokio",
 "yaml-rust2",
]
>>>>>>> replace
```

```toml edit path=Cargo.toml
<<<<<<< find
path = "tests/markup-base.rs"

[dependencies]
# Parse scripts into syntax trees, walk them, and tie each reference to the binding it names
=======
path = "tests/markup-base.rs"

[[test]]
name = "serve"
path = "tests/serve.test.rs"

[dependencies]
# Parse scripts into syntax trees, walk them, and tie each reference to the binding it names
>>>>>>> replace
<<<<<<< find
# Reads the workspace's list that pnpm keeps, which is YAML (spec PACK-3).
yaml-rust2 = { version = "=0.13.2", default-features = false }

[dev-dependencies]
=======
# Reads the workspace's list that pnpm keeps, which is YAML (spec PACK-3).
yaml-rust2 = { version = "=0.13.2", default-features = false }
# Speaks MCP over standard input and output for `serve`: the handshake, the protocol's versions, its
# requests and errors (MCP server spec SRV-2, SRV-4). Moved only in a pull request of its own (SRV-4a).
rmcp = { version = "=3.13.0", default-features = false, features = ["server", "transport-io"] }
# Runs rmcp's side of `serve` on one thread, with the timers rmcp sets, and carries each call's answer
# back from the thread that reads (MCP server spec SRV-4); each reading still runs on a thread of its own.
tokio = { version = "=1.54.2", default-features = false, features = ["rt", "sync", "time"] }

[dev-dependencies]
>>>>>>> replace
```

```rust edit path=src/cli.rs
<<<<<<< find
//! The command line: what the binary was asked to do (spec RUN-1, RUN-2; dead-code spec CMD-1, CMD-2;
//! yak-graph spec CMD-1, CMD-2; MCP server spec CLI-1 to CLI-3).

use std::ffi::OsString;
=======
//! The command line: what the binary was asked to do (spec RUN-1, RUN-2; dead-code spec CMD-1, CMD-2;
//! yak-graph spec CMD-1, CMD-2; MCP server spec SRV-1, CLI-1 to CLI-3).

use std::ffi::OsString;
>>>>>>> replace
<<<<<<< find
const ENTRY_POINTS_COMMAND: &str = "entry-points";

/// The option of `audit` that names the rule whose findings it prints (MCP server spec CLI-2).
const RULE_OPTION: &str = "--rule";
=======
const ENTRY_POINTS_COMMAND: &str = "entry-points";

/// The command that starts the MCP server (MCP server spec SRV-1).
const SERVE_COMMAND: &str = "serve";

/// The option of `audit` that names the rule whose findings it prints (MCP server spec CLI-2).
const RULE_OPTION: &str = "--rule";
>>>>>>> replace
<<<<<<< find
                        [--all] [--path <path>], duplication [--hand-off <file>] [--all] [--path <path>] \
                        [--start-line <line>] [--end-line <line>], entry-points [--hand-off <file>] \
                        [--path <path>], impact --hand-off <file> --project <id> \
                        --path <path> [--symbol <name>] [--json], and links --hand-off <file>";

=======
                        [--all] [--path <path>], duplication [--hand-off <file>] [--all] [--path <path>] \
                        [--start-line <line>] [--end-line <line>], entry-points [--hand-off <file>] \
                        [--path <path>], serve [--hand-off <file>], impact --hand-off <file> --project <id> \
                        --path <path> [--symbol <name>] [--json], and links --hand-off <file>";

>>>>>>> replace
<<<<<<< find
    /// folder (MCP server spec CLI-1).
    EntryPoints { hand_off: Option<PathBuf>, narrow: Narrow },
    /// Read the store a hand-off file describes and print what changing a project's file, or a symbol
    /// in it, affects: as text, or with `json` as one JSON document (yak-graph spec CMD-1).
=======
    /// folder (MCP server spec CLI-1).
    EntryPoints { hand_off: Option<PathBuf>, narrow: Narrow },
    /// Start the MCP server, with a hand-off file or without one (MCP server spec SRV-1).
    Serve { hand_off: Option<PathBuf> },
    /// Read the store a hand-off file describes and print what changing a project's file, or a symbol
    /// in it, affects: as text, or with `json` as one JSON document (yak-graph spec CMD-1).
>>>>>>> replace
<<<<<<< find
            hand_off: listed.hand_off,
            narrow: listed.narrow,
        }),
        [IMPACT_COMMAND, ..] => impact(args),
=======
            hand_off: listed.hand_off,
            narrow: listed.narrow,
        }),
        [SERVE_COMMAND] => Ok(Command::Serve { hand_off: None }),
        [SERVE_COMMAND, HAND_OFF_OPTION, _] => Ok(Command::Serve {
            hand_off: Some(PathBuf::from(&args[2])),
        }),
        [IMPACT_COMMAND, ..] => impact(args),
>>>>>>> replace
```

```rust edit path=src/git.rs
<<<<<<< find

use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Output, Stdio};
use std::thread::{self, JoinHandle};
=======

use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Output, Stdio};
use std::thread::{self, JoinHandle};
>>>>>>> replace
<<<<<<< find
        )))
    }
}

=======
        )))
    }
}

/// The top folder of the work tree that holds the root, as git prints it (MCP server spec CHK-1).
pub fn top(root: &Path) -> Result<PathBuf, Stop> {
    let answer = read(root, &["rev-parse", "--show-toplevel"])?;

    Ok(PathBuf::from(String::from_utf8_lossy(&answer.output).trim()))
}

/// The top folder of each of the repository's checkouts, as `git worktree list` prints them, the main
/// checkout first (MCP server spec CHK-2).
pub fn worktrees(root: &Path) -> Result<Vec<String>, Stop> {
    let answer = read(root, &["worktree", "list", "--porcelain"])?;

    // Each checkout is a run of lines ended by an empty one; the first of each run names its folder.
    // `-z`, which would keep a folder's line break, is newer than the oldest git the analyzer works with.
    Ok(String::from_utf8_lossy(&answer.output)
        .lines()
        .filter_map(|line| line.strip_prefix("worktree "))
        .map(str::to_owned)
        .collect())
}

/// The merge base of `HEAD` with the remote's default branch, `origin/HEAD`, or nothing when the
/// repository has no `origin/HEAD` (design spec MCP-1a; MCP server spec TOOL-1).
pub fn default_base(root: &Path) -> Result<Option<String>, Stop> {
    let named = output(
        root,
        &["rev-parse", "--verify", "--quiet", "refs/remotes/origin/HEAD"],
        None,
    )?;

    if !named.status.success() {
        return Ok(None);
    }

    let answer = read(root, &["merge-base", "HEAD", "refs/remotes/origin/HEAD"])?;

    Ok(Some(String::from_utf8_lossy(&answer.output).trim().to_owned()))
}

>>>>>>> replace
```

```rust edit path=src/hand_off.rs
<<<<<<< find
    /// The stacks that carry declarations, in the order yak applies them.
    pub stacks: Vec<Stack>,
}

=======
    /// The stacks that carry declarations, in the order yak applies them.
    pub stacks: Vec<Stack>,
    /// The folder where yak writes the hand-off files of the repository's other checkouts for this tool
    /// (design spec HAND-2; MCP server spec CHK-3); none for a project of a store.
    pub siblings: Option<PathBuf>,
    /// The full name of the base the gate would use for the checkout's branch, where yak states one
    /// (design spec MCP-1a; MCP server spec TOOL-1).
    pub base: Option<String>,
}

>>>>>>> replace
<<<<<<< find
    let stacks = stacks(fields).map_err(shape)?;

    absolute_path(fields, "siblings").map_err(shape)?;
    base(fields).map_err(shape)?;

    let handed = HandOff {
=======
    let stacks = stacks(fields).map_err(shape)?;

    let siblings = absolute_path(fields, "siblings").map_err(shape)?;
    let base = base(fields).map_err(shape)?;

    let handed = HandOff {
>>>>>>> replace
<<<<<<< find
        truncated,
        stacks,
    };

=======
        truncated,
        stacks,
        siblings: Some(siblings),
        base,
    };

>>>>>>> replace
<<<<<<< find
/// Checks the base commit, where the file states one: a commit's full name in lower-case hexadecimal
/// digits.
fn base(fields: &Map<String, Value>) -> Result<(), String> {
    let Some(base) = fields.get("base") else {
        return Ok(());
    };

=======
/// Checks the base commit, where the file states one: a commit's full name in lower-case hexadecimal
/// digits.
fn base(fields: &Map<String, Value>) -> Result<Option<String>, String> {
    let Some(base) = fields.get("base") else {
        return Ok(None);
    };

>>>>>>> replace
<<<<<<< find
                    .all(|digit| digit.is_ascii_digit() || (b'a'..=b'f').contains(&digit))
        })
        .map(|_| ())
        .ok_or_else(|| "`base` must be a commit's full name, 40 or 64 hexadecimal digits".to_owned())
}
=======
                    .all(|digit| digit.is_ascii_digit() || (b'a'..=b'f').contains(&digit))
        })
        .map(|name| Some(name.to_owned()))
        .ok_or_else(|| "`base` must be a commit's full name, 40 or 64 hexadecimal digits".to_owned())
}
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
//! `duplication` prints the groups of copies, `entry-points` the entry points. `impact` and `links` read
//! a store of projects: `impact` prints what changing a file or a symbol affects across it, and `links`
//! what links its projects.

mod audit;
=======
//! `duplication` prints the groups of copies, `entry-points` the entry points. `impact` and `links` read
//! a store of projects: `impact` prints what changing a file or a symbol affects across it, and `links`
//! what links its projects. `serve` answers the same questions as an MCP server's tools.

mod audit;
>>>>>>> replace
<<<<<<< find
mod resolve;
mod scripts;
mod stop;
mod store_reading;
=======
mod resolve;
mod scripts;
mod serve;
mod stop;
mod store_reading;
>>>>>>> replace
<<<<<<< find
        Ok(Command::Duplication { hand_off, all, narrow }) => ended(duplication::run(hand_off.as_deref(), all, narrow)),
        Ok(Command::EntryPoints { hand_off, narrow }) => ended(entry_points::run(hand_off.as_deref(), narrow)),
        Ok(Command::Impact {
            hand_off,
=======
        Ok(Command::Duplication { hand_off, all, narrow }) => ended(duplication::run(hand_off.as_deref(), all, narrow)),
        Ok(Command::EntryPoints { hand_off, narrow }) => ended(entry_points::run(hand_off.as_deref(), narrow)),
        Ok(Command::Serve { hand_off }) => serve::run(hand_off),
        Ok(Command::Impact {
            hand_off,
>>>>>>> replace
```

```rust edit path=src/readers/built_in.rs
<<<<<<< find
            truncated: project.truncated,
            stacks: project.stacks.clone(),
        };

=======
            truncated: project.truncated,
            stacks: project.stacks.clone(),
            siblings: None,
            base: None,
        };

>>>>>>> replace
```

```rust edit path=src/readers/run.rs
<<<<<<< find
        truncated: project.truncated,
        stacks: project.stacks.clone(),
    };
    let marks = marks::apply(&all.files, Some(&handed), &mut notices).map_err(|stop| stop.text().to_owned())?;
=======
        truncated: project.truncated,
        stacks: project.stacks.clone(),
        siblings: None,
        base: None,
    };
    let marks = marks::apply(&all.files, Some(&handed), &mut notices).map_err(|stop| stop.text().to_owned())?;
>>>>>>> replace
```

```rust path=src/serve.rs
//! The `serve` command: an MCP server over standard input and output whose tools answer what the
//! commands print, about any of the repository's checkouts (MCP server spec SRV-1 to SRV-10).

mod checkout;
mod cut;
mod tools;
mod worker;

use std::future::{self, Future};
use std::path::{Path, PathBuf};
use std::process::{self, ExitCode};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation, ListToolsResult,
    PaginatedRequestParams, ProtocolVersion, ServerCapabilities, ServerConfig,
};
use rmcp::service::RequestContext;
use rmcp::transport::stdio;
use rmcp::{ErrorData, RoleServer, ServerHandler, serve_server};
use tokio::sync::oneshot;

use crate::stop;
use worker::Job;

/// How long a call may run before it is answered as over its time (spec SRV-6a).
const LIMIT: Duration = Duration::from_secs(120);

/// Serves until standard input closes, and returns the exit code: 0 then, and 1 after a second call
/// over its time, which ends the process from the worker (spec SRV-6a, SRV-10).
pub fn run(hand_off: Option<PathBuf>) -> ExitCode {
    let (sender, jobs) = mpsc::channel();
    let closing = Arc::new(AtomicBool::new(false));
    let worker = {
        let closing = Arc::clone(&closing);

        thread::Builder::new()
            .name("calls".to_owned())
            .spawn(move || worker::work(&jobs, LIMIT, &closing, overran))
    };
    let Ok(worker) = worker else {
        eprintln!(
            "{}",
            stop::line("a fault in the analyzer itself, not in the project: no thread for the calls")
        );

        return ExitCode::from(stop::FAULT);
    };
    let handler = Server {
        hand_off: hand_off.map(Arc::from),
        jobs: Arc::new(Mutex::new(Some(sender))),
    };
    let jobs = Arc::clone(&handler.jobs);
    let ended = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .map(|runtime| {
            let ended = runtime.block_on(async {
                match serve_server(handler, stdio()).await {
                    Ok(running) => running.waiting().await.is_ok(),
                    // Standard input ended, or broke, before the handshake: nothing is left to answer.
                    Err(_) => true,
                }
            });

            // The read of standard input that tokio runs on a thread of its own cannot be stopped; it is not
            // waited for.
            runtime.shutdown_background();
            ended
        });

    // Waiting calls are dropped, and the call running ends or reaches its time (spec SRV-10).
    closing.store(true, Ordering::SeqCst);
    jobs.lock().unwrap_or_else(PoisonError::into_inner).take();

    let joined = worker.join().is_ok();

    if matches!(ended, Ok(true)) && joined {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(stop::FAULT)
    }
}

/// Ends the server after a second call over its time while the first's thread still runs, with one
/// line on standard error (spec SRV-6a).
fn overran() {
    eprintln!(
        "{}",
        stop::line(
            "two calls ran over their time, and the first is still running; the server ends so that a host sees \
             it has stopped, and starts it again"
        )
    );
    process::exit(i32::from(stop::STOPPED));
}

/// The server: the hand-off file it was started with, and the queue of calls (spec SRV-6).
#[derive(Clone)]
struct Server {
    /// The hand-off file, where the server was started with one; read afresh at each call (spec SRV-7).
    hand_off: Option<Arc<Path>>,
    /// The queue the worker takes calls from, until the server ends and takes it away.
    jobs: Arc<Mutex<Option<Sender<Job>>>>,
}

impl ServerHandler for Server {
    /// The tools capability alone, with the binary's name and version, and the newest protocol version
    /// the server serves stated outright (spec SRV-2, SRV-3).
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("yak-analyzer", env!("CARGO_PKG_VERSION")))
            .with_protocol_version(ProtocolVersion::V_2026_07_28)
    }

    /// Every tool, answered at once, without reading anything (spec SRV-5).
    fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListToolsResult, ErrorData>> + Send + '_ {
        future::ready(Ok(ListToolsResult::with_all_items(tools::listed())))
    }

    /// Queues the call for the worker and waits for its answer. A tool the server does not offer is
    /// refused as invalid params (spec ANS-4).
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let Some(tool) = tools::named(&request.name) else {
            return Err(ErrorData::invalid_params(
                format!("there is no tool `{}`; the tools are {}", request.name, tools::names()),
                None,
            ));
        };
        let hand_off = self.hand_off.clone();
        let arguments = request.arguments.unwrap_or_default();
        let cancelled = context.ct.clone();
        let (reply, answer) = oneshot::channel();
        let job = Job {
            call: Box::new(move || tools::answer(tool, hand_off.as_deref(), &arguments)),
            cancelled: Box::new(move || cancelled.is_cancelled()),
            over_time: tools::over_time(tool),
            reply,
        };
        let queued = self
            .jobs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .is_some_and(|jobs| jobs.send(job).is_ok());

        if !queued {
            return Ok(refusal("the server is ending; start it again").into());
        }

        // A call skipped as cancelled, or dropped as the server ends, has no answer to send.
        Ok(answer
            .await
            .unwrap_or_else(|_| refusal("the call was cancelled, or the server is ending"))
            .into())
    }
}

/// A tool result that is an error, with the one line given (spec ANS-4).
fn refusal(text: &str) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(stop::line(text))])
}

#[cfg(test)]
mod tests;
```

```rust path=src/serve/checkout.rs
//! Which checkout a tool call is about, and what it reads there: the hand-off file and the root (MCP
//! server spec CHK-1 to CHK-4).

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::git;
use crate::notice::Notice;
use crate::reading::{self, Start};
use crate::stop::Stop;

/// The kind of the notice for a checkout read with the server's own declarations (spec CHK-3).
const NO_HAND_OFF_FOR_CHECKOUT: &str = "no-hand-off-for-checkout";

/// What a tool call reads, and where it is.
pub struct Asked {
    /// What every reading of the call starts from: the hand-off file, the root and the notices so far.
    pub start: Start,
    /// The checkout's top folder, as `git worktree list` prints it (spec CHK-4).
    pub checkout: String,
    /// The root's place in the checkout, `.` at its top (spec CHK-4).
    pub place: String,
    /// The base the checkout's own hand-off file states; none when it states none, or when the checkout
    /// is read with the server's declarations (spec TOOL-1).
    pub base: Option<String>,
}

/// Works out what a call about the checkout given reads, or the server's own checkout when none is
/// given, with the server's hand-off file or with none: each time it is asked, so a worktree made a
/// moment ago, or a hand-off file yak has just written, is seen (spec SRV-7, CHK-2).
pub fn asked(hand_off: Option<&Path>, checkout: Option<&str>) -> Result<Asked, Stop> {
    let own = reading::start(hand_off)?;
    let place = git::prefix(&own.root)?;
    let own_top = canonical(&git::top(&own.root)?)?;
    let tops: Vec<(String, PathBuf)> = git::worktrees(&own.root)?
        .into_iter()
        .filter_map(|top| {
            let made = fs::canonicalize(&top).ok()?;

            Some((top, made))
        })
        .collect();
    let wanted = match checkout {
        None => own_top.clone(),
        Some(path) => fs::canonicalize(path).map_err(|_| refused(path, &tops))?,
    };
    let Some((shown, _)) = tops.iter().find(|(_, top)| *top == wanted) else {
        return Err(refused(checkout.unwrap_or_default(), &tops));
    };

    if wanted == own_top {
        return Ok(Asked {
            base: own.handed.as_ref().and_then(|handed| handed.base.clone()),
            start: own,
            checkout: shown.clone(),
            place: shown_place(&place),
        });
    }

    let Some(mut handed) = own.handed else {
        // A server started without a hand-off file reads every checkout with no declarations (spec SRV-1).
        let root = at_place(shown, &place)?;

        return Ok(Asked {
            start: Start {
                handed: None,
                root,
                notices: own.notices,
            },
            checkout: shown.clone(),
            place: shown_place(&place),
            base: None,
        });
    };

    if let Some(file) = sibling(handed.siblings.as_deref(), &wanted, &tops)? {
        let start = reading::start(Some(&file))?;
        let found = git::prefix(&start.root)?;

        return Ok(Asked {
            base: start.handed.as_ref().and_then(|handed| handed.base.clone()),
            start,
            checkout: shown.clone(),
            place: shown_place(&found),
        });
    }

    // No file of its own: the server's declarations, at the same place in that checkout (spec CHK-3).
    let root = at_place(shown, &place)?;
    let mut notices = own.notices;

    handed.root.clone_from(&root);
    notices.push(Notice::new(
        NO_HAND_OFF_FOR_CHECKOUT,
        None,
        format!(
            "yak has written no hand-off file for the checkout {shown}, so it is read with the declarations of \
             the server's own checkout."
        ),
    ));

    Ok(Asked {
        start: Start {
            handed: Some(handed),
            root,
            notices,
        },
        checkout: shown.clone(),
        place: shown_place(&place),
        base: None,
    })
}

/// The hand-off file in the siblings folder whose root lies in the checkout wanted, and not in another
/// checkout inside it; none when the folder holds none. Only each file's `root` is read to find it, and a
/// file whose `root` cannot be read is passed over, since it cannot be about the checkout asked for
/// (spec CHK-3).
fn sibling(folder: Option<&Path>, wanted: &Path, tops: &[(String, PathBuf)]) -> Result<Option<PathBuf>, Stop> {
    let Some(entries) = folder.and_then(|folder| fs::read_dir(folder).ok()) else {
        return Ok(None);
    };
    let mut found: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|file| {
            root_of(file).is_some_and(|root| {
                tops.iter()
                    .map(|(_, top)| top)
                    .filter(|top| root.starts_with(top))
                    .max_by_key(|top| top.components().count())
                    .is_some_and(|holder| holder == wanted)
            })
        })
        .collect();

    match found.len() {
        0 => Ok(None),
        1 => Ok(found.pop()),
        _ => {
            found.sort();

            let files: Vec<String> = found.iter().map(|file| file.display().to_string()).collect();

            Err(Stop::new(format!(
                "more than one hand-off file names a root in the checkout {}: {}; yak writes one for each \
                 checkout, so remove the stale one",
                wanted.display(),
                files.join(", ")
            )))
        }
    }
}

/// The root a hand-off file names, made canonical, where the file is JSON with a `root` that is a path.
fn root_of(file: &Path) -> Option<PathBuf> {
    let bytes = fs::read(file).ok()?;
    let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    let document: Value = serde_json::from_slice(text).ok()?;

    fs::canonicalize(document.get("root")?.as_str()?).ok()
}

/// The root at the place given in the checkout given, which must be a folder there (spec CHK-3).
fn at_place(checkout: &str, place: &str) -> Result<PathBuf, Stop> {
    let root = Path::new(checkout).join(place.trim_end_matches('/'));

    if root.is_dir() {
        Ok(root)
    } else {
        Err(Stop::new(format!(
            "{} is not a folder in the checkout {checkout}, which has no hand-off file of its own; yak writes one \
             when it runs an audit or launches the server there",
            root.display()
        )))
    }
}

/// A path made canonical by the file system, so letter case, separators, short names and links do not
/// decide whether two paths are one (spec CHK-2).
fn canonical(path: &Path) -> Result<PathBuf, Stop> {
    fs::canonicalize(path).map_err(|error| {
        Stop::new(format!(
            "{} cannot be read ({error}); start the server in a checkout",
            path.display()
        ))
    })
}

/// The root's place as an answer shows it: `.` at the checkout's top, and its folder without the `/` git
/// ends it with.
fn shown_place(place: &str) -> String {
    match place.trim_end_matches('/') {
        "" => ".".to_owned(),
        folder => folder.to_owned(),
    }
}

/// The refusal of a checkout that `git worktree list` does not name, listing those it does (spec CHK-2).
fn refused(path: &str, tops: &[(String, PathBuf)]) -> Stop {
    let listed: Vec<&str> = tops.iter().map(|(top, _)| top.as_str()).collect();

    Stop::new(format!(
        "`{path}` is not one of this repository's checkouts; name one of those `git worktree list` gives: {}",
        listed.join(", ")
    ))
}
```

```rust path=src/serve/cut.rs
//! Cutting a long answer: each list a tool names is cut at its limit of entries, and the answer is kept
//! under its limit of characters, with a word of what was left out and how to narrow it (MCP server spec
//! ANS-3, design spec MCP-4).

use serde_json::{Map, Value, json};

/// The most entries a list keeps (spec ANS-3).
pub const ENTRIES: usize = 500;

/// The most characters an answer's text holds (spec ANS-3).
const CHARACTERS: usize = 60_000;

/// The room kept for the fields the server adds after the cut: `checkout`, `place` and `cut` itself.
const ROOM: usize = 2_000;

/// Cuts each list named, by its name and its JSON pointer in the document, at the limit of entries, and
/// then, while the document's compact text is over the limit of characters and a list still has entries,
/// takes one from the end of the list with the most left. Returns what `cut` holds: `null` when nothing
/// was cut, and otherwise how many entries each list left out and the line that says how to narrow the
/// question. A list the document does not hold is passed over.
pub fn cut(document: &mut Value, lists: &[(&str, &str)], narrow: &str) -> Value {
    let mut left: Map<String, Value> = Map::new();
    let mut kept: Vec<(&str, &str, Vec<usize>)> = Vec::new();

    for (name, pointer) in lists {
        let Some(Value::Array(entries)) = document.pointer_mut(pointer) else {
            continue;
        };
        let over = entries.len().saturating_sub(ENTRIES);

        entries.truncate(ENTRIES);

        if over > 0 {
            left.insert((*name).to_owned(), json!(over));
        }

        let sizes = entries.iter().map(|entry| entry.to_string().len()).collect();

        kept.push((name, pointer, sizes));
    }

    let mut total = document.to_string().len();
    let mut taken = vec![0_usize; kept.len()];

    // Taking the last entry of an array of more than one removes it and the comma before it.
    while total > CHARACTERS - ROOM {
        let Some((most, _)) = kept
            .iter()
            .enumerate()
            .map(|(index, (_, _, sizes))| (index, sizes.len() - taken[index]))
            .filter(|(_, remaining)| *remaining > 0)
            .max_by_key(|(index, remaining)| (*remaining, std::cmp::Reverse(*index)))
        else {
            break;
        };
        let sizes = &kept[most].2;
        let remaining = sizes.len() - taken[most];

        total -= sizes[remaining - 1] + usize::from(remaining > 1);
        taken[most] += 1;
    }

    for ((name, pointer, sizes), taken) in kept.iter().zip(taken) {
        if taken == 0 {
            continue;
        }

        if let Some(Value::Array(entries)) = document.pointer_mut(pointer) {
            entries.truncate(sizes.len() - taken);
        }

        let before = left.get(*name).and_then(Value::as_u64).unwrap_or(0);

        left.insert((*name).to_owned(), json!(before + taken as u64));
    }

    if left.is_empty() {
        Value::Null
    } else {
        json!({ "left": left, "narrow": narrow })
    }
}

#[cfg(test)]
mod tests;
```

```rust path=src/serve/tools.rs
//! The tools: what each is called, what it takes, what it answers, and how it is narrowed (MCP server
//! spec TOOL-1 to TOOL-4, ANS-1 to ANS-5, CHK-1).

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
}

/// One argument a tool takes: its name, its kind and what it says.
type Argument = (&'static str, Kind, &'static str);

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

/// Whether a list holds everything.
const ALL: Argument = (
    "all",
    Kind::Flag,
    "List everything, not only what a person should act on.",
);

/// The tools, in the order `tools/list` gives them: each one's name, description, arguments and the
/// line its cut and its over-time answer say narrows it.
const TOOLS: [(Name, &str, &str, &[Argument], &str); 4] = [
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
];

/// Every tool, as `tools/list` gives it, each with an input schema and the read-only annotation (spec
/// ANS-5).
pub fn listed() -> Vec<Tool> {
    TOOLS
        .iter()
        .map(|(_, name, description, arguments, _)| {
            let properties: Map<String, Value> = arguments
                .iter()
                .map(|(argument, kind, said)| {
                    let shape = match kind {
                        Kind::Text => json!({ "type": "string", "description": said }),
                        Kind::Flag => json!({ "type": "boolean", "description": said }),
                        Kind::Line => json!({ "type": "integer", "minimum": 1, "description": said }),
                    };

                    ((*argument).to_owned(), shape)
                })
                .collect();
            let mut schema = JsonObject::new();

            schema.insert("type".to_owned(), json!("object"));
            schema.insert("properties".to_owned(), Value::Object(properties));
            schema.insert("additionalProperties".to_owned(), json!(false));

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
    let given = Given::checked(name, takes, arguments)?;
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
    };
    let said = cut::cut(&mut document, lists, narrowing);

    if let Some(fields) = document.as_object_mut() {
        fields.insert("checkout".to_owned(), json!(checkout));
        fields.insert("place".to_owned(), json!(place));
        fields.insert("cut".to_owned(), said);
    }

    Ok(document)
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
    /// The arguments, when each is one the tool takes and of its kind; otherwise the refusal, naming the
    /// argument and what the tool takes (spec ANS-4).
    fn checked(tool: &str, takes: &[Argument], arguments: &'a JsonObject) -> Result<Self, Stop> {
        let listed = takes
            .iter()
            .map(|(name, kind, _)| {
                let shown = match kind {
                    Kind::Text => "a string",
                    Kind::Flag => "true or false",
                    Kind::Line => "a line number from 1",
                };

                format!("`{name}` ({shown})")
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
                });

            if !fits {
                return Err(Stop::new(format!(
                    "the argument `{name}` is not one `{tool}` takes, or not of its kind; it takes {listed}, each \
                     optional"
                )));
            }
        }

        Ok(Self(arguments))
    }

    /// A string argument, where it was given.
    fn text(&self, name: &str) -> Option<&'a str> {
        self.0.get(name).and_then(Value::as_str)
    }

    /// A true-or-false argument, false where it was not given.
    fn flag(&self, name: &str) -> bool {
        self.0.get(name).and_then(Value::as_bool).unwrap_or(false)
    }

    /// A line number argument, where it was given.
    fn line(&self, name: &str) -> Option<usize> {
        self.0
            .get(name)
            .and_then(Value::as_u64)
            .and_then(|line| usize::try_from(line).ok())
    }
}
```

```rust path=src/serve/worker.rs
//! The worker: tool calls one at a time, in the order they arrive, each on a thread of its own with a
//! reading's stack, within its time (MCP server spec SRV-6, SRV-6a, SRV-8, SRV-10).

use std::any::Any;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use rmcp::model::{CallToolResult, ContentBlock};
use tokio::sync::oneshot;

use crate::STACK;
use crate::stop;

/// One tool call, as the worker takes it.
pub struct Job {
    /// The call itself: reads and answers.
    pub call: Box<dyn FnOnce() -> CallToolResult + Send>,
    /// Whether the host has cancelled the call (spec SRV-6).
    pub cancelled: Box<dyn Fn() -> bool + Send>,
    /// The line of the answer when the call runs over its time, saying which arguments narrow it (spec
    /// SRV-6a).
    pub over_time: String,
    /// Where the answer goes.
    pub reply: oneshot::Sender<CallToolResult>,
}

/// Takes the calls from the queue until it closes, or until the server is ending, when a call still
/// waiting is dropped. A call the host cancelled before its turn is dropped too. A call that runs over
/// the limit is answered as over its time and its thread is left to end by itself; when a second call
/// runs over its time while that thread still runs, `overran` is called, which ends the process (spec
/// SRV-6, SRV-6a, SRV-10).
pub fn work(jobs: &Receiver<Job>, limit: Duration, closing: &AtomicBool, overran: fn()) {
    let mut abandoned: Option<JoinHandle<()>> = None;

    while let Ok(job) = jobs.recv() {
        if closing.load(Ordering::SeqCst) || (job.cancelled)() {
            continue;
        }

        if abandoned.as_ref().is_some_and(JoinHandle::is_finished) {
            abandoned = None;
        }

        let (done, answered) = mpsc::channel();
        let call = job.call;
        let started = thread::Builder::new().stack_size(STACK).spawn(move || {
            // The worker may have stopped waiting for it: then the answer is dropped (spec SRV-6a).
            let _ = done.send(call());
        });
        let Ok(running) = started else {
            let _ = job.reply.send(fault("no thread for the call"));
            continue;
        };
        let answer = match answered.recv_timeout(limit) {
            Ok(answer) => answer,
            Err(RecvTimeoutError::Timeout) => {
                if abandoned.as_ref().is_some_and(|thread| !thread.is_finished()) {
                    overran();
                }

                abandoned = Some(running);
                CallToolResult::error(vec![ContentBlock::text(stop::line(&job.over_time))])
            }
            // The thread ended without an answer: it panicked, and the join gives the fault's text.
            Err(RecvTimeoutError::Disconnected) => fault(&running.join().err().map_or_else(String::new, text)),
        };

        // A cancelled call's answer is dropped by the protocol's side; the next call starts either way.
        let _ = job.reply.send(answer);
    }
}

/// The answer to a call the analyzer itself failed in (spec SRV-8).
fn fault(text: &str) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(stop::line(&format!(
        "a fault in the analyzer itself, not in the project: {text}"
    )))])
}

/// The text a panic was raised with, where it was text.
fn text(payload: Box<dyn Any + Send>) -> String {
    match payload.downcast::<String>() {
        Ok(text) => *text,
        Err(payload) => payload
            .downcast_ref::<&str>()
            .map_or_else(String::new, |text| (*text).to_owned()),
    }
}
```

- [ ] **Step 4: Run the tests to see them pass**

```sh
cargo test --release --locked --bins --test serve --test cli
```

Expected: PASS: every unit test, the eight server tests, and every command-line test.

- [ ] **Step 5: Run the gates and commit**

```sh
yak stack format && yak stack check
cargo fmt --check && cargo clippy --release --all-targets --locked -- -D warnings && cargo test --release --locked
git add -A && git commit -m "feat: serve the audit, complexity, duplicates and entry_points tools over MCP"
```

Expected: every gate passes, and one commit.

### Task 3: Say what the commands and the server add, in the contributing guide

**Implements:** VER-1, VER-2, VER-3, CLI-1, CLI-2

**Test:** `node --test scripts/contributing.test.mjs`

**Files:**
- Modify: `scripts/contributing.test.mjs`, `CONTRIBUTING.md`

**Interfaces:**
- Consumes: the commands and tools of Tasks 1 and 2.
- Produces: `CONTRIBUTING.md`'s entries for `entry-points` and `serve`, the new options, and a paragraph
  on what the MCP server adds to interface version 1; "a draft until the analyzer's stage 5" is gone.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
    'each group of copies with its kind, its size, its copies',
    '`yak-analyzer duplication --hand-off <file> --all`',
    'not part of the interface\nversion',
    '## Fixtures',
=======
    'each group of copies with its kind, its size, its copies',
    '`yak-analyzer duplication --hand-off <file> --all`',
    '`yak-analyzer entry-points` reads the project as `audit` does',
    '`yak-analyzer serve` starts an MCP server over standard input and output',
    '`--start-line <line>`, `--end-line <line>`',
    '`--rule <rule>` the findings of that rule',
    'not part of the interface\nversion',
    '## Fixtures',
>>>>>>> replace
<<<<<<< find
    'the form of a run that a group\'s fingerprint is made from, which is part',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
  }
});

=======
    'the form of a run that a group\'s fingerprint is made from, which is part',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
  }
});

test('the guide says what the MCP server adds to interface version 1, and that its documents are outside it (MCP server spec VER-1 to VER-3)', () => {
  const text = guide.replaceAll('\r\n', '\n');

  for (const said of [
    'The MCP server adds to interface version 1 and breaks nothing in it',
    '`audit`, `complexity`, `duplicates` and `entry_points`',
    'are not part of the interface version',
    'A field may be added at any time',
  ]) {
    assert.ok(text.replace(/\s+/gu, ' ').includes(said), said);
  }

  assert.ok(!text.includes("draft until the analyzer's stage 5"));
  assert.ok(!text.includes("draft until the analyzer's\n  stage 5"));
});

>>>>>>> replace
```

- [ ] **Step 2: Run the test to see it fail**

```sh
node --test scripts/contributing.test.mjs
```

Expected: FAIL on the new phrases, which the guide does not yet hold.

- [ ] **Step 3: Write the guide**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
  kinds, the five dead-code kinds, complexity and duplication, with the notices as the run's notifications. `yak-analyzer audit
  --hand-off <file> --base <commit>` reads with the hand-off file's declarations, reads the base
  commit from git as well, and marks each finding new or unchanged. A command line it refuses
  exits 2.
- `yak-analyzer complexity` reads the project as `audit` does and prints one JSON document: the
  limits the declarations give `cyclomaticLimit` and `cognitiveLimit`, each function over a limit
  with its scores, the measures it is over and the fingerprint of its finding, and the notices.
  `yak-analyzer complexity --hand-off <file> --all` reads with the hand-off file's declarations
  and lists every function. A command line it refuses exits 2. yak never runs it: it is for a
  person or an agent, and its name, options and document are a draft until the analyzer's stage 5
  releases it as an MCP tool.
- `yak-analyzer duplication` reads the project as `audit` does and prints one JSON document: the
  settings the declarations give duplication, each group of copies with its kind, its size, its copies
  and the fingerprint of its finding, and the notices.
  `yak-analyzer duplication --hand-off <file> --all` reads with the hand-off file's declarations and
  lists the groups a person accepted too. A command line it refuses exits 2. yak never runs it: it is
  for a person or an agent, and its name, options and document are a draft until the analyzer's
  stage 5.
- `yak-analyzer impact --hand-off <file> --project <id> --path <path> [--symbol <name>] [--json]`
  reads every project of the store a format 2 hand-off file describes, with the built-in reader and
=======
  kinds, the five dead-code kinds, complexity and duplication, with the notices as the run's notifications. `yak-analyzer audit
  --hand-off <file> --base <commit>` reads with the hand-off file's declarations, reads the base
  commit from git as well, and marks each finding new or unchanged. `--path <path>` keeps the
  findings in that file or under that folder, and `--rule <rule>` the findings of that rule. A command
  line it refuses exits 2.
- `yak-analyzer complexity` reads the project as `audit` does and prints one JSON document: the
  limits the declarations give `cyclomaticLimit` and `cognitiveLimit`, each function over a limit
  with its scores, the measures it is over and the fingerprint of its finding, and the notices.
  `yak-analyzer complexity --hand-off <file> --all` reads with the hand-off file's declarations
  and lists every function; `--path <path>` keeps the functions in that file or under that folder. A
  command line it refuses exits 2. yak never runs it: it is for a person or an agent, and the server's
  `complexity` tool answers the same document.
- `yak-analyzer duplication` reads the project as `audit` does and prints one JSON document: the
  settings the declarations give duplication, each group of copies with its kind, its size, its copies
  and the fingerprint of its finding, and the notices.
  `yak-analyzer duplication --hand-off <file> --all` reads with the hand-off file's declarations and
  lists the groups a person accepted too; `--path <path>` keeps the groups with a copy in that file or
  under that folder, and with `--start-line <line>`, `--end-line <line>` or both, a copy in that file
  whose lines overlap the range. A command line it refuses exits 2. yak never runs it: it is for a
  person or an agent, and the server's `duplicates` tool answers the same document.
- `yak-analyzer entry-points` reads the project as `audit` does and prints one JSON document: the
  entry points, each with every source that made it one, as `graph` prints them, the packages whose
  entry points could not all be found, and the notices. `--hand-off <file>` reads with the hand-off
  file's declarations, and `--path <path>` keeps the entry points in that file or under that folder. A
  command line it refuses exits 2. The server's `entry_points` tool answers the same document.
- `yak-analyzer serve` starts an MCP server over standard input and output, for an agent, with the
  tools `audit`, `complexity`, `duplicates` and `entry_points`. Each tool answers its command's
  document, compact, about the server's checkout or another checkout of the repository named by its
  `checkout` argument, with the checkout and the root's place in it, and cuts a long answer, saying
  what it left out and how to narrow the question. `yak-analyzer serve --hand-off <file>` reads with
  the hand-off file's declarations, afresh at each call. It ends with exit 0 when its standard input
  closes.
- `yak-analyzer impact --hand-off <file> --project <id> --path <path> [--symbol <name>] [--json]`
  reads every project of the store a format 2 hand-off file describes, with the built-in reader and
>>>>>>> replace
<<<<<<< find
raises the interface version, which `interface` prints and yak checks before it runs the analyzer.
A change that only adds, such as a new rule name, does not raise it.

A `complexity` finding carries its function's scores in its property bag, `complexity`:
=======
raises the interface version, which `interface` prints and yak checks before it runs the analyzer.
A change that only adds, such as a new rule name, does not raise it.

The MCP server adds to interface version 1 and breaks nothing in it: the command `serve`; its tools'
names, `audit`, `complexity`, `duplicates` and `entry_points`, and their arguments' names and meanings;
and the names and options of the commands `complexity`, `duplication` and `entry-points`, and of
`audit`'s `--path` and `--rule`. From the release that brings them they are fixed, and a change that
breaks them raises the interface version. The documents the tools answer, and the documents
`complexity`, `duplication` and `entry-points` print, are not part of the interface version: an agent
or a person reads them, and yak parses none. A field may be added at any time, and a field removed or
renamed is said in the release's notes. The `audit` tool's report is `audit`'s report, which interface
version 1 already covers.

A `complexity` finding carries its function's scores in its property bag, `complexity`:
>>>>>>> replace
```

- [ ] **Step 4: Run the test to see it pass**

```sh
node --test scripts/contributing.test.mjs
```

Expected: PASS.

- [ ] **Step 5: Run the gates and commit**

```sh
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
git add -A && git commit -m "docs: say what serve, entry-points and the new options add"
```

Expected: every test passes, and one commit.

### Task 4: Time the four tools beside fallow's

**Implements:** PACE-1, PACE-2, PACE-3, PACE-4

**Check:** On each of the dead-code comparison's roots (comparison spec CMP-2), at its pinned commit,
start the release build's `yak-analyzer serve` with the root's hand-off file and fallow's MCP server, and
time each pair through its server: `audit` with the pinned commit's first parent as `base` beside
fallow's `audit`, `complexity` beside `check_health`, `duplicates` beside `find_dupes`, and
`entry_points` beside the fallow tool that lists entry points, if there is one (no pair otherwise). Time
each pair's first call after its server starts three times, alternating which server goes first, and its
warm calls as the median of 5. A tool whose first or warm call is slower than fallow's on any root
misses the bar; within 10%, time it once more and that second timing decides. Write the timings in the
judged list in the report folder, with any call that reached the 120-second limit (SRV-6a), and open a
work item for a cache for each tool that misses the bar.

**Files:**
- None: the timings stay in the report folder (FLOOR-5).

**Interfaces:**
- Consumes: Task 2's server, built with `cargo build --release --locked`.
- Produces: the timings in the judged list, and a work item for each tool that misses the bar.

- [ ] **Step 1: Time the four pairs on each root**

```sh
cargo build --release --locked
```

Expected: the build succeeds; the timings are taken through each server as the Check line says.
