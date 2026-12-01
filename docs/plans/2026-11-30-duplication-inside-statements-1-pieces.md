# Duplication inside statements: groups of pieces: implementation plan

**Goal:** the analyzer finds groups of copies of runs of an object literal's properties and of a JSX
element's children inside statements that differ, compares them exactly, chooses them beside the groups
of statements without changing any of those, and reports them with their kind.

**Architecture:** the reading in `src/forms.rs` keeps item lists beside statement lists, in the same
walk, each `List` marked with its `ListKind`; a piece's digest is its exact form's. The grouping in
`src/duplication.rs` runs its suffix-array pass once per kind, so the pass over statements sees exactly
the lists it sees today. The groups of statements are chosen as today; the groups of pieces are then
chosen in the spec's five steps, against the chosen groups of statements. A group carries its kind and
length into the message, the command's document and the SARIF property bag.

**Spec:** docs/specs/2026-11-29-duplication-inside-statements-design.md

**Implements:** PIECE-1 to PIECE-4, EXACT-1 to EXACT-3, BIG-1, BIG-2, NEST-1 to NEST-3, TELL-1 to TELL-6, TRY-1, TRY-2

## Global constraints

- An item list is an object literal's properties (spread properties, getters, setters and methods
  among them) or a JSX element's or fragment's children; a JSX text of white space only is no child, and
  an expression container that holds only a comment is one (Terms).
- Nothing inside an import, and nothing inside a call to a test callee (its arguments and its callee
  chain's arguments, at any depth), is looked at for pieces; a piece that holds a test callee's call
  joins no run (PIECE-3). Pieces are read in the one parse (PIECE-4).
- Pieces are compared exactly, whatever `duplicationIgnore` says; kinds never match each other; copies
  never overlap (EXACT-1 to EXACT-3).
- A run of properties counts each comma between two of its pieces, and not the one after its last
  (BIG-1). The minimums are `duplicationMinimum`, `duplicationMinimumLines` and `duplicationCopies`, as
  for statements (BIG-2).
- No group of statements changes: not its copies, its size, its fingerprint or its message (NEST-1,
  TELL-1, TELL-3).
- The message reads "2 copies of a run of 2 properties, 8 lines (46 tokens): …", "of a run of 3 JSX
  children", "of one property", "of one JSX child" (TELL-1). The property bag and the command's groups
  gain `kind` (`statements`, `properties` or `children`) and `length` (TELL-2, TELL-4).
- The interface version stays 1 (TELL-6). Fixtures are made-up projects, copying nothing from fallow or
  the comparison's repositories (TRY-2).

## The decisions this plan makes

1. **Two plans.** This plan builds and tests the change. A second plan, stacked on this one's branch
   and written once this one is approved, carries the sample run again and what is owed to yakshaver
   (SAMPLE-1 to SAMPLE-5, DEBT-1): it runs this plan's binary on the comparison's pinned roots.
2. **The reading keeps both kinds of list in one `Vec<List>`.** `List` gains `kind: ListKind`
   (`Statements`, `Properties`, `Children`, statements by default), and `Item` gains `body`: where a
   piece's value is a function with a body of statements, the first byte of its first statement and the
   byte after its last. A piece's `digest` is set to its `exact` digest, so nothing downstream needs to
   know pieces are compared exactly. `forms::append` carries the kind and moves `body` with the Vue
   block's offset.
3. **An item list is opened by overriding `visit_object_property_kinds` and `visit_jsx_children`.** An
   empty object, and children that are all white-space text, open no list. A `testing` flag, set while
   the walk is inside a test callee's call (its callee and its arguments), opens none either. The
   existing `open` stack marks every statement and piece around a test callee's call as joining no run.
4. **One `Text` per kind.** `Text::of(files, kind)` takes only the lists of that kind, so the pass over
   statements builds the very sequence it builds today: NEST-1 holds by construction. Properties and
   children are two passes, so they never share a run (EXACT-2).
5. **Choosing.** The removal of copies in unreported files becomes `Unreported::removed`, shared by both
   kinds, which also collects the entries a group can be accepted by and the groups left out. The
   groups of statements are `kept(removed(widest(found)))`, as today. The groups of pieces are
   `widest` over both kinds (step 1), `removed` (step 2), filtered against the chosen groups of
   statements by `inside` (NEST-2) or `bodied` (NEST-3) (step 3), and `kept` (step 4). Acceptance then
   marks both, by the entry before or after the removal (step 5). `outermost` takes a slice of
   references so both `widest` and `kept` can call it.
6. **NEST-3 compares bytes.** A group of one piece is hidden behind a chosen group of statements when
   each of its copies has a `body` equal, path and both bytes, to a distinct copy of that group, and the
   group of statements has at least as many copies. `Place` gains `body`, set only for a run of one
   piece.
7. **The fingerprint's kind word.** A group of pieces is fingerprinted from the word of its kind, then
   one exact digest per piece, through `findings::fingerprint`, which writes each part after its length.
   A digest's part is always 32 hex digits and the word never is, so no group of pieces can share a
   fingerprint with a group of statements, whose parts stay as they are.
8. **The commas** are counted in `duplication::tokens`, which takes the kind: a run of properties adds
   its length less one. The reading's per-item count is unchanged.
9. **The message** says "1 line" for a run of one line and "N lines" otherwise.
10. **The tests go in `tests/pieces.rs`,** with a `[[test]]` entry, named without a dot as the
    `rust-test-file-names` rule asks. The project of statements alone pins the fingerprint the
    analyzer gave its group before this item, `6ab566bb63a2aaa73ee7b6c0ce57423f`, read from the
    analyzer built at this branch's start.

## Review focus

- **A group of statements that changes.** Decision 4 keeps the pass over statements the same; the
  project of statements alone pins a fingerprint from before this item, and every existing duplication
  test runs unchanged but for the property bag's two new names.
- **Pieces in a Vue block.** `forms::append` must move `body` by the block's offset, or NEST-3 never
  matches there; the Vue fixture of Task 1 pins it.
- **A test's table.** `it.each([...])(...)` puts the table in the callee chain's arguments; the `testing`
  flag covers both the callee and the arguments. The test fixture of Task 1 pins a table and a property
  that holds a test.
- **Cost.** Every item list at every depth now joins a suffix array of its own kind. Nothing here
  measures it; the second plan's SAMPLE-4 does.

### Task 1: Groups of pieces, found, chosen and reported

**Implements:** PIECE-1 to PIECE-4, EXACT-1 to EXACT-3, BIG-1, BIG-2, NEST-1 to NEST-3, TELL-1 to TELL-6, TRY-1, TRY-2

**Test:** `cargo test --release --locked --test pieces --test audit`

**Files:**
- Create: `tests/pieces.rs`
- Modify: `Cargo.toml`, `tests/audit.test.rs`, `src/forms.rs`, `src/duplication.rs`, `src/audit.rs`

**Interfaces:**
- Consumes: `forms::lists` and `forms::append` (the reading); `duplication::groups`, `Group`, `Place`
  (the grouping); `findings::fingerprint`; `audit`'s result writer.
- Produces: `forms::ListKind` with `word`, `one` and `many`; `List::kind`; `Item::body`;
  `Group::kind` and `Group::length`; `Place::body`; the command's and the property bag's `kind` and
  `length`. `inherit` reads `duplication::groups` as before, so groups of pieces are compared with the
  base's without a change there (TELL-5).

- [ ] **Step 1: Write the failing tests**

```toml edit path=Cargo.toml
<<<<<<< find
name = "duplication"
path = "tests/duplication.test.rs"

[dependencies]
# Parse scripts into syntax trees, walk them, and tie each reference to the binding it names
# (`oxc_semantic`, spec USE-1); released together, so pinned together (spec AN-2, DEP-3).
=======
name = "duplication"
path = "tests/duplication.test.rs"

[[test]]
name = "pieces"
path = "tests/pieces.rs"

[dependencies]
# Parse scripts into syntax trees, walk them, and tie each reference to the binding it names
# (`oxc_semantic`, spec USE-1); released together, so pinned together (spec AN-2, DEP-3).
>>>>>>> replace
```

```rust path=tests/pieces.rs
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
```

```rust edit path=tests/audit.test.rs
<<<<<<< find
             `src/c.ts` lines 2–6."
        )
    );
    // Its property bag holds its size and its copies in the order of its locations (duplication spec
    // DUP-3).
    assert_eq!(
        result["properties"]["duplication"],
        json!({
=======
             `src/c.ts` lines 2–6."
        )
    );
    // Its property bag holds its size, its copies in the order of its locations, and the kind and length
    // of its runs (duplication spec DUP-3; inside statements spec TELL-2).
    assert_eq!(
        result["properties"]["duplication"],
        json!({
>>>>>>> replace
<<<<<<< find
                { "endLine": 6, "path": "src/b.ts", "startLine": 2 },
                { "endLine": 6, "path": "src/c.ts", "startLine": 2 },
            ],
            "lines": 5,
            "tokens": 20,
        })
=======
                { "endLine": 6, "path": "src/b.ts", "startLine": 2 },
                { "endLine": 6, "path": "src/c.ts", "startLine": 2 },
            ],
            "kind": "statements",
            "length": 3,
            "lines": 5,
            "tokens": 20,
        })
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```
cargo test --release --locked --test pieces --test audit
```

Expected: FAIL: the command's groups have no `kind`, no group of pieces is found, and the property bag
lacks `kind` and `length`.

- [ ] **Step 3: Keep the item lists in the reading**

```rust edit path=src/forms.rs
<<<<<<< find
//! The statements duplication compares, read in the parse that finds a script's imports: each statement
//! list, and for each of its statements the digest of its form, its size, its place, and whether it can
//! join a run (duplication spec COPY-1, COPY-2, COPY-5, SAME-1, SAME-2, SIZE-1, DUP-5).
//!
//! A statement's form is written as the walk meets its syntax tree: the name of each node, and each
//! value that makes two nodes of one kind differ. Formatting, comments and quotes are not in the tree,
//! and parentheses that change nothing are passed over, so they leave the form as it is. What the lens
//! loosens is written as a placeholder. Where it loosens anything, the exact form, with nothing
//! loosened, is written beside it (duplication spec FRESH-1).

use std::collections::BTreeSet;
use std::fmt;
=======
//! The statements and pieces duplication compares, read in the parse that finds a script's imports: each
//! statement list and each item list, an object literal's properties or a JSX element's children, and
//! for each of their statements or pieces the digest of its form, its size, its place, and whether it
//! can join a run (duplication spec COPY-1, COPY-2, COPY-5, SAME-1, SAME-2, SIZE-1, DUP-5; inside
//! statements spec PIECE-1 to PIECE-4, EXACT-1).
//!
//! A statement's or a piece's form is written as the walk meets its syntax tree: the name of each node,
//! and each value that makes two nodes of one kind differ. Formatting, comments and quotes are not in
//! the tree, and parentheses that change nothing are passed over, so they leave the form as it is. What
//! the lens loosens is written as a placeholder. Where it loosens anything, the exact form, with nothing
//! loosened, is written beside it (duplication spec FRESH-1). A piece is compared by its exact form
//! only: the lens loosens statements alone (inside statements spec EXACT-1).

use std::collections::BTreeSet;
use std::fmt;
>>>>>>> replace
<<<<<<< find
use oxc_allocator::Vec as ArenaVec;
use oxc_ast::AstKind;
use oxc_ast::ast::{
    Argument, ArrowFunctionExpression, BindingPattern, CallExpression, ClassElement, JSXAttributeValue, Program,
    PropertyKey, Statement, TemplateElement,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::{Kind, Token};
=======
use oxc_allocator::Vec as ArenaVec;
use oxc_ast::AstKind;
use oxc_ast::ast::{
    Argument, ArrowFunctionBody, ArrowFunctionExpression, BindingPattern, CallExpression, ClassElement, Expression,
    JSXAttributeValue, JSXChild, ObjectPropertyKind, Program, PropertyKey, Statement, TemplateElement,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::{Kind, Token};
>>>>>>> replace
<<<<<<< find
/// What ends a node in a form.
const CLOSE: u8 = b')';

/// One statement list: a file's top level, a block's body, a `switch` case's statements or a class's
/// body (spec COPY-1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct List {
    /// Its statements, in source order.
    pub items: Vec<Item>,
}

=======
/// What ends a node in a form.
const CLOSE: u8 = b')';

/// Which list a run comes from, which is the kind of its group (inside statements spec EXACT-2, TELL-2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum ListKind {
    /// A statement list: a file's top level, a block's body, a `switch` case's statements or a class's
    /// body (spec COPY-1).
    #[default]
    Statements,
    /// An object literal's properties (inside statements spec PIECE-1).
    Properties,
    /// A JSX element's or fragment's children, but for a JSX text of white space only.
    Children,
}

impl ListKind {
    /// The word the property bag and the command give it (inside statements spec TELL-2).
    pub const fn word(self) -> &'static str {
        match self {
            Self::Statements => "statements",
            Self::Properties => "properties",
            Self::Children => "children",
        }
    }

    /// What a message calls one of its items (inside statements spec TELL-1).
    pub const fn one(self) -> &'static str {
        match self {
            Self::Statements => "statement",
            Self::Properties => "property",
            Self::Children => "JSX child",
        }
    }

    /// What a message calls more than one.
    pub const fn many(self) -> &'static str {
        match self {
            Self::Statements => "statements",
            Self::Properties => "properties",
            Self::Children => "JSX children",
        }
    }
}

