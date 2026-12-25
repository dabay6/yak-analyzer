//! Runs the built binary's `duplication`, `audit` and `graph` on made-up projects with stylesheets, and
//! checks the groups of rules they find: rules compared by their declarations whatever their selectors,
//! in their contexts, sized, reported with their kind, and what is not read (duplication in Vue
//! templates and CSS spec READ-1, READ-2, READ-4 to READ-6, RULE-1 to RULE-5, BIG-1 to BIG-4, TELL-1 to
//! TELL-3, TELL-5, TELL-6, TRY-1, TRY-2).

#[expect(
    dead_code,
    reason = "the shared project helpers include `graph` with no hand-off file, and reading a stopped run or a document's paths, which these tests do not need"
)]
#[path = "support/project.rs"]
mod project;

use serde_json::{Value, json};

use project::{Project, notices, printed};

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

/// The fingerprint of a document's first group.
fn fingerprint(document: &Value) -> String {
    document["groups"][0]["fingerprint"]
        .as_str()
        .expect("a fingerprint")
        .to_owned()
}

/// The messages of a run's duplication results, in its order.
fn messages(run: &Value) -> Vec<&str> {
    run["results"]
        .as_array()
        .expect("a list of results")
        .iter()
        .filter(|result| result["ruleId"] == json!("duplication"))
        .map(|result| result["message"]["text"].as_str().expect("a message"))
        .collect()
}

/// The notices of a run of a kind given: each one's file and sentence.
fn notified<'r>(run: &'r Value, kind: &str) -> Vec<(&'r str, &'r str)> {
    run["invocations"][0]["toolExecutionNotifications"]
        .as_array()
        .expect("a list of notifications")
        .iter()
        .filter(|notice| notice["descriptor"]["id"] == json!(kind))
        .map(|notice| {
            (
                notice["locations"][0]["physicalLocation"]["artifactLocation"]["uri"]
                    .as_str()
                    .unwrap_or_default(),
                notice["message"]["text"].as_str().expect("a sentence"),
            )
        })
        .collect()
}

/// Two rules under the selectors given, lines 1 to 10: a run of 28 tokens on 9 lines.
fn panel(title: &str, note: &str) -> String {
    format!(
        "{title} {{\n  display: flex;\n  gap: 0.5rem;\n  align-items: center;\n}}\n\n{note} {{\n  color: #555;\n  \
         font-size: 0.875rem;\n}}\n"
    )
}

#[test]
fn finds_a_run_of_rules_whose_declarations_match_whatever_their_selectors() {
    let project = Project::new("stylesheets-found");

    project
        .write("src/panel.css", &panel(".panel-title", ".panel-note"))
        .write("src/card.css", &panel(".card > h2, .card > h3", "#card-note"))
        .commit();

    let document = looking(&project, json!({ "duplicationMinimum": 20 }));

    // One group of the kind `rules`, two rules long (spec RULE-2, TELL-1, TELL-5).
    assert_eq!(
        groups(&document),
        [("rules", 2, vec![("src/card.css", 1, 10), ("src/panel.css", 1, 10)])]
    );
    assert_eq!(document["groups"][0]["tokens"], json!(28));
    assert_eq!(document["groups"][0]["lines"], json!(9));

    let hand_off = declaring(&project, json!({ "duplicationMinimum": 20 }));

    assert_eq!(
        messages(&audited(&project, &["--hand-off", &hand_off])),
        [
            "2 copies of a run of 2 CSS rules, 9 lines (28 tokens): `src/card.css` lines 1–10, `src/panel.css` lines \
          1–10."
        ]
    );
}

