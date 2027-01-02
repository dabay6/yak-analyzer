# What yakshaver's swap needs from the analyzer: implementation plan

**Goal:** A release of the analyzer that yakshaver can put in fallow's place: a folder that is no package takes nothing
from a pack, a key a project may not state is named, and npm states the interface version.

**Architecture:** One function in `src/reading.rs`, `counted`, takes the folders that don't count out of a checkout's
hand-off file, and the three readings of a checkout start from what it gives. The check of a hand-off file's form
(`src/hand_off.rs`) no longer looks at what a project declares, so the check of the declarations, which names the key,
gets to it. The npm package's `package.json` gains one field, which a test compares with the program's own number.

**Spec:** docs/specs/2027-01-01-yakshaver-swap-needs-design.md

**Implements:** FOLD-1 to FOLD-8, FORM-1 to FORM-4, META-1 to META-3

All of this was built on Linux in a scratch clone of this branch before the plan was written, one commit a task, and a
script made the blocks from those commits. Each task's tests failed without its code and passed with it. With the three in
place, these passed: `cargo fmt`, clippy, all 725 Rust tests, the node tests, the Python reader's tests and the commit
check. Nothing was run on Windows or macOS; CI runs there.

FOLD-8's comparison was tried on that build too. On yakshaver and one other repository of the swap's comparison, its
findings and notices are the same as 0.21.0's, 414 and 116 findings, with 2 and 9 folders left out.

## Global constraints