/// One statement list or one item list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct List {
    /// Which list it is.
    pub kind: ListKind,
    /// Its statements or pieces, in source order.
    pub items: Vec<Item>,
}

>>>>>>> replace
<<<<<<< find
    pub count: u64,
}

/// One statement of a list, or one member of a class's body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    /// The first bytes of the SHA-256 digest of its form, with what the lens loosens as placeholders
    /// (spec SAME-1, SAME-2).
    pub digest: [u8; DIGEST],
    /// The same of its exact form, with nothing loosened; its digest where the lens loosens nothing
    /// (spec FRESH-1).
    pub exact: [u8; DIGEST],
    /// Whether it can join a run: an import cannot, nor a statement that holds a test callee's call
    /// (spec COPY-2, COPY-3).
    pub joins: bool,
    /// How many tokens it holds, as its tree written out in the fixed form counts them (spec SIZE-1).
    pub tokens: u64,
=======
    pub count: u64,
}

/// One statement of a list, one member of a class's body, or one piece of an item list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    /// The first bytes of the SHA-256 digest of its form, with what the lens loosens as placeholders
    /// (spec SAME-1, SAME-2); for a piece, its exact form's (inside statements spec EXACT-1).
    pub digest: [u8; DIGEST],
    /// The same of its exact form, with nothing loosened; its digest where the lens loosens nothing
    /// (spec FRESH-1).
    pub exact: [u8; DIGEST],
    /// Whether it can join a run: an import cannot, nor a statement or a piece that holds a test
    /// callee's call (spec COPY-2, COPY-3; inside statements spec PIECE-3).
    pub joins: bool,
    /// How many tokens it holds, as its tree written out in the fixed form counts them (spec SIZE-1).
    pub tokens: u64,
