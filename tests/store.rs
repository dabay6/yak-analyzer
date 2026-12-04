//! Runs `impact` and `links` on stores of made-up projects, each a git repository of its own, read by the
//! built-in reader and by the C# and SQL readers this repository builds (yak-graph spec CMD-1 to CMD-4,
//! IMP-1 to IMP-5, SCOPE-1 to SCOPE-3, HO-4, AMD-2).

#[expect(
    dead_code,
    reason = "the shared project helpers include `graph`'s own runs and a checkout's hand-off file, which a store's tests do not need"
)]
#[path = "support/project.rs"]
mod project;

use std::fs;
use std::path::Path;
use std::process::Output;

use serde_json::{Value, json};

use project::{Project, printed, stopped};

/// The path of a reader this repository builds, by its project's folder and its assembly's name. A
/// reader not built fails the test with the one command that builds it (yak-graph spec AMD-2).
fn reader(project: &str, assembly: &str) -> String {
    let built = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/readers/bin")
        .join(project)
        .join("debug")
        .join(format!("{assembly}.dll"));

    assert!(
        built.is_file(),
        "the reader {assembly} is not built; run `dotnet test --solution readers/Readers.slnx` first"
    );

    text(&built)
}

/// A path as text.
fn text(path: &Path) -> String {
    path.to_str().expect("the test's folder is valid UTF-8").to_owned()
}

/// The entry of the C# reader this repository builds.
fn csharp() -> Value {
    json!({
        "name": "csharp",
        "version": "0.1.0",
        "extensions": [".cs", ".csproj", ".props"],
        "runtime": ".NET 10 runtime",
        "supplies": ["route", "call", "package"],
        "command": ["dotnet", reader("CSharp", "yak-reader-csharp")],
        "update": "dotnet test --solution readers/Readers.slnx"
    })
}

/// The entry of the SQL reader this repository builds.
fn sql() -> Value {
    json!({
        "name": "sql",
        "version": "0.1.0",
        "extensions": [".sql"],
        "runtime": ".NET 10 runtime",
        "supplies": ["procedure"],
        "command": ["dotnet", reader("Sql", "yak-reader-sql")],
        "update": "dotnet test --solution readers/Readers.slnx"
    })
}

/// A project of a store: its id, its checkout and the rules given.
fn member(id: &str, project: &Project, rules: &Value) -> Value {
    json!({
        "id": id,
        "root": text(&project.root),
        "detection": { "folders": ["."], "truncated": false },
        "stacks": [],
        "rules": rules
    })
}

/// Writes the hand-off file of the store `acme`, with the projects and readers given, in its own folder
/// under the first project's, and returns its path.
fn store(home: &Path, projects: &[Value], readers: &[Value]) -> String {
    let folder = home.join("store");
    let file = folder.join("hand-off.json");

    fs::create_dir_all(&folder).expect("the folder can be made");
    fs::write(
        &file,
        json!({
            "formatVersion": 2,
            "store": "acme",
            "projects": projects,
            "readers": readers
        })
        .to_string(),
    )
    .expect("the hand-off file can be written");

    text(&file)
}

/// Runs a command of the binary on the store's hand-off file, with the arguments given after it.
fn run(project: &Project, command: &str, hand_off: &str, args: &[&str]) -> Output {
    project.start(command, |binary| {
        binary.args(["--hand-off", hand_off]).args(args);
    })
}

/// A store of one TypeScript project, `acme/web`, whose `src/app.ts` calls `greet` from `src/greet.ts`,
/// in the test's folder of the name given.
fn web(name: &str) -> (Project, String) {
    let web = Project::new(name);

    web.write(
        "src/greet.ts",
        "export function greet(name: string) {\n  return `hello ${name}`;\n}\n",
    )
    .write(
        "src/app.ts",
        "import { greet } from \"./greet\";\n\nexport function main() {\n  return greet(\"world\");\n}\n",
    )
    .commit();

    let hand_off = store(&web.home, &[member("acme/web", &web, &json!([]))], &[]);

    (web, hand_off)
}

