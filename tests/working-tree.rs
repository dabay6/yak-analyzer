//! Runs the built binary on made-up projects whose working trees git and the in-process reader could read
//! differently, each both ways, and checks that they read them the same; and checks when the reader falls
//! back to git, and that it starts no git (entry points at fallow's time spec SAME-2 to SAME-4, SAME-6,
//! WT-1 to WT-11).

#[expect(
    dead_code,
    reason = "the shared project helpers include running `graph` alone and writing a hand-off file, which these tests do not need"
)]
#[path = "support/project.rs"]
mod project;

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

use project::{Project, READ_THROUGH_GIT, notices, paths, printed, stopped};

/// The document `graph` prints for the checkout, read both ways and the same, after checking that the
/// in-process run read the working tree itself (spec SAME-1).
fn in_process(project: &Project, change: impl Fn(&mut Command)) -> Value {
    let document = printed(&project.run(change));

    assert!(
        !notices(&document).contains(&"read-through-git"),
        "the working tree was read through git: {document}"
    );

    document
}

/// What an import of a file leads to, as `graph` prints it.
fn outcome<'a>(document: &'a Value, path: &str, specifier: &str) -> &'a Value {
    document["files"]
        .as_array()
        .expect("a list of files")
        .iter()
        .find(|file| file["path"] == json!(path))
        .and_then(|file| file["imports"].as_array())
        .and_then(|imports| imports.iter().find(|import| import["specifier"] == json!(specifier)))
        .map_or_else(|| panic!("{path} imports {specifier}"), |import| &import["outcome"])
}

/// The sentence of the one notice of the kind given.
fn sentence<'a>(document: &'a Value, kind: &str) -> &'a str {
    let found: Vec<&Value> = document["notices"]
        .as_array()
        .expect("a list of notices")
        .iter()
        .filter(|notice| notice["kind"] == json!(kind))
        .collect();

    assert_eq!(found.len(), 1, "{document}");

    found[0]["sentence"].as_str().expect("a sentence")
}

/// A path as git takes it in its settings, with forward slashes.
fn unix(path: &Path) -> String {
    path.to_str()
        .expect("the test's folder is valid UTF-8")
        .replace('\\', "/")
}

/// Records a path in git's index with the mode and content given, and commits it, as a checkout of a
/// repository that already held it would.
fn record(project: &Project, mode: &str, path: &str, content: &str) {
    let source = project.home.join("recorded-content");

    fs::write(&source, content).expect("the content can be written");

    let blob = project.git(&["hash-object", "-w", &unix(&source)]);

    project.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("{mode},{},{path}", blob.trim()),
    ]);
    project.git(&["commit", "--quiet", "--message", "a recorded path"]);
}

/// A folder beside the checkout, made new, for a test's settings files.
fn beside(project: &Project, name: &str) -> std::path::PathBuf {
    let folder = project.home.join(name);

    fs::create_dir_all(&folder).expect("the folder can be made");

    folder
}

#[test]
fn a_negated_pattern_counts_in_a_nested_ignore_file_and_not_under_an_ignored_folder() {
    let project = Project::new("tree-negation");

    project
        .write(".gitignore", "*.log\nbuild/\n!build/keep.ts\n")
        .write("logs/.gitignore", "!keep.log\n")
        .commit()
        .write("logs/keep.log", "")
        .write("logs/other.log", "")
        .write("build/keep.ts", "")
        .write("build/out.ts", "");

    let document = in_process(&project, |_| {});

    assert_eq!(paths(&document), [".gitignore", "logs/.gitignore", "logs/keep.log"]);
}

#[test]
fn a_tracked_file_stays_listed_inside_an_ignored_folder_and_under_a_pattern_that_matches_it() {
    let project = Project::new("tree-tracked-ignored");

    project.write("vendor/kept.ts", "").write("made.ts", "").commit();
    project
        .write(".gitignore", "vendor/\nmade.ts\n")
        .write("vendor/new.ts", "");

    let document = in_process(&project, |_| {});

    assert_eq!(paths(&document), [".gitignore", "made.ts", "vendor/kept.ts"]);
}

#[test]
fn a_pattern_whose_letter_case_differs_does_not_ignore_and_an_ignore_file_of_another_tool_counts_for_nothing() {
    let project = Project::new("tree-case-and-other-tools");

    project
        .write(".gitignore", "*.LOG\n")
        .write(".ignore", "notes.ts\n")
        .write(".rgignore", "notes.ts\n")
        .commit()
        .write("debug.log", "")
        .write("notes.ts", "");

    let document = in_process(&project, |_| {});

    assert_eq!(
        paths(&document),
        [".gitignore", ".ignore", ".rgignore", "debug.log", "notes.ts"]
    );
}

