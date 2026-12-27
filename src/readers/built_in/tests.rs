//! The built-in reader's facts of a made-up project, through the readers' interface (yak-graph spec
//! READ-3, FACT-1 to FACT-6).

// cspell:ignore ababababababababababababababababa babababababababababababababababab abababababababababababababababab eabababababababababababababababa eabababababababababababababababab

use std::fs;
use std::path::PathBuf;

use super::BuiltIn;
use crate::facts::{
    Argument, Dependency, Ecosystem, Entry, Facts, Piece, Published, Reference, Site, StringUse, Target, Unparsed,
    Value,
};
use crate::files::{File, Kind, Listing};
use crate::hand_off::rules::Position;
use crate::hand_off::store::Project;
use crate::readers::{Outcome, Reader, Request};
use crate::work_tree::WorkTree;

/// A folder of the test's own under the system's temporary folder, removed when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// A new folder named for the test and this process, holding the files given.
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let path = std::env::temp_dir().join(format!("yak-analyzer-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);

        for (file, content) in files {
            let full = path.join(file);

            fs::create_dir_all(full.parent().expect("a file has a folder")).expect("the folders can be made");
            fs::write(full, content).expect("the file can be written");
        }

        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// What the built-in reader makes of the files given, each listed as git tracks it, as the project
/// `acme/web`.
fn read(name: &str, files: &[(&str, Kind, &str)]) -> Outcome {
    let written: Vec<(&str, &str)> = files.iter().map(|(path, _, content)| (*path, *content)).collect();
    let folder = Folder::new(name, &written);
    let mut listed: Vec<File> = files
        .iter()
        .map(|(path, kind, _)| File {
            path: (*path).to_owned(),
            kind: *kind,
            tracked: true,
        })
        .collect();

    listed.sort_by(|a, b| a.path.cmp(&b.path));

    let project = Project {
        id: "acme/web".to_owned(),
        root: folder.0.clone(),
        folders: vec![".".to_owned()],
        truncated: false,
        stacks: Vec::new(),
        rules: Vec::new(),
    };
    let listing = Listing {
        files: listed,
        ..Listing::default()
    };

    BuiltIn.read(&Request {
        project: &project,
        listing: &listing,
        work: &WorkTree::open(folder.0.clone(), &mut Vec::new()),
    })
}

/// The facts of a front end, written in a folder of the name given: a file of routes, a file of calls
/// that uses them, a package and a module built into Node, a file that uses all of the calls' file, and a
/// file that does not parse.
fn front_end(name: &str) -> Facts {
    let manifest = r#"{
  "name": "@acme/web",
  "version": "2.0.0",
  "dependencies": {
    "@acme/ui": "^1.2.0"
  }
}
"#;
    let routes = "export const Uri = { items: { byId: 'items/{0}' } };\nexport const BASE = '/api';\n";
    let api = "\
import { Uri } from './routes';
import { Button } from '@acme/ui';
import { readFile } from 'node:fs';
import { thing } from 'unlisted';
export function load() { return get(Uri.items.byId, '/local', readFile, thing); }
function helper() { return Button; }
export const other = () => helper();
";
    let outcome = read(
        name,
        &[
            ("package.json", Kind::Manifest, manifest),
            ("src/routes.ts", Kind::Script, routes),
            ("src/api.ts", Kind::Script, api),
            (
                "src/index.ts",
                Kind::Script,
                "import * as api from './api';\nconsole.log(api);\n",
            ),
            ("src/broken.ts", Kind::Script, "export const = ;\n"),
        ],
    );

    match outcome {
        Outcome::Read(facts) => facts,
        Outcome::Skipped(why) => panic!("the project is read: {why}"),
    }
}

/// A use from a symbol of the file, at a line.
fn reference(within: &str, to: Target, line: u32) -> Reference {
    Reference {
        within: Some(within.to_owned()),
        to,
        call: None,
        line,
        candidates: Vec::new(),
    }
}

/// A use from the file as a whole, as a re-export statement makes, at a line (re-export spec REX-2).
fn re_export(to: Target, line: u32) -> Reference {
    Reference {
        within: None,
        ..reference("", to, line)
    }
}

/// A use as given, as the argument at the position given of a call of the name given.
fn passed(reference: Reference, call: &str, position: u32) -> Reference {
    Reference {
        call: Some(Argument {
            call: unresolved(call, None),
            position: Position::Index(position),
            receiver: None,
        }),
        ..reference
    }
}

/// A use of a symbol the reader resolved.
fn resolved(name: &str, full: &str) -> Target {
    Target {
        name: name.to_owned(),
        full: Some(full.to_owned()),
        namespaces: Vec::new(),
        arity: 0,
        package: None,
        subpath: None,
        module: None,
    }
}

/// A use the reader could not resolve, with the package that holds it where one is known.
fn unresolved(name: &str, package: Option<&str>) -> Target {
    Target {
        name: name.to_owned(),
        full: None,
        namespaces: Vec::new(),
        arity: 0,
        package: package.map(str::to_owned),
        subpath: None,
        module: None,
    }
}

#[test]
fn reports_each_file_and_its_exports_with_star_for_the_files_own_code() {
    let facts = front_end("built-in-declarations");
    let declared: Vec<(&str, Vec<String>)> = facts
        .files
        .iter()
        .map(|file| {
            (
                file.path.as_str(),
                file.declarations
                    .iter()
                    .map(|each| format!("{}@{}", each.full_name(), each.line))
                    .collect(),
            )
        })
        .collect();

    assert_eq!(
        declared,
        vec![
            (
                "src/api.ts",
                vec![
                    "src/api.ts.*@1".to_owned(),
                    "src/api.ts.load@5".to_owned(),
                    "src/api.ts.other@7".to_owned(),
                ]
            ),
            ("src/index.ts", vec!["src/index.ts.*@1".to_owned()]),
            (
                "src/routes.ts",
                vec![
                    "src/routes.ts.*@1".to_owned(),
                    "src/routes.ts.Uri@1".to_owned(),
                    "src/routes.ts.BASE@2".to_owned(),
                    // Each member of an exported object is a symbol of its own (yak-graph spec FACT-9).
                    "src/routes.ts.Uri.items@1".to_owned(),
                    "src/routes.ts.Uri.items.byId@1".to_owned(),
                ]
            ),
        ]
    );
    assert_eq!(
        facts.unparsed,
        vec![Unparsed {
            path: "src/broken.ts".to_owned(),
            reason: "the file does not parse (line 1: Unexpected token)".to_owned(),
        }]
    );
}

#[test]
fn reports_each_use_from_the_export_that_holds_it_to_where_it_lands() {
    let facts = front_end("built-in-references");
    let api = facts
        .files
        .iter()
        .find(|file| file.path == "src/api.ts")
        .expect("the file was read");
    let index = facts
        .files
        .iter()
        .find(|file| file.path == "src/index.ts")
        .expect("the file was read");

    assert_eq!(
        api.references,
        vec![
            reference("src/api.ts.load", resolved("*", "src/api.ts.*"), 5),
            reference("src/api.ts.other", resolved("*", "src/api.ts.*"), 7),
            // A read of an exported object's member by its path names that member (yak-graph spec FACT-9).
            passed(
                reference(
                    "src/api.ts.load",
                    resolved("Uri.items.byId", "src/routes.ts.Uri.items.byId"),
                    5
                ),
                "get",
                0
            ),
            reference(
                "src/api.ts.*",
                Target {
                    subpath: Some(".".to_owned()),
                    ..unresolved("Button", Some("@acme/ui"))
                },
                6,
            ),
            passed(reference("src/api.ts.load", unresolved("thing", None), 5), "get", 3),
        ]
    );
    assert_eq!(
        index.references,
        vec![
            passed(
                reference("src/index.ts.*", resolved("*", "src/api.ts.*"), 2),
                "console.log",
                0
            ),
            passed(
                reference("src/index.ts.*", resolved("load", "src/api.ts.load"), 2),
                "console.log",
                0
            ),
            passed(
                reference("src/index.ts.*", resolved("other", "src/api.ts.other"), 2),
                "console.log",
                0
            ),
        ]
    );
}

#[test]
fn lands_a_use_of_a_vue_components_default_export_on_the_components_star() {
    let outcome = read(
        "built-in-vue-default",
        &[
            (
                "src/Card.vue",
                Kind::Vue,
                "<template><p>card</p></template>\n<script setup lang=\"ts\">\nconst one = 1;\n</script>\n",
            ),
            (
                "src/main.ts",
                Kind::Script,
                "import Card from './Card.vue';\nexport const shown = Card;\n",
            ),
        ],
    );
    let Outcome::Read(facts) = outcome else {
        panic!("the project is read");
    };
    let main = facts
        .files
        .iter()
        .find(|file| file.path == "src/main.ts")
        .expect("the file was read");

    assert!(
        main.references.contains(&reference(
            "src/main.ts.shown",
            resolved("default", "src/Card.vue.*"),
            2
        )),
        "{:?}",
        main.references
    );
}

#[test]
fn lands_a_use_on_the_star_of_a_commonjs_script_beside_its_type_declaration_twin() {
    let outcome = read(
        "built-in-twin-star",
        &[
            ("src/legacy.js", Kind::Script, "module.exports = function () {};\n"),
            (
                "src/legacy.d.ts",
                Kind::Script,
                "declare function legacy(): void;\nexport default legacy;\n",
            ),
            (
                "src/main.ts",
                Kind::Script,
                "import legacy from './legacy';\nexport const run = legacy;\n",
            ),
        ],
    );
    let Outcome::Read(facts) = outcome else {
        panic!("the project is read");
    };
    let main = facts
        .files
        .iter()
        .find(|file| file.path == "src/main.ts")
        .expect("the file was read");

    for landed in ["src/legacy.d.ts.default", "src/legacy.js.*"] {
        assert!(
            main.references
                .contains(&reference("src/main.ts.run", resolved("default", landed), 2)),
            "{landed}: {:?}",
            main.references
        );
    }
}

#[test]
fn reports_the_call_a_use_is_an_argument_of() {
    let outcome = read(
        "built-in-call",
        &[
            ("src/queries.ts", Kind::Script, "export class GetItem {}\n"),
            (
                "src/items.ts",
                Kind::Script,
                "import { GetItem } from './queries';\nexport const load = (bus, id) => bus.execute(new GetItem(id));\n",
            ),
        ],
    );
    let Outcome::Read(facts) = outcome else {
        panic!("the project is read");
    };
    let items = facts
        .files
        .iter()
        .find(|file| file.path == "src/items.ts")
        .expect("the file was read");

    assert_eq!(
        items.references,
        vec![
            reference("src/items.ts.load", resolved("*", "src/items.ts.*"), 2),
            passed(
                reference("src/items.ts.load", resolved("GetItem", "src/queries.ts.GetItem"), 2),
                "bus.execute",
                0
            ),
        ]
    );
}

#[test]
fn reports_the_strings_each_export_uses() {
    let facts = front_end("built-in-strings");
    let api = facts
        .files
        .iter()
        .find(|file| file.path == "src/api.ts")
        .expect("the file was read");
    let routes = facts
        .files
        .iter()
        .find(|file| file.path == "src/routes.ts")
        .expect("the file was read");

    let get = |position| {
        Site::Argument(Argument {
            call: unresolved("get", None),
            position: Position::Index(position),
            receiver: None,
        })
    };
    let used = |within: &str, value: Value, site: Site, line: u32| StringUse {
        within: Some(within.to_owned()),
        value,
        site,
        line,
        passed: None,
        helper: None,
        decorator: false,
    };

    assert_eq!(
        api.strings,
        vec![
            // The member a call is given is worked out from the file it is imported from (yak-graph spec
            // FACT-10).
            used("src/api.ts.load", Value::Constant("items/{0}".to_owned()), get(0), 5),
            used("src/api.ts.load", Value::Constant("/local".to_owned()), get(1), 5),
            used("src/api.ts.load", Value::Unknown, get(2), 5),
            used("src/api.ts.load", Value::Unknown, get(3), 5),
        ]
    );
    assert_eq!(
        routes.strings,
        vec![
            used(
                "src/routes.ts.Uri.items.byId",
                Value::Constant("items/{0}".to_owned()),
                Site::Declared("items.byId".to_owned()),
                1
            ),
            used(
                "src/routes.ts.BASE",
                Value::Constant("/api".to_owned()),
                Site::Declared("BASE".to_owned()),
                2
            ),
        ]
    );
}

#[test]
fn reports_the_packages_published_and_those_depended_on() {
    let facts = front_end("built-in-packages");

    assert_eq!(
        facts.published,
        vec![Published {
            ecosystem: Ecosystem::Npm,
            name: "@acme/web".to_owned(),
            version: Some("2.0.0".to_owned()),
            file: "package.json".to_owned(),
            line: 2,
            entries: Vec::new(),
            modules: Vec::new(),
        }]
    );
    assert_eq!(
        facts.dependencies,
        vec![Dependency {
            ecosystem: Ecosystem::Npm,
            name: "@acme/ui".to_owned(),
            range: Some("^1.2.0".to_owned()),
            file: "package.json".to_owned(),
            line: 5,
        }]
    );
}

#[test]
fn reports_the_source_each_entry_point_of_a_published_package_leads_to_and_the_one_an_import_names() {
    // `.` and each subpath `exports` names without a `*` lead to their source, build output mapped back to
    // it; a pattern and an entry point that leads to no file are left out. An import of a listed package
    // keeps the entry point it names after the package's name (yak-graph spec LINK-4).
    let manifest = r#"{
  "name": "@acme/ui",
  "version": "1.2.3",
  "exports": {
    ".": "./src/index.ts",
    "./button": "./src/button.ts",
    "./icons/*": "./src/icons/*.ts",
    "./gone": "./src/gone.ts",
    "./card": "./dist/card.js"
  },
  "dependencies": {
    "@acme/icons": "^1.0.0"
  }
}
"#;
    let outcome = read(
        "built-in-entries",
        &[
            ("package.json", Kind::Manifest, manifest),
            ("src/index.ts", Kind::Script, "export * from './button';\n"),
            (
                "src/button.ts",
                Kind::Script,
                "import { Star } from '@acme/icons/star';\nexport const Button = Star;\n",
            ),
            ("src/card.ts", Kind::Script, "export const Card = 1;\n"),
            ("src/icons/star.ts", Kind::Script, "export const Star = 1;\n"),
        ],
    );
    let Outcome::Read(facts) = outcome else {
        panic!("the project is read: {outcome:?}");
    };
    let entry = |subpath: &str, file: &str, export: (&str, &str), passes: bool| Entry {
        subpath: subpath.to_owned(),
        files: vec![file.to_owned()],
        exports: vec![(export.0.to_owned(), export.1.to_owned())],
        passes,
    };

    assert_eq!(
        facts
            .published
            .iter()
            .map(|published| &published.entries)
            .collect::<Vec<_>>(),
        vec![&vec![
            entry(".", "src/index.ts", ("Button", "src/button.ts.Button"), true),
            entry("./button", "src/button.ts", ("Button", "src/button.ts.Button"), false),
            entry("./card", "src/card.ts", ("Card", "src/card.ts.Card"), false),
        ]]
    );
    assert_eq!(
        facts
            .files
            .iter()
            .flat_map(|file| &file.references)
            .filter(|reference| reference.to.package.is_some())
            .map(|reference| reference.to.subpath.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("./star")]
    );
}