/// A store of a C# project, `acme/api`, which publishes a package and whose method `Acme.Items.Get` runs the procedure `dbo.GetItem`
/// that a SQL project, `acme/db`, declares, with the readers this repository builds, in the test's folders
/// whose names begin with the name given.
fn procedures(name: &str) -> (Project, Project, String) {
    let api = Project::new(&format!("{name}-api"));
    let db = Project::new(&format!("{name}-db"));

    api.write(
        "Api.csproj",
        "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    \
         <TargetFramework>net10.0</TargetFramework>\n  </PropertyGroup>\n</Project>\n",
    )
    .write(
        "Items.cs",
        "namespace Acme;\n\npublic static class Db\n{\n    public static object Run(string name) => name;\n}\n\n\
         public class Items\n{\n    public object Get() => Db.Run(\"dbo.GetItem\");\n}\n",
    )
    .commit();
    db.write(
        "GetItem.sql",
        "CREATE PROCEDURE dbo.GetItem\nAS\nBEGIN\n    SELECT 1;\nEND\n",
    )
    .commit();

    let rules = json!([{ "pack": "generic", "kind": "procedure", "calls": [{ "name": "Run", "argument": 0 }] }]);
    let hand_off = store(
        &api.home,
        &[member("acme/api", &api, &rules), member("acme/db", &db, &json!([]))],
        &[csharp(), sql()],
    );

    (api, db, hand_off)
}

/// The places of an answer's list, each as its project, file and symbol.
fn places(list: &Value) -> Vec<(String, String, Value)> {
    list.as_array()
        .expect("a list")
        .iter()
        .map(|item| {
            let place = if item["place"].is_object() {
                &item["place"]
            } else {
                item
            };

            (
                place["project"].as_str().expect("a project").to_owned(),
                place["file"].as_str().expect("a file").to_owned(),
                place["symbol"].clone(),
            )
        })
        .collect()
}

#[test]
fn impact_finds_the_files_that_use_a_changed_typescript_export() {
    let (web, hand_off) = web("store-typescript");
    let document = printed(&run(
        &web,
        "impact",
        &hand_off,
        &[
            "--project",
            "acme/web",
            "--path",
            "src/greet.ts",
            "--symbol",
            "greet",
            "--json",
        ],
    ));

    assert_eq!(document["store"], "acme");
    assert_eq!(
        places(&document["changed"]),
        [(
            "acme/web".to_owned(),
            "src/greet.ts".to_owned(),
            // The built-in reader names an export by its file's path and its name.
            json!("src/greet.ts.greet")
        )]
    );
    assert!(
        places(&document["affected"])
            .iter()
            .any(|(project, file, _)| project == "acme/web" && file == "src/app.ts"),
        "{document}"
    );
}

#[test]
fn impact_follows_a_procedure_from_the_sql_that_declares_it_to_the_csharp_that_runs_it() {
    let (api, _db, hand_off) = procedures("store-procedure");
    let document = printed(&run(
        &api,
        "impact",
        &hand_off,
        &["--project", "acme/db", "--path", "GetItem.sql", "--json"],
    ));
    let affected = &document["affected"];

    // The method that runs the procedure, and the package its project publishes, which holds the method.
    assert_eq!(
        places(affected),
        [
            ("acme/api".to_owned(), "Api.csproj".to_owned(), json!(null)),
            ("acme/api".to_owned(), "Items.cs".to_owned(), json!("Acme.Items.Get"))
        ],
        "{document}"
    );
    assert_eq!(affected[0]["chain"][2]["how"], json!({ "kind": "published" }));
    assert_eq!(
        affected[1]["chain"][1]["how"],
        json!({ "kind": "link", "link": { "kind": "procedure" }, "state": { "state": "exact" } })
    );
}

#[test]
fn links_prints_the_procedure_link_between_the_two_projects() {
    let (api, _db, hand_off) = procedures("store-links");
    let document = printed(&run(&api, "links", &hand_off, &[]));
    let links = document["links"].as_array().expect("a list of links");

    assert_eq!(document["store"], "acme");
    assert_eq!(links.len(), 1, "{document}");
    assert_eq!(links[0]["from"]["project"], "acme/api");
    assert_eq!(links[0]["to"]["project"], "acme/db");
    assert_eq!(links[0]["kind"], json!({ "kind": "procedure" }));
    assert_eq!(document["unmatched"], json!([]));
}

#[test]
fn an_answer_says_what_it_could_not_see_and_where_each_project_stood() {
    let (web, _) = web("store-not-seen");

    web.write("scripts/build.py", "print('built')\n");

    let python = json!({
        "name": "python",
        "version": "0.0.0",
        "extensions": [".py"],
        "runtime": "Python 3",
        "supplies": ["route"],
        "unavailable": { "reason": "no reader exists yet for Python", "fix": "read it by hand" }
    });
    let hand_off = store(&web.home, &[member("acme/web", &web, &json!([]))], &[python]);
    let head = web.git(&["rev-parse", "HEAD"]);
    let document = printed(&run(
        &web,
        "impact",
        &hand_off,
        &["--project", "acme/web", "--path", "src/greet.ts", "--json"],
    ));
    let project = &document["projects"][0];

    assert_eq!(project["id"], "acme/web");
    assert_eq!(project["folder"], text(&web.root));
    assert_eq!(project["commit"], head.trim());
    assert_eq!(project["changed"], true);
    assert_eq!(
        project["skips"],
        json!([{ "reader": "python", "line": "no reader exists yet for Python; read it by hand" }])
    );

    let words = String::from_utf8(
        run(
            &web,
            "impact",
            &hand_off,
            &["--project", "acme/web", "--path", "src/greet.ts"],
        )
        .stdout,
    )
    .expect("the text is UTF-8");

    assert!(words.contains(", with changes not committed\n"), "{words}");
    assert!(!words.contains("Nothing else depends on it."), "{words}");
}

