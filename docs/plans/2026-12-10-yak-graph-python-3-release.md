# yak-graph Python 3: the proof, CI, the npm package, release and docs: implementation plan

**Goal:** prove the Python reader end to end on made-up projects of the Intent's shape, run its tests and
the proof on every CI target, release it as its own npm package, say so in the guides, and hand what the
engine and the pack owe to yakshaver and its content pack.

**Architecture:** a new Rust test target, `tests/python-proof.rs`, starts the Python reader in
`readers/python/` from its source folder, as yakshaver starts it, through a reader entry in
`tests/support/python.rs` that finds a Python 3.11 or later (`YAK_TEST_PYTHON`, else `python3` or
`python` on the `PATH`). It writes made-up Flask and FastAPI projects, each a git repository of its own,
and checks what `impact` and `links` answer. CI's target job sets up Python 3.11 (the manylinux images'
own on Linux), names it in `YAK_TEST_PYTHON`, and runs the reader's tests before `cargo test`. The
release scripts' list of readers gains the Python reader, with a `component` and a `runtime`: it is
packed by copying its source files, and the check of a published reader starts it with Python. This is
plan 3 of 3, its own pull request, stacked on plan 2's.

**Spec:** docs/specs/2026-12-06-yak-graph-python-reader-design.md

**Implements:** TST-2, TST-3, TST-4, TST-5, REL-1, REL-2, REL-3, DOC-1, OWE-1, OWE-2

## Global constraints

- The proof's projects are made up, each its own git repository, written to the Intent's shape without
  copying it; no private name goes into a committed file (CONTRIBUTING.md, "No private names"). TST-5's
  check on the owner's work codebase is recorded on the work item's record, never committed.
- The tests that start the Python reader need Python 3.11 or later: `YAK_TEST_PYTHON`, else the first of
  `python3` and `python` on the `PATH` whose `--version` is 3.11 or later, never the `py` launcher; with
  none, a test fails with one line naming both, and never skips (TST-4).
- The reader is started as `<python> -I -S -B -X utf8 <reader folder>/main.py` (PYR-3), in the tests, in
  the package's README and in the check of a published reader.
- Every action is pinned to a full commit hash with its version beside it (CI-4): `actions/setup-python`
  is `6d4fd22b20465ccc0f7354476588e8df7c9ca0e0`, v7.1.0.
- The Python reader is a release component of its own, released as the .NET readers are (VERS-2, REL-1):
  its own version, tag, notes and npm package, `@dabay6/yak-reader-python`; the analyzer's release still
  leaves out `readers/` and `npm/readers/`.
- The gates gain `python -m unittest discover -s readers/python/tests -t readers/python`, before
  `cargo test` (DOC-1).

## The decisions this plan makes

1. **Five tasks:** the proof (1, TST-2 and TST-3), CI (2, TST-4), the npm package and release (3, REL-1 to
   REL-3), the guides (4, DOC-1), and the work owed elsewhere with the owner's check (5, OWE-1, OWE-2,
   TST-5), which has no code.
2. **The proof is a test target of its own,** `python-proof`, needing Python alone, not the .NET readers.
   Its tests test what plans 1 and 2 built, so its failing-first run fails only because the target is
   not registered yet; that is the one code change task 1 makes besides its tests.
3. **The proof's rules are the pack's rules as OWE-2 hands them over:** Flask's `route` on
   `flask.Blueprint` and `flask.Flask` with `methods`, `flask.Blueprint`'s `url_prefix` and
   `register_blueprint`'s prefix, which replaces it; FastAPI's `get` on `fastapi.APIRouter` and
   `fastapi.FastAPI`, `APIRouter`'s `prefix` and `include_router`'s, which goes before it; each
   decorators only; `requests.get` and `requests.post`; and `fetch` with same origin.
4. **TST-3's `RecursionError`** comes from 5,000 unary minus signs, which Python 3.11 to 3.14 all give up
   on with one (200,000 gives a `MemoryError` on 3.11). The LNK-2 test with TypeScript and C# facts was
   plan 1's.
5. **CI names one Python for both test steps:** `actions/setup-python` with `3.11` on Windows and macOS,
   `/opt/python/cp311-cp311/bin/python` in the manylinux images, written to `YAK_TEST_PYTHON` through
   `$GITHUB_ENV`, so the reader's tests and the Rust tests run on the same Python, and a `python3` the
   runner's image puts first on the `PATH` is never taken.
6. **The release scripts' readers** each gain a `runtime` (`dotnet` or `python`), and `assembly` becomes
   `component`, the release component's name, which a .NET reader's assembly shares. A reader's version
   file is its `project`: a .NET project's `<Version>`, or the Python reader's `VERSION` line, marked
   `# x-release-please-version` for release-please's generic updater. The Python reader is built from its
   folder alone, with none of the .NET readers' shared paths.
7. **The package holds `reader/main.py` and `reader/yak_reader/`,** copied without the tests or any
   bytecode, beside the license and `readers/python/README.md`. The check of a published reader starts it
   with `python`, which `actions/setup-python` sets up as 3.11 on each of its five runners.
8. **No `.release-please-manifest.json` entry** until the first release, as the .NET readers had none
   (its test allows a reader with none).
9. **REL-3 asks nothing here:** no task changes the protocol's or the hand-off's schema, so the .NET
   readers are not released.
10. **OWE-1 and OWE-2 are opened as queued work items** in yakshaver and its content pack, from their
    checkouts, with the text task 5 gives; the item closes once each is filed and TST-2 and TST-5 pass.
11. **TST-5's answer is a ruling on task 5:** the hand-off file's shape and what `impact` answered for the
    sign-in route, with no project, path or route named in it.
12. **The Test lines find Python 3.11 through `uv`** (`YAK_TEST_PYTHON="$(uv python find 3.11)"`), as plan 2's
    did, since this machine's `python` is older.

## Review focus

- **A process that ends with no output under load.** On the machine that wrote this plan, a parallel run
  of the proof now and then had one `impact` exit 1 with nothing written, and an existing store test's
  `git init` did the same; run alone, each passed every time. CI is the judge; a failure there with no
  output is that, not the reader.
- **The proof's time.** Each `impact` or `links` run takes about ten seconds on Windows, mostly the store's
  reading; the target has ten tests.
- **release-please's generic updater** is trusted to find the `x-release-please-version` marker; the test
  checks the marker is there, not a release-please run.
- **The first publish of `@dabay6/yak-reader-python`** is a new package's, made with a token (REL-2), as
  CONTRIBUTING.md's "The readers' releases" says; no test covers it.
- **A Windows runner's `python3`.** The finder takes `python3` before `python`; CI never relies on it, since
  `YAK_TEST_PYTHON` is always set there.

## Tasks

### Task 1: the Python reader's proof

**Implements:** TST-2, TST-3, TST-4

**Test:** `uv run --no-project --python 3.11 cargo test --release --locked --test python-proof`

**Files:**
- Modify: `Cargo.toml`
- Create: `tests/python-proof.rs`
- Create: `tests/support/python.rs`

**Interfaces:**
- Consumes: plan 1's analyzer (`impact`, `links`, the hand-off file's `fileNames` and the rule fields
  `decoratorsOnly`, `registrations`, `methodArgument` and `sameOrigin`); plan 2's reader,
  `readers/python/main.py`; the tests' `support/project.rs` and `support/store.rs`.
- Produces: the test target `python-proof`; `tests/support/python.rs`: `python_program() -> String` and
  `python() -> Value`, the Python reader's entry.

Made-up projects of the Intent's shape, each a git repository of its own, read by the Python reader from its
source folder and the built-in reader: a Flask API whose sign-in blueprint takes its prefix where it is
registered, a Flask app with its own front end that checks a sign-in through the API with an f-string whose
server is known at run time, an app that copies the check and declares a route the shop declares too, a
FastAPI project with a router prefix and an `include_router` prefix that publishes a package, and a project
that depends on it (TST-2). A second store holds TST-3's cases.

- [ ] **Step 1: Write the failing tests**

The support file finds the Python as TST-4 says and writes the reader's entry as PYR-6 says; the proof's ten
tests check what `impact` and `links` answer.

