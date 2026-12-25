//! Runs the built binary's `duplication`, `audit` and `graph` on made-up projects with Vue components,
//! and checks the groups of markup their templates hold, and what is said of a template that is not read
//! (duplication in Vue templates and CSS spec READ-2 to READ-6, MARK-1 to MARK-5, BIG-1 to BIG-4, TELL-1,
//! TELL-3, TELL-5, TRY-1, TRY-2).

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

/// The notices of a document `duplication` printed of a kind given: each one's file and sentence.
fn said<'d>(document: &'d Value, kind: &str) -> Vec<(&'d str, &'d str)> {
    document["notices"]
        .as_array()
        .expect("a list of notices")
        .iter()
        .filter(|notice| notice["kind"] == json!(kind))
        .map(|notice| {
            (
                notice["file"].as_str().unwrap_or_default(),
                notice["sentence"].as_str().expect("a sentence"),
            )
        })
        .collect()
}

/// The results of a run, in its order: each one's rule and message.
fn results(run: &Value) -> Vec<(&str, &str)> {
    run["results"]
        .as_array()
        .expect("a list of results")
        .iter()
        .map(|result| {
            (
                result["ruleId"].as_str().expect("a rule"),
                result["message"]["text"].as_str().expect("a message"),
            )
        })
        .collect()
}

/// The notices of a run of a kind given, as `audit` prints them: each one's file and sentence.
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

/// A Vue component whose template holds the markup given, from line 2.
fn component(markup: &str) -> String {
    format!("<template>\n{markup}</template>\n")
}

/// A section of the view given, lines 2 to 8 of a component: one element of 77 tokens, whose classes, id
/// and test hook carry the view's name. Its start tag and heading are 53 tokens on lines 2 to 6.
fn section(view: &str) -> String {
    format!(
        "  <section v-for=\"group in groups\" :key=\"group.id\" class=\"{view}-section\" id=\"{view}\">\n    \
         <h2 class=\"{view}-title\" data-test=\"{view}-title\">\n      {{{{ group.title }}}}\n      \
         <span class=\"{view}-count\">{{{{ format(group.count) }}}}</span>\n    </h2>\n    \
         <p v-if=\"group.late\" class=\"{view}-note\"><app-icon icon=\"clock\" /> Late</p>\n  </section>\n"
    )
}

/// The section of the view given, re-indented and rewrapped, lines 2 to 14 of a component.
fn rewrapped(view: &str) -> String {
    format!(
        "      <section\n        v-for=\"group  in  groups\"\n        :key=\"group.id\"\n        \
         class=\"{view}-section\"\n        id=\"{view}\"\n      >\n        \
         <h2 class=\"{view}-title\" data-test=\"{view}-title\">{{{{group.title}}}}\n          \
         <span class=\"{view}-count\">{{{{format(group.count)}}}}</span></h2>\n        \
         <p v-if=\"group.late\" class=\"{view}-note\">\n          <app-icon icon=\"clock\"/>\n          Late\n        \
         </p>\n      </section>\n"
    )
}

#[test]
fn finds_sections_that_differ_only_in_free_attributes_as_one_group() {
    let project = Project::new("templates-found");

    project
        .write("src/SetsView.vue", &component(&section("sets")))
        .write("src/ExtrasView.vue", &component(&section("extras")))
        .commit();

    let hand_off = declaring(&project, json!({ "duplicationMinimum": 60 }));

    // Classes, ids and test hooks may differ; the element is one item of the top level, and the runs
    // inside it are hidden behind it (spec MARK-1 to MARK-3, BIG-1, BIG-4, TELL-1).
    assert_eq!(
        groups(&looking(&project, json!({ "duplicationMinimum": 60 }))),
        [(
            "markup",
            1,
            vec![("src/ExtrasView.vue", 2, 8), ("src/SetsView.vue", 2, 8)]
        )]
    );
    assert_eq!(
        results(&audited(&project, &["--hand-off", &hand_off]))
            .into_iter()
            .filter(|(rule, _)| *rule == "duplication")
            .collect::<Vec<(&str, &str)>>(),
        [(
            "duplication",
            "2 copies of one markup item, 7 lines (77 tokens): `src/ExtrasView.vue` lines 2–8, `src/SetsView.vue` \
             lines 2–8."
        )]
    );
}