#[test]
fn the_exclude_file_of_the_common_folder_is_read_in_the_main_checkout_and_in_a_linked_worktree() {
    let project = Project::new("tree-info-exclude");

    project.write("src/main.ts", "").commit();
    project.git(&[
        "worktree",
        "add",
        "--quiet",
        &unix(&project.home.join("linked")),
        "-b",
        "linked",
    ]);
    project
        .write(".git/info/exclude", "local/\n")
        .write("local/only.ts", "");
    fs::create_dir_all(project.home.join("linked/local")).expect("the folder can be made");
    fs::write(project.home.join("linked/local/only.ts"), "").expect("the file can be written");
    fs::write(project.home.join("linked/kept.ts"), "").expect("the file can be written");

    assert_eq!(paths(&in_process(&project, |_| {})), ["src/main.ts"]);
    assert_eq!(
        paths(&in_process(&project, |binary| {
            binary.current_dir(project.home.join("linked"));
        })),
        ["kept.ts", "src/main.ts"]
    );
}

#[test]
fn a_linked_worktree_with_a_split_index_is_read_through_git_and_the_main_checkout_is_not() {
    let project = Project::new("tree-split-worktree");

    project.write("src/main.ts", "").commit();
    project.git(&[
        "worktree",
        "add",
        "--quiet",
        &unix(&project.home.join("linked")),
        "-b",
        "linked",
    ]);
    project.git(&[
        "-C",
        &unix(&project.home.join("linked")),
        "update-index",
        "--split-index",
    ]);

    let linked = printed(&project.run(|binary| {
        binary.current_dir(project.home.join("linked"));
    }));

    assert_eq!(paths(&linked), ["src/main.ts"]);
    assert_eq!(
        sentence(&linked, "read-through-git"),
        "The working tree is read through git, since the index is a split index."
    );
    assert_eq!(paths(&in_process(&project, |_| {})), ["src/main.ts"]);
}

#[test]
fn an_excludes_file_is_found_through_home_the_global_settings_and_their_default() {
    let project = Project::new("tree-excludes-file");

    project.write("src/main.ts", "").commit();
    project
        .write("from-home/a.ts", "")
        .write("from-global/a.ts", "")
        .write("from-default/a.ts", "")
        .write("kept.ts", "");

    let home = beside(&project, "home");
    let settings = beside(&project, "settings");
    let xdg = beside(&project, "xdg");

    fs::write(home.join(".gitconfig"), "[core]\n\texcludesFile = ~/ignored\n").expect("the file can be written");
    fs::write(home.join("ignored"), "from-home/\n").expect("the file can be written");
    fs::write(
        settings.join("global"),
        format!("[core]\n\texcludesFile = {}\n", unix(&settings.join("ignored"))),
    )
    .expect("the file can be written");
    fs::write(settings.join("ignored"), "from-global/\n").expect("the file can be written");
    fs::create_dir_all(xdg.join("git")).expect("the folder can be made");
    fs::write(xdg.join("git/ignore"), "from-default/\n").expect("the file can be written");

    // Through the home folder, with no global settings file named: `~/.gitconfig`, and `~` in its value.
    let through_home = in_process(&project, |binary| {
        binary
            .env_remove("GIT_CONFIG_GLOBAL")
            .env("XDG_CONFIG_HOME", beside(&project, "no-xdg"))
            .env_remove("HOMEDRIVE")
            .env_remove("HOMEPATH");

        if cfg!(windows) {
            binary.env_remove("HOME").env("USERPROFILE", &home);
        } else {
            binary.env("HOME", &home);
        }
    });

    assert_eq!(
        paths(&through_home),
        ["from-default/a.ts", "from-global/a.ts", "kept.ts", "src/main.ts"]
    );

    // Through the global settings file the variable names.
    let through_global = in_process(&project, |binary| {
        binary
            .env("GIT_CONFIG_GLOBAL", settings.join("global"))
            .env("XDG_CONFIG_HOME", &xdg);
    });

    assert_eq!(
        paths(&through_global),
        ["from-default/a.ts", "from-home/a.ts", "kept.ts", "src/main.ts"]
    );

    // With none set, git's default, under `XDG_CONFIG_HOME`.
    let by_default = in_process(&project, |binary| {
        binary.env("XDG_CONFIG_HOME", &xdg);
    });

    assert_eq!(
        paths(&by_default),
        ["from-global/a.ts", "from-home/a.ts", "kept.ts", "src/main.ts"]
    );
}

#[test]
fn an_ignore_file_marked_skip_worktree_is_read_from_the_index() {
    let project = Project::new("tree-skipped-ignore-file");

    project
        .write(".gitignore", "secret/\n")
        .write("src/main.ts", "")
        .commit();
    project.git(&["update-index", "--skip-worktree", ".gitignore"]);
    fs::remove_file(project.root.join(".gitignore")).expect("the file can be removed");
    project.write("secret/key.ts", "");

    assert_eq!(paths(&in_process(&project, |_| {})), ["src/main.ts"]);
}

#[test]
fn a_deleted_and_a_skip_worktree_file_that_a_pattern_matches_are_not_ignored_when_imported() {
    let project = Project::new("tree-held-not-ignored");

    project
        .write("gone.ts", "")
        .write("left.ts", "")
        .write(
            "src/main.ts",
            "import './../gone';\nimport './../left';\nimport './../never';\n",
        )
        .commit()
        .write(".gitignore", "gone.ts\nleft.ts\nnever.ts\n");
    project.git(&["update-index", "--skip-worktree", "left.ts"]);
    fs::remove_file(project.root.join("gone.ts")).expect("the file can be removed");
    fs::remove_file(project.root.join("left.ts")).expect("the file can be removed");

    let document = in_process(&project, |_| {});

    assert_eq!(paths(&document), [".gitignore", "src/main.ts"]);
    assert_eq!(outcome(&document, "src/main.ts", "./../gone"), &json!("unresolved"));
    assert_eq!(outcome(&document, "src/main.ts", "./../left"), &json!("unresolved"));
    assert_eq!(outcome(&document, "src/main.ts", "./../never"), &json!("ignored"));
}