```rust path=tests/python-proof.rs
//! The Python reader's proof: made-up Flask and `FastAPI` projects of the shape the Python spec's Intent
//! describes, each a git repository of its own, read by the Python reader in `readers/python/` and the
//! built-in reader, and the answers `impact` and `links` give about them (yak-graph Python spec TST-2).

#[expect(
    dead_code,
    reason = "the shared project helpers include `graph`'s own runs and a checkout's hand-off file, which a store's tests do not need"
)]
#[path = "support/project.rs"]
mod project;
#[path = "support/python.rs"]
mod python;
#[expect(
    dead_code,
    reason = "the store helpers include the .NET readers' entries, which the Python reader's proof does not start"
)]
#[path = "support/store.rs"]
mod stores;

use serde_json::{Value, json};

use project::{Project, printed};
use python::python;
use stores::{member, run, store};

/// Flask's routes, as the generic pack states them: a blueprint's or an app's `route` decorator, a
/// blueprint's own prefix, and `register_blueprint`'s, which replaces it (yak-graph Python spec RT-1 to
/// RT-4, OWE-2).
fn flask() -> Value {
    json!({
        "pack": "generic",
        "kind": "httpRoute",
        "calls": [
            { "name": "flask.Blueprint.route", "method": "GET", "argument": 0, "methodArgument": "methods" },
            { "name": "flask.Flask.route", "method": "GET", "argument": 0, "methodArgument": "methods" }
        ],
        "groupCalls": [{ "name": "flask.Blueprint", "argument": "url_prefix" }],
        "decoratorsOnly": true,
        "registrations": [{ "name": "register_blueprint", "receiver": 0, "argument": "url_prefix", "replaces": true }]
    })
}

/// `FastAPI`'s routes: a router's or an app's method decorators, a router's own prefix, and
/// `include_router`'s, which goes before it.
fn fastapi() -> Value {
    json!({
        "pack": "generic",
        "kind": "httpRoute",
        "calls": [
            { "name": "fastapi.APIRouter.get", "method": "GET", "argument": 0 },
            { "name": "fastapi.FastAPI.get", "method": "GET", "argument": 0 }
        ],
        "groupCalls": [{ "name": "fastapi.APIRouter", "argument": "prefix" }],
        "decoratorsOnly": true,
        "registrations": [{ "name": "include_router", "receiver": 0, "argument": "prefix" }]
    })
}

/// HTTP calls through `requests`, whose base address the reader cannot see (yak-graph Python spec CALL-1).
fn requests() -> Value {
    json!({
        "pack": "generic",
        "kind": "httpCall",
        "calls": [
            { "name": "requests.get", "method": "GET", "argument": 0 },
            { "name": "requests.post", "method": "POST", "argument": 0 }
        ]
    })
}

/// The browser's `fetch`, whose calls with no host go to the server the page came from (yak-graph Python
/// spec CALL-3).
fn fetch() -> Value {
    json!({
        "pack": "generic",
        "kind": "httpCall",
        "calls": [{ "name": "fetch", "method": "GET", "argument": 0 }],
        "sameOrigin": true
    })
}

/// The sign-in check the apps copy from each other: it calls the sign-in API's route, on a server known
/// only at run time.
const SIGNED_IN: &str = "import requests\n\n\ndef signed_in(server, token):\n    \
                         return requests.post(f\"{server}/api/auth/check\", json={\"token\": token}).ok\n";

/// The made-up projects of the Intent's shape.
struct Proof {
    /// `acme/auth`: a Flask API whose sign-in blueprint takes its prefix where it is registered.
    auth: Project,
    /// `acme/shop`: a Flask app with a front end of its own that calls its routes, which checks a sign-in
    /// through the API.
    shop: Project,
    /// `acme/copy`: an app that copies the sign-in check and declares a route the shop declares too.
    copy: Project,
    /// `acme/catalog`: a `FastAPI` project with a router's prefix and an `include_router` prefix, which
    /// publishes the package `acme-catalog`.
    catalog: Project,
    /// `acme/reports`: a project that depends on `acme-catalog`.
    reports: Project,
}

impl Proof {
    /// The projects, in the test's folders whose names begin with the name given.
    fn new(name: &str) -> Self {
        let proof = Self {
            auth: Project::new(&format!("{name}-auth")),
            shop: Project::new(&format!("{name}-shop")),
            copy: Project::new(&format!("{name}-copy")),
            catalog: Project::new(&format!("{name}-catalog")),
            reports: Project::new(&format!("{name}-reports")),
        };

        proof
            .auth
            .write("requirements.txt", "flask\n")
            .write(
                "auth/sign_in.py",
                "from flask import Blueprint\n\nbp = Blueprint(\"sign_in\", __name__, url_prefix=\"/sign-in\")\n\n\n\
                 @bp.route(\"/check\", methods=[\"POST\"])\ndef check():\n    return {\"ok\": True}\n",
            )
            .write(
                "auth/app.py",
                "from flask import Flask\n\nfrom auth.sign_in import bp\n\napp = Flask(__name__)\n\
                 app.register_blueprint(bp, url_prefix=\"/api/auth\")\n",
            )
            .commit();
        proof
            .shop
            .write("requirements.txt", "flask\nrequests\n")
            .write(
                "shop/orders.py",
                "from flask import Blueprint\n\nbp = Blueprint(\"orders\", __name__, url_prefix=\"/api/orders\")\n\n\n\
                 @bp.route(\"/<int:order_id>\")\ndef order(order_id):\n    return {\"id\": order_id}\n",
            )
            .write(
                "shop/app.py",
                "from flask import Flask\n\nfrom shop.orders import bp\n\napp = Flask(__name__)\n\
                 app.register_blueprint(bp)\n\n\n@app.route(\"/api/status\")\ndef status():\n    return {\"up\": True}\n",
            )
            .write("shop/session.py", SIGNED_IN)
            .write("package.json", "{\n  \"name\": \"@acme/shop-web\",\n  \"private\": true\n}\n")
            .write(
                "web/orders.ts",
                "export const order = (id: number) => fetch(`/api/orders/${id}`);\n\n\
                 export const status = () => fetch('/api/status');\n",
            )
            .commit();
        proof
            .copy
            .write("requirements.txt", "flask\nrequests\n")
            .write("copy/session.py", SIGNED_IN)
            .write(
                "copy/app.py",
                "from flask import Flask\n\napp = Flask(__name__)\n\n\n@app.route(\"/api/status\")\ndef status():\n    \
                 return {\"up\": True}\n",
            )
            .commit();
        proof
            .catalog
            .write(
                "pyproject.toml",
                "[build-system]\nrequires = [\"setuptools\"]\nbuild-backend = \"setuptools.build_meta\"\n\n\
                 [project]\nname = \"acme-catalog\"\nversion = \"1.0.0\"\ndependencies = [\"fastapi\"]\n",
            )
            .write(
                "catalog/items.py",
                "from fastapi import APIRouter\n\nrouter = APIRouter(prefix=\"/items\")\n\n\n\
                 def find(item_id):\n    return {\"id\": item_id}\n\n\n@router.get(\"/{item_id}\")\ndef item(item_id: int):\n    \
                 return find(item_id)\n",
            )
            .write(
                "catalog/main.py",
                "from fastapi import FastAPI\n\nfrom catalog import items\n\napp = FastAPI()\n\
                 app.include_router(items.router, prefix=\"/api\")\n",
            )
            .write("catalog/__init__.py", "")
            .commit();
        proof
            .reports
            .write("requirements.txt", "acme-catalog==1.0.0\nrequests\n")
            .write(
                "reports/daily.py",
                "from catalog.items import find\n\n\ndef daily():\n    return [find(1)]\n",
            )
            .write(
                "reports/remote.py",
                "import requests\n\n\ndef remote(base, item_id):\n    \
                 return requests.get(f\"{base}/api/items/{item_id}\").json()\n",
            )
            .commit();

        proof
    }

    /// The store's hand-off file, with every project and its rules, read by the Python reader.
    fn hand_off(&self) -> String {
        store(
            &self.auth.home,
            &[
                member("acme/auth", &self.auth, &json!([flask()])),
                member("acme/shop", &self.shop, &json!([flask(), requests(), fetch()])),
                member("acme/copy", &self.copy, &json!([flask(), requests()])),
                member("acme/catalog", &self.catalog, &json!([fastapi()])),
                member("acme/reports", &self.reports, &json!([requests()])),
            ],
            &[python()],
        )
    }

    /// The answer `impact` gives as JSON about the place given.
    fn impact(&self, hand_off: &str, project: &str, path: &str, symbol: Option<&str>) -> Value {
        let mut args = vec!["--project", project, "--path", path, "--json"];

        if let Some(symbol) = symbol {
            args.extend(["--symbol", symbol]);
        }

        printed(&run(&self.auth, "impact", hand_off, &args))
    }

    /// The answer `links` gives.
    fn links(&self, hand_off: &str) -> Value {
        printed(&run(&self.auth, "links", hand_off, &[]))
    }
}

/// The affected place of an answer at the file given, of the project given.
fn affected_at<'a>(answer: &'a Value, project: &str, file: &str) -> &'a Value {
    answer["affected"]
        .as_array()
        .expect("a list of affected places")
        .iter()
        .find(|affected| affected["place"]["project"] == project && affected["place"]["file"] == file)
        .unwrap_or_else(|| panic!("{project} {file} is affected: {answer}"))
}

/// The affected place of an answer at the symbol given.
fn affected_symbol<'a>(answer: &'a Value, symbol: &str) -> &'a Value {
    answer["affected"]
        .as_array()
        .expect("a list of affected places")
        .iter()
        .find(|affected| affected["place"]["symbol"] == symbol)
        .unwrap_or_else(|| panic!("{symbol} is affected: {answer}"))
}

/// The affected places of an answer, each as its project and file.
fn affected(answer: &Value) -> Vec<(String, String)> {
    answer["affected"]
        .as_array()
        .expect("a list of affected places")
        .iter()
        .map(|affected| {
            (
                affected["place"]["project"].as_str().expect("a project").to_owned(),
                affected["place"]["file"].as_str().expect("a file").to_owned(),
            )
        })
        .collect()
}

/// Each step of an affected place's chain, as its project and the symbol it reached, or its file where it
/// names none, and how.
fn steps(affected: &Value) -> Vec<(String, String, Value)> {
    affected["chain"]
        .as_array()
        .expect("a chain")
        .iter()
        .map(|step| {
            let place = &step["place"];
            let name = place["symbol"].as_str().or(place["file"].as_str()).expect("a name");

            (
                place["project"].as_str().expect("a project").to_owned(),
                name.to_owned(),
                step["how"].clone(),
            )
        })
        .collect()
}

/// How a step crossed a link of the kind given, exactly.
fn exact(kind: &str) -> Value {
    json!({ "kind": "link", "link": { "kind": kind }, "state": { "state": "exact" } })
}

/// The links of a `links` answer, each as where it is from, where it goes, its kind and its state.
fn links_of(answer: &Value) -> Vec<(String, String, String, String)> {
    let name = |place: &Value| {
        format!(
            "{} {}",
            place["project"].as_str().expect("a project"),
            place["symbol"].as_str().or(place["file"].as_str()).expect("a name")
        )
    };

    answer["links"]
        .as_array()
        .expect("a list of links")
        .iter()
        .map(|link| {
            (
                name(&link["from"]),
                name(&link["to"]),
                link["kind"]["kind"].as_str().expect("a kind").to_owned(),
                link["state"]["state"].as_str().expect("a state").to_owned(),
            )
        })
        .collect()
}

/// The project of an answer of the id given.
fn project_named<'a>(answer: &'a Value, id: &str) -> &'a Value {
    answer["projects"]
        .as_array()
        .expect("a list of projects")
        .iter()
        .find(|project| project["id"] == id)
        .unwrap_or_else(|| panic!("{id} is named: {answer}"))
}

/// A link as `links_of` writes it.
fn link(from: &str, to: &str, kind: &str, state: &str) -> (String, String, String, String) {
    (from.to_owned(), to.to_owned(), kind.to_owned(), state.to_owned())
}

#[test]
fn the_sign_in_routes_impact_reaches_the_callers_in_both_other_apps_each_step_named() {
    let proof = Proof::new("python-sign-in");
    let hand_off = proof.hand_off();
    let answer = proof.impact(&hand_off, "acme/auth", "auth/sign_in.py", Some("auth.sign_in.check"));

    assert_eq!(
        affected(&answer),
        [
            ("acme/copy".to_owned(), "copy/session.py".to_owned()),
            ("acme/shop".to_owned(), "shop/session.py".to_owned()),
        ],
        "{answer}"
    );

    for (project, file, symbol) in [
        ("acme/copy", "copy/session.py", "copy.session.signed_in"),
        ("acme/shop", "shop/session.py", "shop.session.signed_in"),
    ] {
        assert_eq!(
            steps(affected_at(&answer, project, file)),
            [
                (
                    "acme/auth".to_owned(),
                    "auth.sign_in.check".to_owned(),
                    json!({ "kind": "changed" })
                ),
                (project.to_owned(), symbol.to_owned(), exact("http")),
            ]
        );
    }

    assert_eq!(answer["possible"], json!([]));
    assert_eq!(answer["unmatched"]["httpCalls"], 0);

    for project in answer["projects"].as_array().expect("a list of projects") {
        assert_eq!(project["skips"], json!([]), "{project}");
    }
}

#[test]
fn the_routes_take_their_prefixes_from_where_they_are_registered_and_the_front_end_links_to_its_own_app_alone() {
    let proof = Proof::new("python-links");
    let hand_off = proof.hand_off();
    let answer = proof.links(&hand_off);
    let links = links_of(&answer);

    for expected in [
        // The blueprint's own prefix is replaced by the one `register_blueprint` gives (RT-3).
        link(
            "acme/shop shop.session.signed_in",
            "acme/auth auth.sign_in.check",
            "http",
            "exact",
        ),
        link(
            "acme/copy copy.session.signed_in",
            "acme/auth auth.sign_in.check",
            "http",
            "exact",
        ),
        // A blueprint registered with no prefix keeps its own, and `<int:order_id>` is one parameter (LNK-1).
        link(
            "acme/shop web/orders.ts.order",
            "acme/shop shop.orders.order",
            "http",
            "exact",
        ),
        // The copy declares the same route, but a call with no host from the shop's own front end goes to the
        // shop alone (LNK-2).
        link(
            "acme/shop web/orders.ts.status",
            "acme/shop shop.app.status",
            "http",
            "exact",
        ),
        // The router's prefix goes after the one `include_router` gives.
        link(
            "acme/reports reports.remote.remote",
            "acme/catalog catalog.items.item",
            "http",
            "exact",
        ),
    ] {
        assert!(links.contains(&expected), "{expected:?} in {links:#?}");
    }

    assert!(
        !links
            .iter()
            .any(|(from, to, _, _)| from == "acme/shop web/orders.ts.status" && to.starts_with("acme/copy")),
        "{links:#?}"
    );
}

#[test]
fn a_project_that_depends_on_the_package_the_fastapi_project_publishes_reaches_it_through_the_package_link() {
    let proof = Proof::new("python-package");
    let hand_off = proof.hand_off();
    let answer = proof.impact(
        &hand_off,
        "acme/catalog",
        "catalog/items.py",
        Some("catalog.items.find"),
    );
    let package = json!({ "kind": "link", "link": { "kind": "package", "range": "==1.0.0", "version": "1.0.0" }, "state": { "state": "exact" } });
    let changed = (
        "acme/catalog".to_owned(),
        "catalog.items.find".to_owned(),
        json!({ "kind": "changed" }),
    );

    assert_eq!(
        steps(affected_symbol(&answer, "reports.daily.daily")),
        [
            changed.clone(),
            ("acme/reports".to_owned(), "reports.daily.daily".to_owned(), package)
        ],
        "{answer}"
    );
    // The route that calls it is reached too, and the call to that route from the other project.
    assert_eq!(
        steps(affected_symbol(&answer, "reports.remote.remote")),
        [
            changed,
            (
                "acme/catalog".to_owned(),
                "catalog.items.item".to_owned(),
                json!({ "kind": "reference" })
            ),
            (
                "acme/reports".to_owned(),
                "reports.remote.remote".to_owned(),
                exact("http")
            ),
        ],
        "{answer}"
    );
}

/// A project of the cases TST-3 names, `acme/cases`, and a project, `acme/catalog`, that publishes the package
/// `acme-catalog`, which the cases depend on by a name written another way.
struct Cases {
    /// `acme/cases`: method calls resolved each way and guessed, calls on what is not the project's, Flask
    /// routes on a blueprint registered twice and one registered by a helper, a front end and a script that
    /// call them, a requirements file with an include and an editable requirement, a module found under two
    /// folders, and two files that cannot be read.
    cases: Project,
    /// `acme/catalog`.
    catalog: Project,
}

impl Cases {
    /// The projects, in the test's folders whose names begin with the name given.
    fn new(name: &str) -> Self {
        let made = Self {
            cases: Project::new(&format!("{name}-cases")),
            catalog: Project::new(&format!("{name}-catalog")),
        };

        made.write_mail();
        made.write_web();
        made.cases
            .write(
                "package.json",
                "{
  \"name\": \"@acme/cases-web\",
  \"private\": true
}
",
            )
            .write(
                "requirements.txt",
                "-r more/base.txt
-e ./vendor/tool
Acme_Catalog>=1
",
            )
            .write(
                "more/base.txt",
                "requests
flask
",
            )
            .write(
                "tools/util.py",
                "def go():
    return \"tools\"
",
            )
            .write(
                "util.py",
                "def go():
    return \"root\"
",
            )
            .write(
                "tools/run.py",
                "import util


def run():
    return util.go()
",
            )
            .write(
                "broken.py",
                "def broken(:
    pass
",
            )
            // Deep enough that Python's own parser gives up with a `RecursionError` (yak-graph Python spec PYR-4).
            .write("deep.py", &format!("x = {}1\n", "-".repeat(5_000)))
            .commit();
        made.catalog
            .write(
                "pyproject.toml",
                "[build-system]\nrequires = [\"setuptools\"]\nbuild-backend = \"setuptools.build_meta\"\n\n\
                 [project]\nname = \"acme-catalog\"\nversion = \"1.2.0\"\n",
            )
            .write("catalog/__init__.py", "")
            .commit();

        made
    }

    /// The method calls: resolved each way, guessed between two classes, and made on what is not the project's.
    fn write_mail(&self) {
        self.cases
            .write(
                "mail/senders.py",
                r"class Base:
    def send(self, to):
        return to

    def close(self):
        return None


class Mailer(Base):
    def send(self, to):
        self.close()
        return to


class Texter:
    def send(self, to):
        return to


class Child(Mailer):
    def send(self, to):
        return super().send(to)
",
            )
            .write(
                "mail/use.py",
                r#"from typing import Optional

from mail.senders import Mailer, Texter


def by_assignment():
    sender = Mailer()
    return sender.send("a")


def by_hint(sender: Texter):
    return sender.send("a")


def by_quoted_hint(sender: "Optional[Texter]"):
    return sender.send("a")


def make() -> Mailer:
    return Mailer()


def by_return():
    sender = make()
    return sender.send("a")


class Holder:
    def __init__(self):
        self.sender = Texter()

    def go(self):
        return self.sender.send("a")
"#,
            )
            .write(
                "mail/guess.py",
                r#"class Post:
    def deliver(self):
        return "post"


class Courier:
    def deliver(self):
        return "courier"

    def track(self):
        return "tracked"


def either(parcel):
    return parcel.deliver()


def tracked(parcel):
    parcel.track()
    return parcel.deliver()
"#,
            )
            .write(
                "mail/outside.py",
                r"class Text:
    def split(self, sep):
        return [sep]

    def index(self, item):
        return 0

    def get(self, url):
        return url
",
            )
            .write(
                "mail/callers.py",
                r#"import requests


def literal():
    return "a,b".split(",")


def built_in(items):
    return sorted(items).index(1)


def external(url):
    return requests.Session().get(url)
"#,
            );
    }

    /// The Flask routes, and the front end and the script that call them.
    fn write_web(&self) {
        self.cases
            .write(
                "web/routes.py",
                r#"from flask import Blueprint, Flask

bp = Blueprint("items", __name__, url_prefix="/items")
admin = Blueprint("admin", __name__, url_prefix="/admin")


@bp.route("/<int:item_id>", methods=["GET", "DELETE"])
def item(item_id):
    return {"id": item_id}


@bp.route("/files/<path:name>")
def file(name):
    return name


@admin.route("/users")
def users():
    return []


def install(app, blueprint, prefix):
    app.register_blueprint(blueprint, url_prefix=prefix)


app = Flask(__name__)
app.register_blueprint(bp, url_prefix="/v1/items")
app.register_blueprint(bp, url_prefix="/v2/items")
install(app, admin, "/api/admin")
"#,
            )
            .write(
                "web/admin.py",
                r#"import requests


def remove(base, item_id):
    return requests.delete(f"{base}/v1/items/{item_id}")
"#,
            )
            .write(
                "web/front.ts",
                r"export const show = (id: number) => fetch(`/v1/items/${id}`);

export const old = (id: number) => fetch(`/v2/items/${id}`);

export const download = () => fetch('/v1/items/files/reports/2026/june.pdf');

export const people = () => fetch('/api/admin/users');
",
            );
    }

    /// The store's hand-off file, with both projects, read by the reader entry given.
    fn hand_off(&self, reader: Value) -> String {
        let deletes = json!({
            "pack": "generic",
            "kind": "httpCall",
            "calls": [{ "name": "requests.delete", "method": "DELETE", "argument": 0 }]
        });

        store(
            &self.cases.home,
            &[
                member("acme/cases", &self.cases, &json!([flask(), deletes, fetch()])),
                member("acme/catalog", &self.catalog, &json!([])),
            ],
            &[reader],
        )
    }

    /// The answer `impact` gives as JSON about a symbol of `acme/cases`, or about a whole file of it.
    fn impact(&self, hand_off: &str, path: &str, symbol: Option<&str>) -> Value {
        let mut args = vec!["--project", "acme/cases", "--path", path, "--json"];

        if let Some(symbol) = symbol {
            args.extend(["--symbol", symbol]);
        }

        printed(&run(&self.cases, "impact", hand_off, &args))
    }
}

/// The affected places of an answer, each as its symbol and how the last step of its chain reached it.
fn reached(answer: &Value) -> Vec<(String, Value)> {
    answer["affected"]
        .as_array()
        .expect("a list of affected places")
        .iter()
        .map(|affected| {
            let chain = affected["chain"].as_array().expect("a chain");

            (
                affected["place"]["symbol"].as_str().expect("a symbol").to_owned(),
                chain.last().expect("a step")["how"].clone(),
            )
        })
        .collect()
}

/// A step that a reference made.
fn reference() -> Value {
    json!({ "kind": "reference" })
}

/// A step that a reference with several candidates made, naming the others.
fn candidate(others: &[(&str, &str, u32)]) -> Value {
    let others: Vec<Value> = others
        .iter()
        .map(|(file, symbol, line)| json!({ "project": "acme/cases", "file": file, "symbol": symbol, "line": line }))
        .collect();

    json!({ "kind": "candidate", "others": others })
}

/// A symbol and the step that reached it, as `reached` gives them.
fn by(symbol: &str, how: Value) -> (String, Value) {
    (symbol.to_owned(), how)
}

#[test]
fn a_method_call_is_resolved_by_each_way_the_reader_works_out_its_receivers_class() {
    let cases = Cases::new("python-ways");
    let hand_off = cases.hand_off(python());

    // `self` in a method, through the base class; then a name bound to `Mailer()`, a call whose return hint names
    // the class, and `super()`, each through the method that overrides it.
    assert_eq!(
        reached(&cases.impact(&hand_off, "mail/senders.py", Some("Base.close"))),
        [
            by("mail.senders.Mailer.send", reference()),
            by("mail.senders.Child.send", reference()),
            by("mail.use.by_assignment", reference()),
            by("mail.use.by_return", reference()),
        ]
    );
    // A parameter's hint, a quoted `Optional` hint, and an attribute `__init__` binds to `Texter()`.
    assert_eq!(
        reached(&cases.impact(&hand_off, "mail/senders.py", Some("Texter.send"))),
        [
            by("mail.use.by_hint", reference()),
            by("mail.use.by_quoted_hint", reference()),
            by("mail.use.Holder.go", reference()),
        ]
    );
}

#[test]
fn a_call_on_a_receiver_of_no_known_class_names_every_candidate_and_a_second_call_narrows_them() {
    let cases = Cases::new("python-candidates");
    let hand_off = cases.hand_off(python());

    // Both classes have `deliver`; only `Courier` also has `track`, which `tracked` calls first.
    assert_eq!(
        reached(&cases.impact(&hand_off, "mail/guess.py", Some("Courier.deliver"))),
        [
            by(
                "mail.guess.either",
                candidate(&[("mail/guess.py", "mail.guess.Post.deliver", 2)])
            ),
            by("mail.guess.tracked", candidate(&[])),
        ]
    );
    assert_eq!(
        reached(&cases.impact(&hand_off, "mail/guess.py", Some("Post.deliver"))),
        [by(
            "mail.guess.either",
            candidate(&[("mail/guess.py", "mail.guess.Courier.deliver", 7)])
        )]
    );
}

#[test]
fn a_method_call_on_a_literal_a_built_ins_result_or_an_outside_import_is_no_candidate_of_the_projects() {
    let cases = Cases::new("python-outside");
    let hand_off = cases.hand_off(python());
    let answer = cases.impact(&hand_off, "mail/outside.py", None);

    // `Text` has `split`, `index` and `get`, and `mail/callers.py` calls each of them on something else.
    assert_eq!(answer["affected"], json!([]), "{answer}");
    assert_eq!(answer["possible"], json!([]), "{answer}");
    assert_eq!(project_named(&answer, "acme/cases")["unresolved"], 0);
}

#[test]
fn a_blueprint_registered_twice_a_methods_list_and_flasks_converters_make_their_route_ends() {
    let cases = Cases::new("python-routes");
    let hand_off = cases.hand_off(python());
    let answer = printed(&run(&cases.cases, "links", &hand_off, &[]));
    let routes: Vec<(String, String, String)> = answer["ends"]
        .as_array()
        .expect("a list of ends")
        .iter()
        .filter(|end| end["kind"] == "route")
        .map(|end| {
            (
                end["place"]["symbol"].as_str().expect("a symbol").to_owned(),
                end["method"].as_str().expect("a method").to_owned(),
                end["path"].as_str().expect("a path").to_owned(),
            )
        })
        .collect();
    let route = |symbol: &str, method: &str, path: &str| (symbol.to_owned(), method.to_owned(), path.to_owned());

    assert_eq!(
        routes,
        [
            route("web.routes.file", "GET", "v1/items/files/{*}"),
            route("web.routes.file", "GET", "v2/items/files/{*}"),
            route("web.routes.item", "DELETE", "v1/items/{}"),
            route("web.routes.item", "DELETE", "v2/items/{}"),
            route("web.routes.item", "GET", "v1/items/{}"),
            route("web.routes.item", "GET", "v2/items/{}"),
            // Registered by a helper no rule names, so only its own prefix is known.
            route("web.routes.users", "GET", "admin/users"),
        ]
    );
    assert_eq!(
        links_of(&answer),
        [
            link(
                "acme/cases requirements.txt",
                "acme/catalog pyproject.toml",
                "package",
                "exact"
            ),
            link(
                "acme/cases web.admin.remove",
                "acme/cases web.routes.item",
                "http",
                "exact"
            ),
            link(
                "acme/cases web/front.ts.download",
                "acme/cases web.routes.file",
                "http",
                "exact"
            ),
            link(
                "acme/cases web/front.ts.old",
                "acme/cases web.routes.item",
                "http",
                "exact"
            ),
            link(
                "acme/cases web/front.ts.show",
                "acme/cases web.routes.item",
                "http",
                "exact"
            ),
        ]
    );
    // `Acme_Catalog>=1` is `acme-catalog` once normalized, and `-r more/base.txt` is followed.
    assert_eq!(
        answer["links"][0]["kind"],
        json!({ "kind": "package", "range": ">=1", "version": "1.2.0" })
    );
    assert!(
        answer["ends"]
            .as_array()
            .expect("a list of ends")
            .iter()
            .any(|end| end["place"]["file"] == "more/base.txt" && end["name"] == "requests"),
        "{answer}"
    );
}

#[test]
fn the_callers_of_a_blueprint_registered_by_a_helper_no_rule_names_are_ends_that_matched_nothing() {
    let cases = Cases::new("python-helper");
    let hand_off = cases.hand_off(python());
    let answer = cases.impact(&hand_off, "web/routes.py", Some("users"));

    assert_eq!(answer["affected"], json!([]), "{answer}");
    assert_eq!(
        answer["possible"],
        json!([{
            "end": {
                "place": { "project": "acme/cases", "file": "web/front.ts", "symbol": "web/front.ts.people", "line": 7 },
                "kind": "call",
                "method": "GET",
                "path": "api/admin/users"
            },
            "unknown": []
        }])
    );
    assert_eq!(answer["unmatched"]["httpCalls"], 1);
}

#[test]
fn what_the_reader_could_not_read_is_named_in_the_answer_and_the_rest_is_read() {
    let cases = Cases::new("python-unread");
    let hand_off = cases.hand_off(python());
    let answer = cases.impact(&hand_off, "util.py", Some("go"));
    let project = project_named(&answer, "acme/cases");
    let unparsed = project["unparsed"].as_array().expect("a list of files not read");

    assert_eq!(unparsed.len(), 2, "{project}");
    assert_eq!(unparsed[0]["path"], "broken.py");
    assert!(
        unparsed[0]["reason"]
            .as_str()
            .expect("a reason")
            .starts_with("SyntaxError: "),
        "{project}"
    );
    assert_eq!(unparsed[1]["path"], "deep.py");
    assert!(
        unparsed[1]["reason"]
            .as_str()
            .expect("a reason")
            .starts_with("RecursionError: "),
        "{project}"
    );
    // The editable requirement names no package, which the project's facts note once.
    assert_eq!(
        project["notes"],
        json!([{
            "path": "requirements.txt",
            "text": "a path or URL requirement names no package, so nothing is depended on through it"
        }])
    );
    // `import util` in `tools/run.py` finds `tools/util.py` beside it and `util.py` at the root: both are named.
    assert_eq!(
        reached(&answer),
        [by("tools.run.run", candidate(&[("tools/util.py", "tools.util.go", 1)]))]
    );
}

#[test]
fn a_project_the_python_reader_cannot_read_is_skipped_in_part() {
    let cases = Cases::new("python-skipped");
    let unavailable = json!({
        "name": "python",
        "version": "0.1.0",
        "extensions": [".py"],
        "fileNames": ["pyproject.toml", "requirements*.txt"],
        "runtime": "Python 3.11 or later",
        "supplies": ["route", "call", "package"],
        "unavailable": { "reason": "no Python 3.11 or later was found", "fix": "install Python 3.11 or later" }
    });
    let hand_off = cases.hand_off(unavailable);
    let answer = printed(&run(
        &cases.cases,
        "impact",
        &hand_off,
        &[
            "--project",
            "acme/cases",
            "--path",
            "web/front.ts",
            "--symbol",
            "show",
            "--json",
        ],
    ));

    assert_eq!(
        project_named(&answer, "acme/cases")["skips"],
        json!([{ "reader": "python", "line": "no Python 3.11 or later was found; install Python 3.11 or later" }])
    );
    // The front end is still read: what it declares is the changed place.
    assert_eq!(answer["changed"][0]["symbol"], "web/front.ts.show", "{answer}");
}
```

