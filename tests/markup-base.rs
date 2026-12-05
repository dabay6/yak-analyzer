//! Runs the built binary's `audit --base` on made-up projects with Vue components, and checks how groups
//! of markup are marked against the base: by their copies' exact forms, and all new where the branch
//! changed a file with a template the base could not read (duplication in Vue templates and CSS spec
//! READ-4, TELL-2, TELL-4, TRY-1).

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

/// A Vue component whose template holds the markup given, from line 2.
fn component(markup: &str) -> String {
    format!("<template>\n{markup}</template>\n")
}

/// A section of the view given, lines 2 to 8 of a component: one element of 77 tokens, whose classes, id
/// and test hook carry the view's name.
fn section(view: &str) -> String {
    format!(
        "  <section v-for=\"group in groups\" :key=\"group.id\" class=\"{view}-section\" id=\"{view}\">\n    \
         <h2 class=\"{view}-title\" data-test=\"{view}-title\">\n      {{{{ group.title }}}}\n      \
         <span class=\"{view}-count\">{{{{ format(group.count) }}}}</span>\n    </h2>\n    \
         <p v-if=\"group.late\" class=\"{view}-note\"><app-icon icon=\"clock\" /> Late</p>\n  </section>\n"
    )
}

/// A card of the view given, lines 2 to 6 of a component: one element of 47 tokens.
fn card(view: &str) -> String {
    format!(
        "  <article class=\"{view}-card\">\n    <img :src=\"item.image\" alt=\"\" />\n    \
         <h3>{{{{ item.name }}}}</h3>\n    <button type=\"button\" @click=\"open(item)\">Open</button>\n  \
         </article>\n"
    )
}

/// A template that can't be read: its `<span>`, on line 3, is never closed.
const BROKEN: &str = "<template>\n  <div>\n    <span>\n  </div>\n</template>\n";

#[test]
fn marks_a_group_of_markup_unchanged_or_new_by_its_copies_exact_forms() {
    let project = Project::new("markup-base-exact");

    project
        .write("src/kept-1.vue", &component(&card("a")))
        .write("src/kept-2.vue", &component(&card("b")))
        .write("src/edited-1.vue", &component(&section("c")))
        .write("src/edited-2.vue", &component(&section("d")))
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project
        .write("src/edited-2.vue", &component(&section("renamed")))
        .commit();

    // A copy whose classes, id and test hook were edited keeps the group's fingerprint, and makes it new
    // with what changed, since its exact form holds them (spec TELL-2, TELL-4; duplication spec FRESH-1,
    // FRESH-3).
    assert_eq!(
        results(&compared(&project)),
        [
            (
                "2 copies of one markup item, 7 lines (77 tokens): `src/edited-1.vue` lines 2–8, `src/edited-2.vue` \
                 lines 2–8. New or changed since the base: `src/edited-2.vue` lines 2–8.",
                "new"
            ),
            (
                "2 copies of one markup item, 5 lines (47 tokens): `src/kept-1.vue` lines 2–6, `src/kept-2.vue` lines \
                 2–6.",
                "unchanged"
            ),
        ]
    );
}

#[test]
fn marks_every_group_of_markup_new_where_the_branch_changed_a_template_the_base_could_not_read() {
    let project = Project::new("markup-base-unreadable");

    project
        .write("src/Panel.vue", BROKEN)
        .write("src/Other.vue", &component(&section("other")))
        .write("src/kept-1.vue", &component(&card("a")))
        .write("src/kept-2.vue", &component(&card("b")))
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project.write("src/Panel.vue", &component(&section("panel"))).commit();

    let run = compared(&project);

    // A copy the branch took out of a template the base could not read cannot be seen there, so every
    // group of markup is new, and a notice says why; the base's notice is marked as the base's (spec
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
            "The template block on line 1 can't be read from line 3, where an element is opened and never closed, \
             so it is not looked at for duplication.",
            true
        )]
    );
}

#[test]
fn compares_groups_of_markup_where_the_branch_left_a_template_the_base_could_not_read_as_it_was() {
    let project = Project::new("markup-base-unreadable-kept");

    project
        .write("src/Panel.vue", BROKEN)
        .write("src/kept-1.vue", &component(&card("a")))
        .write("src/kept-2.vue", &component(&card("b")))
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project.write("src/Other.vue", &component("  <hr />\n")).commit();

    let run = compared(&project);

    // The template the base could not read is as it was, so groups are compared as ever (spec TELL-4).
    assert_eq!(
        results(&run).iter().map(|(_, state)| *state).collect::<Vec<&str>>(),
        ["unchanged"]
    );
    assert_eq!(notified(&run, "duplication-not-compared"), []);
}

#[test]
fn keeps_the_components_script_findings_where_the_base_could_not_read_its_template() {
    let script = "<script lang=\"ts\">\nexport const unused = 1;\n\nexport function total(items: number[]) {\n  \
                  const sum = items.reduce((all, item) => all + item, 0);\n  const tax = sum * 0.2;\n  \
                  console.log(sum, tax);\n  return sum + tax;\n}\n</script>\n";
    let broken = format!("<template>\n  <div>\n    <span>\n  </div>\n</template>\n\n{script}");
    let fixed = format!("<template>\n  <div>\n    <span></span>\n  </div>\n</template>\n\n{script}");
    let run = |name: &str, first: &str| {
        let project = Project::new(name);

        project
            .write("package.json", "{ \"name\": \"views\" }\n")
            .write("src/First.vue", first)
            .write("src/Second.vue", script)
            .commit();
        project.git(&["switch", "--quiet", "-c", "branch"]);
        project.write("src/Other.vue", &component("  <hr />\n")).commit();

        compared(&project)
    };
    let broken_run = run("markup-base-unreadable-script", &broken);
    let fixed_run = run("markup-base-readable-script", &fixed);

    // The template can't be read on the branch or at the base; the run goes on, and the component's
    // script duplication and dead-code findings, new or inherited, are what they are with the template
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
                "The template block on line 1 can't be read from line 3, where an element is opened and never \
                 closed, so it is not looked at for duplication.",
                false
            ),
            (
                "The template block on line 1 can't be read from line 3, where an element is opened and never \
                 closed, so it is not looked at for duplication.",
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