>>>>>>> replace
<<<<<<< find
    pub line: usize,
    /// The line it ends on.
    pub end_line: usize,
}

/// The statement lists of a parsed program, in the order the walk meets them, each statement read
/// through the lens, with its size counted on the program's tokens (spec COPY-5).
pub fn lists(program: &Program<'_>, tokens: &[Token], text: &str, lines: &Lines<'_>, lens: &Lens) -> Vec<List> {
    let mut former = Former {
        lens,
=======
    pub line: usize,
    /// The line it ends on.
    pub end_line: usize,
    /// Where a piece's value is a function with a body of statements, the first byte of its first
    /// statement and the byte after its last (inside statements spec NEST-3).
    pub body: Option<(u32, u32)>,
}

/// The statement lists and item lists of a parsed program, in the order the walk meets them, each
/// statement read through the lens and each piece exactly, with its size counted on the program's
/// tokens (spec COPY-5; inside statements spec PIECE-4, EXACT-1).
pub fn lists(program: &Program<'_>, tokens: &[Token], text: &str, lines: &Lines<'_>, lens: &Lens) -> Vec<List> {
    let mut former = Former {
        lens,
>>>>>>> replace
<<<<<<< find
        lists: Vec::new(),
        open: Vec::new(),
        chained: false,
        attribute: false,
        keys: Vec::new(),
        dropped: Dropped::default(),
=======
        lists: Vec::new(),
        open: Vec::new(),
        chained: false,
        testing: false,
        attribute: false,
        keys: Vec::new(),
        dropped: Dropped::default(),
>>>>>>> replace
<<<<<<< find
    former
        .lists
        .iter()
        .map(|raws| List {
            items: raws
                .iter()
                .map(|raw| counted.item(raw, &former.stream, former.exact.as_deref(), lines))
                .collect(),
        })
        .collect()
=======
    former
        .lists
        .iter()
        .map(|(kind, raws)| List {
            kind: *kind,
            items: raws
                .iter()
                .map(|raw| {
                    let item = counted.item(raw, &former.stream, former.exact.as_deref(), lines);

                    // A piece is the same as another only exactly (inside statements spec EXACT-1).
                    if *kind == ListKind::Statements {
                        item
                    } else {
                        Item {
                            digest: item.exact,
                            ..item
                        }
                    }
                })
                .collect(),
        })
        .collect()
>>>>>>> replace
<<<<<<< find
pub fn append(lists: &mut Vec<List>, block: Vec<List>, above: usize, offset: u32) {
    lists.extend(block.into_iter().map(|list| {
        List {
            items: list
                .items
                .into_iter()
=======
pub fn append(lists: &mut Vec<List>, block: Vec<List>, above: usize, offset: u32) {
    lists.extend(block.into_iter().map(|list| {
        List {
            kind: list.kind,
            items: list
                .items
                .into_iter()
>>>>>>> replace
<<<<<<< find
                    end: item.end + offset,
                    line: item.line + above,
                    end_line: item.end_line + above,
                    ..item
                })
                .collect(),
=======
                    end: item.end + offset,
                    line: item.line + above,
                    end_line: item.end_line + above,
                    body: item.body.map(|(start, end)| (start + offset, end + offset)),
                    ..item
                })
                .collect(),
>>>>>>> replace
<<<<<<< find
        || element.value.raw.as_str().to_owned(),
        |cooked| cooked.display().to_string(),
    ))
}

/// Whether a node with a property key has its key computed; none for a node with no property key.
=======
        || element.value.raw.as_str().to_owned(),
        |cooked| cooked.display().to_string(),
    ))
}

/// Where a piece's value is a function with a body of statements, the first byte of its first statement
/// and the byte after its last; none for any other value, or a body with no statement (inside
/// statements spec NEST-3).
fn body(value: &Expression<'_>) -> Option<(u32, u32)> {
    let statements = match value.without_parentheses() {
        Expression::FunctionExpression(function) => &function.body.as_ref()?.statements,
        Expression::ArrowFunctionExpression(arrow) => match &arrow.body {
            ArrowFunctionBody::FunctionBody(body) => &body.statements,
            _ => return None,
        },
        _ => return None,
    };

    Some((statements.first()?.span().start, statements.last()?.span().end))
}

/// Whether a node with a property key has its key computed; none for a node with no property key.
>>>>>>> replace
<<<<<<< find
    kept
}

/// One statement as the walk found it.
struct Raw {
    /// Where its form starts in the stream.
    from: usize,
=======
    kept
}

/// One statement or piece as the walk found it.
struct Raw {
    /// Where its form starts in the stream.
    from: usize,
>>>>>>> replace
<<<<<<< find
    span: Span,
    /// Whether it can join a run.
    joins: bool,
}

/// Walks a program, writing the form of everything in it to one stream and noting where each
/// statement's form is.
struct Former<'l> {
    /// What to loosen.
    lens: &'l Lens,
=======
    span: Span,
    /// Whether it can join a run.
    joins: bool,
    /// Where a piece's function body is.
    body: Option<(u32, u32)>,
}

/// Walks a program, writing the form of everything in it to one stream and noting where each
/// statement's and each piece's form is.
struct Former<'l> {
    /// What to loosen.
    lens: &'l Lens,
>>>>>>> replace
<<<<<<< find
    stream: Vec<u8>,
    /// The exact forms, end to end, where the lens loosens anything.
    exact: Option<Vec<u8>>,
    /// Each list's statements, in the order the walk met the lists.
    lists: Vec<Vec<Raw>>,
    /// The statements the walk is inside, by their list and their place in it.
    open: Vec<(usize, usize)>,
    /// Whether the walk is in the callee chain of a test callee's call, where each call is part of the
    /// test's (spec COPY-3).
    chained: bool,
    /// Whether the walk is at a JSX attribute's string value.
    attribute: bool,
    /// Whether each node with a property key the walk is inside has its key computed, the innermost
=======
    stream: Vec<u8>,
    /// The exact forms, end to end, where the lens loosens anything.
    exact: Option<Vec<u8>>,
    /// Each list, by its kind, with its statements or pieces, in the order the walk met the lists.
    lists: Vec<(ListKind, Vec<Raw>)>,
    /// The statements and pieces the walk is inside, by their list and their place in it.
    open: Vec<(usize, usize)>,
    /// Whether the walk is in the callee chain of a test callee's call, where each call is part of the
    /// test's (spec COPY-3).
    chained: bool,
    /// Whether the walk is inside a test callee's call, where no item list is looked at (inside
    /// statements spec PIECE-3).
    testing: bool,
    /// Whether the walk is at a JSX attribute's string value.
    attribute: bool,
    /// Whether each node with a property key the walk is inside has its key computed, the innermost
>>>>>>> replace
<<<<<<< find
}

impl Former<'_> {
    /// Walks one statement of a list, noting where its form starts and ends in the stream.
    fn item(&mut self, list: usize, span: Span, joins: bool, walk: impl FnOnce(&mut Self)) {
        let index = self.lists[list].len();
        let exact = self.exact.as_ref().map_or(0, Vec::len);

        self.lists[list].push(Raw {
            from: self.stream.len(),
            to: self.stream.len(),
            exact_from: exact,
            exact_to: exact,
            span,
            joins,
        });
        self.open.push((list, index));
        walk(self);
        self.open.pop();
        self.lists[list][index].to = self.stream.len();
        self.lists[list][index].exact_to = self.exact.as_ref().map_or(0, Vec::len);
    }

    /// Writes a piece of both forms: its tag, then its bytes after their length.