#[test]
fn follows_an_entry_points_re_exports_to_the_file_that_declares_each_name_it_offers() {
    // The index declares `Own` and its default, passes the card's `Card` on renamed `Tile`, and passes on
    // every name the widgets offer, which pass on the button's and, in a cycle, the index's own, and the
    // icons' file as a namespace, which offers all of it; an `export *` passes no default on (yak-graph
    // spec LINK-4).
    let manifest = r#"{
  "name": "@acme/ui",
  "exports": {
    ".": "./src/index.ts"
  }
}
"#;
    let outcome = read(
        "built-in-re-exports",
        &[
            ("package.json", Kind::Manifest, manifest),
            (
                "src/index.ts",
                Kind::Script,
                "export * from './widgets';
export * as Icons from './icons';
export { Card as Tile } from './card';
export const Own = 1;
export default Own;
",
            ),
            (
                "src/widgets.ts",
                Kind::Script,
                "export * from './button';\nexport * from './index';\nexport default 2;\n",
            ),
            ("src/button.ts", Kind::Script, "export const Button = 1;\n"),
            ("src/card.ts", Kind::Script, "export const Card = 1;\n"),
            (
                "src/icons.ts",
                Kind::Script,
                "export const Star = 1;\nexport const Moon = 2;\n",
            ),
        ],
    );
    let Outcome::Read(facts) = outcome else {
        panic!("the project is read: {outcome:?}");
    };

    assert_eq!(
        facts
            .published
            .iter()
            .map(|published| &published.entries)
            .collect::<Vec<_>>(),
        vec![&vec![Entry {
            subpath: ".".to_owned(),
            files: vec!["src/index.ts".to_owned()],
            exports: [
                ("Button", "src/button.ts.Button"),
                ("Icons", "src/icons.ts.*"),
                ("Icons", "src/icons.ts.Moon"),
                ("Icons", "src/icons.ts.Star"),
                ("Own", "src/index.ts.Own"),
                ("Tile", "src/card.ts.Card"),
                ("default", "src/index.ts.default"),
            ]
            .iter()
            .map(|(name, full)| ((*name).to_owned(), (*full).to_owned()))
            .collect(),
            passes: true,
        }]]
    );
}