#[test]
fn finds_no_sections_that_differ_in_anything_but_free_attributes() {
    let project = Project::new("templates-not-found");

    project
        .write("src/SetsView.vue", &component(&section("sets")))
        .write(
            "src/IconView.vue",
            &component(&section("icon").replace("icon=\"clock\"", "icon=\"bell\"")),
        )
        .write(
            "src/BoundView.vue",
            &component(&section("bound").replace("group.late", "group.early")),
        )
        .write(
            "src/TextView.vue",
            &component(&section("text").replace("Late", "Early")),
        )
        .write(
            "src/ShownView.vue",
            &component(&section("shown").replace("format(group.count)", "group.count")),
        )
        .write(
            "src/BareView.vue",
            &component(&section("bare").replace(" id=\"bare\"", "")),
        )
        .commit();

    // A static value that is not free, a directive's expression, a text, an interpolation, or a free
    // attribute in one copy only, each tells the sections apart (spec MARK-2 to MARK-4).
    assert_eq!(groups(&looking(&project, json!({ "duplicationMinimum": 60 }))), []);
}

#[test]
fn finds_a_run_of_a_start_tag_and_its_first_children_where_a_later_child_differs() {
    let project = Project::new("templates-run");

    project
        .write("src/SetsView.vue", &component(&section("sets")))
        .write(
            "src/ExtrasView.vue",
            &component(&section("extras").replace("Late", "Early")),
        )
        .commit();

    // The section's start tag and its heading are a run of its list, though its paragraph differs (spec
    // MARK-1).
    assert_eq!(
        groups(&looking(&project, json!({ "duplicationMinimum": 50 }))),
        [(
            "markup",
            2,
            vec![("src/ExtrasView.vue", 2, 6), ("src/SetsView.vue", 2, 6)]
        )]
    );
}

#[test]
fn finds_the_same_markup_reindented_and_rewrapped_with_one_fingerprint() {
    let alike = Project::new("templates-alike");
    let rewrapped_project = Project::new("templates-rewrapped");

    alike
        .write("src/SetsView.vue", &component(&section("sets")))
        .write("src/ExtrasView.vue", &component(&section("extras")))
        .commit();
    rewrapped_project
        .write("src/SetsView.vue", &component(&section("sets")))
        .write("src/ExtrasView.vue", &component(&rewrapped("extras")))
        .commit();

    let document = looking(&rewrapped_project, json!({ "duplicationMinimum": 60 }));

    // White space between nodes, indentation and line breaks are not compared (spec MARK-1, MARK-3,
    // MARK-4, TELL-3).
    assert_eq!(
        groups(&document),
        [(
            "markup",
            1,
            vec![("src/ExtrasView.vue", 2, 14), ("src/SetsView.vue", 2, 8)]
        )]
    );
    assert_eq!(
        fingerprint(&document),
        fingerprint(&looking(&alike, json!({ "duplicationMinimum": 60 })))
    );
}

#[test]
fn finds_no_group_in_shared_components_used_with_their_own_labels_and_bindings() {
    let project = Project::new("templates-shared-components");

    project
        .write(
            "src/ProfileForm.vue",
            &component(
                "  <form class=\"profile-form\" @submit.prevent=\"save\">\n    \
                 <app-field label=\"Name\" v-model=\"form.name\" :size=\"12\" />\n    \
                 <app-field label=\"Email\" v-model=\"form.email\" :size=\"24\" />\n    \
                 <app-field label=\"Phone\" v-model=\"form.phone\" :size=\"16\" />\n  </form>\n",
            ),
        )
        .write(
            "src/AccountForm.vue",
            &component(
                "  <form class=\"account-form\" @submit.prevent=\"save\">\n    \
                 <app-field label=\"Login\" v-model=\"form.login\" :size=\"10\" />\n    \
                 <app-field label=\"Password\" v-model=\"form.password\" :size=\"20\" />\n    \
                 <app-field label=\"Recovery\" v-model=\"form.recovery\" :size=\"30\" />\n  </form>\n",
            ),
        )
        .commit();

    // The same components with their own labels and bindings are no copy (spec MARK-3).
    assert_eq!(groups(&looking(&project, json!({ "duplicationMinimum": 20 }))), []);
}

