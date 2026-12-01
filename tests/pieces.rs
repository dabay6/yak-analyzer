//! Runs the built binary's `duplication` and `audit` on made-up projects whose copies sit inside
//! statements that differ, and checks the groups of pieces they find: runs of an object literal's
//! properties and of a JSX element's children, compared exactly, sized, chosen beside the groups of
//! statements, and reported with their kind (inside statements spec PIECE-1 to PIECE-4, EXACT-1 to
//! EXACT-3, BIG-1, BIG-2, NEST-1 to NEST-3, TELL-1 to TELL-5, TRY-1, TRY-2).

#[expect(
    dead_code,
    reason = "the shared project helpers include running `graph` and reading a document's paths and notice kinds, which these tests do not need"
)]
#[path = "support/project.rs"]
mod project;

use serde_json::{Value, json};

use project::{Project, printed};

/// A hand-off file for the checkout, with one stack whose project declares what is given.
#[expect(
    clippy::needless_pass_by_value,
    reason = "taken by value so that each test passes its `json!` declarations as they are"
)]
fn declaring(project: &Project, declared: Value) -> String {
    project.hand_off(
        &project.root,
        &["."],
        json!([{ "name": "typescript", "interfaceVersion": 1, "pack": {}, "project": declared }]),
    )
}

/// The document `duplication` prints with a hand-off file whose project declares what is given.
fn looking(project: &Project, declared: Value) -> Value {
    let hand_off = declaring(project, declared);

    printed(&project.start("duplication", |binary| {
        binary.args(["--hand-off", &hand_off]);
    }))
}

/// The one run of the report `audit` prints with the options given.
fn audited(project: &Project, options: &[&str]) -> Value {
    let report = printed(&project.start("audit", |binary| {
        binary.args(options);
    }));

    report["runs"][0].clone()
}

/// A copy of a group: its file, with its first and last lines.
type Copy<'d> = (&'d str, u64, u64);

