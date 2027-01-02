//! Runs `impact` and `links` on stores of made-up projects, each a git repository of its own, read by the
//! built-in reader and by the C# and SQL readers this repository builds (yak-graph spec CMD-1 to CMD-4,
//! IMP-1 to IMP-5, IMP-7, SCOPE-1 to SCOPE-3, HO-4, AMD-2, TEST-7).

#[expect(
    dead_code,
    reason = "the shared project helpers include `graph`'s own runs and a checkout's hand-off file, which a store's tests do not need"
)]
#[path = "common/project.rs"]
mod project;
#[path = "common/store.rs"]
mod stores;

use serde_json::{Value, json};

use project::{Project, printed, stopped};
use stores::{csharp, member, places, run, sql, store, text};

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

/// A store of a C# project, `acme/api`, which publishes a package and whose method `Acme.Items.Get` runs
/// the procedure `dbo.GetItem` that a SQL project, `acme/db`, declares, with the readers this repository
/// builds, in the test's folders whose names begin with the name given.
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
fn a_project_below_the_top_of_its_repository_has_only_its_own_changes_not_committed() {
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

/// The files of an answer's places in the project given that a package publishes: each place reached
/// last as the package the step before is part of.
fn packages_reached(document: &Value, project: &str) -> Vec<String> {
    document["affected"]
        .as_array()
        .expect("a list")
        .iter()
        .filter(|affected| {
            affected["place"]["project"] == project
                && affected["chain"]
                    .as_array()
                    .and_then(|chain| chain.last())
                    .is_some_and(|step| step["how"] == json!({ "kind": "published" }))
        })
        .map(|affected| affected["place"]["file"].as_str().expect("a file").to_owned())
        .collect()
}

#[test]
fn a_change_in_one_workspace_package_reaches_its_package_and_not_the_other_one() {
    let shop = Project::new("store-workspace-packages");

    shop.write(
        "package.json",
        "{ \"name\": \"shop\", \"private\": true, \"version\": \"0.0.0\" }\n",
    )
    .write("pnpm-workspace.yaml", "packages:\n  - \"packages/*\"\n")
    .write(
        "packages/a/package.json",
        "{ \"name\": \"@x/a\", \"version\": \"1.0.0\", \"main\": \"src/a.ts\" }\n",
    )
    .write("packages/a/src/a.ts", "export const a = 1;\n")
    .write(
        "packages/b/package.json",
        "{ \"name\": \"@x/b\", \"version\": \"1.0.0\", \"main\": \"src/b.ts\" }\n",
    )
    .write("packages/b/src/b.ts", "export const b = 2;\n")
    .commit();

    let hand_off = store(&shop.home, &[member("acme/shop", &shop, &json!([]))], &[]);
    let document = printed(&run(
        &shop,
        "impact",
        &hand_off,
        &["--project", "acme/shop", "--path", "packages/a/src/a.ts", "--json"],
    ));

    assert_eq!(
        packages_reached(&document, "acme/shop"),
        ["packages/a/package.json"],
        "{document}"
    );
}

#[test]
fn a_change_in_one_csharp_project_reaches_its_package_and_not_another_projects() {
    let services = Project::new("store-csharp-packages");
    let csproj = |id: &str| {
        format!(
            "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    \
             <TargetFramework>net10.0</TargetFramework>\n    <PackageId>{id}</PackageId>\n  \
             </PropertyGroup>\n</Project>\n"
        )
    };

    services
        .write("Orders/Orders.csproj", &csproj("Acme.Orders"))
        .write(
            "Orders/Place.cs",
            "namespace Acme.Orders;\n\npublic class Place\n{\n    public int Run() => 1;\n}\n",
        )
        .write("Billing/Billing.csproj", &csproj("Acme.Billing"))
        .write(
            "Billing/Charge.cs",
            "namespace Acme.Billing;\n\npublic class Charge\n{\n    public int Run() => 2;\n}\n",
        )
        .commit();

    let hand_off = store(
        &services.home,
        &[member("acme/services", &services, &json!([]))],
        &[csharp()],
    );
    let document = printed(&run(
        &services,
        "impact",
        &hand_off,
        &["--project", "acme/services", "--path", "Orders/Place.cs", "--json"],
    ));

    assert_eq!(
        packages_reached(&document, "acme/services"),
        ["Orders/Orders.csproj"],
        "{document}"
    );
}

/// A store of one front end in a pnpm workspace, `acme/web`, whose app's tsconfig extends a shared config
/// a workspace package serves through its `exports`, and whose route constants are members of an exported
/// object, read by files that call, read and destructure them (yak-graph spec TEST-7).
fn members(name: &str) -> (Project, String) {
    let web = Project::new(name);

    web.write("package.json", r#"{ "name": "root", "private": true }"#)
        .write("pnpm-workspace.yaml", "packages:\n  - apps/*\n  - packages/*\n")
        .write(
            "packages/cfg/package.json",
            r#"{ "name": "@acme/cfg", "private": true, "exports": { "./lib": "./src/lib.json" } }"#,
        )
        .write("packages/cfg/src/lib.json", r#"{ "extends": "./base.json" }"#)
        .write(
            "packages/cfg/src/base.json",
            r#"{ "compilerOptions": { "strict": true } }"#,
        )
        .write("apps/web/package.json", r#"{ "name": "web", "private": true }"#)
        .write(
            "apps/web/tsconfig.json",
            r#"{ "extends": "@acme/cfg/lib", "include": ["src"] }"#,
        )
        .write(
            "apps/web/src/uri.ts",
            "export const Uri = {\n  billing: { run: 'billing/run/report' },\n  other: { x: 'x/y' },\n};\n",
        )
        .write(
            "apps/web/src/pay.ts",
            "import { Uri } from './uri';\n\nexport const pay = (instance) => instance.post(Uri.billing.run, {});\n",
        )
        .write(
            "apps/web/src/page.ts",
            "import { pay } from './pay';\n\nexport const page = (client) => pay(client);\n",
        )
        .write(
            "apps/web/src/other.ts",
            "import { Uri } from './uri';\n\nexport const other = () => fetch(Uri.other.x);\n",
        )
        .write(
            "apps/web/src/pick.ts",
            "import { Uri } from './uri';\n\nexport const pick = () => {\n  const { billing } = Uri;\n\n  \
             return billing;\n};\n",
        )
        .commit();

    let rules = json!([{
        "pack": "generic",
        "kind": "httpCall",
        "calls": [{ "name": "post", "method": "POST", "argument": 0 }]
    }]);
    let hand_off = store(&web.home, &[member("acme/web", &web, &rules)], &[]);

    (web, hand_off)
}

#[test]
fn a_call_given_an_exported_objects_member_is_a_call_end_of_its_value() {
    let (web, hand_off) = members("store-member-call");
    let document = printed(&run(&web, "links", &hand_off, &[]));
    let ends: Vec<&Value> = document["ends"]
        .as_array()
        .expect("a list of ends")
        .iter()
        .filter(|end| end["kind"] == "call")
        .collect();

    // The call passes `Uri.billing.run`, whose value the reader works out through the import, and the
    // app's TypeScript is read through the shared config the workspace package serves (yak-graph spec
    // FACT-9, FACT-10, EXT-1).
    assert_eq!(
        ends,
        [&json!({
            "place": {
                "project": "acme/web",
                "file": "apps/web/src/pay.ts",
                "symbol": "apps/web/src/pay.ts.pay",
                "line": 3
            },
            "kind": "call",
            "method": "POST",
            "path": "billing/run/report"
        })],
        "{document}"
    );
}

#[test]
fn a_change_to_an_exported_objects_member_reaches_only_the_places_that_read_it_or_its_objects() {
    let (web, hand_off) = members("store-member-impact");
    let document = printed(&run(
        &web,
        "impact",
        &hand_off,
        &[
            "--project",
            "acme/web",
            "--path",
            "apps/web/src/uri.ts",
            "--symbol",
            "Uri.billing.run",
            "--json",
        ],
    ));
    let symbols = |list: &Value| -> Vec<String> {
        places(list)
            .into_iter()
            .filter_map(|(_, _, symbol)| symbol.as_str().map(str::to_owned))
            .collect()
    };

    // Nothing of the project is skipped: its tsconfig's `extends` is found (yak-graph spec EXT-1).
    assert_eq!(document["projects"][0]["skips"], json!([]), "{document}");
    assert_eq!(symbols(&document["changed"]), ["apps/web/src/uri.ts.Uri.billing.run"]);

    // The call that passes the member and its user, and the objects that hold the member with the
    // destructuring of one of them; never the reader of the other member (yak-graph spec IMP-8).
    let affected = symbols(&document["affected"]);

    for reached in [
        "apps/web/src/uri.ts.Uri",
        "apps/web/src/uri.ts.Uri.billing",
        "apps/web/src/pay.ts.pay",
        "apps/web/src/page.ts.page",
        "apps/web/src/pick.ts.pick",
    ] {
        assert!(affected.iter().any(|symbol| symbol == reached), "{reached}: {document}");
    }

    assert!(
        !affected
            .iter()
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
