# A skipped jsconfig.json no longer panics the config index: implementation plan

**Goal:** A base whose `jsconfig.json` is skipped finishes its run with the skipped notice, and the
skipped `jsconfig.json` gets no stand-in `tsconfig.json`.

**Architecture:** One guarded read in the stand-in loop of `Loaded::checked` (`src/tsconfig.rs`),
which today indexes the served map with a key a skipped config never got. Regression tests go
through the binary (`tests/audit.test.rs`, `tests/tsconfig.test.rs`), and a unit test of
`Loaded::checked` and `Configs::governing` in a new `src/tsconfig/tests.rs` holds what the audit's
output cannot show: which config governs a file once a `jsconfig.json` is skipped.

**Spec:** docs/specs/2026-12-04-jsconfig-skip-panic-design.md

**Implements:** SKIP-1 to SKIP-3, STAND-1, PROOF-1 to PROOF-4

## Global constraints

- At the base a skipped config stops nothing and governs nothing (dead-code spec COMMIT-4); this
  plan changes no other behavior (spec non-goals).
- The four gates of `CONTRIBUTING.md` pass: `cargo fmt --check`,
  `cargo clippy --release --all-targets --locked -- -D warnings`, `cargo test --release --locked`,
  and the Node tests, which this plan does not touch.
- Tests use made-up projects (`CONTRIBUTING.md`).

## The decisions this plan makes

- **The unit tests sit in `src/tsconfig/tests.rs`,** declared at the end of `src/tsconfig.rs` with
  `#[cfg(test)] mod tests;`, as `src/markup.rs`, `src/scripts.rs` and `src/styles.rs` do and as the
  project's `rust-unit-tests` rule asks. The spec's PROOF-4 says "a `#[cfg(test)] mod tests` at the
  end of `src/tsconfig.rs`"; the declaration is there, and its body is in the module's folder.
  Session's call.
- **One task.** The fix is one statement, and every test is written to fail before it or to hold
  behavior beside it, so splitting would leave a task whose tests pass before its code. PROOF-3
  holds behavior that already works (SKIP-3 (b)), so it passes before the fix; the task's Test line
  still fails before the fix through PROOF-1. Session's call.
- **PROOF-1 and PROOF-2 are one test, `a_skipped_jsconfig_at_the_base_ends_no_run`,** looping over
  four cases, each a project of its own named for its case. Each case's script is `web/app.js`, the
  entry of `package.json`'s `main`, so the configs in `web/` are ones a file depends on. Session's
  call.
- **PROOF-3's aliases** are `@/*` in the `tsconfig.json` and `@app/*` in the `jsconfig.json`, so
  the miss leads outside to the package `@app/util`, as the existing test's `@/lib/util` leads to
  `@/lib`. Session's call.
- **PROOF-4's root** is `std::env::temp_dir()` joined with `yak-analyzer-tsconfig-stand-in`,
  through `clean`, and the folder is never made: the configs are served from memory. Session's call.

## Review focus

- **A skipped `jsconfig.json` in a folder that a served `tsconfig.json` also governs:** the loop
  makes no stand-in and never reached the index, before or after the fix. PROOF-2 holds the run
  finishing for the reverse case; this one needs no test of its own, since `!served.contains_key`
  is checked first and is unchanged.
- **A `jsconfig.json` skipped and also extended by another config:** the other config's `extends`
  loses the target (`checked` retains only unskipped targets), so nothing else reads it. Covered by
  the existing retain; no new test.
- **The resolver's lookup on Windows:** PROOF-4 runs on every CI runner, so a root that is not
  absolute on one of them would show there as a failing `Some` assertion, not a silent pass.

### Task 1: Serve no stand-in for a skipped jsconfig.json

**Implements:** SKIP-1 to SKIP-3, STAND-1, PROOF-1 to PROOF-4

**Test:** `cargo test --release --locked --no-fail-fast --test audit --test tsconfig --bins`

**Files:**
- Create: `src/tsconfig/tests.rs`
- Modify: `src/tsconfig.rs`, `tests/audit.test.rs`, `tests/tsconfig.test.rs`