=======
}

impl Former<'_> {
    /// Starts a list of the kind given, and gives its place.
    fn list(&mut self, kind: ListKind) -> usize {
        self.lists.push((kind, Vec::new()));
        self.lists.len() - 1
    }

    /// Walks one statement or piece of a list, noting where its form starts and ends in the stream.
    fn item(&mut self, list: usize, span: Span, joins: bool, body: Option<(u32, u32)>, walk: impl FnOnce(&mut Self)) {
        let index = self.lists[list].1.len();
        let exact = self.exact.as_ref().map_or(0, Vec::len);

        self.lists[list].1.push(Raw {
            from: self.stream.len(),
            to: self.stream.len(),
            exact_from: exact,
            exact_to: exact,
            span,
            joins,
            body,
        });
        self.open.push((list, index));
        walk(self);
        self.open.pop();
        self.lists[list].1[index].to = self.stream.len();
        self.lists[list].1[index].exact_to = self.exact.as_ref().map_or(0, Vec::len);
    }

    /// Writes a piece of both forms: its tag, then its bytes after their length.
>>>>>>> replace
<<<<<<< find
    }

    fn visit_statements(&mut self, statements: &ArenaVec<'a, Statement<'a>>) {
        let list = self.lists.len();

        self.lists.push(Vec::new());

        for statement in statements {
            // An import never joins a run (spec COPY-2).
=======
    }

    fn visit_statements(&mut self, statements: &ArenaVec<'a, Statement<'a>>) {
        let list = self.list(ListKind::Statements);

        for statement in statements {
            // An import never joins a run (spec COPY-2).
>>>>>>> replace
<<<<<<< find
                    | Statement::TSImportEqualsDeclaration(_)
            );

            self.item(list, statement.span(), joins, |former| {
                former.visit_statement(statement);
            });
        }
    }

    fn visit_class_elements(&mut self, elements: &ArenaVec<'a, ClassElement<'a>>) {
        let list = self.lists.len();

        self.lists.push(Vec::new());

        for element in elements {
            self.item(list, element.span(), true, |former| {
                former.visit_class_element(element);
            });
        }
    }

=======
                    | Statement::TSImportEqualsDeclaration(_)
            );

            self.item(list, statement.span(), joins, None, |former| {
                former.visit_statement(statement);
            });
        }
    }

    fn visit_class_elements(&mut self, elements: &ArenaVec<'a, ClassElement<'a>>) {
        let list = self.list(ListKind::Statements);

        for element in elements {
            self.item(list, element.span(), true, None, |former| {
                former.visit_class_element(element);
            });
        }
    }

    fn visit_object_property_kinds(&mut self, properties: &ArenaVec<'a, ObjectPropertyKind<'a>>) {
        // Nothing inside a test callee's call is looked at for pieces (inside statements spec PIECE-3).
        if self.testing || properties.is_empty() {
            walk::walk_object_property_kinds(self, properties);

            return;
        }

        let list = self.list(ListKind::Properties);

        for property in properties {
            let body = match property {
                ObjectPropertyKind::ObjectProperty(property) => body(&property.value),
                ObjectPropertyKind::SpreadProperty(_) => None,
            };

            self.item(list, property.span(), true, body, |former| {
                former.visit_object_property_kind(property);
            });
        }
    }

    fn visit_jsx_children(&mut self, children: &ArenaVec<'a, JSXChild<'a>>) {
        if self.testing {
            walk::walk_jsx_children(self, children);

            return;
        }

        // A JSX text of white space only is no child (spec SAME-1).
        let blank =
            |child: &JSXChild<'a>| matches!(child, JSXChild::Text(text) if rendered(text.value.as_str()).is_empty());

        if children.iter().all(blank) {
            walk::walk_jsx_children(self, children);

            return;
        }

        let list = self.list(ListKind::Children);

        for child in children {
            if blank(child) {
                self.visit_jsx_child(child);

                continue;
            }

            let body = match child {
                JSXChild::ExpressionContainer(container) => container.expression.as_expression().and_then(body),
                _ => None,
            };

            self.item(list, child.span(), true, body, |former| former.visit_jsx_child(child));
        }
    }

>>>>>>> replace
<<<<<<< find
            return;
        }

        // A statement that holds a test callee's call joins no run (spec COPY-3).
        if !self.chained {
            for &(list, index) in &self.open {
                self.lists[list][index].joins = false;
            }
        }

        let kind = AstKind::CallExpression(self.alloc(call));
        let chained = self.chained;

        self.enter_node(kind);
        self.chained = true;
        self.visit_expression(&call.callee);
        self.chained = false;
=======
            return;
        }

        // A statement or a piece that holds a test callee's call joins no run (spec COPY-3; inside
        // statements spec PIECE-3).
        if !self.chained {
            for &(list, index) in &self.open {
                self.lists[list].1[index].joins = false;
            }
        }

        let kind = AstKind::CallExpression(self.alloc(call));
        let chained = self.chained;
        let testing = self.testing;

        self.enter_node(kind);
        self.testing = true;
        self.chained = true;
        self.visit_expression(&call.callee);
        self.chained = false;
>>>>>>> replace
<<<<<<< find
        }

        self.chained = chained;
        self.leave_node(kind);
    }

=======
        }

        self.chained = chained;
        self.testing = testing;
        self.leave_node(kind);
    }

>>>>>>> replace
<<<<<<< find
        }
    }

    /// One statement, with its digests, its size and its place.
    fn item(&self, raw: &Raw, stream: &[u8], exact: Option<&[u8]>, lines: &Lines<'_>) -> Item {
        let first = self.starts.partition_point(|start| *start < raw.span.start);
        let after = self.starts.partition_point(|start| *start < raw.span.end);
=======
        }
    }

    /// One statement or piece, with its digests, its size and its place.
    fn item(&self, raw: &Raw, stream: &[u8], exact: Option<&[u8]>, lines: &Lines<'_>) -> Item {
        let first = self.starts.partition_point(|start| *start < raw.span.start);
        let after = self.starts.partition_point(|start| *start < raw.span.end);
>>>>>>> replace
<<<<<<< find
            end: raw.span.end,
            line: lines.at(raw.span.start),
            end_line: lines.at(raw.span.end.saturating_sub(1)),
        }
    }
}
=======
            end: raw.span.end,
            line: lines.at(raw.span.start),
            end_line: lines.at(raw.span.end.saturating_sub(1)),
            body: raw.body,
        }
    }
}
>>>>>>> replace
```

- [ ] **Step 4: Group, choose and describe the pieces**

```rust edit path=src/duplication.rs
<<<<<<< find
//! The `duplication` command, and the groups of copies a reading holds, which `audit` reports too:
//! the settings the declarations give, the runs of statements that repeat, the groups they make with
//! their sizes and fingerprints, the groups a person accepted, the message of a group's finding, and the
//! document the command prints (duplication spec SAME-3, SAME-4, SIZE-1, SIZE-2, TUNE-1 to TUNE-7,
//! DUP-2, DUP-4, QUIET-1 to QUIET-4, SHOW-1 to SHOW-5); and each group's copies in unreported files
//! removed (ignoring spec DUPE-1).