```rust path=tests/support/python.rs
//! The Python reader as the tests start it: from its source folder, with a Python 3.11 or later
//! (yak-graph Python spec PYR-3, TST-4).

use std::env;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

/// The environment variable that names the Python the tests start the reader with.
const VARIABLE: &str = "YAK_TEST_PYTHON";

/// Whether a program answers `--version` as a Python 3.11 or later does: `Python 3.<minor>[.<patch>]`.
fn is_recent(program: &str) -> bool {
    let Ok(answered) = Command::new(program).arg("--version").output() else {
        return false;
    };
    let said = String::from_utf8_lossy(&answered.stdout);
    let version = said.trim().strip_prefix("Python 3.").unwrap_or_default();
    let minor = version.split('.').next().unwrap_or_default();

    answered.status.success() && minor.parse::<u32>().is_ok_and(|minor| minor >= 11)
}

/// The Python the tests start the reader with: the one `YAK_TEST_PYTHON` names, else the first of
/// `python3` and `python` on `PATH` whose version is 3.11 or later, never the `py` launcher. With none,
/// the test fails with one line that names both (yak-graph Python spec TST-4).
pub fn python_program() -> String {
    if let Some(named) = env::var_os(VARIABLE) {
        return named.into_string().expect("the variable is valid UTF-8");
    }

    ["python3", "python"]
        .into_iter()
        .find(|program| is_recent(program))
        .map_or_else(
            || panic!("no Python 3.11 or later is on PATH as python3 or python; install one, or name it in {VARIABLE}"),
            str::to_owned,
        )
}

/// The Python reader's main file, in this repository's `readers/python/`.
fn main_file() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("readers/python/main.py")
        .to_str()
        .expect("the repository's folder is valid UTF-8")
        .to_owned()
}

/// The entry of the Python reader this repository holds, started as yakshaver starts it (yak-graph Python
/// spec PYR-3, PYR-6).
pub fn python() -> Value {
    json!({
        "name": "python",
        "version": "0.1.0",
        "extensions": [".py"],
        "fileNames": ["pyproject.toml", "requirements*.txt"],
        "runtime": "Python 3.11 or later",
        "supplies": ["route", "call", "package"],
        "command": [python_program(), "-I", "-S", "-B", "-X", "utf8", main_file()],
        "update": "install Python 3.11 or later"
    })
}
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
YAK_TEST_PYTHON="$(uv python find 3.11)" cargo test --release --locked --test python-proof
```

