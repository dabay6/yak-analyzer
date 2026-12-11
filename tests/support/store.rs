//! What the tests that run `impact` and `links` on a store of made-up projects share: the readers this
//! repository builds, a store's hand-off file, and the places of an answer (yak-graph spec AMD-2).

use std::fs;
use std::path::Path;
use std::process::Output;

use serde_json::{Value, json};

use crate::project::Project;

/// The path of a reader this repository builds, by its project's folder and its assembly's name. A
/// reader not built fails the test with the one command that builds it (yak-graph spec AMD-2).
pub fn reader(project: &str, assembly: &str) -> String {
    let built = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/readers/bin")
        .join(project)
        .join("debug")
        .join(format!("{assembly}.dll"));

    assert!(
        built.is_file(),
        "the reader {assembly} is not built; run `dotnet test --solution readers/dotnet/Readers.slnx` first"
    );

    text(&built)
}

/// A path as text.
pub fn text(path: &Path) -> String {
    path.to_str().expect("the test's folder is valid UTF-8").to_owned()
}

/// A reader's version, read from its project file's `<Version>` line rather than written here: release-please
/// bumps that line, and the analyzer refuses a reader whose hello answers a version other than its entry's.
fn version(project_file: &'static str) -> &'static str {
    project_file
        .lines()
        .find_map(|line| line.trim().strip_prefix("<Version>"))
        .and_then(|rest| rest.split('<').next())
        .expect("the reader's project file sets its Version")
}

/// The entry of the C# reader this repository builds.
pub fn csharp() -> Value {
    json!({
        "name": "csharp",
        "version": version(include_str!("../../readers/dotnet/CSharp/CSharp.csproj")),
        "extensions": [".cs", ".csproj", ".props"],
        "runtime": ".NET 10 runtime",
        "supplies": ["route", "call", "package"],
        "command": ["dotnet", reader("CSharp", "yak-reader-csharp")],
        "update": "dotnet test --solution readers/dotnet/Readers.slnx"
    })
}

/// The entry of the SQL reader this repository builds.
pub fn sql() -> Value {
    json!({
        "name": "sql",
        "version": version(include_str!("../../readers/dotnet/Sql/Sql.csproj")),
        "extensions": [".sql"],
        "runtime": ".NET 10 runtime",
        "supplies": ["procedure"],
        "command": ["dotnet", reader("Sql", "yak-reader-sql")],
        "update": "dotnet test --solution readers/dotnet/Readers.slnx"
    })
}

/// A project of a store: its id, its checkout and the rules given.
pub fn member(id: &str, project: &Project, rules: &Value) -> Value {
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
pub fn store(home: &Path, projects: &[Value], readers: &[Value]) -> String {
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
pub fn run(project: &Project, command: &str, hand_off: &str, args: &[&str]) -> Output {
    project.start(command, |binary| {
        binary.args(["--hand-off", hand_off]).args(args);
    })
}

/// The places of an answer's list, each as its project, file and symbol.
pub fn places(list: &Value) -> Vec<(String, String, Value)> {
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