use std::collections::{BTreeSet, HashMap};
use std::path::Path;
=======
//! The `duplication` command, and the groups of copies a reading holds, which `audit` reports too:
//! the settings the declarations give, the runs of statements and the runs of pieces that repeat, the
//! groups they make with their kinds, sizes and fingerprints, the groups a person accepted, the message
//! of a group's finding, and the document the command prints (duplication spec SAME-3, SAME-4, SIZE-1,
//! SIZE-2, TUNE-1 to TUNE-7, DUP-2, DUP-4, QUIET-1 to QUIET-4, SHOW-1 to SHOW-5); each group's copies
//! in unreported files removed (ignoring spec DUPE-1); and how groups of pieces are chosen beside the
//! groups of statements, which they never change (inside statements spec EXACT-2, EXACT-3, BIG-1,
//! BIG-2, NEST-1 to NEST-3, TELL-1 to TELL-4).
//!
//! A copy is a run of statements or a run of pieces of one item list; `duplicationIgnore` loosens runs
//! of statements only (inside statements spec EXACT-1).

use std::collections::{BTreeSet, HashMap};
use std::path::Path;
>>>>>>> replace
<<<<<<< find
use crate::declarations::WORDS;
use crate::files::{self, Kind};
use crate::findings::{self, Rule};
use crate::forms::{DIGEST, Item, List};
use crate::hand_off::{HandOff, Stack};
use crate::notice::{self, Notice};
use crate::reading::{self, Reading, Start};
=======
use crate::declarations::WORDS;
use crate::files::{self, Kind};
use crate::findings::{self, Rule};
use crate::forms::{DIGEST, Item, List, ListKind};
use crate::hand_off::{HandOff, Stack};
use crate::notice::{self, Notice};
use crate::reading::{self, Reading, Start};
>>>>>>> replace
<<<<<<< find
        .collect()
}

/// One copy of a group: a run of statements of one list of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The file, by its path from the root.
=======
        .collect()
}

/// One copy of a group: a run of statements or of pieces of one list of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The file, by its path from the root.
>>>>>>> replace
<<<<<<< find
    pub tokens: u64,
    /// Its lines (spec SIZE-1).
    pub lines: u64,
}

/// One group of copies (spec SAME-1 to SAME-4, SIZE-1).
=======
    pub tokens: u64,
    /// Its lines (spec SIZE-1).
    pub lines: u64,
    /// Where its run is one piece whose value is a function with a body of statements, the first byte
    /// of that body's first statement and the byte after its last (inside statements spec NEST-3).
    pub body: Option<(u32, u32)>,
}

/// One group of copies (spec SAME-1 to SAME-4, SIZE-1).
>>>>>>> replace
<<<<<<< find
pub struct Group {
    /// The fingerprint `audit` gives, or would give, its finding (spec DUP-4).
    pub fingerprint: String,
    /// Its tokens: the fewest of any of its copies.
    pub tokens: u64,
    /// Its lines: the fewest of any of its copies.
=======
pub struct Group {
    /// The fingerprint `audit` gives, or would give, its finding (spec DUP-4).
    pub fingerprint: String,
    /// The list its runs come from (inside statements spec TELL-2).
    pub kind: ListKind,
    /// The statements or pieces in each of its runs.
    pub length: usize,
    /// Its tokens: the fewest of any of its copies.
    pub tokens: u64,
    /// Its lines: the fewest of any of its copies.
>>>>>>> replace
<<<<<<< find
/// after, with a notice for each entry no group matches; none where no `duplicationMinimum` is
/// declared. A file declared data or generated, and a type declaration file, holds no copy (spec
/// COPY-4, SAME-3, SAME-4, SIZE-2, QUIET-1, QUIET-2; ignoring spec DUPE-1).
pub fn groups(reading: &Reading) -> Grouped {
    let settings = &reading.duplication;
    let Some(minimum) = settings.minimum_tokens else {
=======
/// after, with a notice for each entry no group matches; none where no `duplicationMinimum` is
/// declared. A file declared data or generated, and a type declaration file, holds no copy (spec
/// COPY-4, SAME-3, SAME-4, SIZE-2, QUIET-1, QUIET-2; ignoring spec DUPE-1).
///
/// The groups of statements are chosen as though no piece existed. The groups of pieces are then
/// chosen in turn: made as large as they go and hidden behind one another, their copies in unreported
/// files removed, hidden behind the chosen groups of statements, hidden behind one another again, and
/// marked accepted as a group of statements is (inside statements spec NEST-1 to NEST-3).
pub fn groups(reading: &Reading) -> Grouped {
    let settings = &reading.duplication;
    let Some(minimum) = settings.minimum_tokens else {
>>>>>>> replace
<<<<<<< find
                .map(|read| (file.path.as_str(), read.lists.as_slice()))
        })
        .collect();
    let text = Text::of(files);
    let found: Vec<Group> = text
        .repeats()
        .into_iter()
        .filter_map(|(length, at)| text.group(length, at, settings, minimum))
        .collect();
    let accepted: BTreeSet<&str> = settings
        .accepted
        .iter()
        .map(|accepted| accepted.entry.as_str())
        .collect();
    // Every entry a group can be accepted by: its own as it was found, and as it is once its copies in
    // unreported files are removed.
    let mut entries: BTreeSet<String> = BTreeSet::new();
    let mut left = Vec::new();
    let mut reduced = Vec::new();
    let mut found_as = Vec::new();

    for group in widest(found) {
        let before = accepting(&group);
        let (kept, lost): (Vec<Place>, Vec<Place>) = group
            .copies
            .iter()
            .cloned()
            .partition(|copy| !reading.marks.unreported.contains(&copy.path));

        if u64::try_from(kept.len()).unwrap_or(u64::MAX) < settings.copies {
            // A group left with too few copies is left out, and counted where nobody accepted it.
            if !accepted.contains(before.as_str()) {
                left.push(lost.into_iter().map(|copy| copy.path).collect());
            }
        } else {
            reduced.push(Group {
                tokens: kept.iter().map(|copy| copy.tokens).min().unwrap_or(group.tokens),
                lines: kept.iter().map(|copy| copy.lines).min().unwrap_or(group.lines),
                copies: kept,
                ..group
            });
            found_as.push(before.clone());
        }

        entries.insert(before);
    }

    // A group kept only by its copy in an unreported file can now lie inside a wider one, so the rule
    // runs again (spec SAME-4). Acceptance comes after, so an accepted group still hides the groups
    // inside it (spec QUIET-1).
    let outer = outermost(&reduced);
    let mut groups: Vec<Group> = Vec::new();

    for ((mut group, before), kept) in reduced.into_iter().zip(found_as).zip(outer) {
        if !kept {
            continue;
        }

        let after = accepting(&group);

        group.accepted = accepted.contains(before.as_str()) || accepted.contains(after.as_str());
=======
                .map(|read| (file.path.as_str(), read.lists.as_slice()))
        })
        .collect();
    let found = |kind: ListKind| -> Vec<Group> {
        let text = Text::of(&files, kind);

        text.repeats()
            .into_iter()
            .filter_map(|(length, at)| text.group(length, at, settings, minimum))
            .collect()
    };
    let accepted: BTreeSet<&str> = settings
        .accepted
        .iter()
        .map(|accepted| accepted.entry.as_str())
        .collect();
    let mut unreported = Unreported {
        reading,
        accepted: &accepted,
        entries: BTreeSet::new(),
        left: Vec::new(),
    };

    // A group kept only by its copy in an unreported file can now lie inside a wider one, so the rule
    // runs again (spec SAME-4). Acceptance comes after, so an accepted group still hides the groups
    // inside it (spec QUIET-1).
    let statements: Vec<(Group, String)> = kept(unreported.removed(widest(found(ListKind::Statements))));
    // The groups of pieces, made as large as they go and hidden behind one another (inside statements
    // spec NEST-1, step 1), lose their copies in unreported files (step 2), are hidden behind the chosen
    // groups of statements (step 3), and behind one another again (step 4).
    let pieces: Vec<(Group, String)> = unreported
        .removed(widest(
            [found(ListKind::Properties), found(ListKind::Children)].concat(),
        ))
        .into_iter()
        .filter(|(group, _)| {
            !statements
                .iter()
                .any(|(chosen, _)| inside(group, chosen) || bodied(group, chosen))
        })
        .collect();
    let pieces = kept(pieces);
    let Unreported { mut entries, left, .. } = unreported;
    let mut groups: Vec<Group> = Vec::new();

    for (mut group, before) in statements.into_iter().chain(pieces) {
        let after = accepting(&group);

        group.accepted = accepted.contains(before.as_str()) || accepted.contains(after.as_str());
>>>>>>> replace
<<<<<<< find
    Grouped { groups, notices, left }
}

/// The message of a group's finding: how many copies it has, its size, and where each copy is, with no
/// code (spec DUP-2).
pub fn message(group: &Group) -> String {
    format!(
        "{} copies of a {}-line run ({} tokens): {}.",
        group.copies.len(),
        group.lines,
        group.tokens,
        spans(&group.copies)
    )
=======
    Grouped { groups, notices, left }
}

/// The message of a group's finding: how many copies it has, of a run of what kind and how many pieces
/// for a group of pieces, its size, and where each copy is, with no code (spec DUP-2; inside statements
/// spec TELL-1).
pub fn message(group: &Group) -> String {
    let run = match (group.kind, group.length) {
        (ListKind::Statements, _) => {
            return format!(
                "{} copies of a {}-line run ({} tokens): {}.",
                group.copies.len(),
                group.lines,
                group.tokens,
                spans(&group.copies)
            );
        }
        (kind, 1) => format!("one {}", kind.one()),
        (kind, length) => format!("a run of {length} {}", kind.many()),
    };

    format!(
        "{} copies of {run}, {} {} ({} tokens): {}.",
        group.copies.len(),
        group.lines,
        if group.lines == 1 { "line" } else { "lines" },
        group.tokens,
        spans(&group.copies)
    )
>>>>>>> replace
<<<<<<< find
    format!("{}/{}", group.fingerprint, group.copies.len())
}

/// What groups are sorted by: their first copy's path and lines, then their number of copies.
fn order(group: &Group) -> (Option<(&str, usize, usize)>, usize) {
    (
=======
    format!("{}/{}", group.fingerprint, group.copies.len())
}

/// What the removal of copies in unreported files keeps across the groups of statements and of pieces
/// (ignoring spec DUPE-1, COUNT-2; inside statements spec NEST-1).
struct Unreported<'r> {
    /// The reading, whose marks name the unreported files.
    reading: &'r Reading,
    /// The entries of `duplicationAccepted`.
    accepted: &'r BTreeSet<&'r str>,
    /// Every entry a group can be accepted by: its own as it was found, and as it is once its copies in
    /// unreported files are removed.
    entries: BTreeSet<String>,
    /// Each group the unreported files left with too few copies that nobody accepted, by the files of
    /// the copies it lost there.
    left: Vec<Vec<String>>,
}

impl Unreported<'_> {
    /// The groups given, each with its copies in unreported files removed, with the entry that accepted
    /// it as it was found; a group left with too few copies is left out, and counted where nobody
    /// accepted it.
    fn removed(&mut self, found: Vec<Group>) -> Vec<(Group, String)> {
        let mut reduced = Vec::new();

        for group in found {
            let before = accepting(&group);
            let (kept, lost): (Vec<Place>, Vec<Place>) = group
                .copies
                .iter()
                .cloned()
                .partition(|copy| !self.reading.marks.unreported.contains(&copy.path));

            if u64::try_from(kept.len()).unwrap_or(u64::MAX) < self.reading.duplication.copies {
                if !self.accepted.contains(before.as_str()) {
                    self.left.push(lost.into_iter().map(|copy| copy.path).collect());
                }
            } else {
                reduced.push((
                    Group {
                        tokens: kept.iter().map(|copy| copy.tokens).min().unwrap_or(group.tokens),
                        lines: kept.iter().map(|copy| copy.lines).min().unwrap_or(group.lines),
                        copies: kept,
                        ..group
                    },
                    before.clone(),
                ));
            }

            self.entries.insert(before);
        }

        reduced
    }
}

/// The groups given, each with what accepted it as it was found, but for each that lies inside another
/// (spec SAME-4).
fn kept(groups: Vec<(Group, String)>) -> Vec<(Group, String)> {
    let found: Vec<&Group> = groups.iter().map(|(group, _)| group).collect();
    let outer = outermost(&found);

    groups
        .into_iter()
        .zip(outer)
        .filter_map(|(group, kept)| kept.then_some(group))
        .collect()
}

/// What groups are sorted by: their first copy's path and lines, then their number of copies.
fn order(group: &Group) -> (Option<(&str, usize, usize)>, usize) {
    (
>>>>>>> replace
<<<<<<< find
    )
}

/// Every statement list of the files, end to end, as one sequence of symbols, in which the runs that
/// repeat are found.
struct Text<'r> {
    /// The files, by their paths, with their lists.
    files: Vec<(&'r str, &'r [List])>,
    /// Each place's symbol: one number for each form a statement that joins runs has, a number of its
    /// own for each statement that joins none, and one after each list, so no run crosses a list.
    symbols: Vec<u64>,
=======
    )
}