#[test]
fn keeps_apart_uses_of_one_name_through_two_entry_points_of_a_package() {
    // Two uses of one export, in one symbol on one line, imported through two entry points of a package,
    // are two references: each lands where its own entry point leads (yak-graph spec LINK-4).
    let manifest = r#"{
  "name": "@acme/web",
  "dependencies": {
    "@acme/ui": "^1.0.0"
  }
}
"#;
    let outcome = read(
        "built-in-two-entries",
        &[
            ("package.json", Kind::Manifest, manifest),
            (
                "src/app.ts",
                Kind::Script,
                "import { Button } from '@acme/ui';
import { Button as B } from '@acme/ui/button';
export const app = [Button, B];
",
            ),
        ],
    );
    let Outcome::Read(facts) = outcome else {
        panic!("the project is read: {outcome:?}");
    };

    assert_eq!(
        facts
            .files
            .iter()
            .flat_map(|file| &file.references)
            .filter(|reference| reference.to.package.is_some())
            .map(|reference| reference.to.subpath.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("."), Some("./button")]
    );
}

#[test]
fn skips_the_files_it_takes_when_a_package_json_cannot_be_read() {
    assert_eq!(
        read(
            "built-in-skipped",
            &[
                ("package.json", Kind::Manifest, "{ \"name\": "),
                ("src/index.ts", Kind::Script, "export const one = 1;\n"),
            ],
        ),
        Outcome::Skipped(
            "the package.json package.json cannot be read as a JSON object (line 1, column 10); fix it, or declare it \
             as data if it is broken on purpose"
                .to_owned()
        )
    );
}