- Interface version 1 and hand-off formats 1 and 2 keep their numbers (the spec's anti-goals).
- A store's file, format 2, goes on using every listed folder (FOLD-6).
- No name of a private repository goes into this one (`CONTRIBUTING.md`).
- No dependency is added.

## The decisions this plan makes

Each is the session's call.

1. **The folders are cut from a copy of the hand-off file,** at the start of each of a checkout's three readings: `read`,
   `entries` and `lists`. The code that uses the folders doesn't change, and a store's reading doesn't pass there. The base
   of an `audit` is read by `read` too, with its own list of files, which is what FOLD-3 asks.
2. **Three existing tests get a `package.json`** in the folders they list, since they were written as packages and had
   none. What they check stays the same, but that one of them now finds one package where it found none.
3. **FOLD-7's tests have a file of their own,** `tests/folders.rs`. The one on a store is in `tests/store.rs`, beside the
   helpers it needs. It passes before the change as well, since it holds what must not change.
4. **Format 2's schema says "any JSON"** for a project's declarations in the words it uses for a pack's.
5. **The field is the last in `package.json`,** which release-please doesn't rewrite: it changes the versions it is told
   of, and nothing else.

## Review focus

- **A base read with a hand-off file** whose folders no longer exist there. Such a folder has no `package.json` at the
  base and is left out. A test covers a folder whose `package.json` the branch added, and one it removed.
- **A large checkout.** Each listed folder is looked up in the whole list of files, in each reading. yak lists some tens of
  folders at the most in the repositories here, so this is far below the cost of a reading. The live check times nothing.
- **The MCP server** reads through the same three functions, so its tools follow. The live check asks one of them.

### Task 1: Leave out a listed folder that is no package

**Implements:** FOLD-1 to FOLD-7

**Test:** `cargo test --release --locked --test folders && cargo test --release --locked --test store a_packs_data_glob`

**Files:**
- Create:
  - `tests/folders.rs`
- Modify:
  - `src/hand_off.rs`
  - `src/reading.rs`
  - `tests/entries.rs`
  - `tests/packages.rs`
  - `tests/store.rs`

**Interfaces:**
- Consumes: `HandOff::folders`; `packages::manifest_path(folder)`; each reading's `Listing`.
- Produces: `counted(handed, files) -> Option<HandOff>` in `src/reading.rs`; `HandOff` is `Clone`.

- [ ] **Step 1: Write the failing test.** It fails because the files in the folder with no `package.json` are entry points, data or generated.

```rust edit path=tests/entries.rs
<<<<<<< find

    project
        .write(
            "packages/app/vitest.config.ts",
=======

    project
        .write("packages/app/package.json", "{}")
        .write(
            "packages/app/vitest.config.ts",
>>>>>>> replace
<<<<<<< find

    project
        .write(
            "apps/book/.storybook/main.ts",
=======

    project
        .write("apps/book/package.json", "{}")
        .write("packages/a/package.json", "{}")
        .write(
            "apps/book/.storybook/main.ts",
>>>>>>> replace
```

```rust path=tests/folders.rs
//! Runs the built binary on made-up projects where yak lists a folder that has no `package.json`, and
//! checks that what a pack declares does not apply there (swap needs spec FOLD-1 to FOLD-5, FOLD-7).

#[expect(
    dead_code,
    reason = "the shared project helpers include running `graph` with no hand-off file and the line of a run that stops, which these tests do not need"
)]
#[path = "common/project.rs"]
mod project;

use serde_json::{Value, json};

use project::{Project, notices, printed};

/// One stack named `typescript` whose pack declares what is given.
#[expect(
    clippy::needless_pass_by_value,
    reason = "taken by value so that each test passes its `json!` declarations as they are"
)]
fn stack(pack: Value) -> Value {
    json!([{ "name": "typescript", "interfaceVersion": 1, "pack": pack, "project": {} }])
}

/// The document a command prints for the checkout with the hand-off file and the options given. The run
/// must succeed and write no line.
fn document(project: &Project, command: &str, hand_off: &str, options: &[&str]) -> Value {
    printed(&project.start(command, |binary| {
        binary.args(["--hand-off", hand_off]).args(options);
    }))
}

/// The paths of the entry points a document lists.
fn entries(document: &Value) -> Vec<&str> {
    document["entries"]
        .as_array()
        .expect("a list of entry points")
        .iter()
        .map(|entry| entry["path"].as_str().expect("a path"))
        .collect()
}

/// The files a document marks as the key given, `data` or `generated`.
fn marked<'d>(document: &'d Value, key: &str) -> Vec<&'d str> {
    document["files"]
        .as_array()
        .expect("a list of files")
        .iter()
        .filter(|file| file[key] == json!(true))
        .map(|file| file["path"].as_str().expect("a path"))
        .collect()
}

/// The findings of a report with the rule given: each one's file, and whether it is new where the run says.
fn found<'r>(report: &'r Value, rule: &str) -> Vec<(&'r str, Option<&'r str>)> {
    report["runs"][0]["results"]
        .as_array()
        .expect("a list of results")
        .iter()
        .filter(|result| result["ruleId"] == json!(rule))
        .map(|result| {
            (
                result["locations"][0]["physicalLocation"]["artifactLocation"]["uri"]
                    .as_str()
                    .expect("a file"),
                result["baselineState"].as_str(),
            )
        })
        .collect()
}

#[test]
fn a_packs_globs_apply_in_a_listed_package_and_not_in_a_listed_folder_with_no_package_json() {
    let project = Project::new("folders-globs");

    project
        .write("package.json", r#"{ "name": "app", "main": "./src/main.js" }"#)
        .write("src/main.js", "")
        .write("test/tsconfig.json", "{}")
        .write("packages/lib/package.json", "{}");

    for folder in ["test", "packages/lib"] {
        project
            .write(&format!("{folder}/index.js"), "")
            .write(&format!("{folder}/fixtures/a.js"), "")
            .write(&format!("{folder}/gen/a.js"), "");
    }

    project.commit();

    let hand_off = project.hand_off(
        &project.root,
        &[".", "packages/lib", "test"],
        stack(json!({ "entries": ["index.js"], "data": ["fixtures/**"], "generated": ["gen/**"] })),
    );
    let graph = document(&project, "graph", &hand_off, &[]);

    assert_eq!(entries(&graph), ["packages/lib/index.js", "src/main.js"]);
    assert_eq!(marked(&graph, "data"), ["packages/lib/fixtures/a.js"]);
    assert_eq!(marked(&graph, "generated"), ["packages/lib/gen/a.js"]);
    assert_eq!(notices(&graph), Vec::<&str>::new());
    assert_eq!(
        found(&document(&project, "audit", &hand_off, &[]), "unused-file"),
        [
            ("test/fixtures/a.js", None),
            ("test/gen/a.js", None),
            ("test/index.js", None)
        ]
    );
}

#[test]
fn a_file_in_a_folder_left_out_is_read_from_the_folder_above_it() {
    let project = Project::new("folders-above");

    project
        .write("package.json", "{}")
        .write("checks/b.js", "")
        .write("tools/start.js", "")
        .write("test/tsconfig.json", "{}")
        .write("test/only.config.js", "export default {};\n")
        .write(
            "test/runner.config.js",
            "export default { include: ['checks/*.js'] };\n",
        )
        .write("test/checks/a.js", "")
        .write("test/ci.yml", "jobs:\n  check:\n    run: node tools/start.js\n")
        .write("test/tools/start.js", "")
        .commit();

    let configured = |file: &str| {
        json!({
            "file": file,
            "property": ["include"],
            "value": "globs",
            "relativeTo": "detection",
            "default": []
        })
    };
    let hand_off = project.hand_off(
        &project.root,
        &[".", "test"],
        stack(json!({
            "configEntries": [configured("**/runner.config.js"), configured("only.config.js")],
            "commandFiles": [{ "file": "**/ci.yml", "commands": [["jobs", "*", "run"]] }]
        })),
    );

    // The configuration file's value and the command's folder are the root's, and a glob that names a file
    // of the folder itself finds none there.
    assert_eq!(
        entries(&document(&project, "graph", &hand_off, &[])),
        ["checks/b.js", "test/runner.config.js", "tools/start.js"]
    );
}

#[test]
fn a_packs_internal_path_names_a_package_only_from_a_folder_that_counts() {
    let project = Project::new("folders-internal");

    project
        .write("package.json", "{}")
        .write("libs/tsconfig.json", "{}")
        .write("libs/ui/package.json", r#"{ "name": "ui", "exports": "./index.js" }"#)
        .write("libs/ui/index.js", "")
        .commit();

    let hand_off = project.hand_off(
        &project.root,
        &[".", "libs", "libs/ui"],
        stack(json!({ "internal": ["ui"] })),
    );

    assert_eq!(
        entries(&document(&project, "graph", &hand_off, &[])),
        ["libs/ui/index.js"]
    );

    project.write("libs/package.json", "{}");

    assert_eq!(
        entries(&document(&project, "graph", &hand_off, &[])),
        Vec::<&str>::new()
    );
}

#[test]
fn the_root_counts_with_no_package_json_and_a_glob_that_matches_only_in_a_folder_left_out_matches_nothing() {
    let project = Project::new("folders-root");

    project
        .write("start.js", "")
        .write("test/tsconfig.json", "{}")
        .write("test/only.js", "")
        .write("test/fixtures/a.js", "")
        .commit();

    let hand_off = project.hand_off(
        &project.root,
        &[".", "test"],
        stack(json!({ "entries": ["start.js", "only.js"], "data": ["fixtures/**"] })),
    );
    let graph = document(&project, "graph", &hand_off, &[]);

    assert_eq!(entries(&graph), ["start.js"]);
    assert_eq!(notices(&graph), ["glob-matches-nothing", "glob-matches-nothing"]);
}

#[test]
fn each_side_of_a_base_decides_from_its_own_files() {
    let project = Project::new("folders-base");

    project
        .write("package.json", r#"{ "name": "app", "main": "./main.js" }"#)
        .write("main.js", "")
        .write("lib/package.json", "{}")
        .write("lib/index.js", "")
        .write("test/tsconfig.json", "{}")
        .write("test/index.js", "")
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project.git(&["rm", "--quiet", "lib/package.json"]);
    project.write("test/package.json", "{}").commit();

    let hand_off = project.hand_off(
        &project.root,
        &[".", "lib", "test"],
        stack(json!({ "entries": ["index.js"] })),
    );

    // The branch took `lib`'s `package.json` away, so its file is newly unused, and gave `test` one.
    assert_eq!(
        found(
            &document(&project, "audit", &hand_off, &["--base", "main"]),
            "unused-file"
        ),
        [("lib/index.js", Some("new"))]
    );
}

#[test]
fn the_duplication_command_looks_in_the_same_files_as_audit() {
    let project = Project::new("folders-duplication");
    let body = "  const total = items.length;\n  if (total > 10) {\n    return total * 2;\n  }\n  return total;\n";
    let twice = format!("export function a(items) {{\n{body}}}\nexport function b(items) {{\n{body}}}\n");

    project
        .write("package.json", "{}")
        .write("lib/package.json", "{}")
        .write("lib/fixtures/a.js", &twice)
        .write("test/tsconfig.json", "{}")
        .write("test/fixtures/a.js", &twice)
        .commit();

    let hand_off = project.hand_off(
        &project.root,
        &[".", "lib", "test"],
        stack(json!({ "data": ["fixtures/**"], "duplicationMinimum": 15 })),
    );
    let duplication = document(&project, "duplication", &hand_off, &[]);
    let copies: Vec<&str> = duplication["groups"]
        .as_array()
        .expect("a list of groups")
        .iter()
        .flat_map(|group| group["copies"].as_array().expect("a list of copies"))
        .map(|copy| copy["path"].as_str().expect("a path"))
        .collect();

    assert_eq!(copies, ["test/fixtures/a.js", "test/fixtures/a.js"]);
    assert_eq!(
        found(&document(&project, "audit", &hand_off, &[]), "duplication"),
        [("test/fixtures/a.js", None)]
    );
}
```

```rust edit path=tests/packages.rs
<<<<<<< find
        .write("fixtures/broken/tsconfig.json", "{ not json")
=======
        .write("fixtures/broken/tsconfig.json", "{ not json")
        .write("packages/app/package.json", "{}")
>>>>>>> replace
<<<<<<< find
    assert_eq!(document["packages"], json!([]));
=======
    assert_eq!(document["packages"].as_array().map(Vec::len), Some(1));
    assert_eq!(document["packages"][0]["folder"], json!("packages/app"));
>>>>>>> replace
```

```rust edit path=tests/store.rs
<<<<<<< find
            .any(|(project, file, _)| project == "acme/web" && file == "src/app.ts"),
=======
            .any(|(project, file, _)| project == "acme/web" && file == "src/app.ts"),
        "{document}"
    );
}

#[test]
fn a_packs_data_glob_still_applies_in_a_listed_folder_with_no_package_json() {
    let web = Project::new("store-folder-with-no-manifest");

    web.write("services/api/src/greet.ts", "export const greet = () => 1;\n")
        .write(
            "services/api/src/app.ts",
            "import { greet } from \"./greet\";\n\nexport const app = () => greet();\n",
        )
        .write(
            "services/api/fixtures/use.ts",
            "import { greet } from \"../src/greet\";\n\nexport const use = () => greet();\n",
        )
        .commit();

    let mut project = member("acme/web", &web, &json!([]));

    project["detection"]["folders"] = json!([".", "services/api"]);
    project["stacks"] = json!([{
        "name": "typescript",
        "interfaceVersion": 1,
        "pack": { "data": ["fixtures/**"] },
        "project": {}
    }]);

    let hand_off = store(&web.home, &[project], &[]);
    let document = printed(&run(
        &web,
        "impact",
        &hand_off,
        &["--project", "acme/web", "--path", "services/api/src/greet.ts", "--json"],
    ));
    let files: Vec<String> = places(&document["affected"])
        .into_iter()
        .map(|(_, file, _)| file)
        .collect();

    // A project of a store may be in a language with no `package.json`, so every listed folder counts there
    // (swap needs spec FOLD-6).
    assert!(files.contains(&"services/api/src/app.ts".to_owned()), "{document}");
    assert!(
        !files.contains(&"services/api/fixtures/use.ts".to_owned()),
>>>>>>> replace
```

- [ ] **Step 2: Run it.** Expected: FAIL.

- [ ] **Step 3: Write the code.**

```rust edit path=src/hand_off.rs
<<<<<<< find
#[derive(Debug)]
=======
#[derive(Clone, Debug)]
>>>>>>> replace
```

```rust edit path=src/reading.rs
<<<<<<< find
    read_as(handed, tree, listing, notices, stages, Mode::Checkout)
=======
    let counted = counted(handed, &listing.files);

    read_as(counted.as_ref(), tree, listing, notices, stages, Mode::Checkout)
}

/// A checkout's hand-off file with only the folders that count: the root, and each folder whose own
/// `package.json` is among the reading's files. yak lists every folder where it found a stack, and a pack's
/// globs and paths are for a package's folder. A base's reading decides from the base's files, and a store's
/// reading keeps every folder, since a project in another language has no `package.json` (swap needs spec
/// FOLD-1 to FOLD-4, FOLD-6).
fn counted(handed: Option<&HandOff>, files: &[File]) -> Option<HandOff> {
    handed.map(|handed| {
        let mut counted = handed.clone();

        counted.folders.retain(|folder| {
            let manifest = packages::manifest_path(folder);

            folder == "." || files.iter().any(|file| file.path == manifest)
        });

        counted
    })
>>>>>>> replace
<<<<<<< find
    read_as(handed, tree, listing, notices, &mut Stages::new(false), Mode::Entries)
=======
    let counted = counted(handed, &listing.files);

    read_as(
        counted.as_ref(),
        tree,
        listing,
        notices,
        &mut Stages::new(false),
        Mode::Entries,
    )
>>>>>>> replace
<<<<<<< find
    let files = listing.files.as_slice();
    let marks = marks::apply(files, handed, &mut notices)?;
=======
    let files = listing.files.as_slice();
    let counted = counted(handed, files);
    let handed = counted.as_ref();
    let marks = marks::apply(files, handed, &mut notices)?;
>>>>>>> replace
```

- [ ] **Step 4: Run the test again, then commit.**

```bash
git add -A && git commit -m "fix: leave out a listed folder that is no package"
```

Expected: PASS, and the commit is made.

### Task 2: Name the key a project may not state

**Implements:** FORM-1 to FORM-4

**Test:** `cargo test --release --locked --bin yak-analyzer hand_off:: && cargo test --release --locked --test hand-off --test hand-off-schema && node --test scripts/hand-off-schema.test.mjs`

**Files:**
- Modify:
  - `scripts/hand-off-schema.test.mjs`
  - `src/hand_off.rs`
  - `src/hand_off/store/tests.rs`
  - `tests/hand-off-schema.rs`
  - `tests/hand-off.rs`
  - `tests/hand-off/README.md`
  - `tests/hand-off/hand-off-1.schema.json`
  - `tests/hand-off/hand-off-2.schema.json`

**Interfaces:**
- Consumes: `declarations::check(stacks)`, which both formats already run after the form.
- Produces: a form check that takes any JSON value as a project's declaration, and both formats' schemas to match.

- [ ] **Step 1: Write the failing test.** It fails because the analyzer still refuses the value as a fault of the form, and the schemas and the note beside them are the old ones.

```js edit path=scripts/hand-off-schema.test.mjs
<<<<<<< find
  assert.ok(note.includes('dabay6/yakshaver#213'));
=======
  assert.ok(note.includes('dabay6/yakshaver#425'));
>>>>>>> replace
```

```rust edit path=src/hand_off/store/tests.rs
<<<<<<< find
#[test]
fn the_schema_accepts_what_the_analyzer_reads_and_refuses_what_it_refuses() {
=======
#[test]
fn the_schema_takes_any_value_of_a_projects_and_the_declarations_check_names_the_key() {
    let mut handed = document();

    handed["projects"][0]["stacks"][0]["project"] = json!({ "commandFiles": [{ "file": "ci.yml" }] });

    let stop = checked(&handed, SHOWN).expect_err("only a pack may state the key");

    assert!(accepted(&handed));
    assert_eq!(
        stop.text(),
        "cannot use the declaration `commandFiles` that the project states for the stack `csharp`: only a pack \
         may state this key; change it in the project's own declarations"
    );
}

#[test]
fn the_schema_accepts_what_the_analyzer_reads_and_refuses_what_it_refuses() {
>>>>>>> replace
```

```rust edit path=tests/hand-off-schema.rs
<<<<<<< find
    let mut odd_project_value = plain.clone();
=======
>>>>>>> replace
<<<<<<< find
    odd_project_value["stacks"][0]["project"]["data"] = json!({ "globs": [] });
=======
>>>>>>> replace
<<<<<<< find
        ("a project value that is neither a list nor a number", odd_project_value),
=======
>>>>>>> replace
<<<<<<< find
        assert_eq!(output.status.code(), Some(1), "{name}");
    }
}
=======
        assert_eq!(output.status.code(), Some(1), "{name}");
    }
}

#[test]
fn the_schema_takes_any_value_of_a_projects_and_the_analyzer_still_refuses_one_it_cannot_use() {
    let place = folder("schema-project-value");
    let mut handed = document(&place);

    handed["stacks"][0]["project"]["data"] = json!({ "globs": [] });

    let output = run(&["graph", "--hand-off", &written(&place, &handed)]);

    assert!(accepted(&handed));
    assert_eq!(output.status.code(), Some(1));
}
>>>>>>> replace
```

```rust edit path=tests/hand-off.rs
<<<<<<< find
    let cases: [(&str, Value, &str); 22] = [
=======
    let cases: [(&str, Value, &str); 21] = [
>>>>>>> replace
<<<<<<< find
            "/stacks/0/project/data",
            json!({ "globs": [] }),
            "`stacks[0].project.data` must be a list of text or a positive whole number",
        ),
        (
=======
>>>>>>> replace
<<<<<<< find
            "{line}"
=======
            "{line}"
        );
    }
}

#[test]
fn leaves_what_a_project_may_state_to_the_declarations_check_which_names_the_key() {
    let place = folder("hand-off-project-value");

    for (key, value, problem) in [
        (
            "commandFiles",
            json!([{ "file": "ci.yml", "commands": [["jobs", "*", "run"]] }]),
            "only a pack may state this key",
        ),
        ("data", json!({ "globs": [] }), "its value must be a list of globs"),
        (
            "cyclomaticLimit",
            json!(-1),
            "its value must be a positive whole number",
        ),
    ] {
        let mut handed = document(&place);

        handed["stacks"][0]["project"] = json!({ key: value });

        assert_eq!(
            stopped(&["graph", "--hand-off", &written(&place, &handed)]),
            format!(
                "yak-analyzer: cannot use the declaration `{key}` that the project states for the stack \
                 `typescript`: {problem}; change it in the project's own declarations"
            )
>>>>>>> replace
```

- [ ] **Step 2: Run it.** Expected: FAIL.

- [ ] **Step 3: Write the code, the two schemas and the note beside them.**

```rust edit path=src/hand_off.rs
<<<<<<< find
        if let Some((key, _)) = project.iter().find(|(_, value)| !is_project_value(value)) {
            return Err(format!(
                "`stacks[{index}].project.{key}` must be a list of text or a positive whole number"
            ));
        }

=======
>>>>>>> replace
<<<<<<< find
}

/// Whether a value is one the format lets a project state: a list of text, or a positive whole number.
fn is_project_value(value: &Value) -> bool {
    match value {
        Value::Array(entries) => entries.iter().all(Value::is_string),
        other => other
            .as_u64()
            .is_some_and(|number| (1..=LARGEST_NUMBER).contains(&number)),
    }
=======
>>>>>>> replace
```

```md edit path=tests/hand-off/README.md
<<<<<<< find
- **Pull request:** dabay6/yakshaver#213, not merged when the copy was made
- **Commit:** `0a47b4e134711667010446b046e65aee0bc31540`
- **SHA-256 of the file, with line feeds:** `1f0a37fe9c6b7e4c78fbf0de599d13a6f73b20405eb1f4bcd58c1cbae319b948`
=======
- **Pull request:** dabay6/yakshaver#425, not merged when the copy was made
- **Commit:** `038ad79cbe49f51ef7fb3f81a4886e800a9ba2f7`
- **SHA-256 of the file, with line feeds:** `d69e0a325cc21a64fda0c5799b728eb5dd2948608bb0b91abdcd6be3203760e2`
>>>>>>> replace
```

```json edit path=tests/hand-off/hand-off-1.schema.json
<<<<<<< find
          "description": "The folders, each relative to `root` with forward slashes. The first is `.`, the root itself; the rest are the workspace roots."
=======
          "description": "The folders, each relative to `root` with forward slashes. The first is `.`, the root itself, always there; the rest are every other folder where yak found a stack in force, whether or not it holds a package."
>>>>>>> replace
<<<<<<< find
          "description": "True when detection stopped at its limit of folders, so `folders` is not the whole workspace."
=======
          "description": "True when git could not list the checkout's files and yak's search of the workspace's folders instead stopped at its limit, so `folders` may lack some."
>>>>>>> replace
<<<<<<< find
      "description": "The folders yak looked in for stacks: the checkout root and the workspace roots."
=======
      "description": "The folders where yak found the stacks in force, the checkout root always among them."
>>>>>>> replace
<<<<<<< find
            "description": "The interface version the stack's declarations file says it was written for. Absent only when the stack has no declarations file for this tool server; `pack` and `project` are then empty.",
=======
            "description": "The interface version the stack's declarations file says it was written for. yak always states it; a file written by hand may leave it out.",
>>>>>>> replace
<<<<<<< find
              "anyOf": [
                {
                  "type": "array",
                  "items": {
                    "type": "string"
                  }
                },
                {
                  "type": "integer",
                  "exclusiveMinimum": 0,
                  "maximum": 9007199254740991
                }
              ]
            },
            "description": "The project's own declarations under this stack, kept apart from the pack's: each key with a list of globs or paths, or a positive whole number."
=======
              "$ref": "#/$defs/__schema0"
            },
            "description": "The project's own declarations under this stack, kept apart from the pack's: each key with its value. yak writes a list of globs or paths, or a positive whole number; the format takes any JSON, so that a tool can name a key only a pack may state."
>>>>>>> replace
<<<<<<< find
      "description": "The stacks that carry declarations for this tool server, in the stacks' order. The stack whose audit is running is always among them."
=======
      "description": "The stacks in force that carry declarations for this tool server, in the stacks' order. They are the same whichever stack's audit is running."
>>>>>>> replace
<<<<<<< find
  "description": "What yak hands a tool server for one checkout: where the checkout is, where yak looked for stacks, and the declarations in force, with the pack's and the project's kept apart. yak replaces the file whole each time it runs the tool. A reader ignores a top-level field it does not know.",
=======
  "description": "What yak hands a tool server for one checkout: where the checkout is, where yak found stacks, and the declarations in force, with the pack's and the project's kept apart. There is one file for each checkout and tool server, and yak replaces it whole when what it holds changes. A reader ignores a top-level field it does not know.",
>>>>>>> replace
```

```json edit path=tests/hand-off/hand-off-2.schema.json
<<<<<<< find
          "additionalProperties": {
            "anyOf": [
              { "type": "array", "items": { "type": "string" } },
              { "type": "integer", "exclusiveMinimum": 0, "maximum": 9007199254740991 }
            ]
          },
          "description": "The project's own declarations under this stack."
=======
          "description": "The project's own declarations under this stack: each key with its value, any JSON."
>>>>>>> replace
```

- [ ] **Step 4: Run the test again, then commit.**

```bash
git add -A && git commit -m "fix: name the key a project may not state"
```

Expected: PASS, and the commit is made.

### Task 3: State the interface version in the npm package

**Implements:** META-1 to META-3

**Test:** `node --test npm/yak-analyzer/test/manifests.test.mjs scripts/contributing.test.mjs`

**Files:**
- Modify:
  - `CONTRIBUTING.md`
  - `npm/yak-analyzer/package.json`
  - `npm/yak-analyzer/test/manifests.test.mjs`
  - `scripts/contributing.test.mjs`

**Interfaces:**
- Consumes: `INTERFACE_VERSION` in `src/main.rs`.
- Produces: `yakAnalyzer.interfaceVersion` in `npm/yak-analyzer/package.json`, and the paragraph of `CONTRIBUTING.md` on it.

- [ ] **Step 1: Write the failing test.** It fails because neither the field nor the paragraph is there.

```js edit path=npm/yak-analyzer/test/manifests.test.mjs
<<<<<<< find
    assert.deepEqual(manifest.publishConfig, { access: 'public' }, manifest.name);
  }
});
=======
    assert.deepEqual(manifest.publishConfig, { access: 'public' }, manifest.name);
  }
});

test('the main package states the interface version the analyzer is built with (swap needs spec META-1, META-2)', () => {
  const source = readFileSync(join(ROOT, 'src', 'main.rs'), 'utf8');
  const built = /^const INTERFACE_VERSION: u64 = (?<version>\d+);$/mu.exec(source)?.groups?.version;

  assert.deepEqual(main.yakAnalyzer, { interfaceVersion: Number(built) });
});
>>>>>>> replace
```

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
    'cargo test --release --locked --test resolve',
=======
    'cargo test --release --locked --test resolve',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
  }
});

