//! The first slice's proof: made-up projects of the motivating shape, each a git repository of its own,
//! read by the built-in reader and by the C# and SQL readers this repository builds, and the answers
//! `impact` and `links` give about them (yak-graph spec TEST-1, TEST-2, RULE-8).

#[expect(
    dead_code,
    reason = "the shared project helpers include `graph`'s own runs and a checkout's hand-off file, which a store's tests do not need"
)]
#[path = "support/project.rs"]
mod project;
#[path = "support/store.rs"]
mod stores;

use std::fmt::Write as _;

use serde_json::{Value, json};

use project::{Project, printed};
use stores::{csharp, member, places, run, sql, store, text};

/// A C# project file with nothing in it but its framework.
const CSPROJ: &str = "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    \
                      <TargetFramework>net10.0</TargetFramework>\n  </PropertyGroup>\n</Project>\n";

/// The front end's rule: the values of the `Routes` object are request paths, and so is the first
/// argument of a call of `get`, a GET, or the first argument of a `formatPath` passed there (yak-graph spec
/// RULE-3, RULE-17).
fn web_rules() -> Value {
    json!([{
        "pack": "generic",
        "kind": "httpCall",
        "exports": [{ "name": "Routes" }],
        "calls": [{ "name": "get", "method": "GET", "argument": 0 }],
        "formats": [{ "name": "formatPath", "argument": 0 }]
    }])
}

/// The API's rules: its routes, under a group type's prefix, a group call's or a controller's; its
/// mediator; and its procedures, run by name (yak-graph spec RULE-2, RULE-4, RULE-5).
fn api_rules() -> Value {
    json!([
        {
            "pack": "generic",
            "kind": "httpRoute",
            "calls": [{ "name": "MapGet", "method": "GET", "argument": 0 }],
            "attributes": [{ "name": "HttpGet", "method": "GET", "argument": 0 }],
            "groupTypes": [{ "implements": "IEndpointGroup", "member": "Prefix", "joins": "namespace" }],
            "groupAttributes": [{ "name": "Route", "argument": 0 }],
            "groupCalls": [{ "name": "MapGroup", "argument": 0 }],
            "lends": true,
            "needsPrefix": true,
            "tokens": [
                { "text": "[controller]", "from": "type", "trim": ["Controller"] },
                { "text": "[action]", "from": "handler", "trim": ["Async"] }
            ],
            "rootMarkers": ["/", "~/"]
        },
        {
            "pack": "generic",
            "kind": "dispatch",
            "handler": "IRequestHandler`2",
            "message": 0,
            "sends": ["Send"],
            "handles": ["Handle"]
        },
        { "pack": "generic", "kind": "procedure", "calls": [{ "name": "Run", "argument": 0 }] }
    ])
}

/// The three projects of the motivating shape: a front end, an API and a database.
struct Proof {
    /// `acme/web`: route constants as members of an exported object, used by two files, and calls that
    /// pass a path.
    web: Project,
    /// `acme/api`: endpoints under a group type's prefix, joined by namespace, that send a query through a
    /// mediator to a handler, whose repository runs a stored procedure by name.
    api: Project,
    /// `acme/db`: the procedure, which reads a table.
    db: Project,
}

impl Proof {
    /// The three projects, in the test's folders whose names begin with the name given.
    fn new(name: &str) -> Self {
        let proof = Self {
            web: Project::new(&format!("{name}-web")),
            api: Project::new(&format!("{name}-api")),
            db: Project::new(&format!("{name}-db")),
        };

        proof.write_web();
        proof.write_api();
        proof.write_db();

        proof
    }

    /// The front end's files.
    fn write_web(&self) {
        self.web
            .write(
                "package.json",
                "{\n  \"name\": \"@acme/web\",\n  \"private\": true\n}\n",
            )
            .write(
                "src/routes.ts",
                "export const Routes = {\n  items: {\n    byId: '/api/items/{0}',\n  },\n  stock: {\n    \
                 list: '/api/stock',\n  },\n};\n",
            )
            .write(
                "src/item-page.ts",
                "import { Routes } from './routes';\n\nexport function itemPage(id: number) {\n  return \
                 fetch(Routes.items.byId.replace('{0}', String(id)));\n}\n",
            )
            .write(
                "src/item-list.ts",
                "import { Routes } from './routes';\n\nexport const itemLink = (id: number) => \
                 Routes.items.byId.replace('{0}', String(id));\n",
            )
            .write(
                "src/http.ts",
                "export const http = {\n  get: (url: string) => fetch(url),\n};\n",
            )
            .write(
                "src/orders.ts",
                "import { http } from './http';\n\nexport const order = (id: number) => \
                 http.get(`/api/orders/${id}`);\n\nexport const search = (path: string) => http.get(path);\n",
            )
            .write(
                "src/parts.ts",
                "import { http } from './http';\n\nexport const parts = () => http.get('/api/parts');\n\nexport \
                 const part = (id: number) => http.get(`/api/parts/${id}`);\n",
            )
            .commit();
    }