/// The facts of a front end whose route constants are members of an exported object, re-exported under
/// another name, and read by a call, a namespace, a destructuring and a computed key (yak-graph spec
/// FACT-9, FACT-10, IMP-8).
fn members_front_end(name: &str) -> Facts {
    let outcome = read(
        name,
        &[
            (
                "src/uri.ts",
                Kind::Script,
                "import { Base } from './base';
export const Uri = {
  billing: { run: `${Base}/run/report` },
                   other: { x: 'x/y' },
};
",
            ),
            (
                "src/base.ts",
                Kind::Script,
                "export const Base = 'billing';
",
            ),
            (
                "src/index.ts",
                Kind::Script,
                "export { Uri as Routes } from './uri';
",
            ),
            (
                "src/pay.ts",
                Kind::Script,
                "import { Routes } from './index';
import * as all from './uri';
export const pay = () =>                  instance.post(Routes.billing.run, {});
export const peek = () => all.Uri.other.x;
export                  const pick = () => { const { billing } = all.Uri; return billing; };
export const keyed = (key)                  => send(all.Uri.billing[key]);
",
            ),
        ],
    );

    match outcome {
        Outcome::Read(facts) => facts,
        Outcome::Skipped(why) => panic!("the project is read: {why}"),
    }
}

/// The facts of a file that was read.
fn file_of<'f>(facts: &'f Facts, path: &str) -> &'f crate::facts::File {
    facts
        .files
        .iter()
        .find(|file| file.path == path)
        .expect("the file was read")
}

