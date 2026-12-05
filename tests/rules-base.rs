//! Runs the built binary's `audit --base` on made-up projects with stylesheets and Vue style blocks, and
//! checks how groups of rules are marked against the base: by their copies' exact forms, and all new
//! where the branch changed a file with a block the base could not read (duplication in Vue templates
//! and CSS spec READ-4, TELL-2, TELL-4, TRY-1).

#[expect(
    dead_code,
    reason = "the shared project helpers include running `graph` and reading a stopped run or a document's paths and notice kinds, which these tests do not need"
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

/// The one run of the report `audit` prints against the branch `main`, looking for duplication.
fn compared(project: &Project) -> Value {
    let hand_off = declaring(project, json!({ "duplicationMinimum": 20 }));
    let report = printed(&project.start("audit", |binary| {
        binary.args(["--hand-off", &hand_off, "--base", "main"]);
    }));

    report["runs"][0].clone()
}

/// The duplication results of a run, in its order: each with its message and whether it is new or
/// inherited.
fn results(run: &Value) -> Vec<(&str, &str)> {
    run["results"]
        .as_array()
        .expect("a list of results")
        .iter()
        .filter(|result| result["ruleId"] == json!("duplication"))
        .map(|result| {
            (
                result["message"]["text"].as_str().expect("a message"),
                result["baselineState"].as_str().expect("a state"),
            )
        })
        .collect()
}

/// Every result of a run, in its order: each with its rule, whether it is new or inherited, and its
/// message.
fn findings(run: &Value) -> Vec<(&str, &str, &str)> {
    run["results"]
        .as_array()
        .expect("a list of results")
        .iter()
        .map(|result| {
            (
                result["ruleId"].as_str().expect("a rule"),
                result["baselineState"].as_str().expect("a state"),
                result["message"]["text"].as_str().expect("a message"),
            )
        })
        .collect()
}