#[test]
fn finds_no_run_of_rules_whose_declarations_differ() {
    for (number, other) in [
        // A value.
        panel(".a", ".b").replace("gap: 0.5rem", "gap: 0.75rem"),
        // The order of two declarations.
        panel(".a", ".b").replace("display: flex;\n  gap: 0.5rem;", "gap: 0.5rem;\n  display: flex;"),
        // `!important`.
        panel(".a", ".b").replace("color: #555", "color: #555 !important"),
        // Some declarations shared, and others not.
        panel(".a", ".b")
            .replace("align-items: center", "align-items: start")
            .replace("font-size: 0.875rem", "font-size: 1rem"),
    ]
    .into_iter()
    .enumerate()
    {
        let project = Project::new(&format!("stylesheets-apart-{number}"));

        project
            .write("src/one.css", &panel(".x", ".y"))
            .write("src/two.css", &other)
            .commit();

        assert_eq!(
            looking(&project, json!({ "duplicationMinimum": 20 }))["groups"],
            json!([]),
            "{other}"
        );
    }
}

#[test]
fn finds_a_run_of_rules_only_in_the_same_context() {
    let project = Project::new("stylesheets-contexts");
    let within = |media: &str| format!("@media {media} {{\n{}}}\n", panel(".a", ".b"));

    project
        .write("src/narrow-1.css", &within("(width < 600px)"))
        .write("src/narrow-2.css", &within("(width  <  600px)"))
        .write("src/print.css", &within("print"))
        .write("src/top.css", &panel(".a", ".b"))
        .commit();

    // The rules in two `@media` blocks with the same prelude are a group; the same rules in another
    // `@media`, or at the top level, are not copies of them (spec RULE-1).
    assert_eq!(
        groups(&looking(&project, json!({ "duplicationMinimum": 20 }))),
        [(
            "rules",
            1,
            vec![("src/narrow-1.css", 1, 12), ("src/narrow-2.css", 1, 12)]
        )]
    );
}

#[test]
fn finds_the_same_rules_written_on_one_line_or_across_lines_or_with_crlf_as_one_group() {
    let lines = panel(".a", ".b");
    let one_line = ".a { display: flex; gap: 0.5rem; align-items: center; } .b { color: #555; font-size: 0.875rem; }
";
    let crlf = lines.replace('\n', "\r\n");
    let project = Project::new("stylesheets-written");
    let other = Project::new("stylesheets-written-crlf");

    project
        .write("src/one.css", &lines)
        .write("src/two.css", one_line)
        .commit();
    other.write("src/one.css", &lines).write("src/two.css", &crlf).commit();

    let document = looking(&project, json!({ "duplicationMinimum": 20 }));
    let crlf_document = looking(&other, json!({ "duplicationMinimum": 20 }));

    // Formatting and line endings change nothing but the lines (spec RULE-1, TELL-3).
    assert_eq!(
        groups(&document),
        [("rules", 2, vec![("src/one.css", 1, 10), ("src/two.css", 1, 1)])]
    );
    assert_eq!(fingerprint(&document), fingerprint(&crlf_document));
    assert_eq!(
        groups(&crlf_document),
        [("rules", 2, vec![("src/one.css", 1, 10), ("src/two.css", 1, 10)])]
    );
}

#[test]
fn finds_keyframes_whatever_their_names_and_nested_rules_only_where_their_selectors_match() {
    let frames = |name: &str| {
        format!(
            "@keyframes {name} {{\n  from {{ opacity: 0; transform: scale(0.9); }}\n  to {{ opacity: 1; transform: none; }}\n}}\n"
        )
    };
    let nested = |selector: &str, inner: &str| {
        format!(".{selector} {{\n  display: grid;\n  gap: 1rem;\n  & {inner} {{ margin: 0; padding: 0; }}\n}}\n")
    };
    let project = Project::new("stylesheets-keyframes-nested");

    project
        .write("src/fade.css", &frames("fade-in"))
        .write("src/appear.css", &frames("appear"))
        .write("src/grid-1.css", &nested("list", "> li"))
        .write("src/grid-2.css", &nested("menu", "> li"))
        .write("src/grid-3.css", &nested("tabs", "> a"))
        .commit();

    // Two animations alike but for their names are one group; nested rules are compared with their
    // selectors, so the third grid is not a copy (spec RULE-3, RULE-4).
    assert_eq!(
        groups(&looking(&project, json!({ "duplicationMinimum": 20 }))),
        [
            ("rules", 1, vec![("src/appear.css", 1, 4), ("src/fade.css", 1, 4)]),
            ("rules", 1, vec![("src/grid-1.css", 1, 5), ("src/grid-2.css", 1, 5)]),
        ]
    );
}