**Interfaces:**
- Consumes: `tsconfig::{Loaded, Config, Configs, absolute, clean}` (private, seen from the child
  module), `Loaded::checked`, `Configs::governing`, `oxc_resolver::TsConfig::path`, the test
  helpers `branched`, `audited`, `marked` in `tests/audit.test.rs` and `Project`, `printed`, `led`,
  `files`, `package` in `tests/tsconfig.test.rs`.
- Produces: no new item outside the tests; `Loaded::checked` no longer panics when a named
  `jsconfig.json` is not served.

- [ ] **Step 1: Write the failing tests**

The audit test of the base, its four cases (PROOF-1, PROOF-2):

```rust edit path=tests/audit.test.rs
<<<<<<< find
#[test]
fn the_base_is_read_with_the_hand_off_files_declarations_and_the_working_trees_ignore_rules() {
=======
#[test]
fn a_skipped_jsconfig_at_the_base_ends_no_run() {
    // Each case: its name, the configs in `web/` at the base, and the one the base skips. The working
    // tree mends each broken config to `{}`.
    type Case = (&'static str, &'static [(&'static str, &'static str)], &'static str);

    let cases: [Case; 4] = [
        (
            "base-jsconfig-unparsed",
            &[("web/jsconfig.json", "{ broken")],
            "web/jsconfig.json",
        ),
        (
            "base-jsconfig-extends-missing",
            &[("web/jsconfig.json", r#"{ "extends": "./missing.json" }"#)],
            "web/jsconfig.json",
        ),
        (
            "base-jsconfig-misshapen",
            &[("web/jsconfig.json", r#"{ "include": "src" }"#)],
            "web/jsconfig.json",
        ),
        (
            "base-tsconfig-beside-jsconfig",
            &[("web/tsconfig.json", "{ broken"), ("web/jsconfig.json", "{}")],
            "web/tsconfig.json",
        ),
    ];

    for (name, configs, skipped) in cases {
        let mut base = vec![
            ("package.json", r#"{ "name": "app", "main": "./web/app.js" }"#),
            ("web/app.js", "export {};\n"),
        ];

        base.extend_from_slice(configs);

        let project = branched(name, &base);

        for (path, _) in configs {
            project.write(path, "{}");
        }

        project.commit();

        // The run finishes, and the base's skipped config is the one skipped notice (spec SKIP-1,
        // SKIP-3 (c), PROOF-1, PROOF-2).
        let run = audited(&project, &["--base", "main"]);
        let skips: Vec<_> = marked(&run)
            .into_iter()
            .filter(|(kind, _, _)| *kind == "file-skipped")
            .collect();

        assert_eq!(skips, [("file-skipped", Some(skipped), true)], "{name}");
    }
}

#[test]
fn the_base_is_read_with_the_hand_off_files_declarations_and_the_working_trees_ignore_rules() {
>>>>>>> replace
```

The `graph` test of a folder with both configs (PROOF-3):

```rust edit path=tests/tsconfig.test.rs
<<<<<<< find
#[test]
fn stops_on_a_config_a_file_depends_on_that_cannot_be_read_and_skips_any_other() {
=======
#[test]
fn a_folder_with_both_configs_is_governed_by_its_tsconfig() {
    let project = Project::new("tsconfig-beside-jsconfig");

    project
        .write(
            "both/tsconfig.json",
            r#"{ "compilerOptions": { "paths": { "@/*": ["./*"] } } }"#,
        )
        .write(
            "both/jsconfig.json",
            r#"{ "compilerOptions": { "paths": { "@app/*": ["./*"] } } }"#,
        )
        .write("both/util.ts", "")
        .write("both/app.ts", "import '@/util';\nimport '@app/util';\n")
        .commit();

    let document = project.graph();

    // The `tsconfig.json` governs, and the `jsconfig.json` beside it does not (spec SKIP-3 (b)).
    assert_eq!(
        led(&document, "both/app.ts", "@/util"),
        files("paths", &["both/util.ts"])
    );
    assert_eq!(
        led(&document, "both/app.ts", "@app/util"),
        package("outside", "@app/util", false)
    );
}

#[test]
fn stops_on_a_config_a_file_depends_on_that_cannot_be_read_and_skips_any_other() {
>>>>>>> replace
```

The unit test of what `Loaded::checked` serves (PROOF-4):