#[test]
fn nested_repositories_submodules_and_links_are_left_out_as_git_leaves_them_out() {
    let other = Project::new("tree-elsewhere-other");

    other.write("other.ts", "").commit();

    let project = Project::new("tree-elsewhere");

    project
        .write(
            "src/main.ts",
            "import '../nested/inner.ts';\nimport '../sub/other.ts';\nimport '../.worktrees/second/src/main.ts';\n\
             import '../stray/loose.ts';\nimport '../tracked-link.ts';\nimport '../as-file.ts';\n",
        )
        .commit();
    project.git(&["submodule", "--quiet", "add", &unix(&other.root), "sub"]);
    project.git(&["commit", "--quiet", "--message", "a submodule"]);
    project.git(&["worktree", "add", "--quiet", ".worktrees/second", "-b", "second"]);
    record(&project, "120000", "tracked-link.ts", "src/main.ts");
    project.git(&["checkout", "--", "tracked-link.ts"]);
    record(&project, "120000", "as-file.ts", "src/main.ts");
    // A link checked out where links cannot be made is an ordinary file holding its target.
    project
        .write("as-file.ts", "src/main.ts")
        .write("nested/inner.ts", "")
        .write("stray/.git", "gitdir: ../nowhere\n")
        .write("stray/loose.ts", "");
    project.git(&["-C", "nested", "init", "--quiet"]);

    let document = in_process(&project, |_| {});

    assert_eq!(paths(&document), [".gitmodules", "src/main.ts", "stray/loose.ts"]);
    assert_eq!(
        outcome(&document, "src/main.ts", "../nested/inner.ts"),
        &json!("outside")
    );
    assert_eq!(outcome(&document, "src/main.ts", "../sub/other.ts"), &json!("outside"));
    assert_eq!(
        outcome(&document, "src/main.ts", "../.worktrees/second/src/main.ts"),
        &json!("outside")
    );
    assert_eq!(outcome(&document, "src/main.ts", "../stray/loose.ts"), &json!("files"));
    assert_eq!(
        outcome(&document, "src/main.ts", "../tracked-link.ts"),
        &json!("outside")
    );
    assert_eq!(outcome(&document, "src/main.ts", "../as-file.ts"), &json!("outside"));
}

/// An untracked link can be made by a test only where the system lets any user make one.
#[cfg(unix)]
#[test]
fn an_untracked_symbolic_link_is_left_out_and_not_followed() {
    let project = Project::new("tree-untracked-link");

    project.write("src/main.ts", "import '../loose.ts';\n").commit();
    std::os::unix::fs::symlink("src", project.root.join("folder-link")).expect("a link can be made");
    std::os::unix::fs::symlink("src/main.ts", project.root.join("loose.ts")).expect("a link can be made");

    let document = in_process(&project, |_| {});

    assert_eq!(paths(&document), ["src/main.ts"]);
    assert_eq!(outcome(&document, "src/main.ts", "../loose.ts"), &json!("outside"));
}