test('the guide says where npm states the interface version, and that the field stays there (swap needs spec META-3)', () => {
  for (const said of [
    '`yakAnalyzer.interfaceVersion` in its\n`package.json`',
    '`npm view @dabay6/yak-analyzer@<version> yakAnalyzer.interfaceVersion`',
    'The field keeps its name and place in every later interface\nversion',
>>>>>>> replace
```

- [ ] **Step 2: Run it.** Expected: FAIL.

- [ ] **Step 3: Write the field and the paragraph.**

```md edit path=CONTRIBUTING.md
<<<<<<< find

What `graph` prints is the builder's and the tests' view of a reading, not part of the interface
=======

The npm package states the interface version too, as `yakAnalyzer.interfaceVersion` in its
`package.json`, so that yakshaver can read a release's version from the registry without running it:
`npm view @dabay6/yak-analyzer@<version> yakAnalyzer.interfaceVersion`. A change that raises the version
changes both places, which a test compares. The field keeps its name and place in every later interface
version, since a reader looks there to learn the version.

What `graph` prints is the builder's and the tests' view of a reading, not part of the interface
>>>>>>> replace
```

```json edit path=npm/yak-analyzer/package.json
<<<<<<< find
    "access": "public"
=======
    "access": "public"
  },
  "yakAnalyzer": {
    "interfaceVersion": 1
>>>>>>> replace
```

- [ ] **Step 4: Run the test again, then commit.**

```bash
git add -A && git commit -m "feat: state the interface version in the npm package"
```

Expected: PASS, and the commit is made.

### Task 4: Live check

**Implements:** FOLD-1, FOLD-6, FOLD-8, FORM-2, META-1

**Check:** On the owner's Linux computer, with a release build of this branch and the published 0.21.0.

1. In a made-up project with a listed `test` folder that holds a `tsconfig.json` and no `package.json`, and a pack that
   declares `index.js` as an entry point, 0.21.0's `audit` says nothing of `test/index.js`, and the build calls it unused.
   The server's `audit` tool, asked through `serve`, answers as the command does.
2. With `commandFiles` under the project's part of the hand-off file, 0.21.0 says that the file is not format 1. The build
   names `commandFiles`, and says that only a pack may state it.
3. With files written by a yak built from yakshaver's `feat/analyzer-2-built-in-declarations`, each with at least one
   folder left out and a pack's `entries` and `configEntries`, both versions' `audit` is run on yakshaver and on one other
   repository of the swap's comparison. Each finding that differs is judged against the code. None is expected.
4. The npm package made by `node scripts/pack.mjs main` holds `yakAnalyzer.interfaceVersion` with the number that
   `yak-analyzer interface` prints.

Once the release is published, `npm view @dabay6/yak-analyzer@<version> yakAnalyzer.interfaceVersion` must print that number
too. That can only be seen after the merge, so it is no step of this check: the session that writes yakshaver's swap plan
runs it first.
