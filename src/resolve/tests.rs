//! Where imports lead does not depend on the number of threads they are worked out on (resolving on
//! threads spec SAME-1).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use serde_json::json;

use super::{Outcome, Place, Resolver, Rule};
use crate::files::{self, Listing};
use crate::packages::{self, Packages};
use crate::scripts::{self, Mode, Scripts};
use crate::timings::Stages;
use crate::tree::Tree;
use crate::tsconfig::{self, Configs};
use crate::work_tree::WorkTree;

/// How many scripts each of the project's folders holds: the three make 210, more than any number of
/// threads the test uses.
const SCRIPTS: usize = 70;

/// Each folder of the project that has a tsconfig, with the folder in it that holds its scripts, where
/// the tsconfig's `paths` lead `~/*`.
const FOLDERS: [(&str, &str); 3] = [("app", "src"), ("lib", "code"), ("ring", "src")];

/// The outcome and the rule of each import of each script, by the script's path.
type Led = BTreeMap<String, Vec<(Outcome, Rule)>>;

/// A folder of the test's own under the system's temporary folder, removed when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// A new folder named for the test and this process, holding a repository git would read, with no
    /// commit and no index.
    fn repository(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("yak-analyzer-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);

        for folder in [".git/objects", ".git/refs/heads"] {
            fs::create_dir_all(path.join(folder)).expect("the folder can be made");
        }

        fs::write(path.join(".git/HEAD"), "ref: refs/heads/main\n").expect("the file can be written");
        fs::write(path.join(".git/config"), "").expect("the file can be written");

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

/// Writes the project: in each folder, scripts under a tsconfig of the folder's own, each importing the
/// next through `paths`, the one after it by its path, a package, a file that is not there and a file git
/// ignores. The tsconfig of `ring` extends a config that extends it back.
fn write_project(folder: &Folder) {
    folder.write(".gitignore", "made/\n");
    folder.write("package.json", "{ \"dependencies\": { \"left\": \"1.0.0\" } }\n");
    folder.write("ring/tsconfig.back.json", "{ \"extends\": \"./tsconfig.json\" }\n");

    for (name, inner) in FOLDERS {
        let mut config = json!({ "compilerOptions": { "paths": { "~/*": [format!("./{inner}/*")] } } });

        if name == "ring" {
            config["extends"] = json!("./tsconfig.back.json");
        }

        folder.write(&format!("{name}/tsconfig.json"), &config.to_string());

        for number in 0..SCRIPTS {
            let next = (number + 1) % SCRIPTS;
            let after = (number + 2) % SCRIPTS;

            folder.write(
                &format!("{name}/{inner}/s{number}.ts"),
                &format!(
                    "import '~/s{next}';\nimport './s{after}';\nimport 'left';\nimport './none';\nimport './made/out';\n"
                ),
            );
        }
    }
}

/// Where each import of the project leads, written down apart from the resolver.
fn expected() -> Led {
    let mut led = Led::new();

    for (name, inner) in FOLDERS {
        let script = |number: usize| format!("{name}/{inner}/s{}.ts", number % SCRIPTS);

        for number in 0..SCRIPTS {
            let package = Place::Package {
                name: "left".to_owned(),
                listed: true,
            };
            let ignored = Outcome::Ignored {
                path: format!("{name}/{inner}/made/out"),
                from: None,
            };

            led.insert(
                script(number),
                vec![
                    (Outcome::Files(vec![script(number + 1)]), Rule::Paths),
                    (Outcome::Files(vec![script(number + 2)]), Rule::Relative),
                    (Outcome::Outside(package), Rule::Outside),
                    (Outcome::Unresolved, Rule::Relative),
                    (ignored, Rule::Relative),
                ],
            );
        }
    }

    led
}

/// The project's tsconfigs, loaded afresh, so that nothing is in the cache the threads share.
fn configs(tree: &Tree, listing: &Listing, packages: &Packages) -> Configs {
    tsconfig::load(tree, &listing.files, &BTreeSet::new(), Some(packages), &mut Vec::new())
        .expect("the tsconfigs can be read")
        .checked(&mut Vec::new())
        .unwrap_or_else(|_| panic!("the tsconfigs hold their forms"))
}

/// Where each import of the scripts leads, worked out on the number of threads given.
fn led(tree: &Tree, listing: &Listing, packages: &Packages, scripts: &Scripts, count: usize) -> Led {
    Resolver::new(listing, packages, &configs(tree, listing, packages))
        .resolve(tree, scripts, count)
        .expect("every import can be worked out")
        .into_iter()
        .map(|(path, imports)| {
            (
                path,
                imports.into_iter().map(|each| (each.outcome, each.rule)).collect(),
            )
        })
        .collect()
}

#[test]
fn imports_lead_to_the_same_places_on_any_number_of_threads() {
    let folder = Folder::repository("resolve-threads");

    write_project(&folder);

    let nothing = BTreeSet::new();
    let mut notices = Vec::new();
    let work = WorkTree::open(folder.0.clone(), &mut notices);
    let listing = files::list(&work, &mut notices).expect("the files can be listed");
    let tree = Tree::working(work);
    let packages = packages::load(&tree, &listing.files, &nothing, &mut notices)
        .expect("the package.json can be read")
        .checked(&listing.files, None, &mut notices)
        .unwrap_or_else(|_| panic!("the package.json holds its form"));
    let scripts = scripts::read(
        &tree,
        &listing.files,
        &nothing,
        &nothing,
        None,
        Mode::Checkout,
        &mut notices,
        &mut Stages::new(false),
    )
    .expect("the scripts can be read");
    let expected = expected();

    assert_eq!(expected.len(), 3 * SCRIPTS);

    for (count, runs) in [(1, 1), (2, 20), (3, 20), (8, 20)] {
        for run in 1..=runs {
            assert_eq!(
                led(&tree, &listing, &packages, &scripts, count),
                expected,
                "run {run} on {count} threads"
            );
        }
    }
}