#[test]
fn a_deleted_file_a_sparse_checkout_an_unmerged_entry_and_an_intent_to_add_are_listed_as_git_lists_them() {
    let project = Project::new("tree-index-states");

    project
        .write("src/main.ts", "")
        .write("notes.md", "one\n")
        .write("src/gone.ts", "")
        .write("docs/left.ts", "")
        .commit();
    project.git(&["checkout", "--quiet", "-b", "other"]);
    project.write("notes.md", "two\n").commit();
    project.git(&["checkout", "--quiet", "main"]);
    project.write("notes.md", "three\n").commit();
    // The merge stops on the conflict, leaving stages 1 to 3 of the file.
    let merged = Command::new("git")
        .args([
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.invalid",
            "merge",
            "--quiet",
            "other",
        ])
        .current_dir(&project.root)
        .env("GIT_CONFIG_GLOBAL", project.home.join("none"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git starts");

    assert!(!merged.status.success(), "the merge was meant to conflict");
    project.write("src/new.ts", "");
    project.git(&["add", "--intent-to-add", "src/new.ts"]);
    project.git(&["update-index", "--skip-worktree", "docs/left.ts"]);
    fs::remove_file(project.root.join("src/gone.ts")).expect("the file can be removed");

    assert_eq!(
        paths(&in_process(&project, |_| {})),
        ["notes.md", "src/main.ts", "src/new.ts"]
    );
}

#[test]
fn a_sparse_checkout_without_a_sparse_index_is_read_in_process() {
    let project = Project::new("tree-sparse");

    project
        .write("src/main.ts", "")
        .write("docs/guide.ts", "")
        .write("top.ts", "")
        .commit();
    project.git(&["sparse-checkout", "set", "--no-cone", "/src/"]);

    assert_eq!(paths(&in_process(&project, |_| {})), ["src/main.ts"]);
}

#[test]
fn a_root_below_the_top_takes_the_rules_above_it_and_asks_about_paths_above_it() {
    let project = Project::new("tree-sub-folder");

    project
        .write(".gitignore", "*.gen.ts\nshared/ignored.json\n")
        .write("shared/base.json", "{}")
        .write("app/tsconfig.json", r#"{ "extends": "../shared/base.json" }"#)
        .write(
            "app/tsconfig.ignored.json",
            r#"{ "extends": "../shared/ignored.json" }"#,
        )
        .write(
            "app/tsconfig.missing.json",
            r#"{ "extends": "../shared/missing.json" }"#,
        )
        .write("app/tsconfig.outside.json", r#"{ "extends": "../../outside.json" }"#)
        .write("app/src/main.ts", "")
        .commit()
        .write("shared/ignored.json", "{}")
        .write("app/src/made.gen.ts", "")
        .write("app/src/kept.ts", "");

    let document = in_process(&project, |binary| {
        binary.current_dir(project.root.join("app"));
    });

    assert_eq!(
        paths(&document),
        [
            "src/kept.ts",
            "src/main.ts",
            "tsconfig.ignored.json",
            "tsconfig.json",
            "tsconfig.missing.json",
            "tsconfig.outside.json"
        ]
    );
}

/// A name that is not valid UTF-8 can be made by a test only where the file system takes any bytes.
#[cfg(target_os = "linux")]
#[test]
fn a_tracked_and_an_untracked_name_that_is_not_valid_utf8_are_counted_as_left_out() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let project = Project::new("tree-names");

    project.write("src/main.ts", "").commit();
    fs::write(project.root.join(OsStr::from_bytes(b"tracked-\xff.ts")), "").expect("the file can be written");
    project.git(&["add", "--all"]);
    project.git(&["commit", "--quiet", "--message", "a name"]);
    fs::write(project.root.join(OsStr::from_bytes(b"loose-\xfe.ts")), "").expect("the file can be written");

    let document = in_process(&project, |_| {});

    assert_eq!(paths(&document), ["src/main.ts"]);
    assert!(
        sentence(&document, "names-left-out").starts_with("2 file(s)"),
        "{document}"
    );
}

/// A name in decomposed Unicode is kept as written only by macOS's file systems.
#[cfg(target_os = "macos")]
#[test]
fn a_name_in_decomposed_unicode_is_listed_as_git_lists_it_with_either_setting() {
    for (setting, name) in [("true", "tree-unicode-on"), ("false", "tree-unicode-off")] {
        let project = Project::new(name);

        project.git(&["config", "core.precomposeUnicode", setting]);
        project.write("src/main.ts", "").write("cafe\u{301}.ts", "").commit();
        project.write("ne\u{301}e.ts", "");

        in_process(&project, |_| {});
    }
}

#[test]
fn a_conditional_include_decides_the_excludes_file_as_git_decides_it() {
    let project = Project::new("tree-include-if");
    let settings = beside(&project, "settings");

    project.write("src/main.ts", "").commit();
    project
        .write("by-folder/a.ts", "")
        .write("on-main/a.ts", "")
        .write("on-other/a.ts", "");
    fs::write(
        settings.join("by-folder"),
        format!(
            "[core]\n\texcludesFile = {}\n",
            unix(&settings.join("by-folder.ignore"))
        ),
    )
    .expect("the file can be written");
    fs::write(settings.join("by-folder.ignore"), "by-folder/\n").expect("the file can be written");
    fs::write(
        settings.join("on-main"),
        format!("[core]\n\texcludesFile = {}\n", unix(&settings.join("on-main.ignore"))),
    )
    .expect("the file can be written");
    fs::write(settings.join("on-main.ignore"), "on-main/\n").expect("the file can be written");
    fs::write(
        settings.join("on-other"),
        format!("[core]\n\texcludesFile = {}\n", unix(&settings.join("on-other.ignore"))),
    )
    .expect("the file can be written");
    fs::write(settings.join("on-other.ignore"), "on-other/\n").expect("the file can be written");

    // The folder as git matches a condition against it: real, and on Windows without the `\\?\` the system
    // puts before a real path, which no folder git compares the condition with starts with.
    let real = unix(&fs::canonicalize(project.root.join(".git")).expect("the folder is there"));
    let git_folder = real.strip_prefix("//?/").unwrap_or(&real);

    project.git(&[
        "config",
        &format!("includeIf.gitdir:{git_folder}.path"),
        &unix(&settings.join("by-folder")),
    ]);
    assert_eq!(
        paths(&in_process(&project, |_| {})),
        ["on-main/a.ts", "on-other/a.ts", "src/main.ts"]
    );

    project.git(&["config", "--unset", &format!("includeIf.gitdir:{git_folder}.path")]);
    project.git(&[
        "config",
        "includeIf.onbranch:main.path",
        &unix(&settings.join("on-main")),
    ]);
    project.git(&[
        "config",
        "includeIf.onbranch:other.path",
        &unix(&settings.join("on-other")),
    ]);
    assert_eq!(
        paths(&in_process(&project, |_| {})),
        ["by-folder/a.ts", "on-other/a.ts", "src/main.ts"]
    );

    project.git(&["checkout", "--quiet", "-b", "other"]);
    assert_eq!(
        paths(&in_process(&project, |_| {})),
        ["by-folder/a.ts", "on-main/a.ts", "src/main.ts"]
    );
}

/// A folder no one can open can be made by a test only where the system has such permissions, and only
/// for a user they hold back.
#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_opened_is_left_out_and_said_as_git_warns() {
    use std::os::unix::fs::PermissionsExt;

    // A run that stopped half-way leaves the folder held back, which no new project could then remove.
    let _ = fs::set_permissions(
        Path::new(env!("CARGO_TARGET_TMPDIR")).join("tree-locked/checkout/locked"),
        fs::Permissions::from_mode(0o755),
    );

    let project = Project::new("tree-locked");

    project.write("src/main.ts", "").write("locked/held.ts", "").commit();
    project.write("locked/loose.ts", "");
    fs::set_permissions(project.root.join("locked"), fs::Permissions::from_mode(0o000))
        .expect("the folder's permissions can be set");

    let held_back = fs::read_dir(project.root.join("locked")).is_err();
    let ran = project.run(|_| {});

    fs::set_permissions(project.root.join("locked"), fs::Permissions::from_mode(0o755))
        .expect("the folder's permissions can be set back");

    if held_back {
        let document = printed(&ran);

        assert!(
            sentence(&document, "paths-not-read").starts_with("2 path(s) could not be opened"),
            "{document}"
        );
    }
}

#[test]
fn each_reason_to_read_through_git_falls_back_and_says_why() {
    let reasons = [
        ("tree-fallback-variable", "YAK_ANALYZER_READ_THROUGH_GIT=1 is set"),
        ("tree-fallback-sparse", "the index is a sparse index"),
        ("tree-fallback-corrupt", "the index fails its checksum"),
        ("tree-fallback-format", "the reader cannot open the root's repository"),
    ];

    for (name, reason) in reasons {
        let project = Project::new(name);

        project.write("src/main.ts", "").write("docs/guide.ts", "").commit();

        match name {
            "tree-fallback-sparse" => {
                project.git(&["sparse-checkout", "set", "--cone", "--sparse-index", "src"]);
            }
            "tree-fallback-corrupt" => {
                let index = project.root.join(".git/index");
                let mut bytes = fs::read(&index).expect("the index can be read");
                let last = bytes.len() - 1;

                bytes[last] ^= 0xff;
                fs::write(&index, bytes).expect("the index can be written");
            }
            "tree-fallback-format" => {
                project.git(&["config", "core.repositoryFormatVersion", "2"]);
            }
            _ => {}
        }

        let ran = project
            .binary("graph")
            .env(
                READ_THROUGH_GIT,
                if name == "tree-fallback-variable" { "1" } else { "0" },
            )
            .output()
            .expect("the binary starts");

        if name == "tree-fallback-format" {
            // git refuses what the reader does not read, and its stop is the one printed.
            assert!(
                stopped(&ran).starts_with("yak-analyzer: git cannot read the root"),
                "{reason}"
            );

            continue;
        }

        let document = printed(&ran);

        assert!(
            sentence(&document, "read-through-git").contains(reason),
            "{name}: {document}"
        );
    }
}

#[test]
fn a_root_outside_any_work_tree_stops_with_gits_line() {
    let project = Project::new("tree-no-work-tree");
    let outside = beside(&project, "outside");

    let ran = project.run(|binary| {
        binary
            .current_dir(&outside)
            .env("GIT_CEILING_DIRECTORIES", &project.home);
    });

    assert!(stopped(&ran).starts_with("yak-analyzer: git cannot read the root"));
}

/// A repository owned by another user can be made by a test only where it runs with the power to give a
/// folder away; elsewhere the test has nothing to check.
#[cfg(unix)]
#[test]
fn a_repository_owned_by_another_user_stops_with_gits_line() {
    let project = Project::new("tree-other-owner");

    project.write("src/main.ts", "").commit();

    if std::os::unix::fs::chown(project.root.join(".git"), Some(65_534), Some(65_534)).is_err() {
        return;
    }

    let ran = project.run(|_| {});

    assert!(stopped(&ran).starts_with("yak-analyzer: git cannot read the root"));
}

#[test]
fn graph_entry_points_and_the_tool_read_with_no_git_on_the_path() {
    let project = Project::new("tree-no-git");

    project
        .write(".gitignore", "dist/\n")
        .write("package.json", r#"{ "name": "web", "main": "src/main.ts" }"#)
        .write("src/main.ts", "import './gone';\n")
        .commit()
        .write("dist/out.js", "");

    let empty = beside(&project, "empty-path");

    for command in ["graph", "entry-points"] {
        let with_git = project
            .binary(command)
            .env(READ_THROUGH_GIT, "0")
            .output()
            .expect("the binary starts");
        let without_git = project
            .binary(command)
            .env("PATH", &empty)
            .output()
            .expect("the binary starts");

        assert_eq!(printed(&without_git), printed(&with_git), "{command}");
    }

    let through_git = project
        .binary("graph")
        .env("PATH", &empty)
        .env(READ_THROUGH_GIT, "1")
        .output()
        .expect("the binary starts");

    assert!(stopped(&through_git).contains("which must be on the PATH"));
}

/// A stand-in for git can be put on the `PATH` by a test only where a script is a program.
#[cfg(unix)]
#[test]
fn a_git_on_the_path_is_not_started_when_the_working_tree_is_read_in_process() {
    use std::os::unix::fs::PermissionsExt;

    let project = Project::new("tree-stand-in");

    project.write("src/main.ts", "").commit();

    let bin = beside(&project, "stand-in");
    let git = bin.join("git");
    let ran = project.home.join("stand-in-ran");

    fs::write(
        &git,
        format!(
            "#!/bin/sh
touch '{}'
exit 1
",
            unix(&ran)
        ),
    )
    .expect("the stand-in can be written");
    fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).expect("the stand-in can be made a program");

    for command in ["graph", "entry-points"] {
        printed(
            &project
                .binary(command)
                .env("PATH", &bin)
                .env(READ_THROUGH_GIT, "0")
                .output()
                .expect("the binary starts"),
        );

        assert!(!ran.exists(), "{command} started git");
    }
}

#[test]
fn a_tracked_path_the_disk_holds_as_a_folder_is_listed_as_present_and_the_folder_is_walked() {
    let project = Project::new("tree-file-as-folder");

    // A file that is not a script is listed and never read, so the listing alone is what is seen.
    project.write("src/main.ts", "").write("held.md", "").commit();
    fs::remove_file(project.root.join("held.md")).expect("the file can be removed");
    project.write("held.md/inner.ts", "");

    let document = in_process(&project, |_| {});

    assert_eq!(paths(&document), ["held.md", "held.md/inner.ts", "src/main.ts"]);
}

#[test]
fn a_tracked_script_the_disk_holds_as_a_folder_stops_the_run_as_any_unreadable_script_does() {
    let project = Project::new("tree-script-as-folder");

    project.write("src/main.ts", "").write("held.ts", "").commit();
    fs::remove_file(project.root.join("held.ts")).expect("the file can be removed");
    project.write("held.ts/inner.ts", "");

    let line = stopped(&project.run(|_| {}));

    assert!(line.contains("the file held.ts cannot be read"), "{line}");
}

#[cfg(unix)]
#[test]
fn a_folder_that_can_be_listed_or_gone_into_but_not_both_decides_its_tracked_files_as_git_does() {
    use std::os::unix::fs::PermissionsExt;

    for name in ["tree-unlisted/checkout/unlisted", "tree-unlisted/checkout/unentered"] {
        // A run that stopped half-way leaves the folder held back, which no new project could then remove.
        let _ = fs::set_permissions(
            Path::new(env!("CARGO_TARGET_TMPDIR")).join(name),
            fs::Permissions::from_mode(0o755),
        );
    }

    let project = Project::new("tree-unlisted");

    project
        .write("src/main.ts", "")
        .write("unlisted/held.ts", "")
        .write("unentered/held.ts", "")
        .commit();
    fs::set_permissions(project.root.join("unlisted"), fs::Permissions::from_mode(0o311))
        .expect("the folder's permissions can be set");
    fs::set_permissions(project.root.join("unentered"), fs::Permissions::from_mode(0o644))
        .expect("the folder's permissions can be set");

    let held_back = fs::read_dir(project.root.join("unlisted")).is_err()
        && fs::symlink_metadata(project.root.join("unentered/held.ts")).is_err();
    let ran = project.run(|_| {});

    for name in ["unlisted", "unentered"] {
        fs::set_permissions(project.root.join(name), fs::Permissions::from_mode(0o755))
            .expect("the folder's permissions can be set back");
    }

    if held_back {
        let document = printed(&ran);

        assert_eq!(paths(&document), ["src/main.ts", "unlisted/held.ts"]);
        assert!(
            sentence(&document, "paths-not-read").starts_with("2 path(s) could not be opened"),
            "{document}"
        );
    }
}

#[cfg(any(windows, target_os = "macos"))]
#[test]
fn a_tracked_name_whose_letter_case_differs_on_disk_is_listed_once_by_its_tracked_name() {
    let project = Project::new("tree-letter-case");

    project.write("src/main.ts", "").write("Name.ts", "").commit();
    fs::rename(project.root.join("Name.ts"), project.root.join("name.ts")).expect("the file can be renamed");

    let document = in_process(&project, |_| {});

    // Each reader hands on the disk's spelling as untracked; the file list leaves it out as the same file as
    // the tracked name (reading-a-project spec LIST-10).
    assert_eq!(paths(&document), ["Name.ts", "src/main.ts"]);
    assert!(notices(&document).contains(&"paths-differ-in-case"), "{document}");
}

#[test]
fn a_folder_whose_tracked_files_are_all_skip_worktree_is_listed_as_git_lists_it() {
    let project = Project::new("tree-sparse-folder");

    project
        .write("src/main.ts", "")
        .write("docs/left.ts", "")
        .write("docs/right.ts", "")
        .write("notes/only.ts", "")
        .commit();
    // gix takes a folder of one skip-worktree file and a folder of several by different paths.
    project.git(&[
        "update-index",
        "--skip-worktree",
        "docs/left.ts",
        "docs/right.ts",
        "notes/only.ts",
    ]);
    project.write("docs/new.ts", "").write("notes/new.ts", "");

    let document = in_process(&project, |_| {});

    assert_eq!(paths(&document), ["docs/new.ts", "notes/new.ts", "src/main.ts"]);
}

#[test]
fn a_tracked_folder_the_disk_holds_as_a_file_is_listed_as_git_lists_it() {
    let project = Project::new("tree-folder-as-file");

    project.write("src/main.ts", "").write("held/inner.md", "").commit();
    fs::remove_dir_all(project.root.join("held")).expect("the folder can be removed");
    project.write("held", "");

    let document = in_process(&project, |_| {});

    assert_eq!(paths(&document), ["held", "src/main.ts"]);
    assert!(!notices(&document).contains(&"paths-not-read"), "{document}");
}

#[test]
fn a_deleted_file_marked_assume_unchanged_is_listed_as_git_lists_it() {
    let project = Project::new("tree-assume-unchanged");

    project.write("src/main.ts", "").write("kept.md", "").commit();
    project.git(&["update-index", "--assume-unchanged", "kept.md"]);
    fs::remove_file(project.root.join("kept.md")).expect("the file can be removed");

    let document = in_process(&project, |_| {});

    assert_eq!(paths(&document), ["src/main.ts"]);
}

#[test]
fn a_file_marked_assume_unchanged_the_disk_holds_as_a_folder_is_walked_as_git_walks_it() {
    let project = Project::new("tree-assume-folder");

    project.write("src/main.ts", "").write("kept.md", "").commit();
    project.git(&["update-index", "--assume-unchanged", "kept.md"]);
    fs::remove_file(project.root.join("kept.md")).expect("the file can be removed");
    project.write("kept.md/inner.ts", "");

    let document = in_process(&project, |_| {});

    assert_eq!(paths(&document), ["kept.md", "kept.md/inner.ts", "src/main.ts"]);
}

/// The document `graph` prints for the checkout, the same both ways, after checking that the run read the working
/// tree through git for the reason given, with no notice of paths the reader could not open.
fn through_git(project: &Project, reason: &str) -> Value {
    let document = printed(&project.run(|_| {}));

    assert_eq!(
        sentence(&document, "read-through-git"),
        format!("The working tree is read through git, since {reason}.")
    );
    assert!(!notices(&document).contains(&"paths-not-read"), "{document}");

    document
}

#[test]
fn a_left_out_file_the_disk_holds_as_a_folder_is_read_through_git() {
    // With `core.sparseCheckout` on, git takes a left-out file it finds on disk for an ordinary tracked one.
    for (name, sparse, listed) in [
        (
            "tree-left-out-folder",
            "false",
            ["docs/left.md/inner.ts", "src/main.ts"].as_slice(),
        ),
        (
            "tree-left-out-folder-sparse",
            "true",
            ["docs/left.md", "docs/left.md/inner.ts", "src/main.ts"].as_slice(),
        ),
    ] {
        let project = Project::new(name);

        project.write("src/main.ts", "").write("docs/left.md", "").commit();
        project.git(&["config", "core.sparseCheckout", sparse]);
        project.git(&["update-index", "--skip-worktree", "docs/left.md"]);
        fs::remove_file(project.root.join("docs/left.md")).expect("the file can be removed");
        project.write("docs/left.md/inner.ts", "");

        let document = through_git(
            &project,
            "`docs/left.md` is a folder on disk, where the index holds a file marked skip-worktree",
        );

        assert_eq!(paths(&document), listed);
    }
}

#[test]
fn a_left_out_file_the_disk_holds_as_a_folder_beside_the_root_is_read_through_git() {
    let project = Project::new("tree-left-out-beside");

    project.write("app/main.ts", "").write("docs/left.md", "").commit();
    project.git(&["update-index", "--skip-worktree", "docs/left.md"]);
    fs::remove_file(project.root.join("docs/left.md")).expect("the file can be removed");
    project.write("docs/left.md/inner.ts", "");

    let app = project.root.join("app");
    let document = printed(&project.run(|binary| {
        binary.current_dir(&app);
    }));

    assert_eq!(paths(&document), ["main.ts"]);
    assert!(
        sentence(&document, "read-through-git").contains("`docs/left.md` is a folder on disk"),
        "{document}"
    );
}

#[test]
fn a_folder_of_left_out_files_the_disk_holds_as_a_file_is_read_through_git() {
    let project = Project::new("tree-left-out-under-file");

    project.write("src/main.ts", "").write("docs/left.md", "").commit();
    project.git(&["update-index", "--skip-worktree", "docs/left.md"]);
    fs::remove_dir_all(project.root.join("docs")).expect("the folder can be removed");
    project.write("docs", "");

    let document = through_git(
        &project,
        "`docs` is a file on disk, where the index holds files marked skip-worktree under it",
    );

    assert_eq!(paths(&document), ["docs", "src/main.ts"]);
}

#[test]
fn a_folder_of_a_left_out_submodule_the_disk_holds_as_a_file_is_read_through_git() {
    let project = Project::new("tree-left-out-submodule-under-file");

    project.write("src/main.ts", "").commit();
    record(&project, "160000", "vendor/library", "");
    project.git(&["update-index", "--skip-worktree", "vendor/library"]);
    project.write("vendor", "");

    let document = through_git(
        &project,
        "`vendor` is a file on disk, where the index holds files marked skip-worktree under it",
    );

    assert_eq!(paths(&document), ["src/main.ts", "vendor"]);
}

/// A link can be made by a test only where the system lets any user make one.
#[cfg(unix)]
#[test]
fn a_folder_of_left_out_files_the_disk_holds_as_a_link_is_read_through_git_and_not_followed() {
    for (name, target) in [
        ("tree-left-out-under-link", "src"),
        ("tree-left-out-under-loose-link", "nowhere"),
    ] {
        let project = Project::new(name);

        project.write("src/main.ts", "").write("docs/left.md", "").commit();
        project.git(&["update-index", "--skip-worktree", "docs/left.md"]);
        fs::remove_dir_all(project.root.join("docs")).expect("the folder can be removed");
        std::os::unix::fs::symlink(target, project.root.join("docs")).expect("a link can be made");

        let document = through_git(
            &project,
            "`docs` is a symbolic link on disk, where the index holds files marked skip-worktree under it",
        );

        assert_eq!(paths(&document), ["src/main.ts"]);
        assert!(notices(&document).contains(&"links-left-out"), "{document}");
    }
}

#[test]
fn a_file_left_out_of_a_sparse_checkout_that_is_back_on_disk_is_read_through_git() {
    let project = Project::new("tree-left-out-back");

    project
        .write("src/main.ts", "")
        .write("docs/guide.ts", "")
        .write("docs/other.ts", "")
        .commit();
    project.git(&["sparse-checkout", "set", "--no-cone", "/src/"]);
    project.write("docs/guide.ts", "");

    let document = through_git(
        &project,
        "`docs/guide.ts` is on disk, where the index marks it left out of the sparse checkout",
    );

    assert_eq!(paths(&document), ["docs/guide.ts", "src/main.ts"]);
}

/// A folder is held back from a test only where its permissions say who may go into it.
#[cfg(unix)]
#[test]
fn a_left_out_file_that_cannot_be_looked_at_is_read_through_git() {
    use std::os::unix::fs::PermissionsExt;

    // A run that stopped half-way leaves the folder held back, which no new project could then remove.
    let _ = fs::set_permissions(
        Path::new(env!("CARGO_TARGET_TMPDIR")).join("tree-left-out-locked/checkout/locked"),
        fs::Permissions::from_mode(0o755),
    );

    let project = Project::new("tree-left-out-locked");

    project.write("src/main.ts", "").write("locked/left.ts", "").commit();
    project.git(&["update-index", "--skip-worktree", "locked/left.ts"]);
    fs::set_permissions(project.root.join("locked"), fs::Permissions::from_mode(0o000))
        .expect("the folder's permissions can be set");

    let held_back = fs::read_dir(project.root.join("locked")).is_err();
    let ran = project.run(|_| {});

    fs::set_permissions(project.root.join("locked"), fs::Permissions::from_mode(0o755))
        .expect("the folder's permissions can be set back");

    if held_back {
        let document = printed(&ran);
        let said = sentence(&document, "read-through-git");

        assert!(
            said.contains("`locked/left.ts` cannot be looked at (Permission denied"),
            "{said}"
        );
    }
}

#[test]
fn a_left_out_file_whose_name_windows_does_not_allow_is_not_there_and_is_read_in_process() {
    let project = Project::new("tree-left-out-name");

    project.write("src/main.ts", "").commit();
    // git for Windows records such a name only where it is told not to guard against it.
    project.git(&["config", "core.protectNTFS", "false"]);
    record(&project, "100644", "src/what?.ts", "");
    project.git(&["update-index", "--skip-worktree", "src/what?.ts"]);

    assert_eq!(paths(&in_process(&project, |_| {})), ["src/main.ts"]);
}

#[test]
fn a_left_out_submodule_is_read_in_process_whatever_the_disk_holds_at_its_path() {
    for state in ["nothing", "checkout", "folder", "empty", "file", "link"] {
        let project = Project::new(&format!("tree-left-out-submodule-{state}"));

        project.write("src/main.ts", "").commit();
        record(&project, "160000", "library", "");
        project.git(&["config", "core.sparseCheckout", "true"]);
        project.git(&["update-index", "--skip-worktree", "library"]);

        let library = project.root.join("library");

        match state {
            "checkout" => {
                project.git(&["init", "--quiet", "library"]);
                project.write("library/inner.ts", "");
            }
            "folder" => {
                project.write("library/inner.ts", "");
            }
            "empty" => fs::create_dir(&library).expect("the folder can be made"),
            "file" => {
                project.write("library", "");
            }
            // A link can be made by a test only where the system lets any user make one.
            #[cfg(unix)]
            "link" => std::os::unix::fs::symlink("src", &library).expect("a link can be made"),
            _ => {}
        }

        assert_eq!(paths(&in_process(&project, |_| {})), ["src/main.ts"], "{state}");
    }
}