#[test]
fn makes_each_member_of_an_exported_object_a_symbol_its_object_depends_on_and_its_readers_reference() {
    let facts = members_front_end("built-in-members");
    let uri = file_of(&facts, "src/uri.ts");
    let pay = file_of(&facts, "src/pay.ts");

    assert_eq!(
        uri.declarations
            .iter()
            .map(|each| format!("{}@{}", each.full_name(), each.line))
            .collect::<Vec<_>>(),
        [
            "src/uri.ts.*@1",
            "src/uri.ts.Uri@2",
            "src/uri.ts.Uri.billing@3",
            "src/uri.ts.Uri.billing.run@3",
            "src/uri.ts.Uri.other@4",
            "src/uri.ts.Uri.other.x@4",
        ]
    );

    // The object depends on each member it holds (yak-graph spec IMP-8).
    for (within, member, line) in [
        ("src/uri.ts.Uri", "Uri.billing", 3),
        ("src/uri.ts.Uri.billing", "Uri.billing.run", 3),
        ("src/uri.ts.Uri", "Uri.other", 4),
        ("src/uri.ts.Uri.other", "Uri.other.x", 4),
    ] {
        assert!(
            uri.references.contains(&reference(
                within,
                resolved(member, &format!("src/uri.ts.{member}")),
                line
            )),
            "{member}: {:?}",
            uri.references
        );
    }

    // A read by the full path, through a renamed re-export or a namespace, names the member; a read of an
    // inner object, destructured or read with a computed key, names that object (yak-graph spec FACT-9).
    let named: Vec<(&str, &str)> = pay
        .references
        .iter()
        .filter_map(|each| Some((each.within.as_deref()?, each.to.full.as_deref()?)))
        .filter(|(_, full)| full.starts_with("src/uri.ts."))
        .collect();

    assert_eq!(
        named,
        [
            ("src/pay.ts.pay", "src/uri.ts.Uri.billing.run"),
            ("src/pay.ts.peek", "src/uri.ts.Uri.other.x"),
            ("src/pay.ts.pick", "src/uri.ts.Uri"),
            ("src/pay.ts.keyed", "src/uri.ts.Uri.billing"),
        ]
    );
}

#[test]
fn works_out_a_members_value_and_a_calls_argument_that_reads_it_through_imports() {
    let facts = members_front_end("built-in-member-values");
    let uri = file_of(&facts, "src/uri.ts");
    let pay = file_of(&facts, "src/pay.ts");
    let values = |within: &str| -> Vec<&Value> {
        pay.strings
            .iter()
            .filter(|used| used.within.as_deref() == Some(within))
            .map(|used| &used.value)
            .collect()
    };

    // A member's string is its own, its template's import worked out (yak-graph spec FACT-9, FACT-10).
    assert!(
        uri.strings
            .iter()
            .any(|used| used.within.as_deref() == Some("src/uri.ts.Uri.billing.run")
                && used.value == Value::Constant("billing/run/report".to_owned())),
        "{:?}",
        uri.strings
    );

    // The path the call is given is the member's value, worked out through the re-export; the reference
    // stays beside it. A member read with a computed key has no value to work out (yak-graph spec FACT-10).
    assert_eq!(
        values("src/pay.ts.pay"),
        [&Value::Constant("billing/run/report".to_owned())]
    );
    assert_eq!(values("src/pay.ts.keyed"), [&Value::Unknown]);
}

#[test]
fn leaves_a_value_to_run_time_where_the_files_an_import_leads_to_give_it_none() {
    let outcome = read(
        "built-in-no-value",
        &[
            (
                "src/uri.ts",
                Kind::Script,
                "export const Uri = { run: compute() };\nexport let Moved = 'a';\nMoved = 'b';\n",
            ),
            (
                "src/pay.ts",
                Kind::Script,
                "import { Uri, Moved } from './uri';\nimport { Gone } from 'unlisted';\nexport const pay = () => \
                 [post(Uri.run), post(Moved), post(Gone), post(`${Uri.missing}/x`)];\n",
            ),
        ],
    );
    let Outcome::Read(facts) = outcome else {
        panic!("the project is read: {outcome:?}");
    };
    let pay = facts
        .files
        .iter()
        .find(|file| file.path == "src/pay.ts")
        .expect("the file was read");

    assert_eq!(
        pay.strings.iter().map(|used| &used.value).collect::<Vec<_>>(),
        [
            &Value::Unknown,
            &Value::Unknown,
            &Value::Unknown,
            &Value::Template(vec![Piece::Hole, Piece::Literal("/x".to_owned())]),
        ]
    );
}