#[test]
fn names_a_template_in_another_language_and_passes_over_one_with_a_src() {
    let project = Project::new("templates-languages");

    project
        .write(
            "src/Pug.vue",
            "<template lang=\"pug\">\n  section.a {{ b }}\n</template>\n",
        )
        .write("src/Linked.vue", "<template src=\"./linked.html\"></template>\n")
        .write(
            "src/Html.vue",
            &format!("<template lang=\"html\">\n{}</template>\n", section("html")),
        )
        .write("src/Plain.vue", &component(&section("plain")))
        .commit();

    let document = looking(&project, json!({ "duplicationMinimum": 60 }));

    // The `pug` template is named and not read; the one with a `src` gets no notice; one in `html` is
    // read as plain markup (spec READ-3).
    assert_eq!(
        said(&document, "vue-block-not-read"),
        [(
            "src/Pug.vue",
            "The template block on line 1 is in the language `pug`, which the analyzer does not read, so it is \
             not looked at for duplication."
        )]
    );
    assert_eq!(
        groups(&document),
        [("markup", 1, vec![("src/Html.vue", 2, 8), ("src/Plain.vue", 2, 8)])]
    );
}

#[test]
fn names_a_template_it_cannot_read_and_keeps_the_components_other_findings() {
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

        let hand_off = declaring(&project, json!({ "duplicationMinimum": 20 }));

        audited(&project, &["--hand-off", &hand_off])
    };
    let broken_run = run("templates-broken", &broken);
    let fixed_run = run("templates-fixed", &fixed);

    // The run goes on, and the component's dead-code and script duplication findings are what they are
    // with the template fixed (spec READ-4).
    assert_eq!(results(&broken_run), results(&fixed_run));
    assert!(results(&broken_run).iter().any(|(rule, _)| *rule == "duplication"));
    assert!(results(&broken_run).iter().any(|(rule, _)| *rule == "unused-file"));
    assert_eq!(
        notified(&broken_run, "duplication-block-not-read"),
        [(
            "src/First.vue",
            "The template block on line 1 can't be read from line 3, where an element is opened and never closed, \
             so it is not looked at for duplication."
        )]
    );
}

#[test]
fn names_no_template_in_graph_or_where_no_duplication_is_looked_for() {
    let project = Project::new("templates-graph");

    project
        .write(
            "src/Pug.vue",
            "<template lang=\"pug\">\n  section.a {{ b }}\n</template>\n",
        )
        .write("src/Broken.vue", &component("  <div>\n"))
        .commit();

    let looked = declaring(&project, json!({ "duplicationMinimum": 20 }));
    let not_looked = declaring(&project, json!({}));
    let graph = |hand_off: &str| {
        printed(&project.run(|binary| {
            binary.args(["--hand-off", hand_off]);
        }))
    };
    let looked_graph = graph(&looked);

    // `graph` prints the same with duplication looked for and without, and no notice of a template
    // (spec READ-3, READ-5).
    assert_eq!(looked_graph, graph(&not_looked));
    assert!(!notices(&looked_graph).contains(&"vue-block-not-read"));
    assert!(!notices(&looked_graph).contains(&"duplication-block-not-read"));

    // With no `duplicationMinimum`, no template is read or named.
    let run = audited(&project, &["--hand-off", &not_looked]);

    assert_eq!(notified(&run, "vue-block-not-read"), []);
    assert_eq!(notified(&run, "duplication-block-not-read"), []);
}

#[test]
fn names_a_template_nested_past_the_limit_and_reads_one_nested_to_it() {
    let project = Project::new("templates-deep");
    let nested = |depth: usize| component(&format!("{}{}", "<div>\n".repeat(depth), "</div>\n".repeat(depth)));

    project
        .write("src/SetsView.vue", &component(&section("sets")))
        .write("src/ExtrasView.vue", &component(&section("extras")))
        .write("src/Deep.vue", &nested(257))
        .write("src/Deepest.vue", &nested(256))
        .commit();

    let hand_off = declaring(&project, json!({ "duplicationMinimum": 60 }));
    let run = audited(&project, &["--hand-off", &hand_off]);

    // The built binary reads elements nested as deep as the limit allows, names the one nested deeper,
    // and goes on (spec READ-4, READ-6).
    assert_eq!(
        notified(&run, "duplication-block-not-read"),
        [(
            "src/Deep.vue",
            "The template block on line 1 can't be read from line 258, where elements nest more than 256 deep, so \
             it is not looked at for duplication."
        )]
    );
    assert_eq!(
        results(&run).iter().filter(|(rule, _)| *rule == "duplication").count(),
        1
    );
}