    /// The API's files.
    fn write_api(&self) {
        self.api
            .write("Api.csproj", CSPROJ)
            .write(
                "Db.cs",
                "namespace Acme.Api;\n\npublic record Item(int Id, string Name);\n\npublic static class Db\n{\n    \
                 public static Item Run(string name, int id) => new(id, name);\n}\n",
            )
            .write(
                "Items/ItemsGroup.cs",
                "namespace Acme.Api.Items;\n\npublic class ItemsGroup : IEndpointGroup\n{\n    public string \
                 Prefix => \"/api/items\";\n}\n",
            )
            .write(
                "Items/GetItemEndpoint.cs",
                "namespace Acme.Api.Items;\n\npublic class GetItemEndpoint\n{\n    public void \
                 Map(IEndpointRouteBuilder app)\n    {\n        app.MapGet(\"{id:int}\", (int id, IMediator \
                 mediator) => mediator.Send(new GetItemQuery(id)));\n    }\n}\n",
            )
            .write(
                "Items/GetItemQuery.cs",
                "namespace Acme.Api.Items;\n\npublic record GetItemQuery(int Id) : IRequest<Item>;\n",
            )
            .write(
                "Items/GetItemHandler.cs",
                "namespace Acme.Api.Items;\n\npublic class GetItemHandler : IRequestHandler<GetItemQuery, \
                 Item>\n{\n    private readonly IItemRepository items;\n\n    public \
                 GetItemHandler(IItemRepository items) => this.items = items;\n\n    public Item \
                 Handle(GetItemQuery query) => items.Get(query.Id);\n}\n",
            )
            .write(
                "Items/IItemRepository.cs",
                "namespace Acme.Api.Items;\n\npublic interface IItemRepository\n{\n    Item Get(int id);\n}\n",
            )
            .write(
                "Items/ItemRepository.cs",
                "namespace Acme.Api.Items;\n\npublic class ItemRepository : IItemRepository\n{\n    public Item \
                 Get(int id) => Db.Run(\"dbo.GetItem\", id);\n}\n",
            )
            .write(
                "Items/ItemLookup.cs",
                "namespace Acme.Api.Items;\n\npublic class ItemLookup\n{\n    public Item Find(string \
                 procedure, int id) => Db.Run(procedure, id);\n}\n",
            )
            .write(
                "Orders/OrderEndpoints.cs",
                "using Acme.Api.Items;\n\nnamespace Acme.Api.Orders;\n\npublic class OrderEndpoints\n{\n    \
                 public void Map(IEndpointRouteBuilder app)\n    {\n        \
                 app.MapGroup(\"/api/orders\").MapGet(\"{id}\", (int id, IMediator mediator) => \
                 mediator.Send(new GetItemQuery(id)));\n    }\n}\n",
            )
            .write(
                "Stock/StockController.cs",
                "namespace Acme.Api.Stock;\n\n[Route(\"api/stock\")]\npublic class StockController\n{\n    \
                 [HttpGet]\n    public string[] List() => [];\n}\n",
            )
            .write(
                "Parts/PartsController.cs",
                "namespace Acme.Api.Parts;\n\n[Route(\"api/[controller]\")]\npublic class PartsController\n{\n    \
                 [HttpGet]\n    public string[] List() => [];\n\n    [HttpGet(\"{id}\")]\n    public string Get(int id) \
                 => \"\";\n}\n",
            )
            .commit();
    }

    /// The database's files.
    fn write_db(&self) {
        self.db
            .write(
                "Tables/Items.sql",
                "CREATE TABLE dbo.Items\n(\n    Id INT NOT NULL PRIMARY KEY,\n    Name NVARCHAR(100) NOT \
                 NULL\n);\n",
            )
            .write(
                "Procedures/GetItem.sql",
                "CREATE PROCEDURE dbo.GetItem\n    @Id INT\nAS\nBEGIN\n    SELECT Id, Name FROM dbo.Items WHERE \
                 Id = @Id;\nEND\n",
            )
            .commit();
    }

    /// The three projects as a store's hand-off file lists them, each with its rules.
    fn members(&self) -> Vec<Value> {
        vec![
            member("acme/web", &self.web, &web_rules()),
            member("acme/api", &self.api, &api_rules()),
            member("acme/db", &self.db, &json!([])),
        ]
    }

    /// The store's hand-off file, with the three projects and the projects given, read by the C# reader
    /// given and the SQL reader.
    fn hand_off(&self, more: &[Value], csharp: Value) -> String {
        let mut projects = self.members();

        projects.extend_from_slice(more);
        store(&self.web.home, &projects, &[csharp, sql()])
    }

    /// The answer `impact` gives as JSON about the place given.
    fn impact(&self, hand_off: &str, project: &str, path: &str) -> Value {
        printed(&run(
            &self.web,
            "impact",
            hand_off,
            &["--project", project, "--path", path, "--json"],
        ))
    }

