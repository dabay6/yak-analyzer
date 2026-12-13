//! What a narrowing keeps and what it refuses (MCP server spec TOOL-1 to TOOL-3, CHK-5).

use std::env;

use super::Narrow;

/// A narrowing to the path given, and nothing else.
fn to_path(path: &str) -> Narrow {
    Narrow {
        path: Some(path.to_owned()),
        ..Narrow::default()
    }
}

#[test]
fn a_path_keeps_its_file_and_what_is_under_its_folder_and_nothing_beside_it() {
    let folder = to_path("src/app");

    assert!(folder.holds("src/app"));
    assert!(folder.holds("src/app/main.ts"));
    assert!(folder.holds("src/app/deep/util.ts"));
    assert!(!folder.holds("src/application.ts"));
    assert!(!folder.holds("src/other/main.ts"));
    assert!(to_path("src/app/").holds("src/app/main.ts"));
    assert!(Narrow::default().holds("anything.ts"));
}

#[test]
fn a_range_keeps_the_runs_of_its_file_that_share_a_line_with_it() {
    let range = Narrow {
        path: Some("src/a.ts".to_owned()),
        start_line: Some(10),
        end_line: Some(20),
        ..Narrow::default()
    };

    assert!(range.overlaps("src/a.ts", 5, 10));
    assert!(range.overlaps("src/a.ts", 20, 30));
    assert!(range.overlaps("src/a.ts", 12, 14));
    assert!(!range.overlaps("src/a.ts", 1, 9));
    assert!(!range.overlaps("src/a.ts", 21, 25));
    assert!(!range.overlaps("src/b.ts", 12, 14));

    let from = Narrow {
        path: Some("src/a.ts".to_owned()),
        start_line: Some(10),
        ..Narrow::default()
    };

    assert!(from.overlaps("src/a.ts", 40, 50));
    assert!(!from.overlaps("src/a.ts", 1, 9));
    assert!(to_path("src").overlaps("src/a.ts", 1, 2));
}

#[test]
fn a_rule_keeps_its_own_findings() {
    let rule = Narrow {
        rule: Some("unused-file".to_owned()),
        ..Narrow::default()
    };

    assert!(rule.takes_rule("unused-file"));
    assert!(!rule.takes_rule("unused-export"));
    assert!(Narrow::default().takes_rule("complexity"));
}

#[test]
fn refuses_a_path_that_leaves_the_root_and_a_range_with_no_file() {
    let root = env::temp_dir();

    for leaving in [
        "../outside.ts",
        "/etc/passwd",
        "C:/Windows",
        "src\\..\\..\\x",
        "src/../../x",
        ".//src",
        "./C:/x",
        "./../x",
    ] {
        let refused = to_path(leaving).checked(&root).unwrap_err();

        assert!(
            refused.text().contains("leaves the root"),
            "{leaving}: {}",
            refused.text()
        );
    }

    let no_file = Narrow {
        start_line: Some(3),
        ..Narrow::default()
    }
    .checked(&root)
    .unwrap_err();

    assert!(no_file.text().contains("needs the file"), "{}", no_file.text());

    let folder = Narrow {
        path: Some(".".to_owned()),
        end_line: Some(3),
        ..Narrow::default()
    }
    .checked(&root)
    .unwrap_err();

    assert!(folder.text().contains("is a folder"), "{}", folder.text());
    assert_eq!(to_path("src/a.ts").checked(&root).unwrap(), to_path("src/a.ts"));
}

#[test]
fn a_path_of_the_root_keeps_everything_and_a_leading_dot_slash_is_read_from_the_root() {
    let root = env::temp_dir();

    for whole in [".", "", "./", ".///"] {
        let narrow = to_path(whole).checked(&root).unwrap();

        assert!(narrow.holds("src/a.ts"), "{whole:?}");
        assert!(narrow.holds("main.ts"), "{whole:?}");
    }

    let file = to_path("./src/a.ts").checked(&root).unwrap();

    assert!(file.holds("src/a.ts"));
    assert!(!file.holds("src/b.ts"));
    assert!(to_path("./src/").checked(&root).unwrap().holds("src/a.ts"));

    let range = Narrow {
        path: Some("./src/a.ts".to_owned()),
        start_line: Some(1),
        ..Narrow::default()
    }
    .checked(&root)
    .unwrap();

    assert!(range.overlaps("src/a.ts", 3, 4));
}
