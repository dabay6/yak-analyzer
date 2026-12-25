//! The Python reader's proof: made-up Flask and `FastAPI` projects of the shape the Python spec's Intent
//! describes, each a git repository of its own, read by the Python reader in `readers/python/` and the
//! built-in reader, and the answers `impact` and `links` give about them (yak-graph Python spec TST-2).

// cspell:ignore Texter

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

    def forward(self, to):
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

    // `self` in a method, through the base class; then a name bound to `Mailer()` and a call whose return hint
    // names the class, each through the method that overrides it. `Child.send` also calls it through `super()`,
    // but its chain through the override is shorter, since a step between implementing members does not count
    // (impact closeness spec, Terms); `Child.forward`, which overrides nothing, is reached through `super()` alone.
    assert_eq!(
        reached(&cases.impact(&hand_off, "mail/senders.py", Some("Base.close"))),
        [
            by("mail.senders.Mailer.send", reference()),
            by("mail.senders.Child.send", json!({ "kind": "implements" })),
            by("mail.senders.Child.forward", reference()),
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