#[test]
fn gives_a_read_of_a_conditional_constant_each_of_its_branches_values() {
    let outcome = read(
        "built-in-branches",
        &[
            (
                "src/paths.ts",
                Kind::Script,
                "export const Chosen = Math.random() > 0.5 ? '/api/a' : '/api/b';\n",
            ),
            (
                "src/pay.ts",
                Kind::Script,
                "import { Chosen } from './paths';\nexport const pay = () => [post(Chosen), post(`${Chosen}/x`)];\n",
            ),
        ],
    );
    let Outcome::Read(facts) = outcome else {
        panic!("the project is read: {outcome:?}");
    };
    let pay = facts
        .files
        .iter()
        .find(|file| file.path == "src/pay.ts")
        .expect("the file was read");

    // In a template's part, a value of two branches is known only at run time (yak-graph spec FACT-12).
    assert_eq!(
        pay.strings.iter().map(|used| &used.value).collect::<Vec<_>>(),
        [
            &Value::Constant("/api/a".to_owned()),
            &Value::Constant("/api/b".to_owned()),
            &Value::Template(vec![Piece::Hole, Piece::Literal("/x".to_owned())]),
        ]
    );
}

#[test]
fn gives_a_read_of_a_conditional_constant_its_run_time_branch_and_a_template_part_a_hole() {
    let outcome = read(
        "built-in-branches-run-time",
        &[
            (
                "src/paths.ts",
                Kind::Script,
                "export const Mixed = Math.random() > 0.5 ? '/api/a' : window.name;
export const Same =                  Math.random() > 0.5 ? '/a' : '/a';
export const Partly = Math.random() > 0.5 ? '/a' : undefined;
",
            ),
            (
                "src/pay.ts",
                Kind::Script,
                "import { Mixed, Same, Partly } from './paths';
export const pay = () => [post(Mixed),                  post(Partly), post(`${Mixed}/x`), post(`${Same}/x`), post(`${Partly}/x`)];
",
            ),
        ],
    );
    let Outcome::Read(facts) = outcome else {
        panic!("the project is read: {outcome:?}");
    };
    let values = |path: &str| {
        facts
            .files
            .iter()
            .find(|file| file.path == path)
            .expect("the file was read")
            .strings
            .iter()
            .map(|used| used.value.clone())
            .collect::<Vec<_>>()
    };
    let hole = Value::Template(vec![Piece::Hole, Piece::Literal("/x".to_owned())]);

    // A read gives each branch, one known only at run time as a use of no value, and none for a branch that
    // is never a string; in a template's part, a conditional is known only at run time, whatever its
    // branches (yak-graph spec FACT-12).
    assert_eq!(
        values("src/pay.ts"),
        [
            Value::Constant("/api/a".to_owned()),
            Value::Unknown,
            Value::Constant("/a".to_owned()),
            hole.clone(),
            hole.clone(),
            hole,
        ]
    );
    // The declaring file reports the constant branches alone.
    assert_eq!(
        values("src/paths.ts"),
        [
            Value::Constant("/api/a".to_owned()),
            Value::Constant("/a".to_owned()),
            Value::Constant("/a".to_owned()),
        ]
    );
}

#[test]
fn gives_a_read_the_branches_values_files_agree_on_in_any_order() {
    let outcome = read(
        "built-in-branches-agree",
        &[
            (
                "src/a.ts",
                Kind::Script,
                "export const Chosen = Math.random() > 0.5 ? '/api/a' : '/api/b';\n",
            ),
            (
                "src/b.ts",
                Kind::Script,
                "export const Chosen = Math.random() > 0.5 ? '/api/b' : '/api/a';\n",
            ),
            (
                "src/index.ts",
                Kind::Script,
                "export * from './a';\nexport * from './b';\n",
            ),
            (
                "src/pay.ts",
                Kind::Script,
                "import { Chosen } from './index';\nexport const pay = () => post(Chosen);\n",
            ),
        ],
    );
    let Outcome::Read(facts) = outcome else {
        panic!("the project is read: {outcome:?}");
    };
    let pay = facts
        .files
        .iter()
        .find(|file| file.path == "src/pay.ts")
        .expect("the file was read");

    // Files that give the same values agree, whatever order their branches are in (yak-graph spec FACT-12).
    assert_eq!(
        pay.strings.iter().map(|used| &used.value).collect::<Vec<_>>(),
        [
            &Value::Constant("/api/a".to_owned()),
            &Value::Constant("/api/b".to_owned()),
        ]
    );
}

/// The values the strings of the file given are reported with, in the order they are reported.
fn values(facts: &Facts, path: &str) -> Vec<Value> {
    facts
        .files
        .iter()
        .find(|file| file.path == path)
        .expect("the file was read")
        .strings
        .iter()
        .map(|used| used.value.clone())
        .collect()
}

/// The facts of a project of the scripts given, read on a thread of its own, and none when the reading
/// takes more than ten seconds (spec HANG-1).
fn read_in_time(name: &'static str, scripts: Vec<(String, String)>) -> Option<Facts> {
    let (sender, receiver) = std::sync::mpsc::channel();

    std::thread::spawn(move || {
        let files: Vec<(&str, Kind, &str)> = scripts
            .iter()
            .map(|(path, content)| (path.as_str(), Kind::Script, content.as_str()))
            .collect();
        let _ = sender.send(read(name, &files));
    });

    match receiver.recv_timeout(std::time::Duration::from_secs(10)) {
        Ok(Outcome::Read(facts)) => Some(facts),
        Ok(outcome) => panic!("the project is read: {outcome:?}"),
        Err(_) => None,
    }
}