    /// The answer `links` gives.
    fn links(&self, hand_off: &str) -> Value {
        printed(&run(&self.web, "links", hand_off, &[]))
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

/// Each step of an affected place's chain, as the symbol it reached, or its file where it names none,
/// and how.
fn steps(affected: &Value) -> Vec<(String, Value)> {
    affected["chain"]
        .as_array()
        .expect("a chain")
        .iter()
        .map(|step| {
            let place = &step["place"];
            let name = place["symbol"].as_str().or(place["file"].as_str()).expect("a name");

            (name.to_owned(), step["how"].clone())
        })
        .collect()
}

/// How a step crossed a link of the kind given, exactly.
fn exact(kind: &str) -> Value {
    json!({ "kind": "link", "link": { "kind": kind }, "state": { "state": "exact" } })
}

/// The places of an answer that may be affected, each as its project, file and symbol.
fn possible(answer: &Value) -> Vec<(String, String, Value)> {
    places(&Value::Array(
        answer["possible"]
            .as_array()
            .expect("a list of places that may be affected")
            .iter()
            .map(|possible| possible["end"].clone())
            .collect(),
    ))
}

/// The project of an answer of the id given.
fn project_of<'a>(answer: &'a Value, id: &str) -> &'a Value {
    answer["projects"]
        .as_array()
        .expect("a list of projects")
        .iter()
        .find(|project| project["id"] == id)
        .unwrap_or_else(|| panic!("{id} is named: {answer}"))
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

#[test]
fn the_procedures_impact_reaches_the_front_ends_two_files_through_the_chain_every_link_exact() {
    let proof = Proof::new("proof-chain");
    let hand_off = proof.hand_off(&[], csharp());
    let answer = proof.impact(&hand_off, "acme/db", "Procedures/GetItem.sql");
    let through = json!({ "kind": "through", "member": "Acme.Api.Items.IItemRepository.Get", "ambiguous": false });
    let chain = |last: &str| {
        vec![
            ("dbo.GetItem".to_owned(), json!({ "kind": "changed" })),
            ("Acme.Api.Items.ItemRepository.Get".to_owned(), exact("procedure")),
            ("Acme.Api.Items.GetItemHandler.Handle".to_owned(), through.clone()),
            ("Acme.Api.Items.GetItemEndpoint.Map".to_owned(), exact("dispatch")),
            ("src/routes.ts.Routes.items.byId".to_owned(), exact("http")),
            (last.to_owned(), json!({ "kind": "reference" })),
        ]
    };

    // The procedure's runner, its handler through the repository's interface, the endpoint that sends
    // the handler's query, the front end's route constant, a member of an exported object, and the two
    // files that use it (TEST-1, FACT-9).
    assert_eq!(
        steps(affected_at(&answer, "acme/web", "src/item-page.ts")),
        chain("src/item-page.ts.itemPage")
    );
    assert_eq!(
        steps(affected_at(&answer, "acme/web", "src/item-list.ts")),
        chain("src/item-list.ts.itemLink")
    );

    // No step of any chain crosses a link that is not exact.
    for affected in answer["affected"].as_array().expect("a list") {
        for (_, how) in steps(affected) {
            assert!(how["kind"] != "link" || how["state"]["state"] == "exact", "{affected}");
        }
    }
}

/// A C# project file that references the C# project given, in the same repository.
fn csproj_referencing(project: &str) -> String {
    format!(
        "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    \
         <TargetFramework>net10.0</TargetFramework>\n  </PropertyGroup>\n  <ItemGroup>\n    \
         <ProjectReference Include=\"..\\{project}\\{project}.csproj\" />\n  </ItemGroup>\n</Project>\n"
    )
}

/// The billing store's three projects as the check on the motivating repositories found them (yak-graph
/// spec TEST-7), and its hand-off file: a front end in a pnpm workspace, an API of three C# projects in
/// one repository whose rules two packs state, and a database. Returns the front end, which the store's
/// commands run in.
fn billing(name: &str) -> (Project, String) {
    let web = Project::new(&format!("{name}-web"));
    let api = Project::new(&format!("{name}-api"));
    let db = Project::new(&format!("{name}-db"));

    // The app's tsconfig extends a shared config a workspace package serves through its `exports`, and
    // its route constants are members of an exported object, passed to a call by their path (EXT-1,
    // FACT-9, FACT-10).
    web.write("package.json", r#"{ "name": "billing-web", "private": true }"#)
        .write("pnpm-workspace.yaml", "packages:\n  - apps/*\n  - packages/*\n")
        .write(
            "packages/config/package.json",
            r#"{ "name": "@acme/config", "private": true, "exports": { "./base": "./src/base.json" } }"#,
        )
        .write(
            "packages/config/src/base.json",
            r#"{ "compilerOptions": { "strict": true } }"#,
        )
        .write("apps/web/package.json", r#"{ "name": "web", "private": true }"#)
        .write(
            "apps/web/tsconfig.json",
            r#"{ "extends": "@acme/config/base", "include": ["src"] }"#,
        )
        .write(
            "apps/web/src/uri.ts",
            "export const Uri = {\n  billing: { charge: 'billing/run/charge' },\n};\n",
        )
        .write(
            "apps/web/src/billing.ts",
            "import { Uri } from './uri';\n\nexport const charge = (client, amount: number) => \
             client.post(Uri.billing.charge, { amount });\n",
        )
        .commit();

    // The application's handler calls an interface whose result type comes from a repository outside the
    // store; the infrastructure implements it and runs the procedure; the API references only the
    // infrastructure, and its endpoint sends a parameter, changed with `with`, under a group type whose
    // prefix is a constant of another file (CS-5, CS-6, FACT-8, RULE-10).
    api.write("Application/Application.csproj", CSPROJ)
        .write(
            "Application/ILedger.cs",
            "using System.Threading.Tasks;\nusing Outside.Results;\n\nnamespace Acme.Billing.Application;\n\n\
             public interface ILedger\n{\n    Task<Outcome> Charge(int amount);\n}\n",
        )
        .write(
            "Application/Charge.cs",
            "namespace Acme.Billing.Application;\n\npublic record Charge(int Amount, int UserId);\n",
        )
        .write(
            "Application/ChargeHandler.cs",
            "using System.Threading;\nusing System.Threading.Tasks;\nusing Outside.Results;\n\n\
             namespace Acme.Billing.Application;\n\npublic class ChargeHandler(ILedger ledger) : \
             ICommandHandler<Charge, Outcome>\n{\n    public Task<Outcome> HandleAsync(Charge command, \
             CancellationToken ct) => ledger.Charge(command.Amount);\n}\n",
        )
        .write(
            "Infrastructure/Infrastructure.csproj",
            &csproj_referencing("Application"),
        )
        .write(
            "Infrastructure/Ledger.cs",
            "using System.Data;\nusing System.Threading.Tasks;\nusing Acme.Billing.Application;\nusing \
             Outside.Results;\n\nnamespace Acme.Billing.Infrastructure;\n\npublic class Ledger(IDbConnection \
             connection) : ILedger\n{\n    public Task<Outcome> Charge(int amount) => \
             connection.QuerySingleAsync<Outcome>(new CommandDefinition(\"[billing].[Charge]\", new { amount \
             }, commandType: CommandType.StoredProcedure));\n}\n",
        )
        .write("Api/Api.csproj", &csproj_referencing("Infrastructure"))
        .write(
            "Api/Tags.cs",
            "namespace Acme.Billing.Api;\n\npublic static class Tags\n{\n    public const string Billing = \
             \"billing\";\n}\n",
        )
        .write(
            "Api/Run/BillingEndpoints.cs",
            "namespace Acme.Billing.Api.Run;\n\npublic class BillingEndpoints : IEndpointGroup\n{\n    public \
             string GroupPrefix => Tags.Billing;\n}\n",
        )
        .write(
            "Api/Run/ChargeEndpoint.cs",
            "using System.Threading;\nusing System.Threading.Tasks;\nusing Outside.Results;\n\nnamespace \
             Acme.Billing.Api.Run;\n\npublic class ChargeEndpoint\n{\n    public void \
             Map(IEndpointRouteBuilder builder) => builder.MapPost(\"/run/charge\", HandleAsync);\n\n    \
             private static Task<Outcome> HandleAsync(Application.Charge item, IMediator mediator, \
             CancellationToken ct) => mediator.SendCommandAsync(item with { UserId = 1 }, ct);\n}\n",
        )
        .commit();

    db.write(
        "Procedures/Charge.sql",
        "CREATE PROCEDURE [billing].[Charge]\n    @Amount INT\nAS\nBEGIN\n    SELECT @Amount AS Amount;\nEND\n",
    )
    .commit();

    // A generic pack states the framework's calls, and the organization's pack its group type and its
    // mediator (RULE-7, RULE-9). The front end's rule names the call and the object of route constants
    // both, so the call is an end of its own and the member it passes is one too (RULE-3, RULE-3a).
    let web_rules = json!([{
        "pack": "generic",
        "kind": "httpCall",
        "exports": [{ "name": "Uri" }],
        "calls": [{ "name": "post", "method": "POST", "argument": 0 }]
    }]);
    let api_rules = json!([
        {
            "pack": "generic",
            "kind": "httpRoute",
            "calls": [{ "name": "MapPost", "method": "POST", "argument": 0 }]
        },
        { "pack": "generic", "kind": "procedure", "calls": [{ "name": "CommandDefinition", "argument": 0 }] },
        {
            "pack": "acme",
            "kind": "httpRoute",
            "groupTypes": [{ "implements": "IEndpointGroup", "member": "GroupPrefix", "joins": "namespace" }]
        },
        {
            "pack": "acme",
            "kind": "dispatch",
            "handler": "ICommandHandler`2",
            "message": 0,
            "sends": ["SendCommandAsync"],
            "handles": ["HandleAsync"]
        }
    ]);
    let hand_off = store(
        &web.home,
        &[
            member("acme/billing-web", &web, &web_rules),
            member("acme/billing-api", &api, &api_rules),
            member("acme/billing-db", &db, &json!([])),
        ],
        &[csharp(), sql()],
    );

    (web, hand_off)
}

#[test]
fn the_procedures_impact_reaches_the_route_constant_in_the_shapes_the_check_found_every_link_exact() {
    let (web, hand_off) = billing("proof-billing");
    let answer = printed(&run(
        &web,
        "impact",
        &hand_off,
        &[
            "--project",
            "acme/billing-db",
            "--path",
            "Procedures/Charge.sql",
            "--json",
        ],
    ));
    let through = json!({ "kind": "through", "member": "Acme.Billing.Application.ILedger.Charge", "ambiguous": false });

    // The procedure's runner; the handler, through an interface implemented in another C# project with a
    // result type from outside the store; the endpoint that sends the handler's message as a parameter;
    // the endpoint's map, which names it; and the front end's call, whose route joins the other pack's
    // group type's prefix (TEST-1, TEST-7).
    assert_eq!(
        steps(affected_at(&answer, "acme/billing-web", "apps/web/src/billing.ts")),
        [
            ("billing.Charge".to_owned(), json!({ "kind": "changed" })),
            (
                "Acme.Billing.Infrastructure.Ledger.Charge".to_owned(),
                exact("procedure")
            ),
            ("Acme.Billing.Application.ChargeHandler.HandleAsync".to_owned(), through),
            (
                "Acme.Billing.Api.Run.ChargeEndpoint.HandleAsync".to_owned(),
                exact("dispatch")
            ),
            (
                "Acme.Billing.Api.Run.ChargeEndpoint.Map".to_owned(),
                json!({ "kind": "reference" })
            ),
            ("apps/web/src/billing.ts.charge".to_owned(), exact("http")),
        ],
        "{answer}"
    );

    // The route constant the call passes is reached too, by its own link: a member of the export the
    // rule names (FACT-9, RULE-3a).
    assert!(
        places(&answer["affected"]).contains(&(
            "acme/billing-web".to_owned(),
            "apps/web/src/uri.ts".to_owned(),
            json!("apps/web/src/uri.ts.Uri.billing.charge")
        )),
        "{answer}"
    );

    // No step of any chain crosses a link that is not exact.
    for affected in answer["affected"].as_array().expect("a list") {
        for (_, how) in steps(affected) {
            assert!(how["kind"] != "link" || how["state"]["state"] == "exact", "{affected}");
        }
    }
}

#[test]
fn a_second_api_declaring_the_same_route_makes_the_front_ends_call_ambiguous() {
    let proof = Proof::new("proof-ambiguous");
    let admin = Project::new("proof-ambiguous-admin");

    admin
        .write("Admin.csproj", CSPROJ)
        .write(
            "ItemEndpoints.cs",
            "namespace Acme.Admin;\n\npublic class ItemEndpoints\n{\n    public void Map(IEndpointRouteBuilder \
             app) => app.MapGet(\"/api/items/{id}\", (int id) => id);\n}\n",
        )
        .commit();

    let hand_off = proof.hand_off(&[member("acme/admin", &admin, &api_rules())], csharp());
    let routes: Vec<_> = links_of(&proof.links(&hand_off))
        .into_iter()
        .filter(|(from, _, kind, _)| from.starts_with("acme/web src/routes.ts.Routes.") && kind == "http")
        .collect();
    let ambiguous = |to: &str| {
        (
            "acme/web src/routes.ts.Routes.items.byId".to_owned(),
            to.to_owned(),
            "http".to_owned(),
            "ambiguous".to_owned(),
        )
    };

    // Both APIs are listed; the stock route the other value names is in one API, so it stays exact (LINK-5).
    assert_eq!(
        routes,
        [
            ambiguous("acme/admin Acme.Admin.ItemEndpoints.Map"),
            ambiguous("acme/api Acme.Api.Items.GetItemEndpoint.Map"),
            (
                "acme/web src/routes.ts.Routes.stock.list".to_owned(),
                "acme/api Acme.Api.Stock.StockController.List".to_owned(),
                "http".to_owned(),
                "exact".to_owned(),
            ),
        ]
    );
}

#[test]
fn a_procedure_run_by_a_name_from_a_variable_may_be_affected() {
    let proof = Proof::new("proof-variable");
    let hand_off = proof.hand_off(&[], csharp());
    let answer = proof.impact(&hand_off, "acme/db", "Procedures/GetItem.sql");

    // The lookup runs whatever procedure it is given, so a person checks it by hand (IMP-4).
    assert!(
        possible(&answer).contains(&(
            "acme/api".to_owned(),
            "Items/ItemLookup.cs".to_owned(),
            json!("Acme.Api.Items.ItemLookup.Find")
        )),
        "{answer}"
    );
}

#[test]
fn a_group_calls_prefix_matches_a_call_argument_and_a_call_it_cannot_read_may_be_affected() {
    let proof = Proof::new("proof-group");
    let hand_off = proof.hand_off(&[], csharp());
    let answer = proof.impact(&hand_off, "acme/db", "Procedures/GetItem.sql");

    // The order's path is a call's argument, matched with the group call's prefix (RULE-2, FACT-2, RULE-3).
    assert_eq!(
        steps(affected_at(&answer, "acme/web", "src/orders.ts"))
            .into_iter()
            .skip(3)
            .collect::<Vec<_>>(),
        [
            ("Acme.Api.Orders.OrderEndpoints.Map".to_owned(), exact("dispatch")),
            ("src/orders.ts.order".to_owned(), exact("http")),
        ]
    );

    // The search's path is whatever it is given: a call that may be affected (IMP-4).
    assert!(
        possible(&answer).contains(&(
            "acme/web".to_owned(),
            "src/orders.ts".to_owned(),
            json!("src/orders.ts.search")
        )),
        "{answer}"
    );
}

#[test]
fn an_empty_route_attribute_under_a_controllers_prefix_maps_the_prefix_alone() {
    let proof = Proof::new("proof-attribute");
    let hand_off = proof.hand_off(&[], csharp());

    // `[HttpGet]` under `[Route("api/stock")]` is `GET api/stock`, which the front end's constant matches
    // (RULE-8).
    assert!(links_of(&proof.links(&hand_off)).contains(&(
        "acme/web src/routes.ts.Routes.stock.list".to_owned(),
        "acme/api Acme.Api.Stock.StockController.List".to_owned(),
        "http".to_owned(),
        "exact".to_owned(),
    )));
}

#[test]
fn a_controller_written_as_the_template_of_asp_net_writes_it_links_to_the_front_ends_calls() {
    let proof = Proof::new("proof-controller");
    let hand_off = proof.hand_off(&[], csharp());
    let links = links_of(&proof.links(&hand_off));

    // `[Route("api/[controller]")]` takes the controller's name, and a bare `[HttpGet]` maps the prefix
    // alone: each call's link is exact (RULE-13, RULE-11, TEST-8).
    for (from, to) in [
        ("src/parts.ts.parts", "Acme.Api.Parts.PartsController.List"),
        ("src/parts.ts.part", "Acme.Api.Parts.PartsController.Get"),
    ] {
        assert!(
            links.contains(&(
                format!("acme/web {from}"),
                format!("acme/api {to}"),
                "http".to_owned(),
                "exact".to_owned(),
            )),
            "{from}: {links:?}"
        );
    }
}

#[test]
fn a_call_through_a_path_helper_and_a_call_choosing_between_two_paths_link_exactly() {
    let proof = Proof::new("proof-call-paths");

    proof
        .web
        .write(
            "src/part-paths.ts",
            "import { http } from './http';\n\nconst formatPath = (template: string, ...values: unknown[]) => \
             template;\n\nexport const partByPath = (id: number) => http.get(formatPath('/api/parts/{0}', \
             id));\n\nexport const partOrParts = (id?: number) =>\n  http.get(id === undefined ? '/api/parts' : \
             `/api/parts/${id}`);\n",
        )
        .commit();

    let hand_off = proof.hand_off(&[], csharp());
    let links = links_of(&proof.links(&hand_off));

    // The helper's argument is the call's path, and each branch of the choice is a path of its own: each
    // link is exact (RULE-17, FACT-12, TEST-9).
    for (from, to) in [
        ("src/part-paths.ts.partByPath", "Acme.Api.Parts.PartsController.Get"),
        ("src/part-paths.ts.partOrParts", "Acme.Api.Parts.PartsController.List"),
        ("src/part-paths.ts.partOrParts", "Acme.Api.Parts.PartsController.Get"),
    ] {
        assert!(
            links.contains(&(
                format!("acme/web {from}"),
                format!("acme/api {to}"),
                "http".to_owned(),
                "exact".to_owned(),
            )),
            "{from} to {to}: {links:?}"
        );
    }
}

#[test]
fn a_front_end_that_uses_a_package_another_project_publishes_is_reached_through_the_package_link() {
    let proof = Proof::new("proof-package");
    let ui = Project::new("proof-package-ui");

    ui.write(
        "package.json",
        "{\n  \"name\": \"@acme/ui\",\n  \"version\": \"1.2.3\",\n  \"exports\": {\n    \".\": \
         \"./src/index.ts\",\n    \"./button\": \"./src/button.ts\"\n  }\n}\n",
    )
    .write(
        "src/index.ts",
        "export const Card = 'card';\nexport * from './button';\n",
    )
    .write("src/button.ts", "export const Button = 'button';\n")
    .commit();
    proof
        .web
        .write(
            "package.json",
            "{\n  \"name\": \"@acme/web\",\n  \"private\": true,\n  \"dependencies\": {\n    \"@acme/ui\": \
             \"^1.2.0\"\n  }\n}\n",
        )
        .write(
            "src/toolbar.ts",
            "import { Button } from '@acme/ui/button';\nimport { Card } from '@acme/ui';\n\nexport const \
             toolbar = () => Button;\nexport const panel = () => Card;\n",
        )
        .write(
            "src/menu.ts",
            "import { Button } from '@acme/ui';\n\nexport const menu = () => Button;\n",
        )
        .commit();

    let hand_off = proof.hand_off(&[member("acme/ui", &ui, &json!([]))], csharp());
    let answer = proof.impact(&hand_off, "acme/ui", "src/button.ts");
    let package = json!({
        "kind": "link",
        "link": { "kind": "package", "range": "^1.2.0", "version": "1.2.3" },
        "state": { "state": "exact" }
    });

    // The import of the button's entry point lands on the button's file, not on the package as a whole,
    // and so does the menu's import of the index, which passes the button on; the panel, which imports
    // the index's own card, is not reached (LINK-4).
    assert_eq!(
        steps(affected_at(&answer, "acme/web", "src/toolbar.ts")),
        [
            ("src/button.ts.Button".to_owned(), json!({ "kind": "changed" })),
            ("src/toolbar.ts.toolbar".to_owned(), package.clone()),
        ]
    );
    assert_eq!(
        steps(affected_at(&answer, "acme/web", "src/menu.ts")),
        [
            ("src/button.ts.Button".to_owned(), json!({ "kind": "changed" })),
            ("src/menu.ts.menu".to_owned(), package),
        ]
    );
    assert_eq!(
        places(&answer["affected"])
            .into_iter()
            .filter(|(project, ..)| project == "acme/web")
            .map(|(_, file, _)| file)
            .collect::<Vec<_>>(),
        ["package.json", "src/menu.ts", "src/toolbar.ts"],
        "{answer}"
    );
}

#[test]
fn a_reader_that_cannot_read_the_api_skips_it_and_the_front_ends_call_into_it_is_unknown() {
    let proof = Proof::new("proof-skipped");
    let entry = |change: Value| {
        let mut entry = csharp();

        entry
            .as_object_mut()
            .expect("an entry")
            .extend(change.as_object().expect("a change").clone());
        entry
    };
    let unavailable = {
        let mut entry = entry(json!({
            "unavailable": { "reason": "the C# reader is not installed", "fix": "run `yak tools install csharp`" }
        }));

        entry.as_object_mut().expect("an entry").remove("command");
        entry
    };
    // A reader whose command is not found, one that exits before its `hello`, and one the hand-off file
    // says is not installed (SKIP-1 to SKIP-3). The readers this repository builds name a file they cannot
    // read as not parsed rather than answer `failed`, so a reader played in the analyzer's own tests
    // answers it.
    let cases = [
        (
            entry(json!({ "command": ["yak-proof-no-such-reader"] })),
            "yak-proof-no-such-reader",
        ),
        (
            entry(json!({ "command": ["git", "yak-proof-no-such-command"] })),
            "exited",
        ),
        (
            unavailable,
            "the C# reader is not installed; run `yak tools install csharp`",
        ),
    ];

    for (index, (reader, said)) in cases.into_iter().enumerate() {
        let hand_off = proof.hand_off(&[], reader);
        let answer = proof.impact(&hand_off, "acme/web", "src/routes.ts");
        let skips = &project_of(&answer, "acme/api")["skips"];

        // Each is named with its reader, its reason and its fix.
        assert_eq!(skips.as_array().map(Vec::len), Some(1), "{index}: {skips}");
        assert_eq!(skips[0]["reader"], "csharp", "{index}: {skips}");
        assert!(
            skips[0]["line"].as_str().is_some_and(|line| line.contains(said)),
            "{index}: {skips}"
        );

        // The front end's route constant matches nothing it can see, and the API could hold its match
        // (LINK-6).
        let links = proof.links(&hand_off);
        let unknown: Vec<_> = links["unmatched"]
            .as_array()
            .expect("a list of unmatched ends")
            .iter()
            .filter(|unmatched| {
                unmatched["end"]["place"]["symbol"]
                    .as_str()
                    .is_some_and(|symbol| symbol.starts_with("src/routes.ts.Routes."))
            })
            .map(|unmatched| unmatched["unknown"].clone())
            .collect();

        assert_eq!(unknown, [json!(["acme/api"]), json!(["acme/api"])], "{index}: {links}");
    }
}

#[test]
fn a_csharp_file_and_a_sql_file_that_do_not_parse_are_named_and_the_rest_is_read() {
    let proof = Proof::new("proof-unparsed");

    proof.api.write("Items/Broken.cs", "public class {\n").commit();
    proof.db.write("Procedures/Broken.sql", "CREATE PROCEDURE (\n").commit();

    let hand_off = proof.hand_off(&[], csharp());
    let answer = proof.impact(&hand_off, "acme/db", "Procedures/GetItem.sql");
    // Each is named with its reader's reason (FACT-5), and the chain still reaches the front end.
    assert_eq!(
        project_of(&answer, "acme/api")["unparsed"],
        json!([{ "path": "Items/Broken.cs", "reason": "line 1: Identifier expected" }])
    );
    assert_eq!(
        project_of(&answer, "acme/db")["unparsed"],
        json!([{ "path": "Procedures/Broken.sql", "reason": "line 1: Incorrect syntax near '('." }])
    );
    affected_at(&answer, "acme/web", "src/item-page.ts");
}

#[test]
fn a_project_read_from_a_worktree_answers_with_the_worktrees_code() {
    let proof = Proof::new("proof-worktree");
    let worktree = proof.api.home.join("worktree");

    proof
        .api
        .git(&["worktree", "add", "--quiet", "-b", "audit", &text(&worktree)]);
    std::fs::write(
        worktree.join("Items/ItemAudit.cs"),
        "namespace Acme.Api.Items;\n\npublic class ItemAudit\n{\n    public Item Check(int id) => \
         Db.Run(\"dbo.GetItem\", id);\n}\n",
    )
    .expect("the file can be written");

    let mut projects = proof.members();

    projects[1]["root"] = json!(text(&worktree));

    let hand_off = store(&proof.web.home, &projects, &[csharp(), sql()]);
    let answer = proof.impact(&hand_off, "acme/db", "Procedures/GetItem.sql");

    // The worktree stands in for the API's checkout: its folder is named, with its change (SCOPE-3).
    assert_eq!(
        project_of(&answer, "acme/api")["folder"],
        json!(text(&worktree)),
        "{answer}"
    );
    affected_at(&answer, "acme/api", "Items/ItemAudit.cs");
}

#[test]
fn an_answer_is_cut_at_its_limit() {
    let proof = Proof::new("proof-cut");
    let mut many = String::from("import { Routes } from './routes';\n\n");

    for index in 0..510 {
        let _ = writeln!(many, "export const page{index} = () => Routes.items.byId;");
    }

    proof.web.write("src/many.ts", &many).commit();

    let hand_off = proof.hand_off(&[], csharp());
    let answer = proof.impact(&hand_off, "acme/db", "Procedures/GetItem.sql");

    // 500 places, the affected ones first, and how many of each were left out: the 521 affected places,
    // with the route constant's objects that hold its member (IMP-8), fill it, so the two that may be
    // affected are left out (IMP-6). The pages left out are far from the procedure, so none of them is a
    // direct use (impact closeness spec TOTAL-2).
    assert_eq!(answer["cut"], json!({ "affected": 21, "possible": 2, "direct": 0 }));
    assert_eq!(answer["affected"].as_array().map(Vec::len), Some(500));
    assert_eq!(answer["possible"], json!([]));
}

#[test]
fn rules_apply_only_to_the_projects_whose_packs_state_them() {
    let proof = Proof::new("proof-packs");
    let jobs = Project::new("proof-packs-jobs");

    jobs.write("Jobs.csproj", CSPROJ)
        .write(
            "Nightly.cs",
            "namespace Acme.Jobs;\n\npublic class Nightly\n{\n    public object Go() => Db.Run(\"dbo.GetItem\", \
             1);\n}\n",
        )
        .commit();

    let hand_off = proof.hand_off(&[member("acme/jobs", &jobs, &json!([]))], csharp());

    // The jobs project's packs state no procedure rule, so its run of the procedure makes no link (RULE-7).
    assert_eq!(
        links_of(&proof.links(&hand_off))
            .into_iter()
            .filter(|(_, _, kind, _)| kind == "procedure")
            .map(|(from, ..)| from)
            .collect::<Vec<_>>(),
        ["acme/api Acme.Api.Items.ItemRepository.Get"]
    );
}

#[test]
fn a_wrong_rule_and_a_stores_hand_off_file_given_to_audit_are_refused() {
    let proof = Proof::new("proof-refused");
    let mut projects = proof.members();

    projects[1]["rules"][1]["handles"] = json!([]);

    let wrong = store(&proof.web.home, &projects, &[csharp(), sql()]);
    let refused = run(
        &proof.web,
        "impact",
        &wrong,
        &["--project", "acme/db", "--path", "Procedures/GetItem.sql"],
    );

    let error = String::from_utf8_lossy(&refused.stderr);

    // The rule's pack and position are named (HO-3).
    assert_eq!(refused.status.code(), Some(1));
    assert!(
        error.starts_with(
            "yak-analyzer: cannot use the rule `rules[1]` that the pack `generic` states for the project `acme/api` in "
        ),
        "{error}"
    );
    assert!(
        error.ends_with(": `handles` must be a list of at least one method name; change it in the pack\n"),
        "{error}"
    );

    // A store's file is not a checkout's (HO-4).
    let hand_off = proof.hand_off(&[], csharp());
    let audit = proof.web.start("audit", |binary| {
        binary.args(["--hand-off", &hand_off]);
    });

    let error = String::from_utf8_lossy(&audit.stderr);

    assert_eq!(audit.status.code(), Some(1));
    assert_eq!(
        error,
        format!(
            "yak-analyzer: the hand-off file {hand_off} is format 2, which describes a store, and this command \
             takes format 1, which describes one checkout; pass the hand-off file yak writes for one checkout\n"
        )
    );
}
