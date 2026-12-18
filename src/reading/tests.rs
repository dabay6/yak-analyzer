//! The lists-only reading gives the grouping step what the full reading gives it: the same groups, in
//! the same order, with the same notices (duplicates at fallow's time spec ONLY-5).

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use serde_json::json;

use super::{lists, read};
use crate::duplication;
use crate::files::{File, Kind, Listing};
use crate::forms::ListKind;
use crate::hand_off;
use crate::timings::Stages;
use crate::tree::Tree;
use crate::work_tree::WorkTree;

/// A folder of the test's own under the system's temporary folder, removed when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// A new, empty folder named for the test and this process.
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("yak-analyzer-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);

        fs::create_dir_all(&path).expect("the folder can be made");

        Self(path)
    }

    /// Writes a file at the path given, from the folder, making its folders.
    fn write(&self, path: &str, content: &str) {
        let full = self.0.join(path);

        fs::create_dir_all(full.parent().expect("a file has a folder")).expect("the folders can be made");
        fs::write(full, content).expect("the file can be written");
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A function whose body is long enough to be a copy.
const BODY: &str = "export function sum(items: number[]) {
  const total = items.length;
  if (total > 10) {
    return total * 2;
  }
  return { width: total, height: total * 2, depth: total * 3, label: 'box' };
}
";

/// A component whose template, style block and script are long enough to be copies.
const COMPONENT: &str = "<template>
  <ul>
    <li class=\"one\">one</li>
    <li class=\"two\">two</li>
    <li class=\"three\">three</li>
  </ul>
</template>
<script lang=\"ts\">
export const shape = { width: 1, height: 2, depth: 3, label: 'box' };
</script>
<style>
.panel { color: red; margin: 0 auto; padding: 4px; }
.card { color: blue; margin: 0; padding: 8px; }
</style>
";

/// A stylesheet long enough to be a copy.
const SHEET: &str = ".panel { color: red; margin: 0 auto; padding: 4px; }
.card { color: blue; margin: 0; padding: 8px; }
.list { display: flex; gap: 4px; }
";

/// The files the test's project lists, each with its kind, in path order.
fn listing() -> Listing {
    let files = [
        ("fixtures/copy.ts", Kind::Script),
        ("src/One.vue", Kind::Vue),
        ("src/Two.vue", Kind::Vue),
        ("src/a.ts", Kind::Script),
        ("src/b.ts", Kind::Script),
        ("src/gen.ts", Kind::Script),
        ("src/old/c.ts", Kind::Script),
        ("src/types.d.ts", Kind::Declaration),
        ("styles/a.css", Kind::Style),
        ("styles/b.css", Kind::Style),
    ]
    .into_iter()
    .map(|(path, kind)| File {
        path: path.to_owned(),
        kind,
        tracked: true,
    })
    .collect();

    Listing {
        files,
        elsewhere: BTreeSet::new(),
        links: BTreeSet::new(),
    }
}

#[test]
fn the_lists_only_reading_gives_the_groups_and_notices_the_full_reading_gives() {
    let folder = Folder::new("lists-only");
    let root = folder.0.join("root");
    let home = folder.0.join("hand-off");

    for path in ["fixtures/copy.ts", "src/a.ts", "src/gen.ts", "src/old/c.ts"] {
        folder.write(&format!("root/{path}"), BODY);
    }

    // The object of `sum`'s last statement, in a statement of another form: a group of properties.
    folder.write(
        "root/src/b.ts",
        &format!(
            "{BODY}export function draw(total: number) {{\n  paint({{ width: total, height: total * 2, depth: total * 3, label: 'box' }});\n}}\n"
        ),
    );

    folder.write(
        "root/src/types.d.ts",
        "export interface Shape { width: number; height: number; depth: number; label: string }\n",
    );
    folder.write("root/src/One.vue", COMPONENT);
    folder.write("root/src/Two.vue", COMPONENT);
    folder.write("root/styles/a.css", SHEET);
    folder.write("root/styles/b.css", SHEET);
    folder.write(
        "hand-off/hand-off.json",
        &json!({
            "formatVersion": 1,
            "root": root.to_str().expect("the folder is valid UTF-8"),
            "detection": { "folders": ["."], "truncated": false },
            "stacks": [{
                "name": "typescript",
                "interfaceVersion": 1,
                "pack": {
                    "duplicationMinimum": 5,
                    "data": ["fixtures/**"],
                    "generated": ["src/gen.ts"],
                    "duplicationAccepted": [format!("{}/2", "0".repeat(32))],
                },
                "project": { "unreported": ["src/old/**"] },
            }],
            "siblings": home.to_str().expect("the folder is valid UTF-8"),
        })
        .to_string(),
    );

    let handed = hand_off::read(&home.join("hand-off.json")).expect("the hand-off file is read");
    let tree = Tree::working(WorkTree::open(root, &mut Vec::new()));
    let full = read(Some(&handed), &tree, listing(), Vec::new(), &mut Stages::new(false)).expect("the full reading");
    let cut = lists(Some(&handed), &tree, listing(), Vec::new()).expect("the lists-only reading");
    let (full, cut) = (duplication::groups(&full), duplication::groups(&cut));
    let kinds: Vec<ListKind> = full.groups.iter().map(|group| group.kind).collect();

    // The project holds a group of each kind the duplication fixtures cover, and a stale accepted entry.
    for kind in [
        ListKind::Statements,
        ListKind::Properties,
        ListKind::Markup,
        ListKind::Rules,
    ] {
        assert!(kinds.contains(&kind), "{kind:?} in {kinds:?}");
    }
    assert_ne!(full.notices.len(), 0);

    assert_eq!(cut.groups, full.groups);
    assert_eq!(cut.notices, full.notices);
    assert_eq!(cut.left, full.left);
}
