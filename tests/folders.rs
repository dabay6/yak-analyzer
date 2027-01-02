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