Expected: cargo stops with `error: no test target named `python-proof` in default-run packages`: the target
is not registered yet. What the tests check, plans 1 and 2 built.

- [ ] **Step 3: Write the code**

Register the target.

```toml edit path=Cargo.toml
<<<<<<< find
path = "tests/proof.rs"

[[test]]
name = "pieces"
path = "tests/pieces.rs"

=======
path = "tests/proof.rs"

[[test]]
name = "python-proof"
path = "tests/python-proof.rs"

[[test]]
name = "pieces"
path = "tests/pieces.rs"

>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
YAK_TEST_PYTHON="$(uv python find 3.11)" cargo test --release --locked --test python-proof
```

Expected: `test result: ok. 10 passed; 0 failed`.

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml tests/python-proof.rs tests/support/python.rs
git commit -m "test(python): prove the python reader on made-up flask and fastapi projects"
```

Expected: one commit, the hooks passing.

### Task 2: CI tests the Python reader on every target

**Implements:** TST-4

**Test:** `node --test scripts/workflow.test.mjs`

**Files:**
- Modify: `.github/workflows/ci.yml`
- Modify: `scripts/workflow.test.mjs`

**Interfaces:**
- Consumes: the target job of `.github/workflows/ci.yml`; task 1's `YAK_TEST_PYTHON`.
- Produces: the target job's steps: Python 3.11 set up or named, `YAK_TEST_PYTHON` in `$GITHUB_ENV`, and the
  Python reader's tests before `cargo test`.

Windows and macOS set up Python 3.11; a manylinux image ships its own 3.11. One step names it in
`YAK_TEST_PYTHON` for every later step, so the reader's tests and the Rust tests run on it.

- [ ] **Step 1: Write the failing tests**

The workflow's test reads the target job's text and checks the steps and their order.

```js edit path=scripts/workflow.test.mjs
<<<<<<< find
  assert.ok(readers < cargo, 'the readers are tested before the Rust tests');
});

test("the readers are packed once, after a pull request's commits are checked against their release components (yak-graph spec VERS-2)", () => {
  const packing = job('pack-readers');
  const checked = packing.indexOf('run: node scripts/check-reader-commits.mjs "$BASE" "$HEAD"');
=======
  assert.ok(readers < cargo, 'the readers are tested before the Rust tests');
});

test('every target tests the Python reader with Python 3.11, and names that Python to the Rust tests (yak-graph Python spec TST-4)', () => {
  const target = job('target');
  const setUp = target.indexOf('uses: actions/setup-python@');
  const named = target.indexOf('run: echo "YAK_TEST_PYTHON=${SET_UP:-/opt/python/cp311-cp311/bin/python}" >> "$GITHUB_ENV"');
  const tested = target.indexOf('"$YAK_TEST_PYTHON" -m unittest discover -s readers/python/tests -t readers/python');
  const cargo = target.indexOf('run: cargo test --release --locked');

  // Windows and macOS set it up; a manylinux image ships its own, which the next step names.
  assert.match(
    target,
    /uses: actions\/setup-python@\S+ # v\S+\r?\n {8}id: python\r?\n {8}if: matrix\.image == ''\r?\n {8}with:\r?\n {10}python-version: '3\.11'\r?\n/u
  );
  assert.ok(target.includes('SET_UP: ${{ steps.python.outputs.python-path }}'));
  assert.ok(setUp >= 0 && setUp < named, 'Python is set up before it is named');
  assert.ok(named < tested, 'it is named before the Python reader is tested');
  assert.ok(tested < cargo, 'the Python reader is tested before the Rust tests');
});