/// Every list of one kind of the files, end to end, as one sequence of symbols, in which the runs that
/// repeat are found. One kind's runs are never the same as another's (inside statements spec EXACT-2).
struct Text<'f, 'r> {
    /// The files, by their paths, with their lists.
    files: &'f [(&'r str, &'r [List])],
    /// The kind of the lists it holds.
    kind: ListKind,
    /// Each place's symbol: one number for each form a statement that joins runs has, a number of its
    /// own for each statement that joins none, and one after each list, so no run crosses a list.
    symbols: Vec<u64>,
>>>>>>> replace
<<<<<<< find
    places: Vec<Option<(usize, usize, usize)>>,
}

impl<'r> Text<'r> {
    /// The sequence of the files' lists.
    fn of(files: Vec<(&'r str, &'r [List])>) -> Self {
        let mut forms: HashMap<[u8; DIGEST], u64> = HashMap::new();
        // The numbers of what joins no run start above any form's.
        let mut alone = u64::from(u32::MAX);
=======
    places: Vec<Option<(usize, usize, usize)>>,
}

impl<'f, 'r> Text<'f, 'r> {
    /// The sequence of the files' lists of the kind given.
    fn of(files: &'f [(&'r str, &'r [List])], kind: ListKind) -> Self {
        let mut forms: HashMap<[u8; DIGEST], u64> = HashMap::new();
        // The numbers of what joins no run start above any form's.
        let mut alone = u64::from(u32::MAX);
>>>>>>> replace
<<<<<<< find
        let mut places = Vec::new();

        for (file, (_, lists)) in files.iter().enumerate() {
            for (list, statements) in lists.iter().enumerate() {
                for (index, item) in statements.items.iter().enumerate() {
                    let symbol = if item.joins {
                        let next = u64::try_from(forms.len()).unwrap_or(u64::MAX);
=======
        let mut places = Vec::new();

        for (file, (_, lists)) in files.iter().enumerate() {
            for (list, statements) in lists.iter().enumerate().filter(|(_, list)| list.kind == kind) {
                for (index, item) in statements.items.iter().enumerate() {
                    let symbol = if item.joins {
                        let next = u64::try_from(forms.len()).unwrap_or(u64::MAX);
>>>>>>> replace
<<<<<<< find
            }
        }

        Self { files, symbols, places }
    }

    /// Each run that repeats, as its length in statements and the places it starts at, where its
=======
            }
        }

        Self {
            files,
            kind,
            symbols,
            places,
        }
    }

    /// Each run that repeats, as its length in statements and the places it starts at, where its
>>>>>>> replace
<<<<<<< find
                (path, &lists[list].items[index..index + length])
            })
            .collect();
        let tokens = runs.iter().map(|(_, run)| tokens(run)).min()?;
        let lines = runs.iter().map(|(_, run)| lines(run)).min()?;

        if tokens < minimum || settings.minimum_lines.is_some_and(|least| lines < least) {
=======
                (path, &lists[list].items[index..index + length])
            })
            .collect();
        let tokens = runs.iter().map(|(_, run)| tokens(run, self.kind)).min()?;
        let lines = runs.iter().map(|(_, run)| lines(run)).min()?;