/// The facts of a project of the scripts given.
fn read_scripts(name: &str, scripts: &[(&str, &str)]) -> Facts {
    let files: Vec<(&str, Kind, &str)> = scripts
        .iter()
        .map(|(path, content)| (*path, Kind::Script, *content))
        .collect();
    let outcome = read(name, &files);
    let Outcome::Read(facts) = outcome else {
        panic!("the project is read: {outcome:?}");
    };

    facts
}

#[test]
fn works_out_a_circle_of_imports_that_doubles_at_each_step_in_time() {
    let facts = read_in_time(
        "built-in-doubling-circle",
        vec![
            (
                "src/a.ts".to_owned(),
                "import { B } from './b';\nexport const A = `${B}${B}`;\n".to_owned(),
            ),
            (
                "src/b.ts".to_owned(),
                "import { A } from './a';\nexport const B = `${A}${A}`;\n".to_owned(),
            ),
        ],
    )
    .expect("the circle is worked out within ten seconds");

    // Each step doubles the holes until the value holds the most a value may (spec HANG-1).
    let holes = vec![Value::Template(vec![Piece::Hole; 65_536])];

    assert_eq!(values(&facts, "src/a.ts"), holes);
    assert_eq!(values(&facts, "src/b.ts"), holes);
}

#[test]
fn works_out_a_chain_of_imports_that_converges_at_each_step_in_time() {
    // Each of 32 files reads the next one's constant twice, and the last gives `x`.
    let scripts = (0..32)
        .map(|level| {
            let next = level + 1;
            let content = if level == 31 {
                "export const L31 = 'x';\n".to_owned()
            } else {
                format!(
                    "import {{ L{next} }} from './l{next}';\nexport const L{level} = `${{L{next}}}/${{L{next}}}`;\n"
                )
            };

            (format!("src/l{level}.ts"), content)
        })
        .collect();
    let facts = read_in_time("built-in-converging-chain", scripts).expect("the chain is worked out within ten seconds");

    // Each step doubles the value, which ends past the most a value may hold (spec HANG-1).
    assert_eq!(values(&facts, "src/l30.ts"), [Value::Constant("x/x".to_owned())]);
    assert_eq!(values(&facts, "src/l0.ts"), [Value::Unknown]);
}

#[test]
fn works_out_a_symbol_two_reads_meet_on_as_each_read_alone_would() {
    let facts = read_scripts(
        "built-in-diamond",
        &[
            (
                "src/d0.ts",
                "import { D1 } from './d1';\nexport const call = () => post(`${D1}/${D1}`);\n",
            ),
            (
                "src/d1.ts",
                "import { D2 } from './d2';\nexport const D1 = `${D2}/${D2}`;\n",
            ),
            (
                "src/d2.ts",
                "import { D3 } from './d3';\nexport const D2 = `${D3}-${D3}`;\n",
            ),
            ("src/d3.ts", "export const D3 = 'x';\n"),
        ],
    );

    // The same values before the cache and after it (spec HANG-2).
    assert_eq!(
        values(&facts, "src/d0.ts"),
        [Value::Constant("x-x/x-x/x-x/x-x".to_owned())]
    );
    assert_eq!(values(&facts, "src/d1.ts"), [Value::Constant("x-x/x-x".to_owned())]);
}

#[test]
fn keeps_a_conditional_a_second_read_meets_known_only_at_run_time_in_a_template() {
    let facts = read_scripts(
        "built-in-conditional-diamond",
        &[
            ("src/x.ts", "export const X = '/x';\n"),
            (
                "src/c.ts",
                "import { X } from './x';\nexport const C = Math.random() > 0.5 ? `${X}` : `${X}`;\n",
            ),
            (
                "src/use.ts",
                "import { C } from './c';\nexport const both = () => [post(`${C}${C}/y`), post(C)];\n",
            ),
        ],
    );

    // Both branches give `/x`, so only the conditional makes a part that reads it a hole, the second time
    // as the first; a read that is the whole string gives its one value (spec HANG-3).
    assert_eq!(
        values(&facts, "src/use.ts"),
        [
            Value::Template(vec![Piece::Hole, Piece::Hole, Piece::Literal("/y".to_owned())]),
            Value::Constant("/x".to_owned()),
        ]
    );
}

#[test]
fn cuts_a_circle_of_imports_off_by_how_deep_each_read_reaches_it() {
    let facts = read_scripts(
        "built-in-depth-circle",
        &[
            ("src/a.ts", "import { B } from './b';\nexport const A = `a${B}`;\n"),
            ("src/b.ts", "import { A } from './a';\nexport const B = `b${A}`;\n"),
            (
                "src/c.ts",
                "import { A } from './a';\nexport const ca = () => post(A);\n",
            ),
            (
                "src/d.ts",
                "import { D } from './e';\nexport const da = () => post(D);\n",
            ),
            ("src/e.ts", "import { A } from './a';\nexport const D = `e${A}`;\n"),
        ],
    );
    let cut = |text: &str| vec![Value::Template(vec![Piece::Literal(text.to_owned()), Piece::Hole])];

    // `c.ts` reaches `A` one import deep and `d.ts` two, so each is cut off at its own place (spec HANG-3a).
    assert_eq!(values(&facts, "src/a.ts"), cut("ababababababababababababababababa"));
    assert_eq!(values(&facts, "src/b.ts"), cut("babababababababababababababababab"));
    assert_eq!(values(&facts, "src/c.ts"), cut("abababababababababababababababab"));
    assert_eq!(values(&facts, "src/d.ts"), cut("eabababababababababababababababa"));
    assert_eq!(values(&facts, "src/e.ts"), cut("eabababababababababababababababab"));
}

