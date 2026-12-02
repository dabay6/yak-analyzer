//! Runs the built binary's `duplication`, `audit` and `graph` on made-up projects with Vue components,
//! and checks the groups of rules their plain-CSS style blocks hold, with a stylesheet's, and what is
//! said of a style block that is not read (duplication in Vue templates and CSS spec READ-3 to READ-5,
//! RULE-5, BIG-4, TELL-1, TRY-1, TRY-2).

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

/// Two rules under the class given, lines 10 to 19 of a component: a run of 29 tokens.
fn rules(class: &str) -> String {
    format!(
        ".{class} {{\n  display: flex;\n  gap: 0.5rem;\n  align-items: center;\n}}\n\n.{class} svg {{\n  flex: none;\n  \
         width: 1rem;\n}}\n"
    )
}

/// A component whose style block's start tag and content are given, on line 9.
fn component(style: &str, content: &str) -> String {
    format!(
        "<template>\n  <div class=\"panel\">{{{{ title }}}}</div>\n</template>\n\n<script setup lang=\"ts\">\n\
         defineProps<{{ title: string }}>();\n</script>\n\n{style}\n{content}</style>\n"
    )
}

#[test]
fn finds_the_same_rules_in_two_style_blocks_and_a_stylesheet() {
    let project = Project::new("style-blocks-found");

    project
        .write("src/SetsPanel.vue", &component("<style scoped>", &rules("sets-note")))
        .write("src/ExtrasPanel.vue", &component("<style>", &rules("extras-note")))
        .write(
            "src/OtherPanel.vue",
            &component("<style lang=\"css\">", &rules("other-note")),
        )
        .write("src/shared.css", &rules("shared-note"))
        .commit();

    // The rules are counted in the file, and a style block's rules and a stylesheet's can be copies
    // (spec READ-5, RULE-5).
    assert_eq!(
        groups(&looking(&project, json!({ "duplicationMinimum": 20 }))),
        [(
            "rules",
            2,
            vec![
                ("src/ExtrasPanel.vue", 10, 19),
                ("src/OtherPanel.vue", 10, 19),
                ("src/SetsPanel.vue", 10, 19),
                ("src/shared.css", 1, 10),
            ]
        )]
    );
}

#[test]
fn names_a_style_block_in_another_language_and_passes_over_one_with_a_src() {
    let project = Project::new("style-blocks-languages");

    project
        .write("src/Sass.vue", &component("<style lang=\"scss\">", &rules("a")))
        .write("src/Linked.vue", &component("<style src=\"./linked.css\">", ""))
        .write("src/linked.css", &rules("b"))
        .write("src/plain.css", &rules("c"))
        .commit();

    let document = looking(&project, json!({ "duplicationMinimum": 20 }));

    // The `scss` block is named and not read; the block with a `src` gets no notice, and the stylesheet
    // it names is read as any is (spec READ-3).
    assert_eq!(
        said(&document, "vue-block-not-read"),
        [(
            "src/Sass.vue",
            "The style block on line 9 is in the language `scss`, which the analyzer does not read, so it is not \
             looked at for duplication."
        )]
    );
    assert_eq!(
        groups(&document),
        [("rules", 2, vec![("src/linked.css", 1, 10), ("src/plain.css", 1, 10)])]
    );
}

#[test]
fn names_a_style_block_it_cannot_read_and_keeps_the_components_other_findings() {
    let script = "<script lang=\"ts\">\nexport const unused = 1;\n\nexport function total(items: number[]) {\n  \
                  const sum = items.reduce((all, item) => all + item, 0);\n  const tax = sum * 0.2;\n  \
                  console.log(sum, tax);\n  return sum + tax;\n}\n</script>\n";
    let broken = format!("{script}\n<style>\n.a {{ color: red; }}\n\n.b {{\n  margin: 0;\n</style>\n");
    let fixed = format!("{script}\n<style>\n.a {{ color: red; }}\n\n.b {{\n  margin: 0;\n}}\n</style>\n");
    let run = |name: &str, first: &str| {
        let project = Project::new(name);

        project
            .write(
                "package.json",
                "{ \"name\": \"panels\" }
",
            )
            .write("src/First.vue", first)
            .write("src/Second.vue", script)
            .commit();

        let hand_off = declaring(&project, json!({ "duplicationMinimum": 20 }));

        audited(&project, &["--hand-off", &hand_off])
    };
    let broken_run = run("style-blocks-broken", &broken);
    let fixed_run = run("style-blocks-fixed", &fixed);

    // The run goes on, and the component's dead-code and script duplication findings are what they are
    // with the block fixed (spec READ-4).
    assert_eq!(results(&broken_run), results(&fixed_run));
    assert!(results(&broken_run).iter().any(|(rule, _)| *rule == "duplication"));
    assert!(results(&broken_run).iter().any(|(rule, _)| *rule == "unused-file"));
    assert_eq!(
        broken_run["invocations"][0]["toolExecutionNotifications"]
            .as_array()
            .expect("a list of notifications")
            .iter()
            .filter(|notice| notice["descriptor"]["id"] == json!("duplication-block-not-read"))
            .map(|notice| notice["message"]["text"].as_str().expect("a sentence"))
            .collect::<Vec<&str>>(),
        [
            "The style block on line 12 can't be read from line 15, where a block is opened and never closed, so it \
          is not looked at for duplication."
        ]
    );
}

