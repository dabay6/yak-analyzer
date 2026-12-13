//! Starts the built binary's `explain-export`, `explain-file` and `import-path` on made-up projects, and
//! checks what each answers and what it refuses (MCP server spec TOOL-5 to TOOL-8, CLI-1, CLI-3, CHK-5,
//! ANS-4).

#[expect(
    dead_code,
    reason = "the shared project helpers include reading a document's paths and notices, which these tests do not need"
)]
#[path = "support/project.rs"]
mod project;

use serde_json::{Value, json};

use project::{Project, printed, stopped};

/// A project of one package whose entry point imports a value and a type that share a name, and a type
/// from another file; with an export used only in its own file, one used nowhere, and a file nothing
/// reaches whose import cannot be followed.
fn made(name: &str) -> Project {
    let project = Project::new(name);

    project
        .write("package.json", r#"{ "name": "app", "main": "./src/index.ts" }"#)
        .write(
            "src/index.ts",
            "import { Thing } from './things';\nimport type { Shape } from './shapes';\n\nexport const start = \
             (shape: Shape): number => Thing + shape.size;\n",
        )
        .write(
            "src/things.ts",
            "export const Thing = 1;\nexport type Thing = number;\nexport const spare = 2;\nexport const inner = \
             3;\nconsole.log(inner);\n",
        )
        .write("src/shapes.ts", "export interface Shape {\n  size: number;\n}\n")
        .write(
            "src/loader.ts",
            "export const load = (name: string): Promise<unknown> => import(name);\n",
        )
        .commit();

    project
}

/// Runs an explain command in the checkout with the options given, and returns its document.
fn asked(project: &Project, command: &str, options: &[&str]) -> Value {
    printed(&project.start(command, |binary| {
        binary.args(options);
    }))
}

/// The one line an explain command stopped with, with the options given.
fn refused(project: &Project, command: &str, options: &[&str]) -> String {
    stopped(&project.start(command, |binary| {
        binary.args(options);
    }))
}

#[test]
fn explain_export_answers_each_export_of_the_name_its_uses_and_its_finding() {
    let project = made("explain-export");
    let thing = asked(
        &project,
        "explain-export",
        &["--path", "src/things.ts", "--name", "Thing"],
    );

    // The reading holds a value and a type that share a name as one export, the value, where the name is
    // first written; it is answered with the uses of the name (spec TOOL-5, TOOL-8).
    assert_eq!(thing["path"], json!("src/things.ts"));
    assert_eq!(thing["name"], json!("Thing"));
    assert_eq!(
        thing["exports"],
        json!([{ "column": 14, "finding": null, "kind": "value", "line": 1, "used": true, "usedInFile": false }])
    );
    assert_eq!(
        thing["uses"],
        json!([{ "by": "src/index.ts", "entry": null, "file": "src/things.ts", "line": 4, "name": "Thing" }])
    );
    assert_eq!(thing["entry"], json!([]));
    assert_eq!(thing["reached"], json!(true));
    assert_eq!(thing["text"], json!(false));
    // A used export lists no files with imports that cannot be followed.
    assert_eq!(thing["unfollowed"], json!([]));
    assert_eq!(thing["interfaceVersion"], json!(1));

    // An unused export carries its dead-code finding, as the audit reports it, and the files whose
    // imports cannot be followed (spec TOOL-8, design ENT-6).
    let spare = asked(
        &project,
        "explain-export",
        &["--path", "src/things.ts", "--name", "spare"],
    );
    let audit = printed(&project.start("audit", |binary| {
        binary.args(["--rule", "unused-export", "--path", "src/things.ts"]);
    }));
    let fingerprints: Vec<&Value> = audit["runs"][0]["results"]
        .as_array()
        .expect("a list of results")
        .iter()
        .map(|result| &result["partialFingerprints"]["yakAnalyzer/v1"])
        .collect();

    assert_eq!(spare["exports"][0]["used"], json!(false));
    assert_eq!(spare["exports"][0]["finding"]["rule"], json!("unused-export"));
    assert!(
        fingerprints.contains(&&spare["exports"][0]["finding"]["fingerprint"]),
        "{spare}"
    );
    assert_eq!(spare["uses"], json!([]));
    assert_eq!(
        spare["unfollowed"],
        json!([{ "computedImports": 1, "path": "src/loader.ts" }])
    );

    let inner = asked(
        &project,
        "explain-export",
        &["--path", "src/things.ts", "--name", "inner"],
    );

    assert_eq!(inner["exports"][0]["usedInFile"], json!(true));
    assert_eq!(inner["exports"][0]["finding"]["rule"], json!("unused-export"));

    // An entry point's exports are used by what starts it.
    let start = asked(
        &project,
        "explain-export",
        &["--path", "src/index.ts", "--name", "start"],
    );

    assert_eq!(start["exports"][0]["used"], json!(true));
    assert_eq!(start["uses"][0]["entry"]["from"], json!("main"), "{start}");
    assert_eq!(start["entry"][0]["from"], json!("main"), "{start}");

    // An export in a file nothing reaches has no finding of its own, so it shows the file's unused-file
    // finding, as the audit reports it (spec TOOL-8).
    let load = asked(
        &project,
        "explain-export",
        &["--path", "src/loader.ts", "--name", "load"],
    );
    let loader = asked(&project, "explain-file", &["--path", "src/loader.ts"]);

    assert_eq!(loader["findings"][0]["rule"], json!("unused-file"));
    assert_eq!(load["exports"][0]["used"], json!(false));
    assert_eq!(
        load["exports"][0]["finding"],
        json!({ "fingerprint": loader["findings"][0]["fingerprint"], "rule": "unused-file" })
    );
}

#[test]
fn explain_file_answers_the_file_s_place_in_the_import_graph() {
    let project = made("explain-file");
    let things = asked(&project, "explain-file", &["--path", "./src/things.ts"]);

    assert_eq!(things["path"], json!("src/things.ts"));
    assert_eq!(things["kind"], json!("script"));
    assert_eq!(things["package"], json!("."));
    assert_eq!(things["tracked"], json!(true));
    assert_eq!(
        [&things["data"], &things["generated"], &things["unreported"]],
        [&json!(false), &json!(false), &json!(false)]
    );
    assert_eq!(things["reached"], json!(true));
    assert_eq!(
        things["importers"],
        json!([{ "line": 1, "path": "src/index.ts", "specifier": "./things" }])
    );
    assert_eq!(things["imports"], json!([]));
    assert_eq!(
        things["exports"],
        json!([
            { "kind": "value", "line": 1, "name": "Thing", "used": true },
            { "kind": "value", "line": 3, "name": "spare", "used": false },
            { "kind": "value", "line": 4, "name": "inner", "used": false },
        ])
    );
    assert_eq!(things["computedImports"], json!(0));

    let rules: Vec<(&Value, &Value)> = things["findings"]
        .as_array()
        .expect("a list of findings")
        .iter()
        .map(|finding| (&finding["rule"], &finding["line"]))
        .collect();

    assert_eq!(
        rules,
        [
            (&json!("unused-export"), &json!(3)),
            (&json!("unused-export"), &json!(4))
        ]
    );

    // An entry point's sources, and its imports as `graph` prints them (spec TOOL-6).
    let index = asked(&project, "explain-file", &["--path", "src/index.ts"]);
    let graph = project.graph();
    let listed = graph["files"]
        .as_array()
        .expect("a list of files")
        .iter()
        .find(|file| file["path"] == json!("src/index.ts"))
        .expect("the entry point is listed");

    assert_eq!(index["imports"], listed["imports"]);
    assert_eq!(index["entry"][0]["from"], json!("main"));
    assert_eq!(index["importers"], json!([]));

    // A file git does not track and nothing reaches carries its unused-file finding.
    project.write("src/draft.ts", "export const draft = 1;\n");

    let draft = asked(&project, "explain-file", &["--path", "src/draft.ts"]);

    assert_eq!(draft["tracked"], json!(false));
    assert_eq!(draft["reached"], json!(false));
    assert_eq!(draft["findings"][0]["rule"], json!("unused-file"));
    assert_eq!(draft["findings"][0]["line"], Value::Null);
}

#[test]
fn import_path_answers_the_shortest_chain_the_first_found_of_its_length() {
    let project = Project::new("explain-import-path");

    project
        .write("package.json", r#"{ "name": "app", "main": "./src/index.ts" }"#)
        .write("src/index.ts", "import './a';\nimport './b';\n")
        .write("src/a.ts", "import './c';\n")
        .write("src/b.ts", "export * from './c';\n")
        .write("src/c.ts", "import type { T } from './d';\nexport const c: T = 1;\n")
        .write("src/d.ts", "export type T = 1;\n")
        .commit();

    let path = |from: &str, to: &str| asked(&project, "import-path", &["--from", from, "--to", to]);
    let hops = |document: &Value| -> Vec<(String, String, u64, bool)> {
        document["hops"]
            .as_array()
            .expect("a list of hops")
            .iter()
            .map(|hop| {
                (
                    hop["from"].as_str().expect("a file").to_owned(),
                    hop["specifier"].as_str().expect("a specifier").to_owned(),
                    hop["line"].as_u64().expect("a line"),
                    hop["typeOnly"].as_bool().expect("true or false"),
                )
            })
            .collect()
    };
    let to_c = path("src/index.ts", "src/c.ts");

    // Of the two chains of two hops, the one through the earlier import (spec TOOL-7).
    assert_eq!(to_c["reachable"], json!(true));
    assert_eq!(
        hops(&to_c),
        [
            ("src/index.ts".to_owned(), "./a".to_owned(), 1, false),
            ("src/a.ts".to_owned(), "./c".to_owned(), 1, false),
        ]
    );
    assert_eq!(to_c["hops"][1]["to"], json!("src/c.ts"));

    // A type-only import counts, and says so.
    let to_d = path("src/index.ts", "src/d.ts");

    assert_eq!(to_d["hops"].as_array().map(Vec::len), Some(3));
    assert_eq!(to_d["hops"][2]["typeOnly"], json!(true));

    // A re-export counts.
    let through_b = path("src/b.ts", "src/c.ts");

    assert_eq!(hops(&through_b), [("src/b.ts".to_owned(), "./c".to_owned(), 1, false)]);

    // A file to itself is reachable with no hops; no chain is not reachable.
    assert_eq!(path("src/a.ts", "src/a.ts")["reachable"], json!(true));
    assert_eq!(path("src/a.ts", "src/a.ts")["hops"], json!([]));

    let back = path("src/d.ts", "src/index.ts");

    assert_eq!(back["reachable"], json!(false));
    assert_eq!(back["hops"], json!([]));
}

#[test]
fn a_name_the_file_only_re_exports_is_refused_with_where_it_comes_from() {
    let project = Project::new("explain-re-export");

    project
        .write("package.json", r#"{ "name": "app", "main": "./src/index.ts" }"#)
        .write(
            "src/index.ts",
            "export { Thing } from './things';\nexport * from './shapes';\nexport const own = 1;\n",
        )
        .write("src/things.ts", "export const Thing = 1;\n")
        .write("src/shapes.ts", "export interface Shape {\n  size: number;\n}\n")
        .commit();

    let named = refused(
        &project,
        "explain-export",
        &["--path", "src/index.ts", "--name", "Thing"],
    );

    assert!(
        named.contains(
            "`src/index.ts` declares no `Thing`: it re-exports it from `./things` (line 1), which leads to \
             `src/things.ts`; ask about the file that declares it. It declares `own`"
        ),
        "{named}"
    );

    let starred = refused(
        &project,
        "explain-export",
        &["--path", "src/index.ts", "--name", "Shape"],
    );

    assert!(
        starred.contains(
            "`src/index.ts` declares no `Shape`; it declares `own`, and re-exports every export of `./shapes` \
             (line 2), which leads to `src/shapes.ts`, where `Shape` may be declared"
        ),
        "{starred}"
    );
}

#[test]
fn a_name_the_file_re_exports_renamed_or_as_a_namespace_is_refused_with_the_name_it_comes_from() {
    let project = Project::new("explain-re-export-renamed");

    project
        .write("package.json", r#"{ "name": "app", "main": "./src/index.ts" }"#)
        .write(
            "src/index.ts",
            "export { Thing as Other } from './things';\nexport * as shapes from './shapes';\nexport const own = 1;\n",
        )
        .write("src/things.ts", "export const Thing = 1;\n")
        .write("src/shapes.ts", "export interface Shape {\n  size: number;\n}\n")
        .commit();

    let renamed = refused(
        &project,
        "explain-export",
        &["--path", "src/index.ts", "--name", "Other"],
    );

    assert!(
        renamed.contains(
            "`src/index.ts` declares no `Other`: it re-exports `Thing` from `./things` (line 1), which leads to \
             `src/things.ts`, as `Other`; ask about `Thing` in the file that declares it. It declares `own`"
        ),
        "{renamed}"
    );

    let namespace = refused(
        &project,
        "explain-export",
        &["--path", "src/index.ts", "--name", "shapes"],
    );

    assert!(
        namespace.contains(
            "`src/index.ts` declares no `shapes`: it re-exports every export of `./shapes` (line 2), which leads \
             to `src/shapes.ts`, as the namespace `shapes`; ask about its names in the file that declares them. \
             It declares `own`"
        ),
        "{namespace}"
    );
}

#[test]
fn refuses_a_file_the_checkout_does_not_hold_a_name_it_does_not_export_and_a_path_that_leaves_the_root() {
    let project = made("explain-refusals");

    let named = refused(
        &project,
        "explain-export",
        &["--path", "src/things.ts", "--name", "nothing"],
    );

    assert!(
        named.contains("exports no `nothing`; it exports `Thing`, `inner`, `spare`"),
        "{named}"
    );

    let unread = refused(
        &project,
        "explain-export",
        &["--path", "package.json", "--name", "name"],
    );

    assert!(unread.contains("does not read `package.json`"), "{unread}");

    let missing = refused(&project, "explain-file", &["--path", "src/none.ts"]);

    assert!(missing.contains("holds no file `src/none.ts`"), "{missing}");

    let missing_end = refused(
        &project,
        "import-path",
        &["--from", "src/index.ts", "--to", "src/none.ts"],
    );

    assert!(missing_end.contains("holds no file `src/none.ts`"), "{missing_end}");

    for options in [
        ["--from", "../elsewhere.ts", "--to", "src/index.ts"],
        ["--from", "src/index.ts", "--to", "src\\things.ts"],
    ] {
        let leaving = refused(&project, "import-path", &options);

        assert!(leaving.contains("leaves the root"), "{leaving}");
    }
}