#[test]
fn looks_at_no_stylesheet_declared_data_or_generated_and_drops_copies_in_unreported_ones() {
    let project = Project::new("stylesheets-marks");

    project
        .write("src/one.css", &panel(".a", ".b"))
        .write("src/two.css", &panel(".c", ".d"))
        .write("vendor/three.css", &panel(".e", ".f"))
        .write("dist/built.css", &panel(".g", ".h"))
        .write("data/broken.css", ".a {\n")
        .write("dist/broken.css", ".a {\n")
        .commit();

    let declared = json!({
        "duplicationMinimum": 20,
        "data": ["data/**"],
        "generated": ["dist/**"],
        "unreported": ["vendor/**"],
    });
    let document = looking(&project, declared.clone());

    // A copy in an unreported file is removed from its group; data and generated stylesheets are never
    // read, so a broken one gives no notice (spec READ-2, READ-5; ignoring spec DUPE-1).
    assert_eq!(
        groups(&document),
        [("rules", 2, vec![("src/one.css", 1, 10), ("src/two.css", 1, 10)])]
    );
    assert!(!notices(&document).contains(&"duplication-block-not-read"));
}

#[test]
fn names_a_stylesheet_it_cannot_read_in_a_notice_and_goes_on() {
    let project = Project::new("stylesheets-unreadable");
    let deep = format!("{}{}", "@media print {\n".repeat(257), "}\n".repeat(257));
    let deepest = format!("{}{}", "@media print {\n".repeat(256), "}\n".repeat(256));
    let nested = format!("{}{}", ".a {\n".repeat(256), "}\n".repeat(256));

    project
        .write("src/one.css", &panel(".a", ".b"))
        .write("src/two.css", &panel(".c", ".d"))
        .write("src/open.css", ".a { color: red; }\n\n.b {\n  margin: 0;\n")
        .write("src/deep.css", &deep)
        .write("src/deepest.css", &deepest)
        .write("src/nested.css", &nested)
        .commit();
    std::fs::write(project.root.join("src/latin.css"), b".a { content: \"\xE9\"; }\n").expect("written");

    let hand_off = declaring(&project, json!({ "duplicationMinimum": 20 }));
    let run = audited(&project, &["--hand-off", &hand_off]);

    // The run goes on, and the other stylesheets' groups are found; blocks nested as deep as the limit
    // allows are read (spec READ-4, READ-6).
    assert_eq!(messages(&run).len(), 1);
    assert_eq!(
        notified(&run, "duplication-block-not-read"),
        [
            (
                "src/deep.css",
                "The stylesheet can't be read as plain CSS from line 257, where blocks nest more than 256 deep, so \
                 it is not looked at for duplication."
            ),
            (
                "src/latin.css",
                "The stylesheet is not valid UTF-8, so it is not looked at for duplication."
            ),
            (
                "src/open.css",
                "The stylesheet can't be read as plain CSS from line 3, where a block is opened and never closed, \
                 so it is not looked at for duplication."
            ),
        ]
    );
}

#[test]
fn reads_no_stylesheet_where_no_duplication_is_looked_for_and_no_scss_file_ever() {
    let project = Project::new("stylesheets-not-read");

    project
        .write("src/one.scss", &panel(".a", ".b"))
        .write("src/two.css", &panel(".c", ".d"))
        .write("src/open.css", ".a {\n")
        .commit();

    let hand_off = declaring(&project, json!({}));
    let run = audited(&project, &["--hand-off", &hand_off]);

    // With no `duplicationMinimum`, no stylesheet is read; a `.scss` file is never read, and named in no
    // notice (spec READ-3, READ-5).
    assert_eq!(notified(&run, "duplication-block-not-read"), []);
    assert_eq!(groups(&looking(&project, json!({ "duplicationMinimum": 20 }))), []);
}