#[test]
fn finds_the_same_groups_in_templates_with_crlf_and_with_lf() {
    let lf = Project::new("templates-lf");
    let crlf = Project::new("templates-crlf");
    let first = component(&section("sets"));
    let second = component(&section("extras"));

    lf.write("src/SetsView.vue", &first)
        .write("src/ExtrasView.vue", &second)
        .commit();
    crlf.write("src/SetsView.vue", &first.replace('\n', "\r\n"))
        .write("src/ExtrasView.vue", &second.replace('\n', "\r\n"))
        .commit();

    let lf_document = looking(&lf, json!({ "duplicationMinimum": 60 }));
    let crlf_document = looking(&crlf, json!({ "duplicationMinimum": 60 }));

    // Line endings change neither the groups nor their fingerprints (spec MARK-3; duplication spec
    // DUP-5).
    assert_eq!(groups(&lf_document), groups(&crlf_document));
    assert_eq!(fingerprint(&lf_document), fingerprint(&crlf_document));
    assert_eq!(groups(&lf_document).len(), 1);
}

#[test]
fn reads_and_names_no_template_of_a_generated_component() {
    let project = Project::new("templates-generated");

    project
        .write(
            "src/generated/Pug.vue",
            "<template lang=\"pug\">\n  section.a {{ b }}\n</template>\n",
        )
        .write("src/generated/Broken.vue", &component("  <div>\n"))
        .write("src/generated/SetsView.vue", &component(&section("sets")))
        .write("src/generated/ExtrasView.vue", &component(&section("extras")))
        .commit();

    let document = looking(
        &project,
        json!({ "duplicationMinimum": 60, "generated": ["src/generated/**"] }),
    );

    // Runs of markup are never looked for in a generated file, so its templates are neither named nor
    // copies (spec READ-2, READ-3).
    assert_eq!(said(&document, "vue-block-not-read"), []);
    assert_eq!(said(&document, "duplication-block-not-read"), []);
    assert_eq!(groups(&document), []);
}

#[test]
fn lists_groups_of_markup_with_groups_of_every_other_kind() {
    let project = Project::new("templates-all-kinds");
    let body = "  const total = items.reduce((sum, item) => sum + item.price, 0);\n  const tax = total * 0.2;\n  \
                console.log(total, tax);\n  return total + tax;\n";
    let settings = "  retries: 3,\n  timeout: 500,\n  backoff: \"linear\",\n";
    let rules = ".a {\n  display: flex;\n  gap: 0.5rem;\n  align-items: center;\n}\n";

    project
        .write("src/a.ts", &format!("export function a(items) {{\n{body}}}\n"))
        .write("src/b.ts", &format!("export function b(items) {{\n{body}}}\n"))
        .write(
            "src/c.ts",
            &format!("export const c = {{\n  name: \"c\",\n{settings}}};\n"),
        )
        .write("src/d.ts", &format!("export const d = {{\n  id: 4,\n{settings}}};\n"))
        .write("src/one.css", rules)
        .write("src/two.css", rules)
        .write("src/SetsView.vue", &component(&section("sets")))
        .write("src/ExtrasView.vue", &component(&section("extras")))
        .commit();

    let document = looking(&project, json!({ "duplicationMinimum": 10 }));
    let mut kinds: Vec<&str> = groups(&document).into_iter().map(|(kind, ..)| kind).collect();

    kinds.sort_unstable();
    kinds.dedup();

    // The command lists every kind, each with its kind and length (spec TELL-5).
    assert_eq!(kinds, ["markup", "properties", "rules", "statements"]);
}

#[test]
fn keeps_a_group_of_markup_accepted_when_the_classes_of_a_copy_change() {
    let project = Project::new("templates-accepted");
    let edited = Project::new("templates-accepted-edited");

    project
        .write("src/SetsView.vue", &component(&section("sets")))
        .write("src/ExtrasView.vue", &component(&section("extras")))
        .commit();
    edited
        .write("src/SetsView.vue", &component(&section("sets")))
        .write("src/ExtrasView.vue", &component(&section("renamed")))
        .commit();

    let accepted = format!(
        "{}/2",
        fingerprint(&looking(&project, json!({ "duplicationMinimum": 60 })))
    );
    let document = looking(
        &edited,
        json!({ "duplicationMinimum": 60, "duplicationAccepted": [accepted] }),
    );

    // Free attributes' values are not in the fingerprint, so the group stays accepted, and is not listed
    // (spec TELL-3).
    assert_eq!(document["groups"], json!([]));
    assert!(!notices(&document).contains(&"accepted-group-not-found"));
}
