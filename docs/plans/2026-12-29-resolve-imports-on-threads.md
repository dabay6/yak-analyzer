# Resolve imports on several threads: implementation plan

**Goal:** A reading works out where its scripts' imports lead on several threads, with the same answers as
today, so that the explain tools are no slower than fallow's.

**Architecture:** `Resolver::resolve` (`src/resolve.rs`) gives each script to `scripts::ahead`, the helper that
the file reading, the parse and the duplication grouping already run on, and takes the results in the order of
the scripts' paths. The one reading that calls it (`src/reading.rs`) tells it how many threads to use. The rest
is measuring: one live check on Linux, and one on Windows through a package.

**Spec:** docs/specs/2026-12-29-resolve-imports-on-threads-design.md

**Implements:** LEAD-1 to LEAD-4, SAME-1 to SAME-3, MET-1 to MET-5

## Global constraints

- No answer, notice, or message of a run that stops differs from today's, or from one run to the next
  (anti-goals; SAME-3).
- The number of threads is `scripts::threads`' for the machine's parallelism and the number of scripts; there is
  no setting for it (LEAD-1; non-goals).
- git is asked once, after every script is worked out, and the timing line keeps its keys (LEAD-3, LEAD-4).
- Every existing test passes unchanged (SAME-2).
- No cache, no other step on threads, and no dependency added (non-goals).
- Times, judgments and the names of private repositories go in the item's report folder, never in the
  repository (MET-5; CONTRIBUTING.md).

## The decisions this plan makes

Each is the session's call. The code of Task 1 was built and run in a scratch copy of `ebdec71` while this plan
was written.

1. **`resolve` takes the number of threads as an argument,** as `scripts::bytes` does, so that the test can give
   it. `read_as` is its one caller, and works the number out before the stage it times.
2. **The test sits in `src/resolve/tests.rs`,** a new file, since `resolve` is not public. It reads its made-up
   project through the analyzer's own steps, from the file list on, so nothing in the test stands in for them.
3. **The made-up project is 210 scripts in three folders,** `app`, `lib` and `ring`, each with a tsconfig of its
   own; `ring`'s extends a config that extends it back. Each script imports two others of its folder, so no two
   scripts of a folder have the same outcomes, and a result in the wrong place fails the test. In the scratch
   copy it failed with the results taken in reverse, and with an import left out on more than one thread.
4. **Its 61 runs take 0.2 s.** The scripts of a folder share one missing path and one ignored path. With one of
   each per script it took 6 s, nearly all of it asking which paths git ignores, which is not what it tests.
5. **Task 1's Test line first checks that its test is listed.** The line that declares the test module is code,
   so before it is written the tests file is not compiled, and a filtered `cargo test` would pass with no test
   run.
6. **The measuring is two live checks, Task 2 on Linux and Task 3 on Windows.** They need fallow, the six roots
   and the owner's machines. A fault either finds is fixed before the work is merged.

## Review focus

- **Which failure stops the run when two scripts fail.** The results are taken by path and the first failure
  returns, which reading the code shows. No project is known that causes one, so no test pins it (spec, LEAD-2);
  `src/scripts/tests.rs` pins that `ahead` gives each result in its item's place.
- **A panic while a script is worked out.** `src/scripts/tests.rs` pins that `ahead` keeps it in its item's
  place and `taken` passes it on.
- **A project with no script.** `scripts::threads` gives 0, `ahead` starts no thread and gives no result, and
  git is asked about no path, as today. The tests of projects without scripts run unchanged and cover it.
- **`audit --base`, whose two readings may both resolve at once.** Task 2 compares its output and times it.

### Task 1: Each script's imports worked out on threads

**Implements:** LEAD-1, LEAD-2, LEAD-3, LEAD-4, SAME-1, SAME-2

**Test:** `cargo test --release --locked --bin yak-analyzer resolve::tests -- --list | grep -q 'number_of_threads: test$' && cargo test --release --locked --bin yak-analyzer resolve::tests`

**Files:**
- Create: `src/resolve/tests.rs`
- Change: `src/resolve.rs`, `src/reading.rs`

**Interfaces:**
- Consumes: `scripts::ahead(items: &[I], threads: usize, may_start, each) -> Vec<Slot<T>>`,
  `scripts::taken(slot: Slot<T>) -> Option<T>` and
  `scripts::threads(parallelism: io::Result<NonZeroUsize>, files: usize) -> usize`, all as they stand.
- Produces: `Resolver::resolve(&self, tree: &Tree, scripts: &Scripts, count: usize) -> Result<BTreeMap<String,
  Vec<Resolution>>, Stop>`.

- [ ] **Step 1: Write the failing test**

```rust path=src/resolve/tests.rs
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
```

- [ ] **Step 2: Run it to see it fail**

Run the Test line. Expected: exit 1, with no test of that name listed: the module is not declared yet.

- [ ] **Step 3: Work the scripts out on threads**