#[test]
fn lists_a_stylesheet_in_graph_with_its_kind_and_none_of_its_notices() {
    let project = Project::new("stylesheets-graph");

    project
        .write("src/main.ts", "import './app.css';\n")
        .write("src/app.css", "@import './open.css';\n")
        .write("src/open.css", ".a {\n")
        .commit();

    let hand_off = declaring(
        &project,
        json!({ "duplicationMinimum": 20, "entries": ["src/main.ts"] }),
    );
    let document = printed(&project.run(|binary| {
        binary.args(["--hand-off", &hand_off]);
    }));
    let file = |path: &str| {
        document["files"]
            .as_array()
            .expect("a list of files")
            .iter()
            .find(|file| file["path"] == json!(path))
            .cloned()
            .expect("the file is listed")
    };

    // A stylesheet is of the kind `style`, holds no imports, and is reached as it was; what duplication
    // gives about it is not in `graph` (spec READ-1, READ-4, READ-5).
    assert_eq!(file("src/app.css")["kind"], json!("style"));
    assert_eq!(file("src/app.css").get("imports"), None);
    assert!(
        document["reachable"]
            .as_array()
            .expect("a list of reachable files")
            .contains(&json!({ "path": "src/app.css", "text": false }))
    );
    assert!(!notices(&document).contains(&"duplication-block-not-read"));
}

#[test]
fn lists_groups_of_statements_properties_and_rules_together() {
    let project = Project::new("stylesheets-all-kinds");
    let body = "  const total = items.reduce((sum, item) => sum + item.price, 0);\n  const tax = total * 0.2;\n  \
                console.log(total, tax);\n  return total + tax;\n";
    let settings = "  retries: 3,\n  timeout: 500,\n  backoff: \"linear\",\n";

    project
        .write("src/a.ts", &format!("export function a(items) {{\n{body}}}\n"))
        .write("src/b.ts", &format!("export function b(items) {{\n{body}}}\n"))
        .write(
            "src/c.ts",
            &format!("export const c = {{\n  name: \"c\",\n{settings}}};\n"),
        )
        .write("src/d.ts", &format!("export const d = {{\n  id: 4,\n{settings}}};\n"))
        .write("src/one.css", &panel(".a", ".b"))
        .write("src/two.css", &panel(".c", ".d"))
        .commit();

    let document = looking(&project, json!({ "duplicationMinimum": 10 }));
    let mut kinds: Vec<&str> = groups(&document).into_iter().map(|(kind, ..)| kind).collect();

    kinds.sort_unstable();

    // The command lists every kind, each with its kind and length (spec TELL-5).
    assert_eq!(kinds, ["properties", "rules", "statements"]);
}

#[test]
fn keeps_a_group_of_rules_accepted_when_the_selectors_of_a_copy_change() {
    let project = Project::new("stylesheets-accepted");
    let edited = Project::new("stylesheets-accepted-edited");

    project
        .write("src/one.css", &panel(".a", ".b"))
        .write("src/two.css", &panel(".c", ".d"))
        .commit();
    edited
        .write("src/one.css", &panel(".a", ".b"))
        .write("src/two.css", &panel(".renamed-title", ".renamed-note"))
        .commit();

    let accepted = format!(
        "{}/2",
        fingerprint(&looking(&project, json!({ "duplicationMinimum": 20 })))
    );
    let document = looking(
        &edited,
        json!({ "duplicationMinimum": 20, "duplicationAccepted": [accepted] }),
    );

    // Selectors are not in the fingerprint, so the group stays accepted, and is not listed (spec
    // TELL-3).
    assert_eq!(document["groups"], json!([]));
    assert!(!notices(&document).contains(&"accepted-group-not-found"));
}