```rust path=src/tsconfig/tests.rs
//! The stand-in a `jsconfig.json` is served as: none for one skipped at the base, so the search for
//! the config that governs a file goes on upward (spec SKIP-2, SKIP-3 (c), PROOF-4).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use oxc_resolver::TsConfig;
use serde_json::{Value, json};

use super::{Config, Loaded, absolute, clean};

/// The root the configs are served under: absolute on every system, and never made, since the
/// configs are served from memory.
fn root() -> PathBuf {
    clean(&std::env::temp_dir().join("yak-analyzer-tsconfig-stand-in"))
}

/// The config that governs `app/x.ts` at the base, with each config given read and named, by its
/// path from the root.
fn governing(configs: &[(&str, Value)]) -> Arc<TsConfig> {
    let loaded = Loaded {
        root: root(),
        configs: configs
            .iter()
            .map(|(path, fields)| {
                let fields = fields.as_object().expect("the fields are an object").clone();

                (
                    (*path).to_owned(),
                    Config {
                        fields,
                        extends: Vec::new(),
                        references: Vec::new(),
                    },
                )
            })
            .collect::<BTreeMap<_, _>>(),
        named: configs.iter().map(|(path, _)| (*path).to_owned()).collect(),
        skipping: true,
    };
    let configs = loaded.checked(&mut Vec::new()).expect("the base stops on no config");

    configs
        .governing("app/x.ts")
        .expect("the governing config can be read")
        .expect("a config governs app/x.ts")
}

#[test]
fn a_skipped_jsconfig_gets_no_stand_in_and_the_search_goes_upward() {
    let config = governing(&[
        ("tsconfig.json", json!({})),
        ("app/jsconfig.json", json!({ "include": "src" })),
    ]);

    assert_eq!(config.path(), absolute(&root(), "tsconfig.json"));
}

#[test]
fn a_jsconfig_beside_a_skipped_tsconfig_governs_through_its_stand_in() {
    let config = governing(&[
        ("app/tsconfig.json", json!({ "include": "src" })),
        (
            "app/jsconfig.json",
            json!({ "compilerOptions": { "paths": { "~/*": ["./*"] } } }),
        ),
    ]);

    assert_eq!(config.path(), absolute(&root(), "app/tsconfig.json"));
    assert!(
        config
            .compiler_options
            .paths
            .as_ref()
            .is_some_and(|paths| paths.contains_key("~/*")),
        "the stand-in holds the jsconfig.json's `paths`"
    );
}
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
cargo test --release --locked --no-fail-fast --test audit --test tsconfig --bins
```

Expected: FAIL. `a_skipped_jsconfig_at_the_base_ends_no_run` fails: the run panics in
`Loaded::checked` (`src/tsconfig.rs`, the stand-in loop) for the first case, so `audited` sees no
report. `a_folder_with_both_configs_is_governed_by_its_tsconfig` passes, since SKIP-3 (b) already
holds. The unit tests are not compiled yet: `src/tsconfig.rs` does not declare them.

- [ ] **Step 3: Write the code**

The guarded read (STAND-1), and the declaration of the unit tests:

```rust edit path=src/tsconfig.rs
<<<<<<< find
                if !served.contains_key(&stand_in) {
                    let content = served[&absolute(&self.root, path)].clone();

                    served.insert(stand_in, content);
                }
=======
                // A skipped `jsconfig.json` is not served, so it gets no stand-in, and the search goes on
                // upward (spec SKIP-2, STAND-1).
                if !served.contains_key(&stand_in)
                    && let Some(content) = served.get(&absolute(&self.root, path)).cloned()
                {
                    served.insert(stand_in, content);
                }
>>>>>>> replace
<<<<<<< find
    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        Ok(clean(path))
    }
}
=======
    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        Ok(clean(path))
    }
}

#[cfg(test)]
mod tests;
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```sh
cargo test --release --locked --no-fail-fast --test audit --test tsconfig --bins
```

Expected: PASS, the two unit tests among the binary's.

- [ ] **Step 5: Run the gates and commit**

```sh
cargo fmt --check && cargo clippy --release --all-targets --locked -- -D warnings && cargo test --release --locked
git add -A && git commit -m "fix(tsconfig): skip a broken base jsconfig without a crash"
```

Expected: every gate passes, and one commit.