/// The groups a document lists, in its order: each one's kind and length, and its copies.
fn groups(document: &Value) -> Vec<(&str, u64, Vec<Copy<'_>>)> {
    document["groups"]
        .as_array()
        .expect("a list of groups")
        .iter()
        .map(|group| {
            (
                group["kind"].as_str().expect("a kind"),
                group["length"].as_u64().expect("a length"),
                group["copies"]
                    .as_array()
                    .expect("a list of copies")
                    .iter()
                    .map(|copy| {
                        (
                            copy["path"].as_str().expect("a path"),
                            copy["startLine"].as_u64().expect("a line"),
                            copy["endLine"].as_u64().expect("a line"),
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}

/// The duplication results of a run, in its order: each with its message and whether it is new or
/// inherited where the run says.
fn results(run: &Value) -> Vec<(&str, Option<&str>)> {
    run["results"]
        .as_array()
        .expect("a list of results")
        .iter()
        .filter(|result| result["ruleId"] == json!("duplication"))
        .map(|result| {
            (
                result["message"]["text"].as_str().expect("a message"),
                result["baselineState"].as_str(),
            )
        })
        .collect()
}

/// A function whose return value holds three settings after one of its own: the settings are lines 4
/// to 6, a run of 11 tokens with its two commas.
fn settings(name: &str, first: &str) -> String {
    format!(
        "export function {name}() {{\n  return {{\n    {first},\n    retries: 3,\n    timeout: 500,\n    backoff: \
         \"linear\",\n  }};\n}}\n"
    )
}

#[test]
fn finds_a_run_of_properties_and_a_run_of_jsx_children_each_with_its_kind() {
    let project = Project::new("pieces-found");

    project
        .write("src/a.ts", &settings("first", "name: \"a\""))
        .write(
            "src/b.ts",
            "export const second = {\n  id: 7,\n  retries: 3,\n  timeout: 500,\n  backoff: \"linear\",\n};\n",
        )
        .write(
            "src/Card.tsx",
            r#"export function Card({ title }: { title: string }) {
  return (
    <section>
      <h2>{title}</h2>
      <p className="hint">Saved automatically</p>
      <footer>Last changed today</footer>
    </section>
  );
}
"#,
        )
        .write(
            "src/Panel.tsx",
            r#"export const Panel = () => (
  <div>
    <strong>Panel</strong>
    <p className="hint">Saved automatically</p>
    <footer>Last changed today</footer>
  </div>
);
"#,
        )
        .commit();

    let document = looking(&project, json!({ "duplicationMinimum": 10 }));

    // A run of properties and a run of JSX children inside statements that differ are each a group of
    // their own kind, listed with the others (spec PIECE-1, PIECE-2, TELL-4).
    assert_eq!(
        groups(&document),
        [
            ("children", 2, vec![("src/Card.tsx", 5, 6), ("src/Panel.tsx", 4, 5)]),
            ("properties", 3, vec![("src/a.ts", 4, 6), ("src/b.ts", 3, 5)]),
        ]
    );
    // The commas between the properties count, the one after the last does not; JSX children have no
    // separator (spec BIG-1).
    assert_eq!(document["groups"][1]["tokens"], json!(11));
    assert_eq!(document["groups"][1]["lines"], json!(3));
    assert_eq!(document["groups"][0]["tokens"], json!(19));
    assert_eq!(document["groups"][0]["lines"], json!(2));

    // The finding names the kind and counts the pieces, and its property bag carries both (spec
    // TELL-1, TELL-2).
    let hand_off = declaring(&project, json!({ "duplicationMinimum": 10 }));
    let run = audited(&project, &["--hand-off", &hand_off]);
    let bags: Vec<&Value> = run["results"]
        .as_array()
        .expect("a list of results")
        .iter()
        .filter(|result| result["ruleId"] == json!("duplication"))
        .map(|result| &result["properties"]["duplication"])
        .collect();

    assert_eq!(
        results(&run),
        [
            (
                "2 copies of a run of 2 JSX children, 2 lines (19 tokens): `src/Card.tsx` lines 5–6, \
                 `src/Panel.tsx` lines 4–5.",
                None
            ),
            (
                "2 copies of a run of 3 properties, 3 lines (11 tokens): `src/a.ts` lines 4–6, `src/b.ts` lines \
                 3–5.",
                None
            ),
        ]
    );
    assert_eq!(
        bags.iter()
            .map(|bag| (bag["kind"].clone(), bag["length"].clone()))
            .collect::<Vec<(Value, Value)>>(),
        [(json!("children"), json!(2)), (json!("properties"), json!(3))]
    );
}

#[test]
fn one_property_with_a_long_value_is_a_run_of_one() {
    let project = Project::new("pieces-one");
    let field = "item: z.string().min(1).describe(\"The work item, by its id\")";

    project
        .write(
            "src/open.ts",
            &format!("export const open = z.object({{\n  title: z.string(),\n  {field},\n}});\n"),
        )
        .write(
            "src/close.ts",
            &format!("export const close = z.object({{\n  {field},\n  reason: z.string().optional(),\n}});\n"),
        )
        .commit();

    let document = looking(&project, json!({ "duplicationMinimum": 10 }));

    assert_eq!(
        groups(&document),
        [("properties", 1, vec![("src/close.ts", 2, 2), ("src/open.ts", 3, 3)])]
    );

    let hand_off = declaring(&project, json!({ "duplicationMinimum": 10 }));

    // A run of one piece says so, and a run inside one line has one line (spec PIECE-2, BIG-1, TELL-1).
    assert_eq!(
        results(&audited(&project, &["--hand-off", &hand_off])),
        [(
            "2 copies of one property, 1 line (17 tokens): `src/close.ts` lines 2–2, `src/open.ts` lines 3–3.",
            None
        )]
    );
}

#[test]
fn arrays_arguments_and_attribute_sets_alone_are_not_pieces() {
    let project = Project::new("pieces-other-lists");

    project
        .write(
            "src/a.tsx",
            r#"export const first = [alpha, beta, gamma, delta, epsilon, zeta];
export const made = configure(alpha, beta, gamma, delta, epsilon, zeta, 1);
export const Field = () => <input type="text" name="email" autoComplete="off" required />;
"#,
        )
        .write(
            "src/b.tsx",
            r#"export const second = [omega, alpha, beta, gamma, delta, epsilon, zeta];
export const built = configure(alpha, beta, gamma, delta, epsilon, zeta, 2);
export const Other = () => <textarea type="text" name="email" autoComplete="off" required />;
"#,
        )
        .commit();

    // An array's elements, a call's arguments and a JSX element's attributes are not item lists (spec
    // PIECE-1, Non-goals).
    assert_eq!(groups(&looking(&project, json!({ "duplicationMinimum": 5 }))), []);
}

/// An input schema holding two fields of its own around the two it shares with another, whose
/// description is given: the shared fields are lines 3 and 4.
fn schema(name: &str, own: &str, description: &str) -> String {
    format!(
        "export const {name} = z.object({{\n  {own}: z.string(),\n  item: z.string().describe(\"The work item, by \
         its id\"),\n  plan: z.string().describe(\"{description}\"),\n  {own}Count: z.number().optional(),\n}});\n"
    )
}

#[test]
fn shared_fields_are_a_copy_only_with_the_same_descriptions_whatever_is_loosened() {
    let project = Project::new("pieces-schemas");

    project
        .write("src/start.ts", &schema("start", "branch", "The plan, by its name"))
        .write("src/finish.ts", &schema("finish", "reason", "The plan, by its name"))
        .commit();

    // Two schemas sharing two fields with the same descriptions share a run of two properties (spec
    // EXACT-1).
    assert_eq!(
        groups(&looking(&project, json!({ "duplicationMinimum": 10 }))),
        [("properties", 2, vec![("src/finish.ts", 3, 4), ("src/start.ts", 3, 4)])]
    );

    project
        .write("src/finish.ts", &schema("finish", "reason", "The plan to finish"))
        .commit();

    // With one description changed, the fields are not the same, even with every word of
    // `duplicationIgnore` declared, which loosens runs of statements only: the two statements are then
    // the same, and no piece is (spec EXACT-1).
    let exact = looking(&project, json!({ "duplicationMinimum": 15 }));
    let loosened = looking(
        &project,
        json!({ "duplicationMinimum": 15, "duplicationIgnore": ["strings", "names", "numbers"] }),
    );

    assert_eq!(groups(&exact), []);
    assert_eq!(
        groups(&loosened),
        [("statements", 1, vec![("src/finish.ts", 1, 6), ("src/start.ts", 1, 6)])]
    );
}

/// An object of seven properties whose middle one is given: lines 2 to 4 and 6 to 8 are the runs on
/// either side of it.
fn around(name: &str, middle: &str) -> String {
    format!(
        "export const {name} = {{\n  host: \"localhost\",\n  port: 8080,\n  secure: false,\n  {middle},\n  retries: \
         3,\n  timeout: 500,\n  backoff: \"linear\",\n}};\n"
    )
}

#[test]
fn objects_differing_in_one_property_give_the_runs_on_either_side_that_are_large_enough() {
    let project = Project::new("pieces-around");

    project
        .write("src/a.ts", &around("first", "label: \"first\""))
        .write("src/b.ts", &around("second", "label: \"second\""))
        .commit();

    // The runs on either side of the property that differs are each a group where each reaches the
    // minimums, and nothing is where neither does (spec Non-goals, EXACT-1, BIG-2).
    assert_eq!(
        groups(&looking(&project, json!({ "duplicationMinimum": 10 }))),
        [
            ("properties", 3, vec![("src/a.ts", 2, 4), ("src/b.ts", 2, 4)]),
            ("properties", 3, vec![("src/a.ts", 6, 8), ("src/b.ts", 6, 8)]),
        ]
    );
    assert_eq!(
        groups(&looking(
            &project,
            json!({ "duplicationMinimum": 5, "duplicationMinimumLines": 4 })
        )),
        []
    );
}

/// A component whose markup holds the title and the note given.
fn boxed(name: &str, title: &str, note: &str) -> String {
    format!(
        "export function {name}({{ count }}: {{ count: number }}) {{\n  const shown = count > 0;\n  return \
         <article>\n    <header className=\"box-head\">{title}</header>\n    <p className=\"box-body\">{note}</p>\n  \
         </article>;\n}}\n"
    )
}

#[test]
fn markup_of_one_shape_with_other_texts_is_no_copy_and_rewrapped_markup_is() {
    let differing = Project::new("pieces-jsx-texts");
    let rewrapped = Project::new("pieces-jsx-rewrapped");
    let same = Project::new("pieces-jsx-same");

    differing
        .write("src/a.tsx", &boxed("First", "Usage", "Your plan this month"))
        .write("src/b.tsx", &boxed("Second", "Billing", "Your next invoice"))
        .commit();
    same.write("src/a.tsx", &boxed("First", "Usage", "Your plan this month"))
        .write(
            "src/b.tsx",
            "export const Second = () => (\n  <aside>\n    <header className=\"box-head\">Usage</header>\n    <p \
             className=\"box-body\">Your plan this month</p>\n  </aside>\n);\n",
        )
        .commit();
    rewrapped
        .write("src/a.tsx", &boxed("First", "Usage", "Your plan this month"))
        .write(
            "src/b.tsx",
            "export const Second = () => (\n  <aside>\n    <header\n      className=\"box-head\"\n    >\n      \
             Usage\n    </header>\n    <p className=\"box-body\">\n      Your plan this month\n    </p>\n  \
             </aside>\n);\n",
        )
        .commit();

    let declared = json!({ "duplicationMinimum": 10 });

    // Markup of the same shape whose texts differ is no copy (spec EXACT-1).
    assert_eq!(groups(&looking(&differing, declared.clone())), []);

    let first = looking(&same, declared.clone());
    let second = looking(&rewrapped, declared);

    assert_eq!(
        groups(&first),
        [("children", 2, vec![("src/a.tsx", 4, 5), ("src/b.tsx", 3, 4)])]
    );
    assert_eq!(
        groups(&second),
        [("children", 2, vec![("src/a.tsx", 4, 5), ("src/b.tsx", 3, 10)])]
    );
    // Re-indented and rewrapped, it is the same copy, with the same fingerprint (spec EXACT-1).
    assert_eq!(first["groups"][0]["fingerprint"], second["groups"][0]["fingerprint"]);
}

#[test]
fn a_duplicated_statement_reports_no_object_inside_it_and_an_accepted_one_hides_it_too() {
    let project = Project::new("pieces-inside-statements");
    let statement = "  const options = { retries: 3, timeout: 500, backoff: \"linear\", jitter: true };\n  \
                     return connect(options);\n";

    project
        .write(
            "src/a.ts",
            &format!("export function first() {{\n{statement}}}\nexport const other = {{ size: 1 }};\n"),
        )
        .write("src/b.ts", &format!("export function second() {{\n{statement}}}\n"))
        .commit();

    let document = looking(&project, json!({ "duplicationMinimum": 10 }));
    let fingerprint = document["groups"][0]["fingerprint"]
        .as_str()
        .expect("a fingerprint")
        .to_owned();

    // The object literal's properties lie inside the group of statements, so only that group is
    // reported (spec NEST-2).
    assert_eq!(
        groups(&document),
        [("statements", 2, vec![("src/a.ts", 2, 3), ("src/b.ts", 2, 3)])]
    );

    // An accepted group of statements still hides the group of pieces inside it (spec NEST-1, NEST-2).
    let accepting = json!({
        "duplicationMinimum": 10,
        "duplicationAccepted": [format!("{fingerprint}/2")],
    });

    assert_eq!(groups(&looking(&project, accepting.clone())), []);

    let hand_off = declaring(&project, accepting);
    let every = printed(&project.start("duplication", |binary| {
        binary.args(["--hand-off", &hand_off, "--all"]);
    }));

    assert_eq!(
        groups(&every),
        [("statements", 2, vec![("src/a.ts", 2, 3), ("src/b.ts", 2, 3)])]
    );
}

/// A method's body, the same in every copy: its statements are lines 3 to 5 of the object.
const LOAD: &str = "  load(items: number[]) {\n    const total = items.length;\n    if (total > 10) {\n      return \
                    total * 2;\n    }\n    return total;\n  },\n";

#[test]
fn a_duplicated_method_is_reported_as_its_body_and_a_longer_run_beside_it() {
    let alone = Project::new("pieces-method-alone");
    let longer = Project::new("pieces-method-longer");

    alone
        .write(
            "src/a.ts",
            &format!("export const first = {{\n{LOAD}  name: \"first\",\n}};\n"),
        )
        .write("src/b.ts", &format!("export const second = {{\n  id: 2,\n{LOAD}}};\n"))
        .commit();
    longer
        .write(
            "src/a.ts",
            &format!("export const first = {{\n{LOAD}  retries: 3,\n  timeout: 500,\n  name: \"first\",\n}};\n"),
        )
        .write(
            "src/b.ts",
            &format!("export const second = {{\n  id: 2,\n{LOAD}  retries: 3,\n  timeout: 500,\n}};\n"),
        )
        .commit();

    let declared = json!({ "duplicationMinimum": 10 });

    // A lone method whose whole body is a group of statements is reported once, as its body (spec
    // NEST-3).
    assert_eq!(
        groups(&looking(&alone, declared.clone())),
        [("statements", 3, vec![("src/a.ts", 3, 7), ("src/b.ts", 4, 8)])]
    );
    // A run of several properties holding the method is reported beside the body's group (spec NEST-3).
    assert_eq!(
        groups(&looking(&longer, declared)),
        [
            ("properties", 3, vec![("src/a.ts", 2, 10), ("src/b.ts", 3, 11)]),
            ("statements", 3, vec![("src/a.ts", 3, 7), ("src/b.ts", 4, 8)]),
        ]
    );
}

#[test]
fn a_project_of_statements_alone_keeps_its_groups_fingerprints_and_messages() {
    let project = Project::new("pieces-statements-alone");
    let body = "  const total = items.length;\n  if (total > 10) {\n    return total * 2;\n  }\n  return total;\n";

    project
        .write(
            "src/a.ts",
            &format!("export function first(items: number[]) {{\n{body}}}\n"),
        )
        .write(
            "src/b.ts",
            &format!("export function second(items: number[]) {{\n{body}}}\n"),
        )
        .commit();

    let document = looking(&project, json!({ "duplicationMinimum": 10 }));
    let hand_off = declaring(&project, json!({ "duplicationMinimum": 10 }));

    // The group, its fingerprint and its message are those found before groups of pieces were (spec
    // NEST-1, TELL-3); its entry gains its kind and length (spec TELL-2).
    assert_eq!(
        document["groups"],
        json!([{
            "accepted": false,
            "copies": [
                { "endLine": 6, "path": "src/a.ts", "startLine": 2 },
                { "endLine": 6, "path": "src/b.ts", "startLine": 2 },
            ],
            // The fingerprint the analyzer gave this group before this item.
            "fingerprint": "6ab566bb63a2aaa73ee7b6c0ce57423f",
            "kind": "statements",
            "length": 3,
            "lines": 5,
            "tokens": 20,
        }])
    );
    assert_eq!(
        results(&audited(&project, &["--hand-off", &hand_off])),
        [(
            "2 copies of a 5-line run (20 tokens): `src/a.ts` lines 2–6, `src/b.ts` lines 2–6.",
            None
        )]
    );
}

#[test]
fn a_run_of_statements_and_a_run_of_children_of_one_element_have_two_fingerprints() {
    let project = Project::new("pieces-two-fingerprints");
    let row = "<Row label=\"Total\" value={total} unit=\"items\" />";

    project
        .write(
            "src/a.tsx",
            &format!("export function a(total: number) {{\n  {row};\n}}\n"),
        )
        .write(
            "src/b.tsx",
            &format!("export function b(total: number) {{\n  {row};\n}}\n"),
        )
        .write(
            "src/c.tsx",
            &format!("export const C = ({{ total }}) => <div>\n  {row}\n</div>;\n"),
        )
        .write(
            "src/d.tsx",
            &format!("export const D = ({{ total }}) => <section>\n  {row}\n</section>;\n"),
        )
        .commit();

    let document = looking(&project, json!({ "duplicationMinimum": 5 }));

    // The element is a run of statements in two files and a run of children in two others: two kinds,
    // never the same, with two fingerprints (spec EXACT-2, TELL-3).
    assert_eq!(
        groups(&document),
        [
            ("statements", 1, vec![("src/a.tsx", 2, 2), ("src/b.tsx", 2, 2)]),
            ("children", 1, vec![("src/c.tsx", 2, 2), ("src/d.tsx", 2, 2)]),
        ]
    );
    assert_ne!(
        document["groups"][0]["fingerprint"],
        document["groups"][1]["fingerprint"]
    );
}

#[test]
fn a_test_s_arguments_are_no_pieces_but_a_hook_s_are() {
    let project = Project::new("pieces-tests");

    project
        .write(
            "src/panel.test.ts",
            r#"describe("panel", () => {
  beforeEach(() => {
    mount({ size: 3, theme: "dark", locale: "en", dense: true });
  });
  it.each([{ size: 3, theme: "dark", locale: "en", dense: true }])("opens %o", open);
});
describe("drawer", () => {
  beforeEach(() => {
    render({ size: 3, theme: "dark", locale: "en", dense: true });
  });
  check({ size: 3, theme: "dark", locale: "en", dense: true });
});
"#,
        )
        .write(
            "src/options.ts",
            r#"export const first = {
  size: 3,
  theme: "dark",
  opened: it("opens", () => {}),
  locale: "en",
  dense: true,
};
export const second = {
  size: 3,
  theme: "dark",
  opened: it("closes", () => {}),
  locale: "en",
  dense: true,
};
"#,
        )
        .commit();

    let found = looking(
        &project,
        json!({ "duplicationMinimum": 7, "duplicationTestCallees": ["it", "it.each()", "check"] }),
    );

    // The hooks' object literals are pieces; a test callee's arguments, its table among them, are not
    // looked at; a property that holds a test callee's call joins no run, so it splits the objects'
    // properties into two runs of two (spec PIECE-3).
    assert_eq!(
        groups(&found),
        [
            (
                "properties",
                2,
                vec![
                    ("src/options.ts", 2, 3),
                    ("src/options.ts", 9, 10),
                    ("src/panel.test.ts", 3, 3),
                    ("src/panel.test.ts", 9, 9),
                ]
            ),
            (
                "properties",
                2,
                vec![
                    ("src/options.ts", 5, 6),
                    ("src/options.ts", 12, 13),
                    ("src/panel.test.ts", 3, 3),
                    ("src/panel.test.ts", 9, 9),
                ]
            ),
            (
                "properties",
                4,
                vec![("src/panel.test.ts", 3, 3), ("src/panel.test.ts", 9, 9)]
            ),
        ]
    );
}

#[test]
fn a_comment_between_children_splits_their_run() {
    let project = Project::new("pieces-comment");

    project
        .write(
            "src/a.tsx",
            "export const A = () => (\n  <ul>\n    <li className=\"item\">Profile settings</li>\n    <li \
             className=\"item\">Billing details</li>\n    <li className=\"item\">Sign out now</li>\n  </ul>\n);\n",
        )
        .write(
            "src/b.tsx",
            "export const B = () => (\n  <ol>\n    <li className=\"item\">Profile settings</li>\n    {/* for later \
             */}\n    <li className=\"item\">Billing details</li>\n    <li className=\"item\">Sign out now</li>\n  \
             </ol>\n);\n",
        )
        .commit();

    // A container that holds only a comment is a child, so the run stops at it (spec Terms).
    assert_eq!(
        groups(&looking(&project, json!({ "duplicationMinimum": 15 }))),
        [("children", 2, vec![("src/a.tsx", 4, 5), ("src/b.tsx", 5, 6)])]
    );
}

#[test]
fn a_run_of_children_that_starts_and_ends_with_a_text_is_placed_on_the_text_s_lines() {
    let project = Project::new("pieces-jsx-text-ends");

    project
        .write(
            "src/a.tsx",
            "export const A = () => (\n  <div>\n    Saved automatically\n    <footer className=\"hint\">Last changed \
             today</footer>\n    Thanks for reading\n  </div>\n);\n",
        )
        .write(
            "src/b.tsx",
            "export const B = () => (\n  <section>\n    <h2>Other</h2>\n    Saved automatically\n    <footer \
             className=\"hint\">Last changed today</footer>\n    Thanks for reading\n  </section>\n);\n",
        )
        .commit();

    let document = looking(&project, json!({ "duplicationMinimum": 10 }));

    // A text child is placed on the lines it renders, not on the white space around it that reaches
    // the parent's tags (spec SAME-1; duplication spec DUP-2).
    assert_eq!(
        groups(&document),
        [("children", 3, vec![("src/a.tsx", 3, 5), ("src/b.tsx", 4, 6)])]
    );
    assert_eq!(document["groups"][0]["lines"], json!(3));
}

#[test]
fn an_import_and_data_generated_and_declaration_files_hold_no_piece() {
    let project = Project::new("pieces-files");
    let object = "export const settings = { retries: 3, timeout: 500, backoff: \"linear\", jitter: true };\n";

    project
        .write(
            "src/a.ts",
            "import { alpha, beta, gamma, delta, epsilon } from \"./names\";\nexport const a = alpha;\n",
        )
        .write(
            "src/b.ts",
            "import { alpha, beta, gamma, delta, epsilon } from \"./names\";\nexport const b = beta;\n",
        )
        .write("fixtures/one.ts", object)
        .write("src/gen.ts", object)
        .write("src/kept.ts", &object.replace("settings", "kept"))
        .write(
            "src/types.d.ts",
            "declare const settings: { retries: 3; timeout: 500; backoff: \"linear\"; jitter: true };\n",
        )
        .commit();

    // An import's specifiers are no pieces, and a data, generated or type declaration file holds no
    // copy (spec PIECE-3; duplication spec COPY-2, COPY-4).
    assert_eq!(
        groups(&looking(
            &project,
            json!({
                "duplicationMinimum": 5,
                "data": ["fixtures/**"],
                "generated": ["src/gen.ts"],
            })
        )),
        []
    );
}

#[test]
fn a_group_of_pieces_is_new_where_a_copy_is_pasted_or_removed_and_unchanged_otherwise() {
    let project = Project::new("pieces-base");

    for (path, first) in [
        ("src/kept-1.ts", "name: \"k1\""),
        ("src/kept-2.ts", "name: \"k2\""),
        ("src/removed-1.ts", "size: 1"),
        ("src/removed-2.ts", "size: 2"),
        ("src/removed-3.ts", "size: 3"),
        ("src/pasted-1.ts", "mode: 1"),
        ("src/pasted-2.ts", "mode: 2"),
    ] {
        let tail = match path {
            path if path.contains("kept") => "retries: 3,\n    timeout: 500,\n    backoff: \"linear\"",
            path if path.contains("removed") => "retries: 4,\n    timeout: 600,\n    backoff: \"steep\"",
            _ => "retries: 5,\n    timeout: 700,\n    backoff: \"flat\"",
        };

        project.write(
            path,
            &format!("export function make() {{\n  return {{\n    {first},\n    {tail},\n  }};\n}}\n"),
        );
    }

    project.commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project.git(&["rm", "--quiet", "src/removed-3.ts"]);
    project
        .write(
            "src/pasted-3.ts",
            "export function make() {\n  return {\n    mode: 3,\n    retries: 5,\n    timeout: 700,\n    backoff: \
             \"flat\",\n  };\n}\n",
        )
        .commit();

    let hand_off = declaring(&project, json!({ "duplicationMinimum": 10 }));
    let run = audited(&project, &["--hand-off", &hand_off, "--base", "main"]);

    // A group of pieces the base has with the same copies is unchanged; a copy pasted or removed makes
    // it new, and its message says what changed (spec TELL-5; duplication spec FRESH-1, FRESH-3).
    assert_eq!(
        results(&run),
        [
            (
                "2 copies of a run of 3 properties, 3 lines (11 tokens): `src/kept-1.ts` lines 4–6, \
                 `src/kept-2.ts` lines 4–6.",
                Some("unchanged")
            ),
            (
                "3 copies of a run of 3 properties, 3 lines (11 tokens): `src/pasted-1.ts` lines 4–6, \
                 `src/pasted-2.ts` lines 4–6, `src/pasted-3.ts` lines 4–6. New or changed since the base: \
                 `src/pasted-3.ts` lines 4–6.",
                Some("new")
            ),
            (
                "2 copies of a run of 3 properties, 3 lines (11 tokens): `src/removed-1.ts` lines 4–6, \
                 `src/removed-2.ts` lines 4–6. At the base this run had 3 copies.",
                Some("new")
            ),
        ]
    );
}

#[test]
fn a_group_of_pieces_is_new_where_a_copy_is_edited() {
    let project = Project::new("pieces-edited");
    let jitter = |name: &str, first: &str, on: &str| {
        settings(name, first).replace("\"linear\",", &format!("\"linear\",\n    jitter: {on},"))
    };

    project
        .write("src/edited-1.ts", &jitter("first", "label: 1", "true"))
        .write("src/edited-2.ts", &jitter("second", "level: 2", "true"))
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project
        .write("src/edited-2.ts", &jitter("second", "level: 2", "false"))
        .commit();

    let hand_off = declaring(&project, json!({ "duplicationMinimum": 10 }));
    let run = audited(&project, &["--hand-off", &hand_off, "--base", "main"]);

    // Editing the last property of one copy leaves a shorter run, a group the base lacks, so it is new,
    // and its message says what the base had (spec TELL-5; duplication spec FRESH-1, FRESH-3).
    assert_eq!(
        results(&run),
        [(
            "2 copies of a run of 3 properties, 3 lines (11 tokens): `src/edited-1.ts` lines 4–6, \
             `src/edited-2.ts` lines 4–6. The base reports no group of this run.",
            Some("new")
        )]
    );
}

#[test]
fn a_group_of_pieces_loses_its_copies_in_unreported_files() {
    let project = Project::new("pieces-unreported");

    project
        .write("src/a.ts", &settings("a", "name: \"a\""))
        .write("src/b.ts", &settings("b", "name: \"b\""))
        .write("scripts/c.ts", &settings("c", "name: \"c\""))
        .write(
            "src/d.ts",
            &settings("d", "name: \"d\"").replace("retries: 3", "retries: 9"),
        )
        .write(
            "scripts/e.ts",
            &settings("e", "name: \"e\"").replace("retries: 3", "retries: 9"),
        )
        .commit();

    let wide = looking(&project, json!({ "duplicationMinimum": 10 }));
    let three = wide["groups"][0]["fingerprint"]
        .as_str()
        .expect("a fingerprint")
        .to_owned();

    assert_eq!(
        groups(&wide),
        [
            (
                "properties",
                3,
                vec![("scripts/c.ts", 4, 6), ("src/a.ts", 4, 6), ("src/b.ts", 4, 6)]
            ),
            ("properties", 3, vec![("scripts/e.ts", 4, 6), ("src/d.ts", 4, 6)]),
        ]
    );

    let unreported = |accepted: Vec<String>| {
        looking(
            &project,
            json!({
                "duplicationMinimum": 10,
                "unreported": ["scripts/**"],
                "duplicationAccepted": accepted,
            }),
        )
    };
    let document = unreported(Vec::new());

    // The group of three loses its copy in the script; the group of two is left with one, and left
    // out, which the notice counts (inside statements spec NEST-1; ignoring spec DUPE-1, COUNT-4).
    assert_eq!(
        groups(&document),
        [("properties", 3, vec![("src/a.ts", 4, 6), ("src/b.ts", 4, 6)])]
    );
    assert_eq!(document["groups"][0]["fingerprint"], json!(three));
    assert_eq!(
        document["notices"]
            .as_array()
            .expect("a list of notices")
            .iter()
            .filter(|notice| notice["kind"] == json!("findings-unreported"))
            .map(|notice| notice["sentence"].clone())
            .collect::<Vec<Value>>(),
        [json!(
            "The `unreported` glob `scripts/**` that the project states for the stack `typescript` left out 1 \
             finding(s)."
        )]
    );

    // An entry naming its copies before the removal accepts it, and names no group it misses (ignoring
    // spec DUPE-1; duplication spec QUIET-2).
    let accepted = unreported(vec![format!("{three}/3")]);

    assert_eq!(groups(&accepted), []);
    assert!(
        !accepted["notices"]
            .as_array()
            .expect("a list of notices")
            .iter()
            .any(|notice| notice["kind"] == json!("accepted-group-not-found"))
    );
}

#[test]
fn gives_the_same_groups_of_pieces_whatever_a_checkout_s_line_endings() {
    let unix = Project::new("pieces-lf");
    let windows = Project::new("pieces-crlf");
    let text = format!(
        "{}{}",
        settings("first", "name: \"a\""),
        settings("second", "name: \"b\"")
    );

    unix.write("src/a.ts", &text).commit();
    windows.write("src/a.ts", &text.replace('\n', "\r\n")).commit();

    let lf = looking(&unix, json!({ "duplicationMinimum": 10 }));

    assert_eq!(
        groups(&lf),
        [("properties", 3, vec![("src/a.ts", 4, 6), ("src/a.ts", 12, 14)])]
    );
    // The fingerprint, the size and the lines are the same (duplication spec DUP-5).
    assert_eq!(
        lf["groups"],
        looking(&windows, json!({ "duplicationMinimum": 10 }))["groups"]
    );
}

#[test]
fn a_method_in_a_vue_block_is_reported_as_its_body_too() {
    let project = Project::new("pieces-vue");

    project
        .write(
            "src/a.ts",
            &format!("export const first = {{\n{LOAD}  name: \"first\",\n}};\n"),
        )
        .write(
            "src/Panel.vue",
            &format!(
                "<template>\n  <p>{{{{ second.name }}}}</p>\n</template>\n\n<script setup lang=\"ts\">\nconst second = \
                 {{\n  id: 2,\n{LOAD}}};\n</script>\n"
            ),
        )
        .commit();

    // A Vue block's pieces are placed in the file, so its method's body is the group of statements
    // there, and the method is not reported beside it (spec NEST-3; duplication spec COPY-4).
    assert_eq!(
        groups(&looking(&project, json!({ "duplicationMinimum": 10 }))),
        [("statements", 3, vec![("src/Panel.vue", 9, 13), ("src/a.ts", 3, 7)])]
    );
}