        if tokens < minimum || settings.minimum_lines.is_some_and(|least| lines < least) {
>>>>>>> replace
<<<<<<< find
        }

        Some(Group {
            fingerprint: fingerprint(runs.first()?.1, |item| &item.digest),
            tokens,
            lines,
            copies: runs.iter().map(|(path, run)| place(path, run)).collect(),
            accepted: false,
        })
    }
=======
        }

        Some(Group {
            fingerprint: fingerprint(runs.first()?.1, self.kind, |item| &item.digest),
            kind: self.kind,
            length,
            tokens,
            lines,
            copies: runs.iter().map(|(path, run)| place(path, run, self.kind)).collect(),
            accepted: false,
        })
    }
>>>>>>> replace
<<<<<<< find
    found
}

/// A run's tokens: its statements' together (spec SIZE-1).
fn tokens(run: &[Item]) -> u64 {
    run.iter().map(|item| item.tokens).sum()
}

/// A run's lines: its statements' together, a line two of them share counted once (spec SIZE-1).
=======
    found
}

/// A run's tokens: its statements' or pieces' together, and for a run of properties each comma between
/// two of them (spec SIZE-1; inside statements spec BIG-1).
fn tokens(run: &[Item], kind: ListKind) -> u64 {
    let commas = if kind == ListKind::Properties {
        run.len().saturating_sub(1)
    } else {
        0
    };

    run.iter().map(|item| item.tokens).sum::<u64>() + u64::try_from(commas).unwrap_or(u64::MAX)
}

/// A run's lines: its statements' together, a line two of them share counted once (spec SIZE-1).
>>>>>>> replace
<<<<<<< find
    count
}

/// The fingerprint of a run, made from one digest of each of its statements (spec DUP-4, FRESH-1).
fn fingerprint(run: &[Item], digest: impl Fn(&Item) -> &[u8; DIGEST]) -> String {
    let parts: Vec<String> = run.iter().map(|item| findings::hex(digest(item))).collect();
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();

    findings::fingerprint(Rule::Duplication, &parts)
}

/// Where a run is, with its exact form.
fn place(path: &str, run: &[Item]) -> Place {
    let first = run.first();
    let last = run.last();

=======
    count
}

/// The fingerprint of a run, made from one digest of each of its statements or pieces, after the word
/// of its kind for a run of pieces. Each part is written after its length, and a digest's is never a
/// word's, so a run of pieces never shares a fingerprint with a run of statements or of another kind
/// (spec DUP-4, FRESH-1; inside statements spec TELL-3).
fn fingerprint(run: &[Item], kind: ListKind, digest: impl Fn(&Item) -> &[u8; DIGEST]) -> String {
    let word = (kind != ListKind::Statements).then(|| kind.word().to_owned());
    let parts: Vec<String> = word
        .into_iter()
        .chain(run.iter().map(|item| findings::hex(digest(item))))
        .collect();
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();

    findings::fingerprint(Rule::Duplication, &parts)
}

/// Where a run is, with its exact form.
fn place(path: &str, run: &[Item], kind: ListKind) -> Place {
    let first = run.first();
    let last = run.last();

>>>>>>> replace
<<<<<<< find
        end_line: last.map_or(0, |item| item.end_line),
        start: first.map_or(0, |item| item.start),
        end: last.map_or(0, |item| item.end),
        exact: fingerprint(run, |item| &item.exact),
        tokens: tokens(run),
        lines: lines(run),
    }
}

/// The groups left once each that lies inside another is dropped (spec SAME-4).
fn widest(found: Vec<Group>) -> Vec<Group> {
    let kept = outermost(&found);

    found
        .into_iter()
=======
        end_line: last.map_or(0, |item| item.end_line),
        start: first.map_or(0, |item| item.start),
        end: last.map_or(0, |item| item.end),
        exact: fingerprint(run, kind, |item| &item.exact),
        tokens: tokens(run, kind),
        lines: lines(run),
        body: match run {
            [only] => only.body,
            _ => None,
        },
    }
}

/// The groups left once each that lies inside another is dropped (spec SAME-4).
fn widest(found: Vec<Group>) -> Vec<Group> {
    let kept = outermost(&found.iter().collect::<Vec<&Group>>());

    found
        .into_iter()
>>>>>>> replace
<<<<<<< find
        .collect()
}

/// For each group, whether it stays: not one whose every copy lies inside a different copy of another
/// group with at least as many copies. Of two that each lie inside the other, the first stays (spec
/// SAME-4).
fn outermost(found: &[Group]) -> Vec<bool> {
    let inside = |inner: &Group, outer: &Group| {
        let mut used = BTreeSet::new();

        outer.copies.len() >= inner.copies.len()
            && inner.copies.iter().all(|copy| {
                outer
                    .copies
                    .iter()
                    .position(|around| around.path == copy.path && around.start <= copy.start && copy.end <= around.end)
                    .is_some_and(|at| used.insert(at))
            })
    };
    found
        .iter()
        .enumerate()
=======
        .collect()
}

/// Whether every copy of one group lies inside a different copy of another with at least as many copies
/// (spec SAME-4; inside statements spec NEST-2).
fn inside(inner: &Group, outer: &Group) -> bool {
    let mut used = BTreeSet::new();

    outer.copies.len() >= inner.copies.len()
        && inner.copies.iter().all(|copy| {
            outer
                .copies
                .iter()
                .position(|around| around.path == copy.path && around.start <= copy.start && copy.end <= around.end)
                .is_some_and(|at| used.insert(at))
        })
}

/// Whether a group of one piece is a function whose whole body is, in every copy, a different copy of a
/// group of statements with at least as many copies (inside statements spec NEST-3).
fn bodied(piece: &Group, statements: &Group) -> bool {
    let mut used = BTreeSet::new();

    piece.length == 1
        && statements.kind == ListKind::Statements
        && statements.copies.len() >= piece.copies.len()
        && piece.copies.iter().all(|copy| {
            copy.body.is_some_and(|(start, end)| {
                statements
                    .copies
                    .iter()
                    .position(|body| body.path == copy.path && body.start == start && body.end == end)
                    .is_some_and(|at| used.insert(at))
            })
        })
}

/// For each group, whether it stays: not one whose every copy lies inside a different copy of another
/// group with at least as many copies. Of two that each lie inside the other, the first stays (spec
/// SAME-4).
fn outermost(found: &[&Group]) -> Vec<bool> {
    found
        .iter()
        .enumerate()
>>>>>>> replace
<<<<<<< find
    Ok(format!("{document:#}"))
}