#[test]
fn reports_each_name_a_file_passes_on_as_a_use_held_by_the_file_on_the_line_it_is_written() {
    let facts = read_scripts(
        "re-exports",
        &[
            ("src/a.ts", "export const A = 1;\nexport default function main() {}\n"),
            ("src/types.ts", "export type T = string;\n"),
            (
                "src/index.ts",
                "export { A } from './a';\nexport { A as Alias } from './a';\nexport type { T } from './types';\n\
                 export { default as main } from './a';\nexport * from './a';\nexport * as everything from './a';\n",
            ),
            (
                "src/again.ts",
                "import { A } from './a';\nimport main from './a';\nimport * as ns from './a';\n\
                 import whole = require('./a');\n\nexport {\n  A,\n  A as Renamed,\n  ns,\n  whole,\n};\nexport default main;\n",
            ),
        ],
    );

    // Each name passed on is a use of the export it lands on, from the file as a whole, on the line the
    // name is written; a statement that passes a whole module on is none (REX-1 to REX-3).
    assert_eq!(
        file_of(&facts, "src/index.ts").references,
        [
            re_export(resolved("A", "src/a.ts.A"), 1),
            re_export(resolved("A", "src/a.ts.A"), 2),
            re_export(resolved("T", "src/types.ts.T"), 3),
            re_export(resolved("default", "src/a.ts.default"), 4),
        ]
    );
    assert_eq!(
        file_of(&facts, "src/again.ts").references,
        [
            re_export(resolved("A", "src/a.ts.A"), 7),
            re_export(resolved("A", "src/a.ts.A"), 8),
            re_export(resolved("default", "src/a.ts.default"), 12),
        ]
    );
}

#[test]
fn follows_a_name_passed_on_through_a_chain_and_reports_none_it_cannot_name() {
    let facts = read_scripts(
        "re-export-chain",
        &[
            ("src/a.ts", "export const A = 1;\n"),
            (
                "src/b.ts",
                "export { A as B } from './a';\nexport * as ns from './a';\n",
            ),
            ("src/c.ts", "export { B } from './b';\nexport { ns } from './b';\n"),
            ("src/loop.ts", "export { L } from './loop';\n"),
            (
                "src/outside.ts",
                "export { Y } from 'not-listed';\nexport { readFile } from 'node:fs';\n",
            ),
            (
                "src/both.ts",
                "import { A } from './a';\n\nconst seen = A;\n\nexport { A };\n",
            ),
        ],
    );

    // A rename followed through the chain lands on `a.ts`'s export, and each file it passes through on
    // the way is a use of that file's `*`; a namespace passed on further down is no use of every export
    // (REX-1, REX-3).
    assert_eq!(
        file_of(&facts, "src/c.ts").references,
        [
            re_export(resolved("A", "src/a.ts.A"), 1),
            re_export(resolved("B", "src/b.ts.*"), 1),
            re_export(resolved("ns", "src/b.ts.*"), 2),
        ]
    );
    // A file never uses itself, and a name from nowhere the reader can name is no use (REX-1a, REX-2).
    assert_eq!(file_of(&facts, "src/loop.ts").references, []);
    assert_eq!(file_of(&facts, "src/outside.ts").references, []);
    // A binding the file reads and passes on is a use of its `*` and a use of the file as a whole (REX-2).
    assert_eq!(
        file_of(&facts, "src/both.ts").references,
        [
            reference("src/both.ts.*", resolved("A", "src/a.ts.A"), 3),
            re_export(resolved("A", "src/a.ts.A"), 5),
        ]
    );
}

#[test]
fn counts_a_name_passed_on_in_a_vue_component_or_an_mdx_document_from_the_top_of_its_file() {
    let outcome = read(
        "re-export-pages",
        &[
            ("src/a.ts", Kind::Script, "export const A = 1;\n"),
            (
                "src/Panel.vue",
                Kind::Vue,
                "<template>\n  <div />\n</template>\n\n<script lang=\"ts\">\nexport { A } from './a';\n</script>\n",
            ),
            ("docs/page.mdx", Kind::Mdx, "# Title\n\nexport { A } from '../src/a';\n"),
        ],
    );
    let Outcome::Read(facts) = outcome else {
        panic!("the project is read: {outcome:?}");
    };

    // The line of the name in the whole file, not in its script (REX-2a).
    assert_eq!(
        file_of(&facts, "src/Panel.vue").references,
        [re_export(resolved("A", "src/a.ts.A"), 6)]
    );
    assert_eq!(
        file_of(&facts, "docs/page.mdx").references,
        [re_export(resolved("A", "src/a.ts.A"), 3)]
    );
}