#[test]
fn a_project_below_its_repositorys_top_has_only_its_own_changes_not_committed() {
    let repository = Project::new("store-package");

    repository
        .write("packages/web/src/greet.ts", "export const greet = 1;\n")
        .write("README.md", "acme\n")
        .commit();
    // A change outside the project's folder is the repository's, not the project's.
    repository
        .write("README.md", "acme, changed\n")
        .write("notes.txt", "later\n");

    let root = repository.root.join("packages/web");
    let package = json!({
        "id": "acme/web",
        "root": text(&root),
        "detection": { "folders": ["."], "truncated": false },
        "stacks": [],
        "rules": []
    });
    let hand_off = store(&repository.home, &[package], &[]);
    let args = ["--project", "acme/web", "--path", "src/greet.ts", "--json"];

    assert_eq!(
        printed(&run(&repository, "impact", &hand_off, &args))["projects"][0]["changed"],
        false
    );

    repository.write("packages/web/src/new.ts", "export const later = 2;\n");

    assert_eq!(
        printed(&run(&repository, "impact", &hand_off, &args))["projects"][0]["changed"],
        true
    );
}

#[test]
fn impact_stops_with_one_line_on_a_question_the_store_cannot_answer() {
    let (web, hand_off) = web("store-refused");
    let line = stopped(&run(
        &web,
        "impact",
        &hand_off,
        &["--project", "acme/web", "--path", "src/missing.ts"],
    ));

    assert!(line.starts_with("yak-analyzer: "), "{line}");
    assert!(line.contains("src/missing.ts"), "{line}");
}

#[test]
fn impact_and_links_refuse_a_checkouts_hand_off_file() {
    let web = Project::new("store-checkout-file");
    let hand_off = web.hand_off(&web.root, &["."], json!([]));

    for (command, args) in [
        ("impact", &["--project", "acme/web", "--path", "src/app.ts"][..]),
        ("links", &[][..]),
    ] {
        let line = stopped(&run(&web, command, &hand_off, args));

        assert!(line.contains("is format 1, which describes one checkout"), "{line}");
    }
}

#[test]
fn the_same_store_always_prints_the_same_bytes() {
    let (api, _db, hand_off) = procedures("store-same-bytes");
    let args = ["--project", "acme/db", "--path", "GetItem.sql", "--json"];
    let first = run(&api, "impact", &hand_off, &args);
    let second = run(&api, "impact", &hand_off, &args);

    assert!(first.status.success(), "{}", String::from_utf8_lossy(&first.stderr));
    assert_eq!(first.stdout, second.stdout);
    assert_eq!(
        run(&api, "links", &hand_off, &[]).stdout,
        run(&api, "links", &hand_off, &[]).stdout
    );
}

#[test]
fn impact_writes_the_time_each_reader_took_when_the_timings_are_asked_for() {
    let (api, _db, hand_off) = procedures("store-timings");
    let output = api.start("impact", |binary| {
        binary
            .args(["--hand-off", &hand_off, "--project", "acme/db", "--path", "GetItem.sql"])
            .env("YAK_ANALYZER_TIMINGS", "1");
    });
    let error = String::from_utf8_lossy(&output.stderr);
    let line: Value = serde_json::from_str(error.trim_end()).expect("the timings are one line of JSON");
    let store = &line["timings"]["store"];
    let readers: Vec<&str> = store["readers"]
        .as_array()
        .expect("a list of readers")
        .iter()
        .map(|reader| reader["reader"].as_str().expect("a reader's name"))
        .collect();

    assert!(output.status.success(), "{error}");
    assert_eq!(error.lines().count(), 1, "{error}");
    assert_eq!(readers, ["TypeScript and JavaScript", "csharp", "sql"]);
    // Starting a reader program takes time; the built-in reader starts with the analyzer.
    assert_eq!(store["readers"][0]["starting"], json!(0));
    assert!(store["readers"][1]["starting"].as_u64() > Some(0), "{line}");

    for stage in ["read", "link", "answer"] {
        assert!(store[stage].is_u64(), "{stage}: {line}");
    }

    assert!(line["timings"]["print"].is_u64(), "{line}");
    assert!(line["timings"]["total"].is_u64(), "{line}");
}