/// The notices of a run of a kind given: each one's sentence, and whether the base's reading gave it.
fn notified<'r>(run: &'r Value, kind: &str) -> Vec<(&'r str, bool)> {
    run["invocations"][0]["toolExecutionNotifications"]
        .as_array()
        .expect("a list of notifications")
        .iter()
        .filter(|notice| notice["descriptor"]["id"] == json!(kind))
        .map(|notice| {
            (
                notice["message"]["text"].as_str().expect("a sentence"),
                notice["properties"]["base"] == json!(true),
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

/// Two other rules under the selector given, lines 1 to 9: a run of 27 tokens on 9 lines.
fn badge(name: &str) -> String {
    format!(
        "{name} {{\n  border-radius: 999px;\n  padding: 0 0.5rem;\n}}\n\n{name}:hover {{\n  background: #eee;\n  \
         cursor: pointer;\n}}\n"
    )
}

/// A Vue component with a style block of the content given on line 5.
fn component(content: &str) -> String {
    format!("<template>\n  <span>{{{{ label }}}}</span>\n</template>\n\n<style>\n{content}</style>\n")
}

#[test]
fn marks_a_group_of_rules_unchanged_or_new_by_its_copies_exact_forms() {
    let project = Project::new("rules-base-exact");

    project
        .write("src/kept-1.css", &badge(".a"))
        .write("src/kept-2.css", &badge(".b"))
        .write("src/edited-1.css", &panel(".c", ".d"))
        .write("src/edited-2.css", &panel(".e", ".f"))
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project
        .write("src/edited-2.css", &panel(".renamed-title", ".renamed-note"))
        .commit();

    // A copy whose selectors were edited keeps the group's fingerprint, and makes it new with what
    // changed, since its exact form holds its selectors (spec TELL-2, TELL-4; duplication spec FRESH-1,
    // FRESH-3).
    assert_eq!(
        results(&compared(&project)),
        [
            (
                "2 copies of a run of 2 CSS rules, 9 lines (28 tokens): `src/edited-1.css` lines 1–10, \
                 `src/edited-2.css` lines 1–10. New or changed since the base: `src/edited-2.css` lines 1–10.",
                "new"
            ),
            (
                "2 copies of a run of 2 CSS rules, 8 lines (27 tokens): `src/kept-1.css` lines 1–9, `src/kept-2.css` \
                 lines 1–9.",
                "unchanged"
            ),
        ]
    );
}

#[test]
fn marks_every_group_of_rules_new_where_the_branch_changed_a_block_the_base_could_not_read() {
    let project = Project::new("rules-base-unreadable");

    project
        .write("src/Panel.vue", &component(".a {\n  display: flex;\n"))
        .write("src/panel.css", &panel(".b", ".c"))
        .write("src/kept-1.css", &badge(".a"))
        .write("src/kept-2.css", &badge(".b"))
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project.write("src/Panel.vue", &component(&panel(".a", ".d"))).commit();

    let run = compared(&project);

    // A copy the branch took out of a block the base could not read cannot be seen there, so every
    // group of rules is new, and a notice says why; the base's notice is marked as the base's (spec
    // READ-4, TELL-4).
    assert_eq!(
        results(&run).iter().map(|(_, state)| *state).collect::<Vec<&str>>(),
        ["new", "new"]
    );
    assert_eq!(
        notified(&run, "duplication-not-compared"),
        [(
            "The branch changed or removed 1 file(s) with a template or style block the base could not read, where \
             a copy it took out cannot be seen, so every duplication finding of markup or rules is new: \
             `src/Panel.vue`.",
            false
        )]
    );
    assert_eq!(
        notified(&run, "duplication-block-not-read"),
        [(
            "The style block on line 5 can't be read from line 6, where a block is opened and never closed, so it \
             is not looked at for duplication.",
            true
        )]
    );
}

#[test]
fn compares_groups_of_rules_where_the_branch_left_a_block_the_base_could_not_read_as_it_was() {
    let project = Project::new("rules-base-unreadable-kept");

    project
        .write("src/Panel.vue", &component(".a {\n  display: flex;\n"))
        .write("src/open.css", ".a {\n")
        .write("src/kept-1.css", &badge(".a"))
        .write("src/kept-2.css", &badge(".b"))
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project.write("src/other.css", ".z { color: red; }\n").commit();

    let run = compared(&project);

    // The blocks the base could not read are as they were, so groups are compared as ever (spec TELL-4).
    assert_eq!(
        results(&run).iter().map(|(_, state)| *state).collect::<Vec<&str>>(),
        ["unchanged"]
    );
    assert_eq!(notified(&run, "duplication-not-compared"), []);
}

#[test]
fn compares_groups_of_rules_where_only_the_line_endings_of_a_block_the_base_could_not_read_changed() {
    let project = Project::new("rules-base-unreadable-crlf");
    let unreadable = component(".a {\n  display: flex;\n");

    project
        .write("src/Panel.vue", &unreadable)
        .write("src/kept-1.css", &badge(".a"))
        .write("src/kept-2.css", &badge(".b"))
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project.write("src/Panel.vue", &unreadable.replace('\n', "\r\n"));

    let run = compared(&project);

    // The base's blob has LF and the working tree CRLF, as git's `core.autocrlf` leaves it: line endings
    // change nothing, so the block is as it was and groups are compared as ever (spec TELL-4, MARK-3).
    assert_eq!(
        results(&run).iter().map(|(_, state)| *state).collect::<Vec<&str>>(),
        ["unchanged"]
    );
    assert_eq!(notified(&run, "duplication-not-compared"), []);
}

#[test]
fn compares_groups_of_rules_where_the_branch_changed_a_generated_component_the_base_could_not_read() {
    let project = Project::new("rules-base-unreadable-generated");
    let hand_off = declaring(
        &project,
        json!({ "duplicationMinimum": 20, "generated": ["src/generated/**"] }),
    );

    project
        .write("src/generated/Panel.vue", &component(".a {\n  display: flex;\n"))
        .write("src/kept-1.css", &badge(".a"))
        .write("src/kept-2.css", &badge(".b"))
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project
        .write("src/generated/Panel.vue", &component(&panel(".a", ".d")))
        .commit();

    let report = printed(&project.start("audit", |binary| {
        binary.args(["--hand-off", &hand_off, "--base", "main"]);
    }));
    let run = &report["runs"][0];

    // A generated component holds no copy, at the base or on the branch, so its style block is never
    // read or named, and groups are compared as ever (spec READ-2, READ-3, TELL-4).
    assert_eq!(
        results(run).iter().map(|(_, state)| *state).collect::<Vec<&str>>(),
        ["unchanged"]
    );
    assert_eq!(notified(run, "duplication-not-compared"), []);
    assert_eq!(notified(run, "duplication-block-not-read"), []);
}

#[test]
fn keeps_the_components_script_findings_where_the_base_could_not_read_its_style_block() {
    let script = "<script lang=\"ts\">\nexport const unused = 1;\n\nexport function total(items: number[]) {\n  \
                  const sum = items.reduce((all, item) => all + item, 0);\n  const tax = sum * 0.2;\n  \
                  console.log(sum, tax);\n  return sum + tax;\n}\n</script>\n";
    let broken = format!("{script}\n<style>\n.a {{ color: red; }}\n\n.b {{\n  margin: 0;\n</style>\n");
    let fixed = format!("{script}\n<style>\n.a {{ color: red; }}\n\n.b {{\n  margin: 0;\n}}\n</style>\n");
    let run = |name: &str, first: &str| {
        let project = Project::new(name);

        project
            .write("package.json", "{ \"name\": \"panels\" }\n")
            .write("src/First.vue", first)
            .write("src/Second.vue", script)
            .commit();
        project.git(&["switch", "--quiet", "-c", "branch"]);
        project.write("src/other.css", ".z { color: red; }\n").commit();

        compared(&project)
    };
    let broken_run = run("rules-base-unreadable-script", &broken);
    let fixed_run = run("rules-base-readable-script", &fixed);

    // The style block can't be read on the branch or at the base; the run goes on, and the component's
    // script duplication and dead-code findings, new or inherited, are what they are with the block
    // fixed (spec READ-4, TRY-1).
    assert_eq!(findings(&broken_run), findings(&fixed_run));
    assert_eq!(notified(&fixed_run, "duplication-block-not-read"), []);
    assert!(
        findings(&broken_run)
            .iter()
            .any(|(rule, state, _)| *rule == "duplication" && *state == "unchanged")
    );
    assert!(
        broken_run["results"]
            .as_array()
            .expect("a list of results")
            .iter()
            .any(|result| {
                result["ruleId"] == json!("unused-file")
                    && result["baselineState"] == json!("unchanged")
                    && result["locations"][0]["physicalLocation"]["artifactLocation"]["uri"] == json!("src/First.vue")
            })
    );
    assert_eq!(notified(&broken_run, "duplication-not-compared"), []);
    assert_eq!(
        notified(&broken_run, "duplication-block-not-read"),
        [
            (
                "The style block on line 12 can't be read from line 15, where a block is opened and never closed, so \
                 it is not looked at for duplication.",
                false
            ),
            (
                "The style block on line 12 can't be read from line 15, where a block is opened and never closed, so \
                 it is not looked at for duplication.",
                true
            )
        ]
    );
    // Both notices name the component, the base's as well as the branch's (spec READ-4).
    assert_eq!(
        broken_run["invocations"][0]["toolExecutionNotifications"]
            .as_array()
            .expect("a list of notifications")
            .iter()
            .filter(|notice| notice["descriptor"]["id"] == json!("duplication-block-not-read"))
            .map(|notice| notice["locations"][0]["physicalLocation"]["artifactLocation"]["uri"].as_str())
            .collect::<Vec<Option<&str>>>(),
        [Some("src/First.vue"), Some("src/First.vue")]
    );
}