/// One group as the document lists it (spec SHOW-2).
fn entry(group: &Group) -> Value {
    json!({
        "accepted": group.accepted,
        "copies": group
            .copies
            .iter()
=======
    Ok(format!("{document:#}"))
}

/// One group as the document lists it, with its kind (spec SHOW-2; inside statements spec TELL-4).
fn entry(group: &Group) -> Value {
    json!({
        "accepted": group.accepted,
        "kind": group.kind.word(),
        "length": group.length,
        "copies": group
            .copies
            .iter()
>>>>>>> replace
```

- [ ] **Step 5: Put the kind and length in the property bag**

```rust edit path=src/audit.rs
<<<<<<< find
        result["properties"] = json!({ "complexity": bag(detail) });
    }

    // A duplication finding's copies are its locations, in their order (duplication spec DUP-3).
    if let Some(group) = &finding.group {
        result["properties"] = json!({ "duplication": {
            "copies": std::iter::once(&finding.location)
                .chain(&finding.related)
                .map(|copy| json!({ "endLine": copy.end_line, "path": copy.path, "startLine": copy.line }))
                .collect::<Vec<Value>>(),
            "lines": group.lines,
            "tokens": group.tokens,
        } });
=======
        result["properties"] = json!({ "complexity": bag(detail) });
    }

    // A duplication finding's copies are its locations, in their order, with the kind of its runs and
    // their length (duplication spec DUP-3; inside statements spec TELL-2).
    if let Some(group) = &finding.group {
        result["properties"] = json!({ "duplication": {
            "copies": std::iter::once(&finding.location)
                .chain(&finding.related)
                .map(|copy| json!({ "endLine": copy.end_line, "path": copy.path, "startLine": copy.line }))
                .collect::<Vec<Value>>(),
            "kind": group.kind.word(),
            "length": group.length,
            "lines": group.lines,
            "tokens": group.tokens,
        } });
>>>>>>> replace
```

- [ ] **Step 6: Run the tests to see them pass, then every gate**

```
cargo test --release --locked --test pieces --test audit
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
```

Expected: PASS for the tests, and every gate passes; no other test changes, since a project with no
repeated piece reports what it reported before.

- [ ] **Step 7: Commit**

```
yak stack format
yak stack check
git add Cargo.toml tests/pieces.rs tests/audit.test.rs src/forms.rs src/duplication.rs src/audit.rs
git commit -m "feat(duplication): find repeated pieces inside statements"
```

Expected: the format and the check report nothing left to fix, and the commit is made.

### Task 2: The guide says what a copy is now

**Implements:** TELL-6

**Test:** `node --test scripts/contributing.test.mjs`

**Files:**
- Modify: `scripts/contributing.test.mjs`, `CONTRIBUTING.md`

**Interfaces:**
- Consumes: Task 1's `kind` and `length`.
- Produces: the guide's account of the command's groups and of the property bag's names.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
    '`yak-analyzer complexity` reads the project as `audit` does',
    '`yak-analyzer complexity --hand-off <file> --all`',
    '`yak-analyzer duplication` reads the project as `audit` does',
    '`yak-analyzer duplication --hand-off <file> --all`',
    'not part of the interface\nversion',
    '## Fixtures',
=======
    '`yak-analyzer complexity` reads the project as `audit` does',
    '`yak-analyzer complexity --hand-off <file> --all`',
    '`yak-analyzer duplication` reads the project as `audit` does',
    'each group of copies with its kind, its size, its copies',
    '`yak-analyzer duplication --hand-off <file> --all`',
    'not part of the interface\nversion',
    '## Fixtures',
>>>>>>> replace
<<<<<<< find
    '`duplicationMinimumLines`, `duplicationCopies`, `duplicationIgnore`, `duplicationTestCallees` and',
    'a `duplication` finding\'s property bag, `duplication`',
    'each copy\'s `path`, `startLine` and `endLine`',
    'the form of a run that a group\'s fingerprint is made from, which is part',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
=======
    '`duplicationMinimumLines`, `duplicationCopies`, `duplicationIgnore`, `duplicationTestCallees` and',
    'a `duplication` finding\'s property bag, `duplication`',
    'each copy\'s `path`, `startLine` and `endLine`',
    '`kind`, `length` and `copies`',
    'A copy is a run of statements or a run of pieces',
    '`duplicationIgnore` loosens runs of statements only.',
    'the form of a run that a group\'s fingerprint is made from, which is part',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
>>>>>>> replace
```

- [ ] **Step 2: Run the test to see it fail**

```
node --test scripts/contributing.test.mjs
```

Expected: FAIL: the guide names neither `kind` nor `length`.

- [ ] **Step 3: Write the guide**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
  person or an agent, and its name, options and document are a draft until the analyzer's stage 5
  releases it as an MCP tool.
- `yak-analyzer duplication` reads the project as `audit` does and prints one JSON document: the
  settings the declarations give duplication, each group of copies with its size, its copies and the
  fingerprint of its finding, and the notices.
  `yak-analyzer duplication --hand-off <file> --all` reads with the hand-off file's declarations and
  lists the groups a person accepted too. A command line it refuses exits 2. yak never runs it: it is
  for a person or an agent, and its name, options and document are a draft until the analyzer's
=======
  person or an agent, and its name, options and document are a draft until the analyzer's stage 5
  releases it as an MCP tool.
- `yak-analyzer duplication` reads the project as `audit` does and prints one JSON document: the
  settings the declarations give duplication, each group of copies with its kind, its size, its copies
  and the fingerprint of its finding, and the notices.
  `yak-analyzer duplication --hand-off <file> --all` reads with the hand-off file's declarations and
  lists the groups a person accepted too. A command line it refuses exits 2. yak never runs it: it is
  for a person or an agent, and its name, options and document are a draft until the analyzer's
>>>>>>> replace
<<<<<<< find
Duplication adds to interface version 1 and breaks nothing in it: the rule name `duplication`; the
unit of `duplicationMinimum`, tokens, which no pack declared before; the keys
`duplicationMinimumLines`, `duplicationCopies`, `duplicationIgnore`, `duplicationTestCallees` and
`duplicationAccepted`; and a `duplication` finding's property bag, `duplication`: `tokens`, `lines`
and `copies`, each copy's `path`, `startLine` and `endLine`, in the order of the finding's locations.
The property bag's names, and the form of a run that a group's fingerprint is made from, which is part
of the fingerprint scheme, are a draft until the swap: from then, a change that breaks either raises
the interface version, and a change to the form stops every accepted group and recorded reason from
=======
Duplication adds to interface version 1 and breaks nothing in it: the rule name `duplication`; the
unit of `duplicationMinimum`, tokens, which no pack declared before; the keys
`duplicationMinimumLines`, `duplicationCopies`, `duplicationIgnore`, `duplicationTestCallees` and
`duplicationAccepted`; and a `duplication` finding's property bag, `duplication`: `tokens`, `lines`,
`kind`, `length` and `copies`, each copy's `path`, `startLine` and `endLine`, in the order of the
finding's locations. A copy is a run of statements or a run of pieces, an object literal's properties
or a JSX element's children, and `kind` says which: `statements`, `properties` or `children`, a set a
later release may add words to; `length` counts the statements or pieces in each copy.
`duplicationIgnore` loosens runs of statements only.
The property bag's names, and the form of a run that a group's fingerprint is made from, which is part
of the fingerprint scheme, are a draft until the swap: from then, a change that breaks either raises
the interface version, and a change to the form stops every accepted group and recorded reason from
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
```

Expected: PASS.

- [ ] **Step 5: Commit**

```
yak stack format
yak stack check
git add scripts/contributing.test.mjs CONTRIBUTING.md
git commit -m "docs: say a copy can be a run of pieces"
```

Expected: the format and the check report nothing left to fix, and the commit is made.