test("the readers are packed once, after a pull request's commits are checked against their release components (yak-graph spec VERS-2)", () => {
  const packing = job('pack-readers');
  const checked = packing.indexOf('run: node scripts/check-reader-commits.mjs "$BASE" "$HEAD"');
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
node --test scripts/workflow.test.mjs
```

Expected: `# fail 1`: the new test finds no `actions/setup-python` in the target job.

- [ ] **Step 3: Write the code**

Add the steps after the .NET readers' tests.

```yaml edit path=.github/workflows/ci.yml
<<<<<<< find
        run: dotnet test --solution readers/dotnet/Readers.slnx
        env:
          DOTNET_SYSTEM_GLOBALIZATION_INVARIANT: 'true'
      - name: Tests, on the release build that is packed
        run: cargo test --release --locked
      - name: What the binary asks of the system
=======
        run: dotnet test --solution readers/dotnet/Readers.slnx
        env:
          DOTNET_SYSTEM_GLOBALIZATION_INVARIANT: 'true'
      # The Python reader's tests, and the Rust tests that start it, need Python 3.11 or later (yak-graph Python spec
      # TST-4): set up on Windows and macOS, and in the manylinux images the 3.11 each image ships.
      - uses: actions/setup-python@6d4fd22b20465ccc0f7354476588e8df7c9ca0e0 # v7.1.0
        id: python
        if: matrix.image == ''
        with:
          python-version: '3.11'
      - name: Name the Python the tests start
        run: echo "YAK_TEST_PYTHON=${SET_UP:-/opt/python/cp311-cp311/bin/python}" >> "$GITHUB_ENV"
        env:
          SET_UP: ${{ steps.python.outputs.python-path }}
      - name: The Python reader's tests
        run: |
          "$YAK_TEST_PYTHON" -m unittest discover -s readers/python/tests -t readers/python
      - name: Tests, on the release build that is packed
        run: cargo test --release --locked
      - name: What the binary asks of the system
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
node --test scripts/workflow.test.mjs
```

Expected: `# pass 16`, `# fail 0`.

- [ ] **Step 5: Commit**

```bash
git add .github/workflows/ci.yml scripts/workflow.test.mjs
git commit -m "ci(python): test the python reader on every target"
```

Expected: one commit, the hooks passing.

### Task 3: the Python reader's npm package and release

**Implements:** REL-1, REL-2, REL-3

**Test:** `node --test scripts/readers.test.mjs scripts/release-settings.test.mjs scripts/publishing.test.mjs scripts/workflow.test.mjs`

**Files:**
- Modify: `.github/workflows/ci.yml`
- Create: `npm/readers/python/package.json`
- Create: `readers/python/README.md`
- Modify: `readers/python/yak_reader/__init__.py`
- Modify: `release-please-config.json`
- Modify: `scripts/check-published.mjs`
- Modify: `scripts/check-reader-commits.mjs`
- Modify: `scripts/lib/readers.mjs`
- Modify: `scripts/lib/run.mjs`
- Modify: `scripts/pack-readers.mjs`
- Modify: `scripts/publishing.test.mjs`
- Modify: `scripts/readers.test.mjs`
- Modify: `scripts/release-settings.test.mjs`
- Modify: `scripts/workflow.test.mjs`

**Interfaces:**
- Consumes: `scripts/lib/readers.mjs`'s `READERS`, `BUILD`, `SHARED`, `sources`, `projectVersion` and
  `unreleased`; `scripts/lib/run.mjs`'s `RELEASES`; `release-please-config.json`;
  `readers/python/yak_reader/__init__.py`'s `VERSION`.
- Produces: `READERS` entries of `{ component, folder, package, project, runtime, dir }`; the npm package
  `@dabay6/yak-reader-python` under `npm/readers/python/`; the release component `readers/python`;
  `readers/python/README.md`.

The Python reader becomes a release component and an npm package of its own, as the .NET readers are: packed
by copying its source files, checked once published by starting it with Python and reading its `hello` back.
No task changes a schema, so the .NET readers are not released (REL-3).

- [ ] **Step 1: Write the failing tests**

The scripts' tests check the readers' list, each reader's package and release-please component, the tags,
the commit check for a Python reader's package, and that the check of a published reader sets up Python.

```js edit path=scripts/publishing.test.mjs
<<<<<<< find
    RELEASES.map(({ dirs, tag }) => ({ dirs, tag })),
    [
      { dirs: PACKAGE_DIRS, tag: `v${manifest(MAIN_DIR).version}` },
      ...READERS.map(({ assembly, dir }) => ({ dirs: [dir], tag: `${assembly}-v${manifest(dir).version}` })),
    ]
  );
});
=======
    RELEASES.map(({ dirs, tag }) => ({ dirs, tag })),
    [
      { dirs: PACKAGE_DIRS, tag: `v${manifest(MAIN_DIR).version}` },
      ...READERS.map(({ component, dir }) => ({ dirs: [dir], tag: `${component}-v${manifest(dir).version}` })),
    ]
  );
});
>>>>>>> replace
```

```js edit path=scripts/readers.test.mjs
<<<<<<< find
/** The script that stops a commit release-please would release nothing of. */
const CHECK = join(ROOT, 'scripts', 'check-reader-commits.mjs');

test('each reader is an npm package of its own, named after its assembly, holding its build alone (yak-graph spec VERS-2)', () => {
  for (const reader of READERS) {
    const { bin, files, name, publishConfig } = manifest(reader.dir);

    assert.equal(name, `@dabay6/${reader.assembly}`);
    assert.deepEqual(files, [BUILD]);
    assert.deepEqual(publishConfig, { access: 'public' });
    // The hand-off file starts the reader with `dotnet`, never through a launcher script (OWED-1).
    assert.equal(bin, undefined);
    assert.ok(existsSync(join(ROOT, reader.folder, 'README.md')), reader.folder);
  }
});

test('the readers are the projects under readers/dotnet/ that build a reader program, each in its own folder', () => {
  const programs = readdirSync(join(ROOT, 'readers', 'dotnet'), { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .flatMap((entry) => {
=======
/** The script that stops a commit release-please would release nothing of. */
const CHECK = join(ROOT, 'scripts', 'check-reader-commits.mjs');

test('each reader is an npm package of its own, named after its component, holding its build alone (yak-graph spec VERS-2; yak-graph Python spec REL-1)', () => {
  for (const reader of READERS) {
    const { bin, files, name, publishConfig } = manifest(reader.dir);

    assert.equal(name, `@dabay6/${reader.component}`);
    assert.deepEqual(files, [BUILD]);
    assert.deepEqual(publishConfig, { access: 'public' });
    // The hand-off file starts the reader with `dotnet` or Python, never through a launcher script (OWED-1).
    assert.equal(bin, undefined);
    assert.ok(existsSync(join(ROOT, reader.folder, 'README.md')), reader.folder);
  }
});

test('the .NET readers are the projects under readers/dotnet/ that build a reader program, each in its own folder', () => {
  const programs = readdirSync(join(ROOT, 'readers', 'dotnet'), { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .flatMap((entry) => {
>>>>>>> replace
<<<<<<< find
    .filter((project) => readFileSync(join(ROOT, project), 'utf8').includes('<AssemblyName>yak-reader-'));

  assert.deepEqual(
    READERS.map(({ project }) => project),
    programs.sort()
  );
});

test("a reader's package has the version its project file sets, which its hello answers with", () => {
=======
    .filter((project) => readFileSync(join(ROOT, project), 'utf8').includes('<AssemblyName>yak-reader-'));

  assert.deepEqual(
    READERS.filter(({ runtime }) => runtime === 'dotnet').map(({ project }) => project),
    programs.sort()
  );
});

test('the Python reader is the folder readers/python/, whose main file starts it (yak-graph Python spec PYR-3, REL-1)', () => {
  const python = READERS.filter(({ runtime }) => runtime === 'python');

  assert.deepEqual(
    python.map(({ component, folder, package: from }) => ({ component, folder, from })),
    [{ component: 'yak-reader-python', folder: 'readers/python', from: 'npm/readers/python' }]
  );
  assert.ok(existsSync(join(ROOT, 'readers', 'python', 'main.py')));
});

test("a reader's package has the version its project file sets, which its hello answers with", () => {
>>>>>>> replace
<<<<<<< find
  }
});

test('a reader is built from its folder, the shared protocol library and settings, and its npm package', () => {
  assert.deepEqual(sources(READERS[0]), [
    'readers/dotnet/CSharp/',
    'readers/dotnet/Protocol/',
=======
  }
});

test("the Python reader's version is the one release-please keeps, on the line it marks", () => {
  const python = READERS.find(({ runtime }) => runtime === 'python');

  assert.match(readFileSync(join(ROOT, python.project), 'utf8'), /^VERSION = "[^"]+" {2}# x-release-please-version$/mu);
});

test('a .NET reader is built from its folder, the shared protocol library and settings, and its npm package', () => {
  assert.deepEqual(sources(READERS[0]), [
    'readers/dotnet/CSharp/',
    'readers/dotnet/Protocol/',
>>>>>>> replace
<<<<<<< find
  assert.deepEqual(SHARED.filter((path) => !existsSync(join(ROOT, path))), []);
});

test("a commit that changes what a reader is built from without touching the reader's folder is found, for each reader", () => {
  const found = unreleased([
    { files: ['readers/dotnet/Protocol/Messages.cs'], sha: 'a' },
=======
  assert.deepEqual(SHARED.filter((path) => !existsSync(join(ROOT, path))), []);
});

test('the Python reader is packed from its folder and its npm package alone', () => {
  assert.deepEqual(sources(READERS.find(({ runtime }) => runtime === 'python')), ['readers/python/', 'npm/readers/python/']);
});

test("a commit that changes what a reader is built from without touching the reader's folder is found, for each reader", () => {
  const found = unreleased([
    { files: ['readers/dotnet/Protocol/Messages.cs'], sha: 'a' },
>>>>>>> replace
<<<<<<< find
    { files: ['npm/readers/sql/package.json'], sha: 'd' },
    { files: ['readers/dotnet/Tests/SessionTests.cs', 'src/main.rs', 'readers/dotnet/Readers.slnx'], sha: 'e' },
    { files: ['readers/dotnet/CSharp/CSharpReader.cs'], sha: 'f' },
  ]);

  assert.deepEqual(found, [
    { assembly: 'yak-reader-csharp', folder: 'readers/dotnet/CSharp', path: 'readers/dotnet/Protocol/', sha: 'a' },
    { assembly: 'yak-reader-sql', folder: 'readers/dotnet/Sql', path: 'readers/dotnet/Protocol/', sha: 'a' },
    { assembly: 'yak-reader-sql', folder: 'readers/dotnet/Sql', path: 'readers/dotnet/Protocol/', sha: 'b' },
    { assembly: 'yak-reader-sql', folder: 'readers/dotnet/Sql', path: 'npm/readers/sql/', sha: 'd' },
  ]);
});

=======
    { files: ['npm/readers/sql/package.json'], sha: 'd' },
    { files: ['readers/dotnet/Tests/SessionTests.cs', 'src/main.rs', 'readers/dotnet/Readers.slnx'], sha: 'e' },
    { files: ['readers/dotnet/CSharp/CSharpReader.cs'], sha: 'f' },
    { files: ['npm/readers/python/package.json'], sha: 'g' },
    { files: ['npm/readers/python/package.json', 'readers/python/README.md'], sha: 'h' },
  ]);

  assert.deepEqual(found, [
    { component: 'yak-reader-csharp', folder: 'readers/dotnet/CSharp', path: 'readers/dotnet/Protocol/', sha: 'a' },
    { component: 'yak-reader-sql', folder: 'readers/dotnet/Sql', path: 'readers/dotnet/Protocol/', sha: 'a' },
    { component: 'yak-reader-sql', folder: 'readers/dotnet/Sql', path: 'readers/dotnet/Protocol/', sha: 'b' },
    { component: 'yak-reader-sql', folder: 'readers/dotnet/Sql', path: 'npm/readers/sql/', sha: 'd' },
    { component: 'yak-reader-python', folder: 'readers/python', path: 'npm/readers/python/', sha: 'g' },
  ]);
});

>>>>>>> replace
```

```js edit path=scripts/release-settings.test.mjs
<<<<<<< find
  );
});

test("each reader is a release component of its own folder: its tag is its assembly's name and the version, and it bumps the project file and the npm package", () => {
  for (const reader of READERS) {
    const component = JSON.parse(read('release-please-config.json')).packages[reader.folder];

    assert.equal(component['release-type'], 'simple');
    assert.equal(component.component, reader.assembly);
    assert.equal(component['package-name'], reader.assembly);
    assert.equal(component['include-component-in-tag'], true);
    assert.equal(component['include-v-in-tag'], true);
    assert.equal(component['bump-minor-pre-major'], true);
    // A component release-please has never released starts at 1.0.0 unless it is told otherwise.
    assert.equal(component['initial-version'], '0.1.0');
    assert.deepEqual(component['extra-files'], [
      { path: reader.project.slice(reader.folder.length + 1), type: 'xml', xpath: '//Project/PropertyGroup/Version' },
      { jsonpath: '$.version', path: `/${reader.package}/package.json`, type: 'json' },
    ]);
  }
=======
  );
});

test("each reader is a release component of its own folder: its tag is its component's name and the version, and it bumps the project file and the npm package", () => {
  /** How release-please bumps each runtime's project file: a .NET project's `<Version>`, the Python reader's marked line. */
  const bumps = {
    dotnet: (path) => ({ path, type: 'xml', xpath: '//Project/PropertyGroup/Version' }),
    python: (path) => ({ path, type: 'generic' }),
  };

  for (const reader of READERS) {
    const component = JSON.parse(read('release-please-config.json')).packages[reader.folder];

    assert.equal(component['release-type'], 'simple');
    assert.equal(component.component, reader.component);
    assert.equal(component['package-name'], reader.component);
    assert.equal(component['include-component-in-tag'], true);
    assert.equal(component['include-v-in-tag'], true);
    assert.equal(component['bump-minor-pre-major'], true);
    // A component release-please has never released starts at 1.0.0 unless it is told otherwise.
    assert.equal(component['initial-version'], '0.1.0');
    assert.deepEqual(component['extra-files'], [
      bumps[reader.runtime](reader.project.slice(reader.folder.length + 1)),
      { jsonpath: '$.version', path: `/${reader.package}/package.json`, type: 'json' },
    ]);
  }
>>>>>>> replace
```

```js edit path=scripts/workflow.test.mjs
<<<<<<< find
  assert.ok(packing.includes('name: pkg-readers'));
});

test("the rehearsal and the publishing take the readers' packed files too, and the check of a published reader starts it with .NET", () => {
  assert.match(job('rehearse'), /needs: \[pack-main, target, pack-readers\]/u);
  assert.match(job('publish'), /needs: \[release-facts, pack-main, target, pack-readers, rehearse\]/u);
  assert.ok(job('check-published').includes('uses: actions/setup-dotnet@'));
  assert.equal(count('uses: actions/setup-dotnet@'), 3);
});

test("each release it published gets the publishing job's line for that release in its notes (spec PUB-13)", () => {
=======
  assert.ok(packing.includes('name: pkg-readers'));
});

test("the rehearsal and the publishing take the readers' packed files too, and the check of a published reader starts it with .NET or Python", () => {
  assert.match(job('rehearse'), /needs: \[pack-main, target, pack-readers\]/u);
  assert.match(job('publish'), /needs: \[release-facts, pack-main, target, pack-readers, rehearse\]/u);
  assert.ok(job('check-published').includes('uses: actions/setup-dotnet@'));
  assert.equal(count('uses: actions/setup-dotnet@'), 3);
  assert.match(job('check-published'), /uses: actions\/setup-python@\S+ # v\S+\r?\n {8}with:\r?\n {10}python-version: '3\.11'\r?\n/u);
  assert.equal(count('uses: actions/setup-python@'), 2);
});

test("each release it published gets the publishing job's line for that release in its notes (spec PUB-13)", () => {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
node --test scripts/readers.test.mjs scripts/release-settings.test.mjs scripts/publishing.test.mjs scripts/workflow.test.mjs
```

Expected: `# fail 9`: the readers have no `component` and no Python reader, and the check of a published
reader sets up no Python.

- [ ] **Step 3: Write the code**

Generalize the readers' list, pack and check the Python reader, and add its package, its README, its release
component and its version's marker.

```yaml edit path=.github/workflows/ci.yml
<<<<<<< find
          LINES: ${{ needs.publish.outputs.lines }}

  # Installs the packages of each release made on this commit by name from npmjs.com on every target, as a user's
  # npm will, starts a reader with the .NET runtime as the hand-off file does, and reads back their provenance
  # (spec PUB-9, PUB-15; yak-graph spec VERS-2). It waits up to 15 minutes for npmjs.com to serve the new version
  # (spec WAIT-6). It runs when a release's tag is on this commit and this run published, or every package was
  # already there, so running it again checks again; never when a failed job stopped the publish, since npm answers
  # a version nobody published as it answers one it has not served yet (spec WAIT-6a).
=======
          LINES: ${{ needs.publish.outputs.lines }}

  # Installs the packages of each release made on this commit by name from npmjs.com on every target, as a user's
  # npm will, starts a reader with the .NET runtime or Python as the hand-off file does, and reads back their
  # provenance (spec PUB-9, PUB-15; yak-graph spec VERS-2; yak-graph Python spec REL-2). It waits up to 15 minutes for npmjs.com to serve the new version
  # (spec WAIT-6). It runs when a release's tag is on this commit and this run published, or every package was
  # already there, so running it again checks again; never when a failed job stopped the publish, since npm answers
  # a version nobody published as it answers one it has not served yet (spec WAIT-6a).
>>>>>>> replace
<<<<<<< find
      - uses: actions/setup-dotnet@0f4a354dd5547a28c70b7853dbd95d5b67886e73 # v6.1.0
        with:
          dotnet-version: 10.0.x
      - run: node scripts/check-published.mjs
=======
      - uses: actions/setup-dotnet@0f4a354dd5547a28c70b7853dbd95d5b67886e73 # v6.1.0
        with:
          dotnet-version: 10.0.x
      - uses: actions/setup-python@6d4fd22b20465ccc0f7354476588e8df7c9ca0e0 # v7.1.0
        with:
          python-version: '3.11'
      - run: node scripts/check-published.mjs
>>>>>>> replace
```

```json path=npm/readers/python/package.json
{
  "name": "@dabay6/yak-reader-python",
  "version": "0.1.0",
  "description": "yak-analyzer's reader of Python files, pyproject.toml and requirements files, run on Python 3.11 or later",
  "keywords": [
    "yak-analyzer",
    "yakshaver",
    "python"
  ],
  "homepage": "https://github.com/dabay6/yak-analyzer/tree/main/readers/python#readme",
  "bugs": {
    "url": "https://github.com/dabay6/yak-analyzer/issues"
  },
  "repository": {
    "type": "git",
    "url": "git+https://github.com/dabay6/yak-analyzer.git",
    "directory": "npm/readers/python"
  },
  "license": "MIT",
  "files": [
    "reader"
  ],
  "publishConfig": {
    "access": "public"
  }
}
```

````markdown path=readers/python/README.md
# yak-reader-python

yak-analyzer's reader of Python: it reads `.py` files, `pyproject.toml` and `requirements*.txt` files,
from their source alone, and hands yak-analyzer what they declare and use: the modules, classes and
functions they declare, what each name and call resolves to, the routes their decorators declare, the
calls they make, and the packages they publish and depend on. It never runs the project's code, writes
inside the project or uses the network.

yak-analyzer starts it as a program of its own, which speaks the reader protocol on its standard
input and output. The package holds the reader's Python files, which use the standard library alone
and run on Python 3.11 or later, on any platform:

```sh
python -I -S -B -X utf8 node_modules/@dabay6/yak-reader-python/reader/main.py
```

Each flag keeps the project's environment out of the reader: `-I` ignores `PYTHONPATH` and the user's
site folder, `-S` loads no `site` module, so no virtual environment's `.pth` file runs, `-B` writes
no bytecode, and `-X utf8` makes text UTF-8. A store's hand-off file names that command in the
reader's entry; yakshaver writes it.

The reader is released on its own, apart from yak-analyzer, from
[`readers/python`](https://github.com/dabay6/yak-analyzer/tree/main/readers/python) in the
yak-analyzer repository. A change to its npm package that changes what it does is noted here, so
that it is released.
````

```python edit path=readers/python/yak_reader/__init__.py
<<<<<<< find
NAME = "python"
"""The reader's name in its hello."""

VERSION = "0.1.0"
"""The reader's version, which release-please keeps (yak-graph Python spec REL-1)."""
=======
NAME = "python"
"""The reader's name in its hello."""

VERSION = "0.1.0"  # x-release-please-version
"""The reader's version, which release-please keeps (yak-graph Python spec REL-1)."""
>>>>>>> replace
```

```json edit path=release-please-config.json
<<<<<<< find
          "jsonpath": "$.version"
        }
      ]
    }
  }
}
=======
          "jsonpath": "$.version"
        }
      ]
    },
    "readers/python": {
      "release-type": "simple",
      "package-name": "yak-reader-python",
      "component": "yak-reader-python",
      "include-component-in-tag": true,
      "include-v-in-tag": true,
      "bump-minor-pre-major": true,
      "initial-version": "0.1.0",
      "extra-files": [
        {
          "type": "generic",
          "path": "yak_reader/__init__.py"
        },
        {
          "type": "json",
          "path": "/npm/readers/python/package.json",
          "jsonpath": "$.version"
        }
      ]
    }
  }
}
>>>>>>> replace
```

```js edit path=scripts/check-published.mjs
<<<<<<< find
/**
 * Installs each release made on this commit by its name and version from npmjs.com into a new folder, as a
 * user's npm will, and reads back what it answers: the analyzer's launcher its version (spec PUB-9), and a
 * reader's build, started with `dotnet` as the hand-off file starts it, its `hello` (yak-graph spec VERS-2). While
 * npmjs.com has not caught up with the publish, each install is tried again for up to 15 minutes, as
 * `lib/published.mjs` decides (spec WAIT-1 to WAIT-12). It then reads from npmjs.com that each package it installed
 * carries provenance at that version (spec PUB-15). It needs no secret, and the .NET runtime for a reader.
 */
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
=======
/**
 * Installs each release made on this commit by its name and version from npmjs.com into a new folder, as a
 * user's npm will, and reads back what it answers: the analyzer's launcher its version (spec PUB-9), and a
 * reader, started with `dotnet` or Python as the hand-off file starts it, its `hello` (yak-graph spec VERS-2;
 * yak-graph Python spec REL-2). While
 * npmjs.com has not caught up with the publish, each install is tried again for up to 15 minutes, as
 * `lib/published.mjs` decides (spec WAIT-1 to WAIT-12). It then reads from npmjs.com that each package it installed
 * carries provenance at that version (spec PUB-15). It needs no secret, the .NET runtime for a .NET reader, and
 * Python 3.11 or later, as `python`, for the Python reader.
 */
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
>>>>>>> replace
<<<<<<< find

/** The messages a reader is sent: the analyzer's `hello`, then the end of the session (yak-graph spec PROTO-3). */
const SESSION = '{"type":"hello","protocols":[1]}\n{"type":"shutdown"}\n';

/**
 * Installs a package by its name and version into a new folder, trying again while npmjs.com catches up with the
=======

/** The messages a reader is sent: the analyzer's `hello`, then the end of the session (yak-graph spec PROTO-3). */
const SESSION = '{"type":"hello","protocols":[1]}\n{"type":"shutdown"}\n';

/**
 * The command that starts an installed reader, as the hand-off file starts it: a .NET reader's assembly with `dotnet`,
 * and the Python reader's main file with Python's flags (yak-graph Python spec PYR-3).
 *
 * @param {(typeof READERS)[number]} reader - The reader.
 * @param {string} installed - Its installed package's folder.
 * @returns {[string, string[]]} The program and its arguments.
 */
const command = ({ component, runtime }, installed) => {
  return runtime === 'python'
    ? ['python', ['-I', '-S', '-B', '-X', 'utf8', join(installed, BUILD, 'main.py')]]
    : ['dotnet', [join(installed, BUILD, `${component}.dll`)]];
};

/**
 * Installs a package by its name and version into a new folder, trying again while npmjs.com catches up with the
>>>>>>> replace
<<<<<<< find
  carriesProvenance(platform, version);
}

for (const { assembly, dir } of READERS) {
  const { name, version } = manifest(dir);

  if (!here.some(({ dirs }) => dirs.includes(dir))) {
    continue;
  }

  const problem = installed(name, version, name, (folder) => {
    const started = spawnSync('dotnet', [join(folder, 'node_modules', name, BUILD, `${assembly}.dll`)], {
      encoding: 'utf8',
      input: SESSION,
    });
=======
  carriesProvenance(platform, version);
}

for (const reader of READERS) {
  const { name, version } = manifest(reader.dir);

  if (!here.some(({ dirs }) => dirs.includes(reader.dir))) {
    continue;
  }

  const problem = installed(name, version, name, (folder) => {
    const [program, args] = command(reader, join(folder, 'node_modules', name));
    const started = spawnSync(program, args, {
      encoding: 'utf8',
      input: SESSION,
    });
>>>>>>> replace
<<<<<<< find
    fail(problem);
  }

  console.log(`${name}@${version}, installed from npmjs.com and started with dotnet, answers its hello`);
  carriesProvenance(name, version);
}
=======
    fail(problem);
  }

  console.log(`${name}@${version}, installed from npmjs.com and started with ${reader.runtime}, answers its hello`);
  carriesProvenance(name, version);
}
>>>>>>> replace
```

```js edit path=scripts/check-reader-commits.mjs
<<<<<<< find
/**
 * Stops a pull request with a commit that changes what a reader is built from (the shared protocol library, the
 * readers' shared build settings or the reader's npm package) without touching the reader's own folder: that
 * folder is the reader's release component, and release-please releases a reader only for the commits that touch
 * it (yak-graph spec VERS-2).
 *
=======
/**
 * Stops a pull request with a commit that changes what a reader is built from (the .NET readers' shared protocol
 * library and build settings, or the reader's npm package) without touching the reader's own folder: that
 * folder is the reader's release component, and release-please releases a reader only for the commits that touch
 * it (yak-graph spec VERS-2).
 *
>>>>>>> replace
<<<<<<< find
/** The commits release-please would release nothing of, for each reader. */
const found = unreleased(commits);

for (const { assembly, folder, path, sha } of found) {
  console.error(
    `${sha.slice(0, 12)} changes ${path} but not ${folder}/, so release-please would not release ${assembly} for it; touch ${folder}/ in the same commit, such as a line in its README.md on what the change brings`
  );
}

=======
/** The commits release-please would release nothing of, for each reader. */
const found = unreleased(commits);

for (const { component, folder, path, sha } of found) {
  console.error(
    `${sha.slice(0, 12)} changes ${path} but not ${folder}/, so release-please would not release ${component} for it; touch ${folder}/ in the same commit, such as a line in its README.md on what the change brings`
  );
}

>>>>>>> replace
```

```js edit path=scripts/lib/readers.mjs
<<<<<<< find
const ROOT = join(import.meta.dirname, '..', '..');

/**
 * The readers released as npm packages of their own, each a framework-dependent .NET build (yak-graph spec
 * VERS-2). `folder` is its release-please component's path, `project` its project file, `package` its npm
 * package's folder from the root and `dir` that folder on this machine, and `assembly` the file the hand-off
 * file's reader entry starts with `dotnet`; a release's tag is the assembly's name, `-v` and the version.
 */
export const READERS = [
  { assembly: 'yak-reader-csharp', folder: 'readers/dotnet/CSharp', package: 'npm/readers/csharp', project: 'readers/dotnet/CSharp/CSharp.csproj' },
  { assembly: 'yak-reader-sql', folder: 'readers/dotnet/Sql', package: 'npm/readers/sql', project: 'readers/dotnet/Sql/Sql.csproj' },
].map((reader) => {
  return { ...reader, dir: join(ROOT, reader.package) };
});

/** Where a packed reader's build lies inside its package. */
export const BUILD = 'reader';

/**
 * The paths every reader is built from besides its own folder. release-please gives a commit only to the
 * components whose folders it touches, so a commit that changes one of these releases no reader unless it also
 * touches each reader's folder (yak-graph spec VERS-2).
 */
export const SHARED = ['readers/dotnet/Protocol/', 'readers/dotnet/Directory.Build.props', 'readers/dotnet/Directory.Packages.props'];

/**
 * The paths a reader is built and packed from: its own folder, the shared paths and its npm package's folder.
 *
 * @param {(typeof READERS)[number]} reader - The reader.
 * @returns {string[]} The paths, from the repository's root, a folder's ending in `/`.
 */
export function sources(reader) {
  return [`${reader.folder}/`, ...SHARED, `${reader.package}/`];
}

/**
=======
const ROOT = join(import.meta.dirname, '..', '..');

/**
 * The readers released as npm packages of their own (yak-graph spec VERS-2; yak-graph Python spec REL-1): the .NET
 * readers, each a framework-dependent build, and the Python reader, its source files. `component` is its
 * release-please component and its npm package's name after the scope; a release's tag is it, `-v` and the version,
 * and a .NET reader's assembly, which the hand-off file's reader entry starts with `dotnet`, is named the same.
 * `runtime` is what starts it, `folder` its release-please component's path, `project` the file that sets its
 * version, `package` its npm package's folder from the root and `dir` that folder on this machine.
 */
export const READERS = [
  {
    component: 'yak-reader-csharp',
    folder: 'readers/dotnet/CSharp',
    package: 'npm/readers/csharp',
    project: 'readers/dotnet/CSharp/CSharp.csproj',
    runtime: 'dotnet',
  },
  {
    component: 'yak-reader-sql',
    folder: 'readers/dotnet/Sql',
    package: 'npm/readers/sql',
    project: 'readers/dotnet/Sql/Sql.csproj',
    runtime: 'dotnet',
  },
  {
    component: 'yak-reader-python',
    folder: 'readers/python',
    package: 'npm/readers/python',
    project: 'readers/python/yak_reader/__init__.py',
    runtime: 'python',
  },
].map((reader) => {
  return { ...reader, dir: join(ROOT, reader.package) };
});

/** Where a packed reader's build, or its source files, lie inside its package. */
export const BUILD = 'reader';

/**
 * The paths every .NET reader is built from besides its own folder. release-please gives a commit only to the
 * components whose folders it touches, so a commit that changes one of these releases no reader unless it also
 * touches each reader's folder (yak-graph spec VERS-2). The Python reader is its own folder alone.
 */
export const SHARED = ['readers/dotnet/Protocol/', 'readers/dotnet/Directory.Build.props', 'readers/dotnet/Directory.Packages.props'];

/** How each runtime's project file sets the reader's version: a .NET project's `<Version>`, the Python reader's `VERSION`. */
const VERSIONS = {
  dotnet: /<Version>([^<]+)<\/Version>/u,
  python: /^VERSION = "([^"]+)"/mu,
};

/**
 * The paths a reader is built and packed from: its own folder, the shared paths of a .NET reader, and its npm
 * package's folder.
 *
 * @param {(typeof READERS)[number]} reader - The reader.
 * @returns {string[]} The paths, from the repository's root, a folder's ending in `/`.
 */
export function sources(reader) {
  return [`${reader.folder}/`, ...(reader.runtime === 'dotnet' ? SHARED : []), `${reader.package}/`];
}

/**
>>>>>>> replace
<<<<<<< find
 * @returns {string | undefined} The version, or nothing when the file sets none.
 */
export function projectVersion(reader) {
  return /<Version>([^<]+)<\/Version>/u.exec(readFileSync(join(ROOT, reader.project), 'utf8'))?.[1];
}

/**
=======
 * @returns {string | undefined} The version, or nothing when the file sets none.
 */
export function projectVersion(reader) {
  return VERSIONS[reader.runtime].exec(readFileSync(join(ROOT, reader.project), 'utf8'))?.[1];
}

/**
>>>>>>> replace
<<<<<<< find
 * release-please would release nothing of the change for it (yak-graph spec VERS-2).
 *
 * @param {readonly { files: readonly string[], sha: string }[]} commits - Each commit and the files it touches.
 * @returns {{ assembly: string, folder: string, path: string, sha: string }[]} One entry for each such commit and
 * reader, with the first path it touches that the reader is built from.
 */
export function unreleased(commits) {
=======
 * release-please would release nothing of the change for it (yak-graph spec VERS-2).
 *
 * @param {readonly { files: readonly string[], sha: string }[]} commits - Each commit and the files it touches.
 * @returns {{ component: string, folder: string, path: string, sha: string }[]} One entry for each such commit and
 * reader, with the first path it touches that the reader is built from.
 */
export function unreleased(commits) {
>>>>>>> replace
<<<<<<< find
      const path = sources(reader).find(touches);

      if (path !== undefined && !touches(`${reader.folder}/`)) {
        found.push({ assembly: reader.assembly, folder: reader.folder, path, sha });
      }
    }
  }
=======
      const path = sources(reader).find(touches);

      if (path !== undefined && !touches(`${reader.folder}/`)) {
        found.push({ component: reader.component, folder: reader.folder, path, sha });
      }
    }
  }
>>>>>>> replace
```

```js edit path=scripts/lib/run.mjs
<<<<<<< find

/**
 * Each release and its packages' folders, in the order they are published: the analyzer's, whose tag is `v` and
 * the version, then each reader's, released on its own with a tag of its assembly's name, `-v` and the version
 * (spec PUB-2a; yak-graph spec VERS-2).
 */
export const RELEASES = [
  { dirs: PACKAGE_DIRS, tag: `v${manifest(MAIN_DIR).version}` },
  ...READERS.map(({ assembly, dir }) => {
    return { dirs: [dir], tag: `${assembly}-v${manifest(dir).version}` };
  }),
];

=======

/**
 * Each release and its packages' folders, in the order they are published: the analyzer's, whose tag is `v` and
 * the version, then each reader's, released on its own with a tag of its component's name, `-v` and the version
 * (spec PUB-2a; yak-graph spec VERS-2).
 */
export const RELEASES = [
  { dirs: PACKAGE_DIRS, tag: `v${manifest(MAIN_DIR).version}` },
  ...READERS.map(({ component, dir }) => {
    return { dirs: [dir], tag: `${component}-v${manifest(dir).version}` };
  }),
];

>>>>>>> replace
```

```js edit path=scripts/pack-readers.mjs
<<<<<<< find
/**
 * Packs each reader into `dist/`, as the file npm would publish (yak-graph spec VERS-2): the reader's
 * framework-dependent release build, which runs on the .NET runtime of any platform, with no launcher of its own,
 * beside the license and the reader's README.
 *
 * `node scripts/pack-readers.mjs` needs the .NET SDK the readers build with.
 */
import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync, rmSync } from 'node:fs';
import { join } from 'node:path';

import { BUILD, projectVersion, READERS } from './lib/readers.mjs';
import { DIST, fail, manifest, npm, ROOT } from './lib/run.mjs';
=======
/**
 * Packs each reader into `dist/`, as the file npm would publish (yak-graph spec VERS-2; yak-graph Python spec
 * REL-1): a .NET reader's framework-dependent release build, which runs on the .NET runtime of any platform, with no
 * launcher of its own, or the Python reader's source files, which any Python 3.11 or later runs, beside the license
 * and the reader's README.
 *
 * `node scripts/pack-readers.mjs` needs the .NET SDK the .NET readers build with.
 */
import { spawnSync } from 'node:child_process';
import { copyFileSync, cpSync, mkdirSync, rmSync } from 'node:fs';
import { basename, join } from 'node:path';

import { BUILD, projectVersion, READERS } from './lib/readers.mjs';
import { DIST, fail, manifest, npm, ROOT } from './lib/run.mjs';
>>>>>>> replace
<<<<<<< find
  // A build left from an earlier run could hold a file this one no longer makes.
  rmSync(build, { force: true, recursive: true });

  // No host program: the hand-off file starts the reader as `dotnet <assembly>.dll`, on every platform.
  const published = spawnSync(
    'dotnet',
    [
      'publish',
      join(ROOT, reader.project),
      '--configuration',
      'Release',
      '--output',
      build,
      '-p:UseAppHost=false',
      '-p:SatelliteResourceLanguages=en',
    ],
    { stdio: 'inherit' }
  );

  if (published.status !== 0) {
    fail(`dotnet publish failed for ${reader.project}`);
  }

  copyFileSync(join(ROOT, 'LICENSE'), join(reader.dir, 'LICENSE'));
=======
  // A build left from an earlier run could hold a file this one no longer makes.
  rmSync(build, { force: true, recursive: true });

  if (reader.runtime === 'python') {
    // The hand-off file starts `main.py` with Python, which imports the package beside it; the tests stay behind,
    // and so does any bytecode a local run left.
    mkdirSync(build, { recursive: true });
    copyFileSync(join(ROOT, reader.folder, 'main.py'), join(build, 'main.py'));
    cpSync(join(ROOT, reader.folder, 'yak_reader'), join(build, 'yak_reader'), {
      filter: (path) => {
        return basename(path) !== '__pycache__';
      },
      recursive: true,
    });
  } else {
    // No host program: the hand-off file starts the reader as `dotnet <assembly>.dll`, on every platform.
    const published = spawnSync(
      'dotnet',
      [
        'publish',
        join(ROOT, reader.project),
        '--configuration',
        'Release',
        '--output',
        build,
        '-p:UseAppHost=false',
        '-p:SatelliteResourceLanguages=en',
      ],
      { stdio: 'inherit' }
    );

    if (published.status !== 0) {
      fail(`dotnet publish failed for ${reader.project}`);
    }
  }

  copyFileSync(join(ROOT, 'LICENSE'), join(reader.dir, 'LICENSE'));
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
node --test scripts/readers.test.mjs scripts/release-settings.test.mjs scripts/publishing.test.mjs scripts/workflow.test.mjs
```

Expected: `# pass 43`, `# fail 0`.

- [ ] **Step 5: Commit**

```bash
git add .github/workflows/ci.yml npm/readers/python/package.json readers/python/README.md readers/python/yak_reader/__init__.py release-please-config.json scripts/check-published.mjs scripts/check-reader-commits.mjs scripts/lib/readers.mjs scripts/lib/run.mjs scripts/pack-readers.mjs scripts/publishing.test.mjs scripts/readers.test.mjs scripts/release-settings.test.mjs scripts/workflow.test.mjs
git commit -m "feat(python): release the python reader as an npm package of its own"
```

Expected: one commit, the hooks passing.

### Task 4: the guides name the Python reader

**Implements:** DOC-1

**Test:** `node --test scripts/contributing.test.mjs scripts/readme.test.mjs`

**Files:**
- Modify: `CONTRIBUTING.md`
- Modify: `README.md`
- Modify: `scripts/contributing.test.mjs`
- Modify: `scripts/readme.test.mjs`

**Interfaces:**
- Consumes: CONTRIBUTING.md's "Toolchain", "The gates" and "The readers' releases"; README.md.
- Produces: the guides' text on the Python reader.

CONTRIBUTING.md's toolchain gains Python 3.11 or later, its gates the reader's tests before `cargo test`,
its `readers/` paragraph the Python reader's folder, and its readers' releases the Python reader's package;
README.md names Python among the languages a store is read in.

- [ ] **Step 1: Write the failing tests**

The guides' tests check each passage.

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
  assert.ok(readers < text.indexOf('cargo test --release --locked\n'));
});

test('the guide names the store commands and what a store adds to interface version 1 (yak-graph spec CMD-1, CMD-2, VERS-1)', () => {
  const text = guide.replaceAll('\r\n', '\n');

=======
  assert.ok(readers < text.indexOf('cargo test --release --locked\n'));
});

test('the gates and the toolchain name the Python reader and its tests, which run before the Rust tests (yak-graph Python spec DOC-1)', () => {
  const text = guide.replaceAll('\r\n', '\n');
  const python = text.indexOf('python -m unittest discover -s readers/python/tests -t readers/python\n');

  assert.ok(text.includes('- Python 3.11 or later, for the Python reader in `readers/python/`'));
  assert.ok(text.includes('`readers/python/` holds the Python reader'));
  assert.ok(text.includes('Six commands. All six pass'));
  assert.ok(python > 0);
  assert.ok(python < text.indexOf('cargo test --release --locked\n'));
  assert.ok(text.includes('fails with one\nline naming it and `YAK_TEST_PYTHON`.'));
});

test('the guide says how the Python reader is released and started (yak-graph Python spec REL-1)', () => {
  const text = guide.replaceAll('\r\n', '\n');

  for (const said of [
    '`@dabay6/yak-reader-python`',
    '`yak-reader-python-v0.1.0`',
    '`python -I -S -B -X utf8 <package>/reader/main.py`',
    'or\nwith Python for the Python reader',
  ]) {
    assert.ok(text.includes(said), said);
  }
});

test('the guide names the store commands and what a store adds to interface version 1 (yak-graph spec CMD-1, CMD-2, VERS-1)', () => {
  const text = guide.replaceAll('\r\n', '\n');

>>>>>>> replace
```

```js edit path=scripts/readme.test.mjs
<<<<<<< find
  assert.ok(!readme.includes('The one program it may start is `git`.'));
});

test('it opens with the logo, light or dark to match the reader\'s theme, from the synced brand files (brand-assets item)', () => {
  const top = readme.slice(0, readme.indexOf('\n## '));

=======
  assert.ok(!readme.includes('The one program it may start is `git`.'));
});

test('it names Python among the languages a store is read in, through a reader (yak-graph Python spec DOC-1)', () => {
  assert.ok(readme.includes('in C#, SQL\nand Python as well as TypeScript and JavaScript'));
  assert.ok(readme.includes('such as the C#, SQL and Python readers in `readers/`'));
});

test('it opens with the logo, light or dark to match the reader\'s theme, from the synced brand files (brand-assets item)', () => {
  const top = readme.slice(0, readme.indexOf('\n## '));

>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
node --test scripts/contributing.test.mjs scripts/readme.test.mjs
```

Expected: `# fail 3`: the guides do not name the Python reader yet.

- [ ] **Step 3: Write the code**

Write the passages.

````markdown edit path=CONTRIBUTING.md
<<<<<<< find
- The .NET 10 SDK or later, for the C# and SQL readers in `readers/dotnet/`. `global.json` runs
  their tests on Microsoft.Testing.Platform, and their packages are pinned in
  `readers/dotnet/Directory.Packages.props`.

`readers/` holds one folder for each runtime a reader is written for. `readers/dotnet/` holds the
.NET readers: their solution `Readers.slnx`, their shared `Directory.Build.props` and
`Directory.Packages.props`, the protocol library, each reader's project and their tests. A reader
written in another language goes in a folder of its own beside it, such as `readers/python/`, with
its own build and its own tests, so no reader's build reaches another's.

Every dependency in `Cargo.toml` is pinned to one exact version, written with `=`, and
`Cargo.lock` is committed.

## The gates

Five commands. All five pass before a change is reviewable.

```bash
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
dotnet test --solution readers/dotnet/Readers.slnx
cargo test --release --locked
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
```

`dotnet test` builds the readers and leaves them under `target/readers/`, where the Rust tests
that start a reader look for them, so it runs before `cargo test`. A Rust test that needs a reader
and finds none built fails with one line naming that command; it never skips.

CI runs them on all five targets, each on a runner of its own operating system and processor. It
then packs the npm packages, installs the packed files into a new folder with no registry to
=======
- The .NET 10 SDK or later, for the C# and SQL readers in `readers/dotnet/`. `global.json` runs
  their tests on Microsoft.Testing.Platform, and their packages are pinned in
  `readers/dotnet/Directory.Packages.props`.
- Python 3.11 or later, for the Python reader in `readers/python/` and the Rust tests that start
  it. It uses the standard library alone, so nothing is installed for it. The Rust tests take the
  Python that `YAK_TEST_PYTHON` names, else the first of `python3` and `python` on the `PATH` that
  is 3.11 or later, never the `py` launcher.

`readers/` holds one folder for each runtime a reader is written for. `readers/dotnet/` holds the
.NET readers: their solution `Readers.slnx`, their shared `Directory.Build.props` and
`Directory.Packages.props`, the protocol library, each reader's project and their tests.
`readers/python/` holds the Python reader: its main file `main.py`, its package `yak_reader`, and
its tests. A reader written in another language goes in a folder of its own beside them, with its own
build and its own tests, so no reader's build reaches another's.

Every dependency in `Cargo.toml` is pinned to one exact version, written with `=`, and
`Cargo.lock` is committed.

## The gates

Six commands. All six pass before a change is reviewable.

```bash
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
dotnet test --solution readers/dotnet/Readers.slnx
python -m unittest discover -s readers/python/tests -t readers/python
cargo test --release --locked
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
```

`dotnet test` builds the readers and leaves them under `target/readers/`, where the Rust tests
that start a reader look for them, so it runs before `cargo test`. A Rust test that needs a reader
and finds none built fails with one line naming that command; it never skips. The Python reader has
no build: its tests run from its folder, which `-t readers/python` puts on their import path, and
the Rust tests start it from there. A Rust test that finds no Python 3.11 or later fails with one
line naming it and `YAK_TEST_PYTHON`.

CI runs them on all five targets, each on a runner of its own operating system and processor. It
then packs the npm packages, installs the packed files into a new folder with no registry to
>>>>>>> replace
<<<<<<< find
the release pull request, and its own tag, `yak-reader-csharp-v0.1.0` for one. The analyzer's release leaves out
`readers/` and `npm/readers/`, so a reader's release never moves the analyzer's version.

release-please releases a reader only for the commits that touch its folder. A commit that changes
what a reader is built from, the protocol library in `readers/dotnet/Protocol`, the readers' shared
`Directory.Build.props` and `Directory.Packages.props`, or the reader's package under
=======
the release pull request, and its own tag, `yak-reader-csharp-v0.1.0` for one. The analyzer's release leaves out
`readers/` and `npm/readers/`, so a reader's release never moves the analyzer's version.

The Python reader is released the same way, as `@dabay6/yak-reader-python`, from its folder
`readers/python`, a release component of its own whose first tag is `yak-reader-python-v0.1.0`. Its
package holds the reader's Python files, started as
`python -I -S -B -X utf8 <package>/reader/main.py`. release-please writes its version into
`yak_reader/__init__.py`, on the line it marks, and into its package. It is built from its folder
alone, so only a commit that changes its package under `npm/readers/` also has to touch its folder.

release-please releases a reader only for the commits that touch its folder. A commit that changes
what a reader is built from, the protocol library in `readers/dotnet/Protocol`, the readers' shared
`Directory.Build.props` and `Directory.Packages.props`, or the reader's package under
>>>>>>> replace
<<<<<<< find

A reader's release is made as the analyzer's is: the merge of the release pull request and the
approval of the publishing job, which publishes each release whose tag is on the merged commit,
and nothing else. Five jobs then install each reader published, start it with the .NET runtime and
read its `hello` back. A reader's first release is the first publish of a new package, so it is made
with a token, before npm stops publishing with tokens in January 2027: make an access token that can
write to `@dabay6`, with "Bypass 2FA" chosen and a life of days, and store it as the secret
`NPM_TOKEN` of the environment `npm` before approving the job. Afterwards delete the token, on
=======

A reader's release is made as the analyzer's is: the merge of the release pull request and the
approval of the publishing job, which publishes each release whose tag is on the merged commit,
and nothing else. Five jobs then install each reader published, start it with the .NET runtime, or
with Python for the Python reader, and read its `hello` back. A reader's first release is the first publish of a new package, so it is made
with a token, before npm stops publishing with tokens in January 2027: make an access token that can
write to `@dabay6`, with "Bypass 2FA" chosen and a life of days, and store it as the secret
`NPM_TOKEN` of the environment `npm` before approving the job. Afterwards delete the token, on
>>>>>>> replace
````

```markdown edit path=README.md
<<<<<<< find
`yak-analyzer graph` prints what it read, as JSON, and `yak-analyzer interface` prints the
interface version and the hand-off formats it reads.

It also reads a store: the projects yakshaver registers, each in its own repository, in C# and SQL
as well as TypeScript and JavaScript. `yak-analyzer impact` says what changing a file or a symbol
affects across them, through uses, HTTP routes and calls, dispatched messages, stored procedures and
packages, and says what it could not see; `yak-analyzer links` prints how the projects link.

## Install

=======
`yak-analyzer graph` prints what it read, as JSON, and `yak-analyzer interface` prints the
interface version and the hand-off formats it reads.

It also reads a store: the projects yakshaver registers, each in its own repository, in C#, SQL
and Python as well as TypeScript and JavaScript. `yak-analyzer impact` says what changing a file or a
symbol affects across them, through uses, HTTP routes and calls, dispatched messages, stored
procedures and packages, and says what it could not see; `yak-analyzer links` prints how the
projects link.

## Install

>>>>>>> replace
<<<<<<< find
  the project is built, or a cache is warm.
- **It only reads.** It never runs a project's code, writes nothing inside a checkout, and uses
  no network. The programs it may start are `git` and the reader programs a store's hand-off file
  names. A reader it starts is trusted not to run the project's code or use the network: the C# and
  SQL readers in `readers/` are tested for it. Since it starts the programs the hand-off file names,
  the file is trusted as yakshaver's tool installs are.
- **SARIF 2.1.0** is its report format.
- **Shipped through npm:** one main package and one package per platform holding the binary.
- **TypeScript and JavaScript,** and for duplication Vue template markup and plain CSS too: Vue
  components' templates, stylesheets, and Vue components' plain-CSS style blocks. It reads syntax,
  scopes and imports; it is not type-aware. Other languages come through readers: a reader program,
  such as the C# and SQL readers in `readers/`, reads its own language's files and hands the facts
  over a protocol of their own.

## What it will not do

=======
  the project is built, or a cache is warm.
- **It only reads.** It never runs a project's code, writes nothing inside a checkout, and uses
  no network. The programs it may start are `git` and the reader programs a store's hand-off file
  names. A reader it starts is trusted not to run the project's code or use the network: the C#,
  SQL and Python readers in `readers/` are tested for it. Since it starts the programs the hand-off
  file names, the file is trusted as yakshaver's tool installs are.
- **SARIF 2.1.0** is its report format.
- **Shipped through npm:** one main package and one package per platform holding the binary.
- **TypeScript and JavaScript,** and for duplication Vue template markup and plain CSS too: Vue
  components' templates, stylesheets, and Vue components' plain-CSS style blocks. It reads syntax,
  scopes and imports; it is not type-aware. Other languages come through readers: a reader program,
  such as the C#, SQL and Python readers in `readers/`, reads its own language's files and hands
  the facts over a protocol of their own.

## What it will not do

>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
node --test scripts/contributing.test.mjs scripts/readme.test.mjs
```

Expected: `# pass 20`, `# fail 0`.

- [ ] **Step 5: Commit**

```bash
git add CONTRIBUTING.md README.md scripts/contributing.test.mjs scripts/readme.test.mjs
git commit -m "docs(python): name the python reader in the guides"
```

Expected: one commit, the hooks passing.

### Task 5: the work owed elsewhere, and the owner's check

**Implements:** OWE-1, OWE-2, TST-5

**Check:** the owner reads the two queued work items, in yakshaver and its content pack, and runs `impact` on
the work codebase's sign-in route with a hand-made hand-off file: its callers in the other repositories are
among the affected places, each through an `http` link.

**Files:** none.

**Interfaces:**
- Consumes: the built analyzer and reader; the rules in `tests/python-proof.rs`, which the pack's rules
  follow; the reader's entry in `tests/support/python.rs`, which the engine's follows.
- Produces: a queued work item in yakshaver and one in its content pack; a ruling on this task with TST-5's
  answer.

This task has no code and no test command: each step is checked by what it prints, and the last is
recorded as a ruling.

- [ ] **Step 1: Open OWE-1 in yakshaver**

```bash
cd ../yakshaver
yak work open --slug python-reader-engine --title "Start yak-analyzer's Python reader: find Python 3.11 or later, write its entry and file names" --priority soon --description "yak-analyzer's Python reader (yak-analyzer's spec docs/specs/2026-12-06-yak-graph-python-reader-design.md, OWE-1) needs the engine to: find a Python 3.11 or later on each platform by running it and reading its version, never the py launcher (which starts a second program) and never the Microsoft Store's python stub; write the reader's command as <python> -I -S -B -X utf8 <package>/reader/main.py (PYR-3); write the entry's fileNames, pyproject.toml and requirements*.txt, for an analyzer whose interface lists fileNames and python among its readerFeatures (HOX-1, HOX-3), and for an older analyzer the entry with the reason 'the analyzer is too old to read Python' and the yak command that updates it; and, when no suitable Python is found, write the reason and the fix: install Python 3.11 or later (SKIP-2). The reader's entry as yak-analyzer's tests write it is in tests/support/python.rs."
```

Expected: one line naming the queued item's id, `<date>-python-reader-engine`.

- [ ] **Step 2: Open OWE-2 in yakshaver's content pack**

```bash
cd ../<the content pack's checkout>
yak work open --slug python-reader-pack --title "The Python reader as a pinned tool, and Flask, FastAPI, requests and httpx rules" --priority soon --description "yak-analyzer's Python reader (yak-analyzer's spec docs/specs/2026-12-06-yak-graph-python-reader-design.md, OWE-2) needs the pack to: pin the npm package @dabay6/yak-reader-python as a tool with its runtime 'Python 3.11 or later', its extension .py, its file names pyproject.toml and requirements*.txt, and the kinds it supplies, route, call and package (PYR-6); and give the generic pack's rules: Flask's route decorators on flask.Blueprint and flask.Flask with the methods argument (default GET), Blueprint's url_prefix and register_blueprint's url_prefix, which replaces it; FastAPI's method decorators and api_route on fastapi.APIRouter and fastapi.FastAPI, APIRouter's prefix and include_router's prefix, which goes before it; each a decorators-only rule named through its group call (RT-2); HTTP calls through requests and httpx, and a Session, Client or AsyncClient bound from them (CALL-1); and same origin on fetch (CALL-3). The rules yak-analyzer's proof uses are in tests/python-proof.rs."
```

Expected: one line naming the queued item's id, `<date>-python-reader-pack`.

- [ ] **Step 3: The owner's check (TST-5)**

With the owner: build the analyzer (`cargo build --release`), write by hand a hand-off file, kept outside
every repository, that lists the work codebase's Python projects with the rules of `tests/python-proof.rs`
and the reader's entry as `tests/support/python.rs` writes it, and ask the impact of the sign-in route the
Intent describes:

```bash
target/release/yak-analyzer impact --hand-off <the file> --project <its project> --path <its file> --symbol <its function> --json
```

Expected: the callers in the other repositories are among the affected places, each reached through an
`http` link.

- [ ] **Step 4: Record the answer**

```bash
yak work ruling --node plan:2026-12-10-yak-graph-python-3-release --task 5 --decision "TST-5: <what impact answered, by count and link kind>" --why "<the hand-off file's shape: how many projects, readers and rules>" --cost "<what a wrong answer would hide>"
```

Expected: the ruling is recorded. It names no project, path or route of the work codebase.