#[test]
fn names_no_style_block_in_graph_or_where_no_duplication_is_looked_for() {
    let project = Project::new("style-blocks-graph");

    project
        .write("src/Sass.vue", &component("<style lang=\"scss\">", &rules("a")))
        .write("src/Broken.vue", &component("<style>", ".a {\n"))
        .commit();

    let looked = declaring(&project, json!({ "duplicationMinimum": 20 }));
    let not_looked = declaring(&project, json!({}));
    let graph = |hand_off: &str| {
        printed(&project.run(|binary| {
            binary.args(["--hand-off", hand_off]);
        }))
    };
    let looked_graph = graph(&looked);

    // `graph` prints the same with duplication looked for and without, and no notice of a style block
    // (spec READ-3, READ-5).
    assert_eq!(looked_graph, graph(&not_looked));
    assert!(!notices(&looked_graph).contains(&"vue-block-not-read"));
    assert!(!notices(&looked_graph).contains(&"duplication-block-not-read"));

    // With no `duplicationMinimum`, no style block is read or named.
    let run = audited(&project, &["--hand-off", &not_looked]);
    let kinds: Vec<&str> = run["invocations"][0]["toolExecutionNotifications"]
        .as_array()
        .expect("a list of notifications")
        .iter()
        .map(|notice| notice["descriptor"]["id"].as_str().expect("a kind"))
        .collect();

    assert!(!kinds.contains(&"vue-block-not-read"));
    assert!(!kinds.contains(&"duplication-block-not-read"));
}

#[test]
fn finds_the_same_groups_in_components_with_crlf_and_with_lf() {
    let lf = Project::new("style-blocks-lf");
    let crlf = Project::new("style-blocks-crlf");
    let first = component("<style>", &rules("a"));
    let second = component("<style>", &rules("b"));

    lf.write("src/A.vue", &first).write("src/B.vue", &second).commit();
    crlf.write("src/A.vue", &first.replace('\n', "\r\n"))
        .write("src/B.vue", &second.replace('\n', "\r\n"))
        .commit();

    let lf_document = looking(&lf, json!({ "duplicationMinimum": 20 }));
    let crlf_document = looking(&crlf, json!({ "duplicationMinimum": 20 }));

    // Line endings change neither the groups nor their fingerprints (duplication spec DUP-5).
    assert_eq!(groups(&lf_document), groups(&crlf_document));
    assert_eq!(
        lf_document["groups"][0]["fingerprint"],
        crlf_document["groups"][0]["fingerprint"]
    );
    assert_eq!(groups(&lf_document).len(), 1);
}

#[test]
fn reads_and_names_no_style_block_of_a_generated_component() {
    let project = Project::new("style-blocks-generated");

    project
        .write(
            "src/generated/Sass.vue",
            &component("<style lang=\"scss\">", &rules("a")),
        )
        .write("src/generated/Broken.vue", &component("<style>", ".a {\n"))
        .write("src/generated/Plain.vue", &component("<style>", &rules("b")))
        .write("src/plain.css", &rules("c"))
        .commit();

    let document = looking(
        &project,
        json!({ "duplicationMinimum": 20, "generated": ["src/generated/**"] }),
    );

    // Runs of rules are never looked for in a generated file, so its style blocks are neither named nor
    // copies (spec READ-2, READ-3).
    assert_eq!(said(&document, "vue-block-not-read"), []);
    assert_eq!(said(&document, "duplication-block-not-read"), []);
    assert_eq!(groups(&document), []);
}