```rust edit path=src/resolve.rs
<<<<<<< find
use crate::imports::{Form, Import};
=======
use crate::imports::{Form, Import, Read};
>>>>>>> replace
<<<<<<< find
use crate::scripts::Scripts;
=======
use crate::scripts::{Scripts, ahead, taken};
>>>>>>> replace
<<<<<<< find
    /// Where every import of every script read leads, by the script's path, in the order of its imports.
    pub fn resolve(&self, tree: &Tree, scripts: &Scripts) -> Result<BTreeMap<String, Vec<Resolution>>, Stop> {
        let mut found: Vec<(&str, Vec<(Found, Rule)>)> = Vec::with_capacity(scripts.read.len());

        for (path, read) in &scripts.read {
            found.push((
                path,
                read.imports
                    .iter()
                    .map(|import| self.one(path, import))
                    .collect::<Result<_, Stop>>()?,
            ));
        }
=======
    /// Where every import of every script read leads, by the script's path, in the order of its imports.
    /// The scripts are worked out on the number of threads given, and their results taken in the order of
    /// their paths, so the first of them that fails stops the run (resolving on threads spec LEAD-1,
    /// LEAD-2).
    pub fn resolve(
        &self,
        tree: &Tree,
        scripts: &Scripts,
        count: usize,
    ) -> Result<BTreeMap<String, Vec<Resolution>>, Stop> {
        let read: Vec<(&String, &Read)> = scripts.read.iter().collect();
        let work = |(path, read): &(&String, &Read)| {
            read.imports
                .iter()
                .map(|import| self.one(path, import))
                .collect::<Result<Vec<_>, Stop>>()
        };
        let mut found: Vec<(&str, Vec<(Found, Rule)>)> = Vec::with_capacity(read.len());

        for (script, slot) in read.iter().zip(ahead(&read, count, |_| true, work)) {
            // A script no thread worked out is worked out here.
            found.push((script.0, taken(slot).unwrap_or_else(|| work(script))?));
        }
>>>>>>> replace
<<<<<<< find
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}
=======
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}

#[cfg(test)]
mod tests;
>>>>>>> replace
```

```rust edit path=src/reading.rs
<<<<<<< find
use std::path::{Path, PathBuf};
=======
use std::path::{Path, PathBuf};
use std::thread;
>>>>>>> replace
<<<<<<< find
    let resolutions = stages.time("resolve", || resolver.resolve(tree, &scripts))?;
=======
    // As many threads as the machine runs at once, and never more than the scripts (resolving on threads
    // spec LEAD-1).
    let count = scripts::threads(thread::available_parallelism(), scripts.read.len());
    let resolutions = stages.time("resolve", || resolver.resolve(tree, &scripts, count))?;
>>>>>>> replace
```

- [ ] **Step 4: Run the test to see it pass**

Run the Test line. Expected: `test result: ok. 1 passed; 0 failed`.

- [ ] **Step 5: Run the gates**

Run the seven commands `CONTRIBUTING.md` lists under "The gates". Expected: each exits 0, with no existing test
changed (SAME-2).

- [ ] **Step 6: Commit**

```bash
git add src/resolve.rs src/resolve/tests.rs src/reading.rs
git commit -m "perf: work out where imports lead on several threads"
```

Expected: one commit, which the hooks accept.

### Task 2: The Linux comparison and timing

**Implements:** SAME-3, MET-1, MET-2, MET-3, MET-4, MET-5

**Check:** On the owner's Linux machine, with a release build of this branch and one of `ebdec71`, or of the
newer `main` this branch has taken in, on the six roots set up as MET-1 says: (1) `graph --hand-off <file>`, and
`audit --hand-off <file> --base <commit>`, print the same bytes with both builds on every root, and so does
`links` on the store file made from yakshaver's hand-off file, before any timing counts; (2) the explain tools
are timed beside fallow's matching tools through both servers, first calls and warm calls, and on each root no
median is slower than fallow's, where two medians within a tenth of each other are timed once more and the
second timing decides; (3) `audit` with a base, `complexity` and `entry_points` are timed with both builds taking
turns, and `links` by five runs of each build in turns, and no median is slower by more than a tenth after a
second timing; one that is gets fixed before merging; (4) a root that misses fallow's time does not hold the work
back: the cache item, `2026-12-29-mcp-hash-checked-cache`, gets a finding that names it. The times and judgments
go in `judged-pace.md` in the item's report folder. The session runs all of this; the owner reads the result.

**Files:** none in the repository.

**Interfaces:**
- Consumes: both release builds; the scripts, settings, configs and hand-off files MET-1 names.
- Produces: `judged-pace.md`, its Linux part, in the item's report folder.

### Task 3: The Windows comparison and timing

**Implements:** SAME-3, MET-1, MET-2, MET-3, MET-4, MET-5

**Check:** The session sends a package to the owner's Windows machine by Taildrop: the source of both builds, to
build there, the timing scripts, a settings file for the explain tools and one for the other tools, and
instructions an agent there follows. It holds no private repository's code. The owner starts that run, and it
does there what Task 2 does, except for `links`: (1) the same bytes from `graph` and `audit` with both builds on
every root; (2) the explain tools beside fallow's; (3) the other tools with both builds taking turns; (4) a
finding on the cache item for a root that misses. The owner sends the results back, and they go in the same
`judged-pace.md`, with the machine's name. The owner validates once this part is judged too.

**Files:** none in the repository.

**Interfaces:**
- Consumes: the package; the roots and fallow on the Windows machine, made again where they are gone.
- Produces: `judged-pace.md`, its Windows part, in the item's report folder.
