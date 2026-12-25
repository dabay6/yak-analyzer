# Read the working tree without git: implementation plan

**Goal:** The working tree is listed, and its ignore, `above` and spelling questions answered, in-process
with gix, as git would answer them, so a run that reads only the working tree starts no git; the MCP
tools' checkout check is answered the same way; and `entry_points` is then timed against fallow's bar.

**Architecture:** A new module, `src/work_tree.rs`, holds a `WorkTree`: the root and, where the reader
can be sure it reads the repository as git would, an in-process `Reader` (the gix repository, its index,
the root's place). `WorkTree::open` decides once, before anything is listed, and a fallback adds the
`read-through-git` notice; every question then goes the same way, so the list and the answers never mix
the two. `files::list` takes the `WorkTree`: the reader yields the same records git's `ls-files` parse
yields today, and the existing fold (links, letter-case pairs, notices, sorting) is kept whole as
`files::folded`. `Tree` carries the `WorkTree` for its ignore and `above` questions, and a commit's
reading (`Tree::base`, `git::commit`, the store's `git::state`) stays on git. Task 2 adds `Checkout`
beside it for the MCP server's checkout check.

**Spec:** docs/specs/2026-12-13-entry-points-at-fallow-time-design.md

**Implements:** WT-1 to WT-11, WHERE-1, SAME-1 to SAME-6, BAR-1 to BAR-5, DEP-1, PR-2

## Global constraints

- Apart from `read-through-git`, `git-warning` (only through git) and `paths-not-read` (only
  in-process, where git would have warned), every command's output on a repository the reader reads is
  the same as today's (WT-9; SAME-1).
- The reader keeps RUN-6a's pinned settings: `core.ignorecase=false`, `core.fsmonitor=false`,
  `core.untrackedCache=false`; the `REPOSITORY_VARIABLES` of `src/git.rs` are not honored; the system
  file is read only where `GIT_CONFIG_SYSTEM` names it, or at `/etc/gitconfig` on Linux and macOS (WT-4).
- The reader writes nothing, anywhere, and starts no program: gix is opened with every way it has of
  starting git turned off (WT-4, DEP-1; reading spec RUN-6).
- `YAK_ANALYZER_READ_THROUGH_GIT=1` makes every run fall back, naming the variable as the reason (WT-8).
- Reading a commit stays on git: `files::stored`, `git::commit`, `git::default_base`, `git::partial`,
  `Tree::base`'s place from `git::prefix`, and the store's `git::state` (WT-10).
- gix is pinned to one exact version with only the features it needs, and no crate that reaches the
  network is compiled in (DEP-1; CONTRIBUTING.md's exact pins).
- The interface version stays 1; a notice's kind is outside it (CONTRIBUTING.md).
- Times and private repository names go in the item's report folder, never in the repository (BAR-5;
  CONTRIBUTING.md).
- clippy pedantic with `-D warnings`; no `unwrap` outside tests (CONTRIBUTING.md).

## The decisions this plan makes

1. **gix 0.91.0, features `dirwalk`, `parallel` and `sha1`, with `default-features = false`** (DEP-1).
   `dirwalk` brings the walk and the exclude matcher (and through `attributes`, the index); `sha1`
   verifies the index's checksum; `parallel` is needed because a `gix::Repository` is not `Send`
   without it, and the `WorkTree` crosses threads in `audit` and the scripts stage. `gix-protocol` and
   `gix-transport` are compiled in by gix's types, with no client feature (`gix-transport`'s default
   features are empty), so no networking code is built; `gix-command` is compiled in through
   `attributes` and is never reached, since `git_binary` is off in every permission. Measured on Linux
   x64 from a clean target: the release build goes from 1 min 04 s to 1 min 22 s, the binary from
   13.8 MB to 16.7 MB, and the normal dependency tree from 162 crates to 233. The other four targets
   are measured in Task 3, from the release workflow's builds.
2. **`filetime =0.2.30`,** the version gix-index uses, because `gix::index::State::from_bytes` takes a
   `filetime::FileTime` that gix does not re-export. Only the index's change checks use it, which the
   reader does not make.
3. **`clone_without_trust()` turns off `GIT_WORK_TREE`, `GIT_INDEX_FILE` and the rest** (WT-4). gix's
   own switch for them is crate-private; this public call clears it, and the object database's
   variables are denied in the environment permissions. So the root decides the repository, as with
   git today, and a caller's variables cause no fallback (the existing test
   `does_not_obey_a_callers_variables_that_point_git_at_another_repository` holds it).
4. **The fallback reasons beyond SAME-4's** (WT-8): on Windows with `HOME` unset and `HOMEDRIVE` with
   `HOMEPATH` set, where git and gix would find different home folders; a repository extension other
   than `objectformat`, `worktreeConfig`, `partialClone`, `preciousObjects` and `noop`; and
   `extensions.refStorage` other than `files` (reftable). Each is read through git, with its reason in
   the notice.
5. **A tracked file whose presence cannot be checked** for a reason other than its absence is listed as
   missing, as git's `ls-files --deleted` lists it (git 2.56.1, checked with a folder of mode 000), and
   named in `paths-not-read` with any folder the walk could not open (WT-3b). The spec's "kept as
   present" was written before that check; git's own output decides, and SAME-1 compares them.
6. **An error of the walk after the repository opened is a stop, not a fallback,** naming
   `YAK_ANALYZER_READ_THROUGH_GIT=1` and asking for a report: by then the list is half made, and a
   fallback would mix the two readings.
7. **`readers::Request` gets a `work: &WorkTree` field,** so the store's built-in reader reads its
   project's tree as the list was read; `reading::store` takes it.
8. **SAME-3's full comparison is `graph`'s whole document,** compared by `tests/support/project.rs` on
   every `graph` run: files with `tracked`, imports with their outcomes (which show nested
   repositories, submodules, links and ignore answers), and notices. `git-warning` and
   `paths-not-read` are compared as one kind with no sentence, and the notices sorted, since the two
   kinds do not sort alike; `read-through-git` is dropped. A stopped run's line is compared word for
   word; a run's timings, on standard error, are not compared.
9. **The fixtures follow the Rust test-file rules,** so the new ones are `tests/working-tree.rs` and
   `src/work_tree/tests.rs`. The plan format's test globs match neither (yakshaver's open item
   `2026-12-12-plan-format-rust-test-globs`), so the engine records no red run for them; the Test lines
   still fail before each task's code, since the code they call does not exist.
10. **The measuring is a live check (Task 3),** as PR-1's timing was: it needs fallow, the six roots and
    the owner's two machines.

## Review focus

- **A difference in a corner no fixture reaches.** SAME-1 runs every `graph` fixture both ways, and
  `tests/working-tree.rs` the cases SAME-2 names; a difference found later is fixed, or read through git
  by a new WT-8 reason.
- **The `Mutex` around the reader.** `WorkTree` is shared by `Tree` and the scripts stage's threads; a
  poisoned lock is taken over rather than propagated, since the reader holds no half-written state.
- **The system file on Windows and Homebrew** (WT-4's known limit), which the README now names beside
  the escape hatch; no fixture can make one.
- **A repository owned by another user** is tested only where the test can give a folder away (as
  root); elsewhere `a_repository_owned_by_another_user_stops_with_gits_line` checks nothing.

### Task 1: The in-process reader

**Implements:** WT-1, WT-2, WT-3, WT-3a, WT-3b, WT-4, WT-5, WT-6, WT-7, WT-8, WT-9, WT-10, WT-11, SAME-1, SAME-2, SAME-3, SAME-4, SAME-6, DEP-1

**Test:** `cargo test --release --locked --bin yak-analyzer work_tree && cargo test --release --locked --test working-tree --test file-list --test resolve --test tsconfig --test entries`

**Files:**
- Create: `src/work_tree.rs`
- Modify: `Cargo.toml`, `Cargo.lock`, `README.md`
- Modify: `src/main.rs`, `src/files.rs`, `src/tree.rs`, `src/resolve.rs`, `src/tsconfig.rs`, `src/reading.rs`
- Modify: `src/audit.rs`, `src/complexity.rs`, `src/duplication.rs`, `src/explain.rs`, `src/entry_points.rs`
- Modify: `src/readers.rs`, `src/readers/run.rs`, `src/readers/built_in.rs`
- Test: `src/work_tree/tests.rs`, `tests/working-tree.rs`, `tests/support/project.rs`, `tests/file-list.test.rs`,
  `src/readers/built_in/tests.rs`, `src/readers/external/tests.rs`, `src/scripts/tests.rs`

**Interfaces:**
- Consumes: `git::ignored`, `git::above`, `git::read`, `files::Listing`, `Notice`, `Stop`; gix's
  `ThreadSafeRepository::discover_opts`, `Repository::excludes`, `Repository::dirwalk`,
  `gix::index::State::from_bytes`.
- Produces: `work_tree::WorkTree` (`open(root: PathBuf, notices: &mut Vec<Notice>) -> Self`, `root()`,
  `reader()`, `ignored(&[&str]) -> Result<Vec<String>, Stop>`, `above(&str) -> Result<Above, Stop>`);
  `work_tree::READ_THROUGH_GIT`; `files::Record`; `files::list(work: &WorkTree, notices) -> Result<Listing, Stop>`;
  `Tree::working(work: WorkTree)`, `Tree::base(work: WorkTree, commit, notices)`, `Tree::ignored`;
  `Resolver::resolve(&self, tree: &Tree, scripts)`; `reading::store(handed, work: WorkTree, listing)`;
  `readers::Request::work`; the notice kinds `read-through-git` and `paths-not-read`.

- [ ] **Step 1: Write the failing tests**

The reader's own tests (the gix options, the pinned settings, the extensions it leaves to git); the
fixtures of SAME-2, SAME-4 and SAME-6; the harness that runs every `graph` fixture both ways and compares
them (SAME-1, SAME-3); the two tests of a missing or old git, which now read through git (WT-11); and the
unit tests' new `WorkTree` arguments.

```rust path=src/work_tree/tests.rs
//! The options the in-process reader opens a repository with, the settings it pins, and the repositories it
//! leaves to git (entry points at fallow's time spec WT-4, WT-8, DEP-1, SAME-6).

use std::fs;
use std::path::PathBuf;

use super::{opened, place, repository};

/// A folder of the test's own under the system's temporary folder, removed when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// A new folder named for the test and this process, holding a repository git would read: a `.git` folder
    /// with the settings given, no commit and no index.
    fn repository(name: &str, config: &str) -> Self {
        let path = std::env::temp_dir().join(format!("yak-analyzer-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);

        for folder in [".git/objects", ".git/refs/heads", "app"] {
            fs::create_dir_all(path.join(folder)).expect("the folder can be made");
        }

        fs::write(path.join(".git/HEAD"), "ref: refs/heads/main\n").expect("the file can be written");
        fs::write(path.join(".git/config"), config).expect("the file can be written");

        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_options_turn_off_every_way_gix_has_of_starting_git() {
    let options = opened(gix::open::Options::isolated());
    let permissions = options.permissions;

    // Asking git where it is installed is how gix finds the installation's settings and attributes.
    assert!(!permissions.config.git_binary);
    assert!(!permissions.attributes.git_binary);
    // No attributes are read: the listing needs none, and the system's would be found through git.
    assert!(!permissions.attributes.system);
    assert!(!permissions.attributes.git);
    // The settings git reads, with their includes, and no `GIT_CONFIG_COUNT` pairs, which git is started without.
    assert!(permissions.config.git);
    assert!(permissions.config.user);
    assert!(permissions.config.includes);
    assert!(!permissions.config.env);
    assert_eq!(permissions.env.objects, gix::sec::Permission::Deny);
}

#[test]
fn the_pinned_settings_win_over_the_repositorys_own() {
    let folder = Folder::repository(
        "pinned",
        "[core]\n\trepositoryformatversion = 0\n\tignorecase = true\n\tfsmonitor = true\n\tuntrackedCache = true\n",
    );
    let repo = repository(&folder.0.join("app")).expect("the reader opens the repository");
    let config = repo.config_snapshot();

    assert_eq!(config.boolean("core.ignorecase"), Some(false));
    assert_eq!(config.boolean("core.fsmonitor"), Some(false));
    assert_eq!(config.boolean("core.untrackedCache"), Some(false));
    assert_eq!(place(&repo, &folder.0.join("app")), "app/");
}

#[test]
fn an_extension_the_reader_does_not_read_and_reftable_are_left_to_git() {
    let unknown = Folder::repository(
        "unknown-extension",
        "[core]\n\trepositoryformatversion = 1\n[extensions]\n\tnewThing = true\n",
    );
    let reftable = Folder::repository(
        "reftable",
        "[core]\n\trepositoryformatversion = 1\n[extensions]\n\trefStorage = reftable\n",
    );
    let known = Folder::repository(
        "known-extensions",
        "[core]\n\trepositoryformatversion = 1\n[extensions]\n\tworktreeConfig = true\n\trefStorage = files\n",
    );

    assert_eq!(
        repository(&unknown.0).err(),
        Some("the repository sets extensions.newthing, which the reader does not read".to_owned())
    );
    assert_eq!(
        repository(&reftable.0).err(),
        Some("the repository keeps its references in reftable".to_owned())
    );
    assert!(repository(&known.0).is_ok());
}
```

```rust edit path=tests/support/project.rs
<<<<<<< find
    /// Runs a command of the binary in the checkout, after the change the test asks for, and returns
    /// how it ended.
    pub fn start(&self, command: &str, change: impl FnOnce(&mut Command)) -> Output {
        let mut binary = self.binary(command);
=======
    /// Runs a command of the binary in the checkout, after the change the test asks for, and returns
    /// how it ended. `graph` runs twice, in-process and through git, and the two must end the same, apart
    /// from the notices a reading through git alone gives (entry points at fallow's time spec SAME-1).
    pub fn start(&self, command: &str, change: impl Fn(&mut Command)) -> Output {
        let mut binary = self.binary(command);
>>>>>>> replace
<<<<<<< find

        binary.output().expect("the binary starts")
    }
=======

        let output = binary.output().expect("the binary starts");
        let asked = binary.get_envs().any(|(name, _)| name == READ_THROUGH_GIT);

        if command == "graph" && !asked {
            let mut through_git = self.binary(command);

            change(&mut through_git);
            through_git.env(READ_THROUGH_GIT, "1");
            same(&output, &through_git.output().expect("the binary starts"));
        }

        output
    }
>>>>>>> replace
<<<<<<< find
    /// Runs `graph` in the checkout, after the change the test asks for, and returns how it ended.
    pub fn run(&self, change: impl FnOnce(&mut Command)) -> Output {
        self.start("graph", change)
=======
    /// Runs `graph` in the checkout, after the change the test asks for, and returns how it ended.
    pub fn run(&self, change: impl Fn(&mut Command)) -> Output {
        self.start("graph", change)
>>>>>>> replace
<<<<<<< find
    }
}
=======
    }
}

/// The variable that makes a run read the working tree through git (entry points at fallow's time spec WT-8).
pub const READ_THROUGH_GIT: &str = "YAK_ANALYZER_READ_THROUGH_GIT";

/// Checks that a run in-process and the same run through git ended the same: the same exit code and line,
/// and the same document once the notice of a reading through git is left out, and git's warning and the
/// in-process reader's paths not read are taken as one (spec SAME-1, WT-9).
fn same(in_process: &Output, through_git: &Output) {
    assert_eq!(in_process.status.code(), through_git.status.code());

    // A stopped run's line is compared; a run that went on may have written its timings, which vary.
    if !in_process.status.success() {
        assert_eq!(
            String::from_utf8_lossy(&in_process.stderr),
            String::from_utf8_lossy(&through_git.stderr)
        );

        return;
    }

    let compared = |output: &Output| {
        let mut document: Value = serde_json::from_slice(&output.stdout).expect("the binary prints JSON");

        if let Some(notices) = document["notices"].as_array_mut() {
            notices.retain(|notice| notice["kind"] != "read-through-git");

            for notice in notices.iter_mut() {
                if notice["kind"] == "git-warning" || notice["kind"] == "paths-not-read" {
                    *notice = json!({ "kind": "paths-not-read" });
                }
            }

            // The notices are printed in the order of their kinds, which the two kinds above do not share.
            notices.sort_by_key(ToString::to_string);
        }

        document
    };

    assert_eq!(compared(in_process), compared(through_git));
}
>>>>>>> replace
```

```rust edit path=tests/file-list.test.rs
<<<<<<< find

use project::{Project, notices, paths, printed, stopped};

=======

use project::{Project, READ_THROUGH_GIT, notices, paths, printed, stopped};

>>>>>>> replace
<<<<<<< find
}

#[test]
fn stops_when_git_cannot_be_started() {
=======
}

/// The working tree is read through git, as a reason to fall back reads it: a run that reads it in-process
/// starts no git (entry points at fallow's time spec WT-11).
#[test]
fn stops_when_git_cannot_be_started() {
>>>>>>> replace
<<<<<<< find
    let line = stopped(&project.run(|binary| {
        binary.env("PATH", &empty);
    }));
=======
    let line = stopped(&project.run(|binary| {
        binary.env("PATH", &empty).env(READ_THROUGH_GIT, "1");
    }));
>>>>>>> replace
<<<<<<< find

/// A stand-in for an old git can be put on the `PATH` by a test only where a script is a program.
#[cfg(unix)]
=======

/// A stand-in for an old git can be put on the `PATH` by a test only where a script is a program. The
/// working tree is read through git, as in the test above.
#[cfg(unix)]
>>>>>>> replace
<<<<<<< find
        stopped(&project.run(|binary| {
            binary.env("PATH", &bin);
        })),
=======
        stopped(&project.run(|binary| {
            binary.env("PATH", &bin).env(READ_THROUGH_GIT, "1");
        })),
>>>>>>> replace
```

```rust path=tests/working-tree.rs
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

    let git_folder = fs::canonicalize(project.root.join(".git")).expect("the folder is there");

    project.git(&[
        "config",
        &format!("includeIf.gitdir:{}.path", unix(&git_folder)),
        &unix(&settings.join("by-folder")),
    ]);
    assert_eq!(
        paths(&in_process(&project, |_| {})),
        ["on-main/a.ts", "on-other/a.ts", "src/main.ts"]
    );

    project.git(&[
        "config",
        "--unset",
        &format!("includeIf.gitdir:{}.path", unix(&git_folder)),
    ]);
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
```

```rust edit path=src/readers/built_in/tests.rs
<<<<<<< find
use crate::readers::{Outcome, Reader, Request};

=======
use crate::readers::{Outcome, Reader, Request};
use crate::work_tree::WorkTree;

>>>>>>> replace
<<<<<<< find
        listing: &listing,
    })
=======
        listing: &listing,
        work: &WorkTree::open(folder.0.clone(), &mut Vec::new()),
    })
>>>>>>> replace
```

```rust edit path=src/readers/external/tests.rs
<<<<<<< find
use crate::readers::{Outcome, Reader, Request};

=======
use crate::readers::{Outcome, Reader, Request};
use crate::work_tree::WorkTree;

>>>>>>> replace
<<<<<<< find
        listing: &listing(paths),
    })
=======
        listing: &listing(paths),
        work: &WorkTree::open("/work/api".into(), &mut Vec::new()),
    })
>>>>>>> replace
<<<<<<< find
        listing: &listing(&["src/Run.cs"]),
    });
=======
        listing: &listing(&["src/Run.cs"]),
        work: &WorkTree::open("/work/jobs".into(), &mut Vec::new()),
    });
>>>>>>> replace
```

```rust edit path=src/scripts/tests.rs
<<<<<<< find
use crate::tree::Tree;

=======
use crate::tree::Tree;
use crate::work_tree::WorkTree;

>>>>>>> replace
<<<<<<< find
    let data = data();
    let wanted = wanted(&files, &data);
    let tree = Tree::working(folder.0.clone());
    let expected = one_by_one(&tree, &wanted);
    let place = |path: &str| {
=======
    let data = data();
    let wanted = wanted(&files, &data);
    let tree = Tree::working(WorkTree::open(folder.0.clone(), &mut Vec::new()));
    let expected = one_by_one(&tree, &wanted);
    let place = |path: &str| {
>>>>>>> replace
<<<<<<< find
    let wanted = wanted(&files, &data);
    let tree = Tree::working(folder.0.clone());
    let expected = one_by_one(&tree, &wanted);
=======
    let wanted = wanted(&files, &data);
    let tree = Tree::working(WorkTree::open(folder.0.clone(), &mut Vec::new()));
    let expected = one_by_one(&tree, &wanted);
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --release --locked --bin yak-analyzer work_tree`
Expected: FAIL to compile: `src/work_tree.rs` and `Cargo.toml`'s `working-tree` entry do not exist.

- [ ] **Step 3: Write the reader and pass the working tree through**

The dependency; the module; the listing split into the reader's records or git's, then one fold; the
tree, the resolver, tsconfig and the readers asking the `WorkTree`; each command opening it; the README's
lines on git.

```toml edit path=Cargo.toml
<<<<<<< find

[dependencies]
=======

[[test]]
name = "working-tree"
path = "tests/working-tree.rs"

[dependencies]
>>>>>>> replace
<<<<<<< find
tokio = { version = "=1.54.2", default-features = false, features = ["rt", "sync", "time"] }

=======
tokio = { version = "=1.54.2", default-features = false, features = ["rt", "sync", "time"] }
# Reads the working tree as git would, without starting it: the repository, its configuration, the index,
# the ignore rules and the walk of the folder (entry points at fallow's time spec DEP-1, WT-1 to WT-8).
gix = { version = "=0.91.0", default-features = false, features = ["dirwalk", "parallel", "sha1"] }
# The time gix's index decoder takes for the index it reads, which only its checks of changed files use; the
# version gix-index itself uses.
filetime = "=0.2.30"

>>>>>>> replace
```

```toml edit path=Cargo.lock
<<<<<<< find
checksum = "683d7910e743518b0e34f1186f92494becacb047c7b6bf616c96772180fef923"

=======
checksum = "683d7910e743518b0e34f1186f92494becacb047c7b6bf616c96772180fef923"

[[package]]
name = "arc-swap"
version = "1.9.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "84a22b5d51209f6de83d37a0b33d320acb8da88823e42a94c075140708f032a5"
dependencies = [
 "rustversion",
]

>>>>>>> replace
<<<<<<< find
name = "bitflags"
version = "2.13.2"
=======
name = "bitflags"
version = "1.3.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "bef38d45163c2f1dde094a7dfd33ccf595c92905c8f8f4fdc18d06fb1037718a"

[[package]]
name = "bitflags"
version = "2.13.2"
>>>>>>> replace
<<<<<<< find
checksum = "dc0b364ead1874514c8c2855ab558056ebfeb775653e7ae45ff72f28f8f3166c"

=======
checksum = "dc0b364ead1874514c8c2855ab558056ebfeb775653e7ae45ff72f28f8f3166c"

[[package]]
name = "bstr"
version = "1.14.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a680398c10c7bc0488067c4612226ea905a85f607134b69f3068d505d58c4214"
dependencies = [
 "memchr",
 "regex-automata",
 "serde_core",
]

>>>>>>> replace
<<<<<<< find
checksum = "4e7648175b45a9a48536d676f68d918270699102aa8dab5496df06904c914600"

=======
checksum = "4e7648175b45a9a48536d676f68d918270699102aa8dab5496df06904c914600"

[[package]]
name = "clru"
version = "0.6.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "197fd99cb113a8d5d9b6376f3aa817f32c1078f2343b714fff7d2ca44fdf67d5"
dependencies = [
 "hashbrown 0.16.1",
]

>>>>>>> replace
<<<<<<< find
[[package]]
name = "crossbeam-utils"
=======
[[package]]
name = "crc32fast"
version = "1.5.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "fd9ae8fcb3ea71b0b26338b4ffb13006bb175de8fd07921089a906ce7e5e6945"
dependencies = [
 "cfg-if",
]

[[package]]
name = "crossbeam-channel"
version = "0.5.17"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "98b0cc327b5bc766e7fda9c9260cc0fa81b43a8e240440422dff70788e3f9ef1"
dependencies = [
 "crossbeam-utils",
]

[[package]]
name = "crossbeam-deque"
version = "0.8.8"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "622f3fc73690be383c7214310406f28a90e6edeadc3cea882f9d71e495b9711a"
dependencies = [
 "crossbeam-epoch",
 "crossbeam-utils",
]

[[package]]
name = "crossbeam-epoch"
version = "0.9.21"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "dc74980687109a3b14c72fd458107bf0baa1da1a1a805e178d15501ba9b86d9d"
dependencies = [
 "crossbeam-utils",
]

[[package]]
name = "crossbeam-utils"
>>>>>>> replace
<<<<<<< find
 "hashbrown 0.14.5",
 "lock_api",
 "once_cell",
 "parking_lot_core",
]
=======
 "hashbrown 0.14.5",
 "lock_api 0.4.14",
 "once_cell",
 "parking_lot_core 0.9.12",
]
>>>>>>> replace
<<<<<<< find
checksum = "4583a4551df46e2792f82ceeac45e850d2e2d5debba0b91f102385cda5b11f06"

=======
checksum = "4583a4551df46e2792f82ceeac45e850d2e2d5debba0b91f102385cda5b11f06"

[[package]]
name = "defmt"
version = "0.3.101"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4deef977660e373c458df605a913d4ab121db0ccd18d1ad6976dff7d37cddb53"
dependencies = [
 "defmt 1.2.0",
]

[[package]]
name = "defmt"
version = "1.2.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e4a0795ac740cb54d7b3775c9c17345f6aaecf884c01733b39d6017738e0e3e1"
dependencies = [
 "bitflags 1.3.2",
 "defmt-macros",
]

[[package]]
name = "defmt-macros"
version = "1.2.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "840bb056bd99c495c9188198a258ab787c79f306d864db3e6e8451442d6d8366"
dependencies = [
 "defmt-parser",
 "proc-macro2",
 "quote",
 "syn 3.0.10",
]

[[package]]
name = "defmt-parser"
version = "1.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "71958f69fb2de856c5dd51ac9377e986ca1aa5919f931bf5395a807277f889a0"
dependencies = [
 "thiserror",
]

>>>>>>> replace
<<<<<<< find
 "quote",
 "syn 3.0.10",
]

[[package]]
name = "dyn-clone"
=======
 "quote",
 "syn 3.0.10",
]

[[package]]
name = "dunce"
version = "1.0.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "92773504d58c093f6de2459af4af33faa518c13451eb8f2b5698ed3d36e7c813"

[[package]]
name = "dyn-clone"
>>>>>>> replace
<<<<<<< find
[[package]]
name = "fastrand"
=======
[[package]]
name = "faster-hex"
version = "2.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "52094542d09210d54b87d1a7a13996182c8170cd84e7baa56b332b7ca0d7a7de"
dependencies = [
 "defmt 0.3.101",
 "serde",
]

[[package]]
name = "fastrand"
>>>>>>> replace
<<<<<<< find
checksum = "da7c62ceae207dd37ea5b845da6a0696c799f85e97da1ab5b7910be3c1c80223"

=======
checksum = "da7c62ceae207dd37ea5b845da6a0696c799f85e97da1ab5b7910be3c1c80223"

[[package]]
name = "filetime"
version = "0.2.30"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e1255e7a9f1902190d4c10a75f2f7f495d3d3ce13e9ba26e6c48683a0f4dbed7"
dependencies = [
 "cfg-if",
 "libc",
]

>>>>>>> replace
<<<<<<< find
 "ref-cast",
 "serde",
]

[[package]]
name = "foldhash"
=======
 "ref-cast",
 "serde",
]

[[package]]
name = "fnv"
version = "1.0.7"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3f9eec918d3f24069decb9af1554cad7c880e2da24a9afd88aca000531ab82c1"

[[package]]
name = "foldhash"
>>>>>>> replace
<<<<<<< find
 "r-efi 7.2.0",
]
=======
 "r-efi 7.2.0",
]

[[package]]
name = "gix"
version = "0.91.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "c55489aa5c697624ae3841c75c5817bc08e87c3f44743d2b9621920e21a9a4c5"
dependencies = [
 "gix-actor",
 "gix-attributes",
 "gix-command",
 "gix-commitgraph",
 "gix-config",
 "gix-date",
 "gix-diff",
 "gix-dir",
 "gix-discover",
 "gix-error",
 "gix-filter",
 "gix-fs",
 "gix-glob",
 "gix-hash",
 "gix-hashtable",
 "gix-ignore",
 "gix-index",
 "gix-lock",
 "gix-macros",
 "gix-note",
 "gix-object",
 "gix-odb",
 "gix-pack",
 "gix-parallel",
 "gix-path",
 "gix-pathspec",
 "gix-protocol",
 "gix-quote",
 "gix-ref",
 "gix-refspec",
 "gix-revision",
 "gix-revwalk",
 "gix-sec",
 "gix-shallow",
 "gix-submodule",
 "gix-tempfile",
 "gix-trace",
 "gix-traverse",
 "gix-url",
 "gix-utils",
 "gix-validate",
 "gix-worktree",
 "gix-worktree-stream",
 "gix-zlib",
 "nonempty",
 "smallvec",
]

[[package]]
name = "gix-actor"
version = "0.45.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "bb0ca2b29b2b0c1f13d83434f9e4344a4b7fe0c59eeb104fa68e3bb6e62415e7"
dependencies = [
 "bstr",
 "gix-date",
 "gix-error",
 "gix-macros",
]

[[package]]
name = "gix-attributes"
version = "0.38.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d036e63be361bc5ec653cbf41c8cef56313a518082b0730cc41bfefccafca66d"
dependencies = [
 "bstr",
 "gix-error",
 "gix-glob",
 "gix-parallel",
 "gix-path",
 "gix-quote",
 "gix-trace",
 "smallvec",
 "unicode-bom",
]

[[package]]
name = "gix-bitmap"
version = "0.6.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9543567ee22142c81fdf75b2811160bec749a5b9f48665e4763f88b1789b8612"
dependencies = [
 "gix-error",
]

[[package]]
name = "gix-chunk"
version = "0.10.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "60cd5f0e47ffae98bad241ccbc031693765004fb4c2a419f7fda2963232af1e3"
dependencies = [
 "gix-error",
]

[[package]]
name = "gix-command"
version = "0.12.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "2986e78ebad43510ccd7dd18bd9f22e9afd52f2de791e2979b9c715bacb6f0a8"
dependencies = [
 "bstr",
 "gix-error",
 "gix-path",
 "gix-quote",
 "gix-trace",
]

[[package]]
name = "gix-commitgraph"
version = "0.43.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cf9c1d5c9411f84b5e61edff9190542bec56e56d7643dd282c6c8befc9d7e80c"
dependencies = [
 "bstr",
 "gix-chunk",
 "gix-error",
 "gix-hash",
 "memmap2",
 "nonempty",
]

[[package]]
name = "gix-config"
version = "0.63.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f06d363f95262db002209d4603a53fd5464101d37b4387698d6045e4d06745ea"
dependencies = [
 "bstr",
 "gix-config-value",
 "gix-error",
 "gix-glob",
 "gix-parallel",
 "gix-path",
 "gix-ref",
 "gix-sec",
 "gix-trace",
 "gix-utils",
 "smallvec",
 "unicode-bom",
]

[[package]]
name = "gix-config-value"
version = "0.21.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d7666081ef0ecc5e1dc54bc6ce16dac9d7b9490780f6c130393ef9e50c909d4a"
dependencies = [
 "bitflags 2.13.2",
 "bstr",
 "gix-error",
 "gix-path",
 "gix-utils",
 "libc",
]

[[package]]
name = "gix-date"
version = "0.19.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b44e409b7d777f1c9288adb02462a6c713e4837a182a8126f70d68cf280042f0"
dependencies = [
 "bstr",
 "gix-error",
 "gix-macros",
 "itoa",
 "jiff",
]

[[package]]
name = "gix-diff"
version = "0.71.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "23c3d75df24ec51259717e7fe7dc6ec39137fdd26c663683447084c27b67e0fd"
dependencies = [
 "bstr",
 "gix-error",
 "gix-hash",
 "gix-object",
]

[[package]]
name = "gix-dir"
version = "0.33.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f5b4e8eec61a38abda01405cdc2dc9ebb883f49bfc415cbed6eb93d8ac687ded"
dependencies = [
 "bstr",
 "gix-discover",
 "gix-error",
 "gix-fs",
 "gix-ignore",
 "gix-index",
 "gix-object",
 "gix-path",
 "gix-pathspec",
 "gix-trace",
 "gix-utils",
 "gix-worktree",
]

[[package]]
name = "gix-discover"
version = "0.58.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cbcdeda976044272db7c6f57b8b987e2609825ea3a0ebbf1bde2053d88738ac0"
dependencies = [
 "bstr",
 "dunce",
 "gix-error",
 "gix-fs",
 "gix-path",
 "gix-ref",
 "gix-sec",
]

[[package]]
name = "gix-encoding"
version = "0.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9d1c46c06ae282ef913b650ed3d0003453bca0fffdbf0cc4d858c4682577f99f"
dependencies = [
 "gix-error",
 "gix-zlib",
]

[[package]]
name = "gix-error"
version = "0.5.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "50ad6c42fa50280f382026ff838a8afa7ab2ad83e92349cab4392972baae69cd"
dependencies = [
 "bstr",
]

[[package]]
name = "gix-filter"
version = "0.37.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3e0be902515f7d8039eda97acc917c9080065ba57b385291a949df68d66b6c71"
dependencies = [
 "bstr",
 "gix-attributes",
 "gix-command",
 "gix-encoding",
 "gix-error",
 "gix-hash",
 "gix-object",
 "gix-packetline",
 "gix-path",
 "gix-quote",
 "gix-trace",
 "gix-utils",
 "smallvec",
]

[[package]]
name = "gix-fs"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "516aec0f136bdfb26420ced8e43e1d5b36b967cd94aa1c763036208f25b8e888"
dependencies = [
 "bstr",
 "gix-error",
 "gix-macros",
 "gix-parallel",
 "gix-path",
 "gix-utils",
 "libc",
 "walkdir",
]

[[package]]
name = "gix-glob"
version = "0.30.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "48b4b3c2353cc9f9709a49d8c3b9c7a7a0188d43eeb756ac9a5a36bc397b013c"
dependencies = [
 "bitflags 2.13.2",
 "bstr",
 "gix-fs",
 "gix-path",
 "gix-trace",
 "gix-utils",
]

[[package]]
name = "gix-hash"
version = "0.29.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "2b6253d384423a2240f1098c2fefe11d44191c1668e94546f6f727f4afc6b8b3"
dependencies = [
 "faster-hex",
 "gix-error",
 "gix-macros",
 "gix-utils",
 "sha1dc",
]

[[package]]
name = "gix-hashtable"
version = "0.19.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "647aa884e63e533c8f5dc32ee7f47a3ed3bc268abdb6ba0312168c238899cde0"
dependencies = [
 "gix-hash",
 "hashbrown 0.17.1",
 "parking_lot 0.13.0",
]

[[package]]
name = "gix-ignore"
version = "0.25.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b71efa44b3ec875f5180f44c1051f22816778f0889e43a2a68c0f016231cf7f2"
dependencies = [
 "bstr",
 "gix-glob",
 "gix-path",
 "gix-trace",
 "unicode-bom",
]

[[package]]
name = "gix-index"
version = "0.59.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "0dd26a69f9f1dc3d41140472d1494cde938a34a5ace620c2945df99a4317b628"
dependencies = [
 "bitflags 2.13.2",
 "bstr",
 "filetime",
 "fnv",
 "gix-bitmap",
 "gix-error",
 "gix-fs",
 "gix-hash",
 "gix-lock",
 "gix-object",
 "gix-parallel",
 "gix-trace",
 "gix-traverse",
 "gix-utils",
 "gix-validate",
 "hashbrown 0.17.1",
 "itoa",
 "libc",
 "memmap2",
 "rustix",
 "smallvec",
]

[[package]]
name = "gix-lock"
version = "27.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9699276e6ce4321f42a648e6964615ac3e0c4efabf6644e8d7c044971817894d"
dependencies = [
 "gix-error",
 "gix-fs",
 "gix-macros",
 "gix-tempfile",
 "gix-utils",
]

[[package]]
name = "gix-macros"
version = "0.2.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "79ca2ec664aea06d549444f9cd35546dd1732b2ea188b48159cea4fbf2a05848"
dependencies = [
 "proc-macro2",
 "quote",
 "syn 3.0.10",
]

[[package]]
name = "gix-note"
version = "0.4.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e6960a93c036a132802cc72824a8973327777ff291fdb16455db44cb18dcd1c5"
dependencies = [
 "gix-error",
 "gix-hash",
 "gix-object",
]

[[package]]
name = "gix-object"
version = "0.67.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "902209f89e8f90fb347bb34eaf79b5bd0f4f1d998e7996bfa87cf7efb9b00cb8"
dependencies = [
 "bstr",
 "gix-actor",
 "gix-command",
 "gix-date",
 "gix-error",
 "gix-hash",
 "gix-hashtable",
 "gix-path",
 "gix-tempfile",
 "gix-utils",
 "gix-validate",
 "itoa",
 "smallvec",
]

[[package]]
name = "gix-odb"
version = "0.88.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "aa609d917320d748466e5be7f65243cdbb42f94eedc3d041d5ee3549d42c6c8e"
dependencies = [
 "arc-swap",
 "crc32fast",
 "gix-error",
 "gix-fs",
 "gix-hash",
 "gix-hashtable",
 "gix-object",
 "gix-pack",
 "gix-parallel",
 "gix-path",
 "gix-quote",
 "gix-trace",
 "gix-utils",
 "gix-zlib",
 "memmap2",
 "parking_lot 0.13.0",
 "tempfile",
]

[[package]]
name = "gix-pack"
version = "0.78.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d73ec40dd101c3fd10f83037e354ee4ac200f81cd45c39e63d517d3fc03a186a"
dependencies = [
 "clru",
 "crc32fast",
 "crossbeam-deque",
 "gix-chunk",
 "gix-error",
 "gix-hash",
 "gix-hashtable",
 "gix-object",
 "gix-parallel",
 "gix-path",
 "gix-trace",
 "gix-utils",
 "gix-zlib",
 "memmap2",
 "smallvec",
]

[[package]]
name = "gix-packetline"
version = "0.24.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6e198121152a397ad1007e3334931b04b393fa17f6af34f17b33e376b15bf5ea"
dependencies = [
 "bstr",
 "faster-hex",
 "gix-error",
 "gix-trace",
]

[[package]]
name = "gix-parallel"
version = "0.50.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d3a5c86eeec0194a3444611b4762ba05cc5029408a617348b4f6a74a34c222cd"
dependencies = [
 "crossbeam-channel",
 "gix-trace",
 "once_cell",
 "parking_lot 0.13.0",
]

[[package]]
name = "gix-path"
version = "0.14.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "615e3ff75800c67022ec8065b67e0846420a88c5f484e6c4fd81c78472e4c77a"
dependencies = [
 "bstr",
 "gix-error",
 "gix-trace",
 "gix-validate",
 "winreg",
]

[[package]]
name = "gix-pathspec"
version = "0.23.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "22f8e8267083ef4bbf074fa7e6f289aa9bb8ff9bc296ac05dbb4c8bfa335ff5c"
dependencies = [
 "bitflags 2.13.2",
 "bstr",
 "gix-attributes",
 "gix-config-value",
 "gix-error",
 "gix-glob",
 "gix-path",
]

[[package]]
name = "gix-protocol"
version = "0.69.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6faba99a4e1b831c6fe8500601cac3e8e167be548977adb800ab1cf709255253"
dependencies = [
 "bstr",
 "gix-date",
 "gix-error",
 "gix-fs",
 "gix-hash",
 "gix-macros",
 "gix-ref",
 "gix-shallow",
 "gix-transport",
 "gix-utils",
 "nonempty",
]

[[package]]
name = "gix-quote"
version = "0.10.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5069a7ec021bb47abe9f12dcc075d292e8cf4a9dff5fffd38595b39c6b419aaa"
dependencies = [
 "bstr",
 "gix-error",
 "gix-utils",
]

[[package]]
name = "gix-ref"
version = "0.70.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f83eab15f4e13abd04d85b9e1e90f42d6590bdac03e1c2fa244423549b93bee7"
dependencies = [
 "gix-actor",
 "gix-error",
 "gix-fs",
 "gix-hash",
 "gix-lock",
 "gix-object",
 "gix-parallel",
 "gix-path",
 "gix-utils",
 "gix-validate",
 "memmap2",
]

[[package]]
name = "gix-refspec"
version = "0.48.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "08952887f08278177edb42d7a6ee0d8f6dbdcca70bf8a2cf4403d4fdfa3d6a25"
dependencies = [
 "bstr",
 "gix-error",
 "gix-hash",
 "gix-validate",
 "smallvec",
]

[[package]]
name = "gix-revision"
version = "0.53.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "95fc3aab116a365eda6ceca976933f6883bed16ea6c578c367b7699dbb8a63b3"
dependencies = [
 "bstr",
 "gix-commitgraph",
 "gix-date",
 "gix-error",
 "gix-hash",
 "gix-object",
 "gix-revwalk",
 "nonempty",
]

[[package]]
name = "gix-revwalk"
version = "0.39.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a076d96d648ef96da59488ecd73b00c9ced978df4b5d579d3c2876e4a249ee96"
dependencies = [
 "gix-commitgraph",
 "gix-date",
 "gix-error",
 "gix-hash",
 "gix-hashtable",
 "gix-object",
 "smallvec",
]

[[package]]
name = "gix-sec"
version = "0.17.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "7a5b38f169ca1d20c255d7e25d2d043bcf68765f30ba5ff7f6672af98284f528"
dependencies = [
 "bitflags 2.13.2",
 "gix-path",
 "libc",
 "windows-sys",
]

[[package]]
name = "gix-shallow"
version = "0.16.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cc2e70667c3ef18153751b45636c34f6927358974bf0d6b909789ab53c724e1a"
dependencies = [
 "bstr",
 "gix-error",
 "gix-hash",
 "gix-lock",
 "nonempty",
]

[[package]]
name = "gix-submodule"
version = "0.37.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "054540f0a5735dad94e5e311e7dabeddeb944e95e6b3fe6f3436c50bb82f3190"
dependencies = [
 "bstr",
 "gix-config",
 "gix-error",
 "gix-path",
 "gix-pathspec",
 "gix-refspec",
 "gix-url",
]

[[package]]
name = "gix-tempfile"
version = "27.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "2f8d5e0ff49e478166c5dfb46389f30ad143aea8735da32e554079e03b4de142"
dependencies = [
 "dashmap",
 "gix-fs",
 "libc",
 "parking_lot 0.13.0",
 "tempfile",
 "windows-sys",
]

[[package]]
name = "gix-trace"
version = "0.3.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "1c96f84d731a96780e6a7ad5ee70b4ecc398499946b62617945fbaeb6ab878f8"

[[package]]
name = "gix-transport"
version = "0.63.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ca5b6ec3375166c8693d0768198106cfc241e67433b06de8736b025c5997241c"
dependencies = [
 "bstr",
 "gix-command",
 "gix-error",
 "gix-packetline",
 "gix-path",
 "gix-quote",
 "gix-sec",
 "gix-trace",
 "gix-url",
 "gix-utils",
]

[[package]]
name = "gix-traverse"
version = "0.65.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6add38e8233db45018e85ee540775fe6c26bbae16ca850aa96799364575826e9"
dependencies = [
 "bitflags 2.13.2",
 "gix-commitgraph",
 "gix-date",
 "gix-error",
 "gix-hash",
 "gix-hashtable",
 "gix-object",
 "gix-revwalk",
 "smallvec",
]

[[package]]
name = "gix-url"
version = "0.41.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6c70991bc97388e98cba88fe98adb270fbd9bd1724c68836e58556d593829197"
dependencies = [
 "bstr",
 "gix-error",
 "gix-path",
 "gix-utils",
 "percent-encoding",
]

[[package]]
name = "gix-utils"
version = "0.5.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b5e6d46894c7a4fd9c5e26d233a0fa836002ba0af9a11aef58923d317c486e10"
dependencies = [
 "bstr",
 "bytes",
 "fastrand",
 "getrandom 0.4.4",
 "gix-error",
 "prodash",
 "unicode-normalization",
]

[[package]]
name = "gix-validate"
version = "0.13.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5d6f293fd8abd9bd9bc1e0a23541f73607e932b5a2bde2246320da38edde5726"
dependencies = [
 "bstr",
 "gix-error",
]

[[package]]
name = "gix-worktree"
version = "0.60.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e807850d480b352b7eff5b6671eb51e41bb1a879e46add941a18b52a8a9671a8"
dependencies = [
 "bstr",
 "gix-attributes",
 "gix-error",
 "gix-fs",
 "gix-glob",
 "gix-hash",
 "gix-ignore",
 "gix-index",
 "gix-object",
 "gix-path",
 "gix-validate",
]

[[package]]
name = "gix-worktree-stream"
version = "0.40.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e5a4062dc780f7fad657ecf30c0fd5c4b7e555929b967345a8ba0f4a81e29ec0"
dependencies = [
 "gix-attributes",
 "gix-error",
 "gix-filter",
 "gix-fs",
 "gix-hash",
 "gix-object",
 "gix-parallel",
 "gix-path",
 "gix-trace",
 "gix-traverse",
 "gix-utils",
 "parking_lot 0.13.0",
]

[[package]]
name = "gix-zlib"
version = "0.4.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "81a49a8b263d2a140f1c178ff93375b8d4cc7b1d3252cd87ce1ca88bce62b9b9"
dependencies = [
 "gix-error",
 "zlib-rs",
]
>>>>>>> replace
<<<<<<< find
 "jiff-static",
 "log",
=======
 "jiff-static",
 "jiff-tzdb-platform",
 "log",
>>>>>>> replace
<<<<<<< find
 "portable-atomic-util",
 "serde_core",
]

=======
 "portable-atomic-util",
 "serde_core",
 "windows-link",
]

>>>>>>> replace
<<<<<<< find
 "jiff-core",
 "proc-macro2",
 "quote",
 "syn 3.0.10",
]

[[package]]
name = "js-sys"
=======
 "jiff-core",
 "proc-macro2",
 "quote",
 "syn 3.0.10",
]

[[package]]
name = "jiff-tzdb"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "12e71a1b68a875a44a33bb7a1dd84392cb77145a3367a552a3cfe6a4f5cf3afc"

[[package]]
name = "jiff-tzdb-platform"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "dc65b284afcfa8f6cf189c7274c805505314a7ab975c60e1f548bff56525420e"
dependencies = [
 "jiff-tzdb",
]

[[package]]
name = "js-sys"
>>>>>>> replace
<<<<<<< find
[[package]]
name = "log"
=======
[[package]]
name = "lock_api"
version = "0.5.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "65d91b22da179613dcf4d6ec8349563f52a363f6849e03b00dd0a185ec4a59af"
dependencies = [
 "scopeguard",
]

[[package]]
name = "log"
>>>>>>> replace
<<<<<<< find
checksum = "cf8baf1c55e62ffcace7a9f06f4bd9cd3f0c4beb022d3b367256b91b87513d98"

=======
checksum = "cf8baf1c55e62ffcace7a9f06f4bd9cd3f0c4beb022d3b367256b91b87513d98"

[[package]]
name = "memmap2"
version = "0.9.12"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6b0ca1155a9ecc25aa12e8313a119f32edf0255fea2f44839c4ac0a12b2ac157"
dependencies = [
 "libc",
]

>>>>>>> replace
<<<<<<< find
checksum = "a5eb86a92577833b75522336f210c49d9ebd7dd55a44d80a92e68c668a75f27c"

=======
checksum = "a5eb86a92577833b75522336f210c49d9ebd7dd55a44d80a92e68c668a75f27c"

[[package]]
name = "nonempty"
version = "0.12.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9737e026353e5cd0736f98eddae28665118eb6f6600902a7f50db585621fecb6"

>>>>>>> replace
<<<<<<< find
checksum = "bc5ac049e885e553878688ca583184cc2b8de02177914328f59616e59ffc224f"
dependencies = [
 "bitflags",
 "oxc_allocator",
 "oxc_ast_macros",
=======
checksum = "bc5ac049e885e553878688ca583184cc2b8de02177914328f59616e59ffc224f"
dependencies = [
 "bitflags 2.13.2",
 "oxc_allocator",
 "oxc_ast_macros",
>>>>>>> replace
<<<<<<< find
checksum = "4fd93cb9811da8634acfd28a864889d1bf68bce2c546a52372205afabd4a63e7"
dependencies = [
 "bitflags",
 "cow-utils",
 "memchr",
=======
checksum = "4fd93cb9811da8634acfd28a864889d1bf68bce2c546a52372205afabd4a63e7"
dependencies = [
 "bitflags 2.13.2",
 "cow-utils",
 "memchr",
>>>>>>> replace
<<<<<<< find
dependencies = [
 "bitflags",
 "oxc_allocator",
=======
dependencies = [
 "bitflags 2.13.2",
 "oxc_allocator",
>>>>>>> replace
<<<<<<< find
dependencies = [
 "bitflags",
 "cow-utils",
=======
dependencies = [
 "bitflags 2.13.2",
 "cow-utils",
>>>>>>> replace
<<<<<<< find
dependencies = [
 "lock_api",
 "parking_lot_core",
]
=======
dependencies = [
 "lock_api 0.4.14",
 "parking_lot_core 0.9.12",
]

[[package]]
name = "parking_lot"
version = "0.13.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a9cf937ca4e1d0b7578784559063422fc39ae7c5a00f02471f2614d5486fd226"
dependencies = [
 "lock_api 0.5.0",
 "parking_lot_core 0.10.0",
]
>>>>>>> replace
<<<<<<< find
 "libc",
 "redox_syscall",
 "smallvec",
=======
 "libc",
 "redox_syscall 0.5.18",
 "smallvec",
 "windows-link",
]

[[package]]
name = "parking_lot_core"
version = "0.10.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9cfff060068cc18aa7815010fcaf80c68c7fb9e85fc7f5c0f9bf142c21d19826"
dependencies = [
 "libc",
 "redox_syscall 0.9.5",
 "smallvec",
>>>>>>> replace
<<<<<<< find
[[package]]
name = "quote"
=======
[[package]]
name = "prodash"
version = "31.0.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cf52d87428247c5aa3760ac8e7d8b13ec7b3579b955a8c3f311668b6860acba5"
dependencies = [
 "parking_lot 0.12.5",
]

[[package]]
name = "quote"
>>>>>>> replace
<<<<<<< find
dependencies = [
 "bitflags",
]
=======
dependencies = [
 "bitflags 2.13.2",
]

[[package]]
name = "redox_syscall"
version = "0.9.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "580c875845b41ecb1564ad1ae4703044cef774145e3d7a94dc2b3fa7c97868fd"
dependencies = [
 "bitflags 2.13.2",
]
>>>>>>> replace
<<<<<<< find
 "micromap",
 "parking_lot",
 "percent-encoding",
=======
 "micromap",
 "parking_lot 0.12.5",
 "percent-encoding",
>>>>>>> replace
<<<<<<< find
dependencies = [
 "bitflags",
 "errno",
=======
dependencies = [
 "bitflags 2.13.2",
 "errno",
>>>>>>> replace
<<<<<<< find
 "serde_core",
 "zmij",
]

[[package]]
name = "sha2"
=======
 "serde_core",
 "zmij",
]

[[package]]
name = "sha1dc"
version = "0.1.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "c5b0ebf6537e3e8db8bb7d21ecb6d7399738c953c757945c6b95e46c4e95df7b"

[[package]]
name = "sha2"
>>>>>>> replace
<<<<<<< find
[[package]]
name = "textwrap"
=======
[[package]]
name = "tempfile"
version = "3.27.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "32497e9a4c7b38532efcdebeef879707aa9f794296a4f0244f6f69e9bc8574bd"
dependencies = [
 "fastrand",
 "getrandom 0.4.4",
 "once_cell",
 "rustix",
 "windows-sys",
]

[[package]]
name = "textwrap"
>>>>>>> replace
<<<<<<< find
[[package]]
name = "unicode-general-category"
=======
[[package]]
name = "unicode-bom"
version = "2.0.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "7eec5d1121208364f6793f7d2e222bf75a915c19557537745b195b253dd64217"

[[package]]
name = "unicode-general-category"
>>>>>>> replace
<<<<<<< find
checksum = "5c3082ca00d5a5ef149bb8b555a72ae84c9c59f7250f013ac822ac2e49b19c64"

=======
checksum = "5c3082ca00d5a5ef149bb8b555a72ae84c9c59f7250f013ac822ac2e49b19c64"

[[package]]
name = "walkdir"
version = "2.5.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b42e295b7452c4604982280d8586001fcad9b8b201cac67bca9771e7a7475403"
dependencies = [
 "same-file",
 "winapi-util",
]

>>>>>>> replace
<<<<<<< find
[[package]]
name = "wit-bindgen"
=======
[[package]]
name = "winreg"
version = "0.56.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "7d6f32a0ff4a9f6f01231eb2059cc85479330739333e0e58cadf03b6af2cca10"
dependencies = [
 "cfg-if",
 "windows-sys",
]

[[package]]
name = "wit-bindgen"
>>>>>>> replace
<<<<<<< find
dependencies = [
 "json-strip-comments",
=======
dependencies = [
 "filetime",
 "gix",
 "json-strip-comments",
>>>>>>> replace
<<<<<<< find
[[package]]
name = "zmij"
=======
[[package]]
name = "zlib-rs"
version = "0.6.9"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "aa76918995d776d9dd34d371030be228d021137449771493d56e29f77e4148ac"

[[package]]
name = "zmij"
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
mod uses;
mod yaml;
=======
mod uses;
mod work_tree;
mod yaml;
>>>>>>> replace
```

```rust path=src/work_tree.rs
//! The working tree read in-process, as git would read it, without starting git: the file list's records,
//! whether git ignores a path, what git says of a path above the root, and the root's spelling (entry points at
//! fallow's time spec WT-1 to WT-9).
//!
//! Where the reader cannot be sure it reads a working tree as git would, that working tree is read through git,
//! as before, and a notice says why (spec WT-8). The reader starts no program (spec DEP-1).

use std::collections::BTreeSet;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use gix::bstr::{BString, ByteSlice as _};
use gix::dir::walk::{Action, Delegate, ForDeletionMode};
use gix::dir::{EntryRef, entry};
use gix::index::entry::{Flags, Mode};
use gix::open::permissions::{Attributes, Config, Environment};

use crate::files::{Entry, Record, lowered, one_folder};
use crate::git::{self, Above};
use crate::notice::Notice;
use crate::stop::Stop;

/// The variable that makes every run read the working tree through git (spec WT-8).
pub const READ_THROUGH_GIT: &str = "YAK_ANALYZER_READ_THROUGH_GIT";

/// The kind of the notice for a working tree read through git (spec WT-8).
const THROUGH_GIT: &str = "read-through-git";

/// The kind of the notice for the folders and files the reader could not open (spec WT-3b).
const NOT_READ: &str = "paths-not-read";

/// The settings every start of git is given, given the reader the same way (spec WT-4; reading spec RUN-6a).
const PINNED: [&str; 3] = [
    "core.ignorecase=false",
    "core.fsmonitor=false",
    "core.untrackedCache=false",
];

/// The repository extensions git reads and the reader reads as git does (spec WT-8); a repository that sets
/// any other is read through git.
const EXTENSIONS: [&str; 5] = [
    "objectformat",
    "worktreeconfig",
    "partialclone",
    "preciousobjects",
    "noop",
];

/// The working tree under a root, read in-process where the reader can be sure it reads it as git would, and
/// through git where it cannot (spec WT-8). Every question about it goes the same way, so the list and the
/// answers never mix the two.
#[derive(Clone)]
pub struct WorkTree {
    /// The root.
    root: PathBuf,
    /// The reader, or none where the working tree is read through git.
    reader: Option<Arc<Mutex<Reader>>>,
}

impl WorkTree {
    /// The working tree under the root. Whether it is read in-process is decided here, before anything in it is
    /// listed; a fallback to git adds its notice to the notices given, once (spec WT-8).
    pub fn open(root: PathBuf, notices: &mut Vec<Notice>) -> Self {
        let reader = match Reader::open(&root) {
            Ok(reader) => Some(Arc::new(Mutex::new(reader))),
            Err(reason) => {
                through_git(&reason, notices);

                None
            }
        };

        Self { root, reader }
    }

    /// The root.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The in-process reader, or none where the working tree is read through git.
    pub fn reader(&self) -> Option<MutexGuard<'_, Reader>> {
        self.reader
            .as_ref()
            .map(|reader| reader.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Which of the paths given, relative to the root, git ignores (spec WT-5; reading spec LIST-5).
    pub fn ignored(&self, paths: &[&str]) -> Result<Vec<String>, Stop> {
        match self.reader() {
            Some(mut reader) => reader.ignored(&self.root, paths),
            None => git::ignored(&self.root, paths),
        }
    }

    /// What git says of a path above the root (spec WT-6; reading spec LIST-4, CFG-3).
    pub fn above(&self, path: &str) -> Result<Above, Stop> {
        match self.reader() {
            Some(mut reader) => reader.above(&self.root, path),
            None => git::above(&self.root, path),
        }
    }
}

/// A working tree's repository and index, read in-process.
pub struct Reader {
    /// The repository.
    repo: gix::Repository,
    /// Its index, each entry marked up to date, so the walk takes every entry for tracked as git does.
    index: gix::index::State,
    /// The root's folder from the top of the work tree, ending in `/`, or empty at the top.
    prefix: String,
}

impl Reader {
    /// The reader of the working tree under the root, or why it cannot be sure it reads it as git would
    /// (spec WT-8).
    fn open(root: &Path) -> Result<Self, String> {
        let repo = repository(root)?;
        let index = index(&repo)?;

        Ok(Self {
            prefix: place(&repo, root),
            repo,
            index,
        })
    }

    /// The root's folder from the top of the work tree, ending in `/`, or empty at the top.
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// Stops the run when the root is a sub-folder that the index holds files under by another spelling of its
    /// path, as the file list's check through git does (spec WT-7; reading spec LIST-11).
    pub fn spelling(&self, root: &Path) -> Option<String> {
        if fs::symlink_metadata(root.join(".git")).is_ok() || self.prefix.is_empty() {
            return None;
        }

        let depth = self.prefix.trim_end_matches('/').split('/').count();
        let lowered_prefix = lowered(&self.prefix);

        self.index
            .entries()
            .iter()
            .filter_map(|entry| std::str::from_utf8(entry.path(&self.index)).ok())
            .filter(|path| !path.starts_with(&self.prefix) && lowered(path).starts_with(&lowered_prefix))
            .map(|path| path.split('/').take(depth).collect::<Vec<_>>().join("/"))
            .collect::<BTreeSet<String>>()
            .into_iter()
            .find(|spelling| {
                self.repo
                    .workdir()
                    .is_some_and(|top| one_folder(root, &top.join(spelling)))
            })
    }

    /// The file list's records: every entry of the index under the root, with whether it is missing from the
    /// working tree, then every untracked file and nested repository the walk finds that git does not ignore
    /// (spec WT-1 to WT-3b). The folders and files it could not open are added to the notices.
    pub fn records(&self, root: &Path, notices: &mut Vec<Notice>) -> Result<Vec<Record>, Stop> {
        let mut records = Vec::new();
        let mut unopened: Vec<String> = Vec::new();

        for entry in self.index.entries() {
            let Some(name) = entry.path(&self.index).strip_prefix(self.prefix.as_bytes()) else {
                continue;
            };
            let Ok(name) = std::str::from_utf8(name) else {
                records.push(Record::Unreadable);

                continue;
            };
            // A skip-worktree entry is missing whatever the disk holds, as git's `S` letter makes it; any other is
            // missing when it cannot be looked at, as git's `R` makes it, which says so when nothing is there.
            let missing = entry.flags.contains(Flags::SKIP_WORKTREE)
                || match fs::symlink_metadata(root.join(name)) {
                    Ok(_) => false,
                    Err(error) => {
                        if !matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) {
                            unopened.push(name.to_owned());
                        }

                        true
                    }
                };

            records.push(Record::Tracked {
                name: name.to_owned(),
                entry: if entry.mode == Mode::SYMLINK {
                    Entry::Link
                } else if entry.mode == Mode::COMMIT {
                    Entry::Submodule
                } else {
                    Entry::File
                },
                missing,
            });
        }

        let walked = self.walk(self.prefix.trim_end_matches('/'))?;

        for (path, kind) in walked.untracked {
            let Some(name) = path.strip_prefix(self.prefix.as_bytes()) else {
                continue;
            };
            let Ok(name) = std::str::from_utf8(name) else {
                records.push(Record::Unreadable);

                continue;
            };

            records.push(match kind {
                entry::Kind::Repository => Record::Nested(name.to_owned()),
                _ => Record::Untracked(name.to_owned()),
            });
        }

        unopened.extend(walked.unopened.iter().filter_map(|folder| {
            let name = folder.strip_prefix(self.prefix.as_bytes())?;

            Some(format!("{}/", String::from_utf8_lossy(name)))
        }));
        unopened.sort();

        if let Some(first) = unopened.first() {
            notices.push(Notice::new(
                NOT_READ,
                None,
                format!(
                    "{} path(s) could not be opened, so the file list leaves out what is in them, as git does; the \
                     first is `{first}`.",
                    unopened.len()
                ),
            ));
        }

        Ok(records)
    }

    /// Which of the paths given, relative to the root, git ignores, with the answer `git check-ignore` gives: a
    /// path the index holds is never ignored, and any other is matched against the ignore rules, a folder above
    /// it that they ignore ignoring it too (spec WT-5).
    fn ignored(&mut self, root: &Path, paths: &[&str]) -> Result<Vec<String>, Stop> {
        let mut found = Vec::new();

        for path in paths {
            // git stops on a path that leaves the work tree: it is asked, so its stop is the one printed.
            let Some(from_top) = from_top(&self.prefix, path) else {
                return git::ignored(root, paths);
            };

            if self.excluded(root, &from_top)? {
                found.push((*path).to_owned());
            }
        }

        Ok(found)
    }

    /// What git says of a path above the root (spec WT-6; reading spec LIST-4).
    fn above(&mut self, root: &Path, path: &str) -> Result<Above, Stop> {
        let Some(from_top) = from_top(&self.prefix, path).filter(|_| !git::leaves_work_tree(&self.prefix, path)) else {
            return Ok(Above::OutsideWorkTree);
        };

        if self.holds(&from_top) || !self.walk(&from_top)?.untracked.is_empty() {
            Ok(Above::File)
        } else if self.excluded(root, &from_top)? {
            Ok(Above::Ignored)
        } else {
            Ok(Above::Missing)
        }
    }

    /// Whether the index holds the path, as a file or as a folder of files.
    fn holds(&self, from_top: &str) -> bool {
        self.index.entry_range(from_top.into()).is_some()
            || self
                .index
                .prefixed_entries_range(format!("{from_top}/").as_str().into())
                .is_some()
    }

    /// Whether git ignores a path from the top of the work tree that the index may hold.
    fn excluded(&mut self, root: &Path, from_top: &str) -> Result<bool, Stop> {
        if self.holds(from_top) {
            return Ok(false);
        }

        let top = self
            .repo
            .workdir()
            .map_or_else(|| root.to_path_buf(), Path::to_path_buf);
        let mut stack = self
            .repo
            .excludes(
                &self.index,
                None,
                gix::worktree::stack::state::ignore::Source::WorktreeThenIdMappingIfNotSkipped,
            )
            .map_err(|error| reader_fault(&error))?;
        let segments: Vec<&str> = from_top.split('/').collect();

        for end in 1..=segments.len() {
            let path = segments[..end].join("/");
            let folder =
                end < segments.len() || fs::symlink_metadata(top.join(&path)).is_ok_and(|facts| facts.is_dir());
            let platform = stack
                .at_entry(path.as_str(), Some(if folder { Mode::DIR } else { Mode::FILE }))
                .map_err(|error| reader_fault(&error))?;

            if platform.is_excluded() {
                return Ok(true);
            }
        }

        Ok(false)
    }

    /// The untracked files and nested repositories at or under a path from the top of the work tree that git
    /// does not ignore, and the folders under it the walk could not open.
    fn walk(&self, from_top: &str) -> Result<Walked, Stop> {
        let options = self
            .repo
            .dirwalk_options()
            .map_err(|error| reader_fault(&error))?
            .emit_tracked(false)
            .emit_ignored(None)
            .emit_pruned(false)
            .emit_empty_directories(false)
            .emit_untracked(gix::dir::walk::EmissionMode::Matching)
            .recurse_repositories(false)
            .classify_untracked_bare_repositories(false)
            .symlinks_to_directories_are_ignored_like_directories(false);
        let patterns: Vec<BString> = if from_top.is_empty() {
            Vec::new()
        } else {
            vec![format!(":(top,literal){from_top}").into()]
        };
        let mut walked = Walked::default();
        let outcome = self
            .repo
            .dirwalk(&self.index, patterns, &AtomicBool::new(false), options, &mut walked)
            .map_err(|error| reader_fault(&error))?;

        if outcome.dirwalk.read_dir_errors > 0 {
            let top = self.repo.workdir().map_or_else(PathBuf::new, Path::to_path_buf);

            walked
                .entered
                .retain(|folder| fs::read_dir(top.join(folder.to_str_lossy().as_ref())).is_err());
            walked.unopened = std::mem::take(&mut walked.entered);
        } else {
            walked.entered.clear();
        }

        Ok(walked)
    }
}

/// What a walk found.
#[derive(Default)]
struct Walked {
    /// The untracked files, links and nested repositories git does not ignore, each with its kind, by its path
    /// from the top of the work tree.
    untracked: Vec<(BString, entry::Kind)>,
    /// Every folder the walk went into.
    entered: Vec<BString>,
    /// The folders the walk could not open.
    unopened: Vec<BString>,
}

impl Delegate for Walked {
    fn emit(&mut self, entry: EntryRef<'_>, _collapsed: Option<entry::Status>) -> Action {
        // A pipe, a socket or a device is never listed, as git lists none.
        if entry.status == entry::Status::Untracked
            && let Some(kind @ (entry::Kind::File | entry::Kind::Symlink | entry::Kind::Repository)) = entry.disk_kind
        {
            self.untracked.push((entry.rela_path.into_owned(), kind));
        }

        Action::Continue(())
    }

    fn can_recurse(
        &mut self,
        entry: EntryRef<'_>,
        for_deletion: Option<ForDeletionMode>,
        worktree_root_is_repository: bool,
    ) -> bool {
        let recurse = entry.status.can_recurse(
            entry.disk_kind,
            entry.pathspec_match,
            for_deletion,
            worktree_root_is_repository,
        );

        if recurse {
            self.entered.push(entry.rela_path.clone().into_owned());
        }

        recurse
    }
}

/// The repository the root is in, opened with git's pinned settings, or why the reader cannot be sure it reads it
/// as git would (spec WT-4, WT-8).
fn repository(root: &Path) -> Result<gix::Repository, String> {
    if env::var_os(READ_THROUGH_GIT).is_some_and(|value| value == "1") {
        return Err(format!("{READ_THROUGH_GIT}=1 is set"));
    }

    if let Some(reason) = home_differs() {
        return Err(reason);
    }

    let mut discovery = gix::discover::upwards::Options::default().apply_environment();

    // git passes over a ceiling folder that does not hold the root.
    discovery.match_ceiling_dir_or_error = false;
    discovery.cross_fs = env::var_os("GIT_DISCOVERY_ACROSS_FILESYSTEM").is_some_and(|value| truthy(&value));

    let repo = gix::ThreadSafeRepository::discover_opts(root, discovery, |options, _| opened(options))
        .map_err(|error| format!("the reader cannot open the root's repository ({error})"))?
        .to_thread_local();

    if repo.git_dir_trust() != gix::sec::Trust::Full {
        return Err("the repository is owned by another user and safe.directory does not list it".to_owned());
    }

    if repo.workdir().is_none() {
        return Err("the root is not in a work tree".to_owned());
    }

    if let Some(sections) = repo.config_snapshot().plumbing().sections_by_name("extensions") {
        for section in sections {
            for name in section.value_names() {
                let name = name.to_ascii_lowercase();

                if name == "refstorage" {
                    if section.value(&name).is_some_and(|value| value.as_bstr() != "files") {
                        return Err("the repository keeps its references in reftable".to_owned());
                    }
                } else if !EXTENSIONS.contains(&name.as_str()) {
                    return Err(format!(
                        "the repository sets extensions.{name}, which the reader does not read"
                    ));
                }
            }
        }
    }

    Ok(repo)
}

/// The options the reader opens each repository with: the configuration git reads, with its includes, and none
/// that asks git where it is installed; git's pinned settings on top (spec WT-4, DEP-1).
fn opened(options: gix::open::Options) -> gix::open::Options {
    let system = env::var_os("GIT_CONFIG_SYSTEM")
        .map(PathBuf::from)
        .or_else(|| cfg!(unix).then(|| PathBuf::from("/etc/gitconfig")));
    let options = options
        .permissions(gix::open::Permissions {
            config: Config {
                git_binary: false,
                system: system.is_some(),
                git: true,
                user: true,
                env: false,
                includes: true,
            },
            attributes: Attributes {
                git_binary: false,
                system: false,
                git: false,
            },
            // The object database's variables are among those git is started without (`src/git.rs`).
            env: Environment {
                objects: gix::sec::Permission::Deny,
                ..Environment::all()
            },
        })
        .config_overrides(PINNED);

    let options = match system {
        Some(system) => options.system_config_path(system),
        None => options,
    };

    // The variables that point git at another work tree, index or history (`GIT_WORK_TREE`, `GIT_INDEX_FILE`
    // and the like) are not honored: git is started without them, so the root decides the repository.
    options.clone_without_trust()
}

/// Why the reader would find another home folder than git does, on Windows, where git takes `HOMEDRIVE` with
/// `HOMEPATH` before `USERPROFILE` when `HOME` is unset (spec WT-3).
fn home_differs() -> Option<String> {
    if !cfg!(windows) || env::var_os("HOME").is_some() {
        return None;
    }

    let (Some(drive), Some(path)) = (env::var_os("HOMEDRIVE"), env::var_os("HOMEPATH")) else {
        return None;
    };
    let mut gits = drive;

    gits.push(path);

    let gits = PathBuf::from(gits);

    (gits.is_dir() && env::home_dir().is_none_or(|home| home != gits)).then(|| {
        "the home folder git takes, from HOMEDRIVE and HOMEPATH, is not the one the reader would take".to_owned()
    })
}

/// Whether a variable's value is true as git reads a boolean.
fn truthy(value: &OsString) -> bool {
    matches!(
        value.to_string_lossy().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "on"
    )
}

/// The index of the repository, or why the reader does not read it (spec WT-8). A missing index is an empty
/// one, as git takes it.
fn index(repo: &gix::Repository) -> Result<gix::index::State, String> {
    let path = repo.index_path();
    let data = match fs::read(&path) {
        Ok(data) => data,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(gix::index::State::new(repo.object_hash())),
        Err(error) => return Err(format!("the index cannot be read ({error})")),
    };
    let hash = repo.object_hash();
    let length = hash.len_in_bytes();

    // git checks the checksum at the end of the index unless it is all zeros, which `index.skipHash` writes.
    if data.len() > length {
        let (body, stored) = data.split_at(data.len() - length);

        if stored.iter().any(|byte| *byte != 0) {
            let mut hasher = gix::hash::hasher(hash);

            hasher.update(body);

            let computed = hasher
                .try_finalize()
                .map_err(|error| format!("the index's checksum cannot be computed ({error})"))?;

            if computed.as_slice() != stored {
                return Err("the index fails its checksum".to_owned());
            }
        }
    }

    let (mut state, _) = gix::index::State::from_bytes(
        &data,
        filetime::FileTime::now(),
        hash,
        gix::index::decode::Options::default(),
    )
    .map_err(|error| format!("the index does not parse ({error})"))?;

    if state.link().is_some() {
        return Err("the index is a split index".to_owned());
    }

    if state.is_sparse() {
        return Err("the index is a sparse index".to_owned());
    }

    for entry in state.entries_mut() {
        entry.flags.insert(Flags::UPTODATE);
    }

    Ok(state)
}

/// The root's folder from the top of its work tree, ending in `/`, or empty at the top, as `git rev-parse
/// --show-prefix` prints it.
fn place(repo: &gix::Repository, root: &Path) -> String {
    let (Some(top), Ok(root)) = (
        repo.workdir().and_then(|top| fs::canonicalize(top).ok()),
        fs::canonicalize(root),
    ) else {
        return String::new();
    };

    root.strip_prefix(&top).ok().map_or_else(String::new, |inside| {
        inside.components().fold(String::new(), |mut place, segment| {
            place.push_str(&segment.as_os_str().to_string_lossy());
            place.push('/');
            place
        })
    })
}

/// A path from the root as a path from the top of the work tree, with `.` and `..` worked out, or none where it
/// leaves the work tree.
fn from_top(prefix: &str, path: &str) -> Option<String> {
    let mut segments: Vec<&str> = prefix.split('/').filter(|segment| !segment.is_empty()).collect();

    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop()?;
            }
            _ => segments.push(segment),
        }
    }

    Some(segments.join("/"))
}

/// Adds the notice of a working tree read through git, unless the run has it already (spec WT-8).
fn through_git(reason: &str, notices: &mut Vec<Notice>) {
    let notice = Notice::new(
        THROUGH_GIT,
        None,
        format!("The working tree is read through git, since {reason}."),
    );

    if !notices.contains(&notice) {
        notices.push(notice);
    }
}

/// The stop for a reader that failed after it opened the repository, which is a fault.
fn reader_fault(error: &dyn std::fmt::Display) -> Stop {
    Stop::new(format!(
        "the working tree cannot be read in-process ({error}); set {READ_THROUGH_GIT}=1 to read it through git, \
         and report it"
    ))
}

#[cfg(test)]
mod tests;
```

```rust edit path=src/files.rs
<<<<<<< find
use crate::stop::Stop;

=======
use crate::stop::Stop;
use crate::work_tree::WorkTree;

>>>>>>> replace
<<<<<<< find
        if one_folder(root, &Path::new(top).join(&spelling)) {
            return Err(Stop::new(format!(
                "the root {} is spelled `{}` on disk, and git holds the files under it as `{spelling}`; rename the \
                 folder on disk to git's spelling, or record the disk's with `git mv`, and run again",
                root.display(),
                prefix.trim_end_matches('/')
            )));
        }
=======
        if one_folder(root, &Path::new(top).join(&spelling)) {
            return Err(misspelt(root, prefix, &spelling));
        }
>>>>>>> replace
<<<<<<< find
/// Whether two paths are one folder on disk, by their identities (spec LIST-11).
fn one_folder(first: &Path, second: &Path) -> bool {
    let folder = |path: &Path| fs::symlink_metadata(path).is_ok_and(|facts| facts.file_type().is_dir());
=======
/// Whether two paths are one folder on disk, by their identities (spec LIST-11).
pub fn one_folder(first: &Path, second: &Path) -> bool {
    let folder = |path: &Path| fs::symlink_metadata(path).is_ok_and(|facts| facts.file_type().is_dir());
>>>>>>> replace
<<<<<<< find
/// neighbors (spec LIST-10).
fn lowered(path: &str) -> String {
    path.chars().flat_map(char::to_lowercase).collect()
=======
/// neighbors (spec LIST-10).
pub fn lowered(path: &str) -> String {
    path.chars().flat_map(char::to_lowercase).collect()
>>>>>>> replace
<<<<<<< find
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Entry {
    /// A file, which is read.
=======
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    /// A file, which is read.
>>>>>>> replace
<<<<<<< find

/// Asks git for the file list of the root. What was left out on the way is added to the notices.
#[expect(
    clippy::too_many_lines,
    reason = "one pass over git's list, each step of spec LIST-1 to LIST-10 in order; split, the steps would lose the state they share"
)]
pub fn list(root: &Path, notices: &mut Vec<Notice>) -> Result<Listing, Stop> {
    root_spelling(root)?;

    let answer = git::read(root, &LIST)?;
=======

/// One record of the working tree's list, as git's index and the walk give it, or `git ls-files` (spec
/// LIST-2, LIST-3; entry points at fallow's time spec WT-1).
pub enum Record {
    /// A path the index holds, with what it records it as, and whether it is missing from the working tree:
    /// deleted, or left out by a sparse checkout.
    Tracked {
        /// Its path from the root.
        name: String,
        /// What the index records it as.
        entry: Entry,
        /// Whether it is missing from the working tree.
        missing: bool,
    },
    /// An untracked file that git does not ignore, by its path from the root.
    Untracked(String),
    /// The folder of an untracked nested repository, which is never entered (spec LIST-3).
    Nested(String),
    /// A path whose name is not valid UTF-8.
    Unreadable,
}

/// The file list of the working tree: read in-process, or through git where the working tree is (entry points
/// at fallow's time spec WT-1, WT-8). What was left out on the way is added to the notices.
pub fn list(work: &WorkTree, notices: &mut Vec<Notice>) -> Result<Listing, Stop> {
    let records = if let Some(reader) = work.reader() {
        if let Some(spelling) = reader.spelling(work.root()) {
            return Err(misspelt(work.root(), reader.prefix(), &spelling));
        }

        reader.records(work.root(), notices)?
    } else {
        root_spelling(work.root())?;
        listed(work.root(), notices)?
    };

    Ok(folded(work.root(), records, notices))
}

/// The stop for a root spelled on disk otherwise than git holds the files under it (spec LIST-11).
fn misspelt(root: &Path, prefix: &str, spelling: &str) -> Stop {
    Stop::new(format!(
        "the root {} is spelled `{}` on disk, and git holds the files under it as `{spelling}`; rename the \
         folder on disk to git's spelling, or record the disk's with `git mv`, and run again",
        root.display(),
        prefix.trim_end_matches('/')
    ))
}

/// Asks git for the records of the working tree's list. A warning git gave is added to the notices.
fn listed(root: &Path, notices: &mut Vec<Notice>) -> Result<Vec<Record>, Stop> {
    let answer = git::read(root, &LIST)?;
>>>>>>> replace
<<<<<<< find

    // The tracked names with what each is, the untracked names, and the tracked names that are missing
    // from the working tree.
    let mut tracked: BTreeMap<String, Entry> = BTreeMap::new();
    let mut untracked: BTreeSet<String> = BTreeSet::new();
    let mut missing: BTreeSet<String> = BTreeSet::new();
    let mut elsewhere: BTreeSet<String> = BTreeSet::new();
    let mut link_paths: BTreeSet<String> = BTreeSet::new();
    let mut unreadable_names = 0_usize;

=======

    let mut records = Vec::new();

>>>>>>> replace
<<<<<<< find
        .output
        .split(|byte| *byte == 0)
        .filter(|record| !record.is_empty())
    {
        let Ok(record) = std::str::from_utf8(record) else {
            unreadable_names += 1;

            continue;
        };

        if let Some(name) = record.strip_prefix("? ") {
=======
        .output
        .split(|byte| *byte == 0)
        .filter(|record| !record.is_empty())
    {
        let Ok(record) = std::str::from_utf8(record) else {
            records.push(Record::Unreadable);

            continue;
        };

        if let Some(name) = record.strip_prefix("? ") {
>>>>>>> replace
<<<<<<< find
            // A name that ends in a slash is a nested repository, which is never entered (spec LIST-3).
            match name.strip_suffix('/') {
                Some(folder) => {
                    elsewhere.insert(folder.to_owned());
                }
                None => {
                    untracked.insert(name.to_owned());
                }
            }

=======
            // A name that ends in a slash is a nested repository, which is never entered (spec LIST-3).
            records.push(match name.strip_suffix('/') {
                Some(folder) => Record::Nested(folder.to_owned()),
                None => Record::Untracked(name.to_owned()),
            });

>>>>>>> replace
<<<<<<< find

        // `R` marks a tracked file missing from the working tree, and `S` one a sparse checkout left out.
        if matches!(letter, "R" | "S") {
            missing.insert(name.to_owned());
        }

        if mode == LINK_MODE {
            link_paths.insert(name.to_owned());
            tracked.insert(name.to_owned(), Entry::Link);
        } else {
            if mode == SUBMODULE_MODE {
                elsewhere.insert(name.to_owned());
            }

            tracked.entry(name.to_owned()).or_insert(if mode == SUBMODULE_MODE {
                Entry::Submodule
            } else {
                Entry::File
            });
        }
=======

        records.push(Record::Tracked {
            name: name.to_owned(),
            entry: match mode {
                LINK_MODE => Entry::Link,
                SUBMODULE_MODE => Entry::Submodule,
                _ => Entry::File,
            },
            // `R` marks a tracked file missing from the working tree, and `S` one a sparse checkout left out.
            missing: matches!(letter, "R" | "S"),
        });
    }

    Ok(records)
}

/// The file list from the working tree's records (spec LIST-1 to LIST-10).
#[expect(
    clippy::too_many_lines,
    reason = "one pass over the records, each step of spec LIST-1 to LIST-10 in order; split, the steps would lose the state they share"
)]
fn folded(root: &Path, records: Vec<Record>, notices: &mut Vec<Notice>) -> Listing {
    // The tracked names with what each is, the untracked names, and the tracked names that are missing
    // from the working tree.
    let mut tracked: BTreeMap<String, Entry> = BTreeMap::new();
    let mut untracked: BTreeSet<String> = BTreeSet::new();
    let mut missing: BTreeSet<String> = BTreeSet::new();
    let mut elsewhere: BTreeSet<String> = BTreeSet::new();
    let mut link_paths: BTreeSet<String> = BTreeSet::new();
    let mut unreadable_names = 0_usize;

    for record in records {
        match record {
            Record::Unreadable => unreadable_names += 1,
            Record::Nested(folder) => {
                elsewhere.insert(folder);
            }
            Record::Untracked(name) => {
                untracked.insert(name);
            }
            Record::Tracked {
                name,
                entry,
                missing: gone,
            } => {
                if gone {
                    missing.insert(name.clone());
                }

                if entry == Entry::Link {
                    link_paths.insert(name.clone());
                    tracked.insert(name, Entry::Link);
                } else {
                    if entry == Entry::Submodule {
                        elsewhere.insert(name.clone());
                    }

                    tracked.entry(name).or_insert(entry);
                }
            }
        }
>>>>>>> replace
<<<<<<< find

    Ok(Listing {
        files,
=======

    Listing {
        files,
>>>>>>> replace
<<<<<<< find
        links: link_paths,
    })
}
=======
        links: link_paths,
    }
}
>>>>>>> replace
```

```rust edit path=src/tree.rs
<<<<<<< find
use crate::stop::Stop;

=======
use crate::stop::Stop;
use crate::work_tree::WorkTree;

>>>>>>> replace
<<<<<<< find
    root: PathBuf,
    /// The commit's files, for the base; none for the working tree.
=======
    root: PathBuf,
    /// The working tree, whose ignore rules both trees ask (dead-code spec COMMIT-3).
    work: WorkTree,
    /// The commit's files, for the base; none for the working tree.
>>>>>>> replace
<<<<<<< find
    /// The working tree under the root, as it is on disk.
    pub const fn working(root: PathBuf) -> Self {
        Self { root, stored: None }
    }

    /// The files git stores at a commit under the root, with their list (dead-code spec COMMIT-2).
    pub fn base(root: PathBuf, commit: &str, notices: &mut Vec<Notice>) -> Result<(Self, Listing), Stop> {
        let (listing, objects) = files::stored(&root, commit, notices)?;
=======
    /// The working tree under the root, as it is on disk.
    pub fn working(work: WorkTree) -> Self {
        Self {
            root: work.root().to_path_buf(),
            work,
            stored: None,
        }
    }

    /// The files git stores at a commit under the working tree's root, with their list (dead-code spec
    /// COMMIT-2).
    pub fn base(work: WorkTree, commit: &str, notices: &mut Vec<Notice>) -> Result<(Self, Listing), Stop> {
        let root = work.root().to_path_buf();
        let (listing, objects) = files::stored(&root, commit, notices)?;
>>>>>>> replace
<<<<<<< find
                root,
                stored: Some(stored),
=======
                root,
                work,
                stored: Some(stored),
>>>>>>> replace
<<<<<<< find
        let Some(stored) = &self.stored else {
            return git::above(&self.root, path);
        };
=======
        let Some(stored) = &self.stored else {
            return self.work.above(path);
        };
>>>>>>> replace
<<<<<<< find
            Above::File
        } else if git::ignored(&self.root, &[path])?.is_empty() {
            Above::Missing
=======
            Above::File
        } else if self.work.ignored(&[path])?.is_empty() {
            Above::Missing
>>>>>>> replace
<<<<<<< find
        })
    }
=======
        })
    }

    /// Which of the paths given, relative to the root, git ignores, by the working tree's rules (spec LIST-5;
    /// entry points at fallow's time spec WT-5).
    pub fn ignored(&self, paths: &[&str]) -> Result<Vec<String>, Stop> {
        self.work.ignored(paths)
    }
>>>>>>> replace
```

```rust edit path=src/resolve.rs
<<<<<<< find
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

=======
use std::collections::{BTreeMap, BTreeSet};

>>>>>>> replace
<<<<<<< find
use crate::files::Listing;
use crate::git;
use crate::imports::{Form, Import};
=======
use crate::files::Listing;
use crate::imports::{Form, Import};
>>>>>>> replace
<<<<<<< find
use crate::stop::Stop;
use crate::tsconfig::Configs;
=======
use crate::stop::Stop;
use crate::tree::Tree;
use crate::tsconfig::Configs;
>>>>>>> replace
<<<<<<< find
    /// Where every import of every script read leads, by the script's path, in the order of its imports.
    pub fn resolve(&self, root: &Path, scripts: &Scripts) -> Result<BTreeMap<String, Vec<Resolution>>, Stop> {
        let mut found: Vec<(&str, Vec<(Found, Rule)>)> = Vec::with_capacity(scripts.read.len());
=======
    /// Where every import of every script read leads, by the script's path, in the order of its imports.
    pub fn resolve(&self, tree: &Tree, scripts: &Scripts) -> Result<BTreeMap<String, Vec<Resolution>>, Stop> {
        let mut found: Vec<(&str, Vec<(Found, Rule)>)> = Vec::with_capacity(scripts.read.len());
>>>>>>> replace
<<<<<<< find

        // One start of git answers for every path that led to no file.
        let asked: BTreeSet<&str> = found
=======

        // One question answers for every path that led to no file.
        let asked: BTreeSet<&str> = found
>>>>>>> replace
<<<<<<< find
            .collect();
        let ignored: BTreeSet<String> = git::ignored(root, &asked.into_iter().collect::<Vec<_>>())?
            .into_iter()
=======
            .collect();
        let ignored: BTreeSet<String> = tree
            .ignored(&asked.into_iter().collect::<Vec<_>>())?
            .into_iter()
>>>>>>> replace
```

```rust edit path=src/tsconfig.rs
<<<<<<< find
use crate::files::{File, Kind};
use crate::git::{self, Above};
use crate::notice::Notice;
=======
use crate::files::{File, Kind};
use crate::git::Above;
use crate::notice::Notice;
>>>>>>> replace
<<<<<<< find

        Ok(if git::ignored(self.tree.root(), &asked)?.is_empty() {
            Target::Missing(tried[0].clone())
=======

        Ok(if self.tree.ignored(&asked)?.is_empty() {
            Target::Missing(tried[0].clone())
>>>>>>> replace
```

```rust edit path=src/reading.rs
<<<<<<< find
use crate::uses::{self, Uses};

=======
use crate::uses::{self, Uses};
use crate::work_tree::WorkTree;

>>>>>>> replace
<<<<<<< find
    } = stages.time("handOff", || start(hand_off_path))?;
    let listing = stages.time("files", || files::list(&root, &mut notices))?;

    read(handed.as_ref(), &Tree::working(root), listing, notices, stages)
}
=======
    } = stages.time("handOff", || start(hand_off_path))?;
    let (work, listing) = stages.time("files", || {
        let work = WorkTree::open(root, &mut notices);
        let listing = files::list(&work, &mut notices)?;

        Ok::<_, Stop>((work, listing))
    })?;

    read(handed.as_ref(), &Tree::working(work), listing, notices, stages)
}
>>>>>>> replace
<<<<<<< find
/// The faults that stop an audit's reading stop this one too, and a store's reading skips with them.
pub fn store(handed: &HandOff, listing: Listing) -> Result<Reading, Stop> {
    read_as(
        Some(handed),
        &Tree::working(handed.root.clone()),
        listing,
=======
/// The faults that stop an audit's reading stop this one too, and a store's reading skips with them.
pub fn store(handed: &HandOff, work: WorkTree, listing: Listing) -> Result<Reading, Stop> {
    read_as(
        Some(handed),
        &Tree::working(work),
        listing,
>>>>>>> replace
<<<<<<< find
    let resolver = stages.time("resolve", || Resolver::new(&listing, &packages, &configs));
    let resolutions = stages.time("resolve", || resolver.resolve(tree.root(), &scripts))?;
    let mut entries = stages.time("entries", || {
=======
    let resolver = stages.time("resolve", || Resolver::new(&listing, &packages, &configs));
    let resolutions = stages.time("resolve", || resolver.resolve(tree, &scripts))?;
    let mut entries = stages.time("entries", || {
>>>>>>> replace
```

```rust edit path=src/audit.rs
<<<<<<< find
use crate::tree::Tree;
use crate::{INTERFACE_VERSION, STACK};
=======
use crate::tree::Tree;
use crate::work_tree::WorkTree;
use crate::{INTERFACE_VERSION, STACK};
>>>>>>> replace
<<<<<<< find
    } = start;
    let listing = files::list(&root, &mut notices)?;
    let Some(base) = base else {
=======
    } = start;
    let work = WorkTree::open(root.clone(), &mut notices);
    let listing = files::list(&work, &mut notices)?;
    let Some(base) = base else {
>>>>>>> replace
<<<<<<< find
            handed.as_ref(),
            &Tree::working(root),
            listing,
=======
            handed.as_ref(),
            &Tree::working(work),
            listing,
>>>>>>> replace
<<<<<<< find
    let mut base_notices = Vec::new();
    let (base_tree, base_listing) = Tree::base(root.clone(), &commit, &mut base_notices)?;
    let working_tree = Tree::working(root);

=======
    let mut base_notices = Vec::new();
    let (base_tree, base_listing) = Tree::base(work.clone(), &commit, &mut base_notices)?;
    let working_tree = Tree::working(work);

>>>>>>> replace
```

```rust edit path=src/complexity.rs
<<<<<<< find
use crate::tree::Tree;

=======
use crate::tree::Tree;
use crate::work_tree::WorkTree;

>>>>>>> replace
<<<<<<< find
    } = start;
    let listing = files::list(&root, &mut notices)?;
    let mut reading = reading::read(
        handed.as_ref(),
        &Tree::working(root),
        listing,
=======
    } = start;
    let work = WorkTree::open(root, &mut notices);
    let listing = files::list(&work, &mut notices)?;
    let mut reading = reading::read(
        handed.as_ref(),
        &Tree::working(work),
        listing,
>>>>>>> replace
```

```rust edit path=src/duplication.rs
<<<<<<< find
use crate::tree::Tree;

=======
use crate::tree::Tree;
use crate::work_tree::WorkTree;

>>>>>>> replace
<<<<<<< find
    } = start;
    let listing = files::list(&root, &mut notices)?;
    let mut reading = reading::read(
        handed.as_ref(),
        &Tree::working(root),
        listing,
=======
    } = start;
    let work = WorkTree::open(root, &mut notices);
    let listing = files::list(&work, &mut notices)?;
    let mut reading = reading::read(
        handed.as_ref(),
        &Tree::working(work),
        listing,
>>>>>>> replace
```

```rust edit path=src/explain.rs
<<<<<<< find
use crate::uses::{Reach, Use};

=======
use crate::uses::{Reach, Use};
use crate::work_tree::WorkTree;

>>>>>>> replace
<<<<<<< find
    } = start;
    let listing = files::list(&root, &mut notices)?;
    let reading = reading::read(
        handed.as_ref(),
        &Tree::working(root),
        listing,
=======
    } = start;
    let work = WorkTree::open(root, &mut notices);
    let listing = files::list(&work, &mut notices)?;
    let reading = reading::read(
        handed.as_ref(),
        &Tree::working(work),
        listing,
>>>>>>> replace
```

```rust edit path=src/entry_points.rs
<<<<<<< find
use crate::tree::Tree;

=======
use crate::tree::Tree;
use crate::work_tree::WorkTree;

>>>>>>> replace
<<<<<<< find
    } = start;
    let listing = files::list(&root, &mut notices)?;
    let reading = reading::entries(handed.as_ref(), &Tree::working(root), listing, notices)?;
    let entries: Vec<Value> = graph::entry_points(&reading.entries)
=======
    } = start;
    let work = WorkTree::open(root, &mut notices);
    let listing = files::list(&work, &mut notices)?;
    let reading = reading::entries(handed.as_ref(), &Tree::working(work), listing, notices)?;
    let entries: Vec<Value> = graph::entry_points(&reading.entries)
>>>>>>> replace
```

```rust edit path=src/readers.rs
<<<<<<< find
use crate::hand_off::store::Project;

=======
use crate::hand_off::store::Project;
use crate::work_tree::WorkTree;

>>>>>>> replace
<<<<<<< find
    pub listing: &'a Listing,
}
=======
    pub listing: &'a Listing,
    /// The project's working tree, which the list was read from (entry points at fallow's time spec WT-8).
    pub work: &'a WorkTree,
}
>>>>>>> replace
```

```rust edit path=src/readers/run.rs
<<<<<<< find
use crate::stop::Stop;

=======
use crate::stop::Stop;
use crate::work_tree::WorkTree;

>>>>>>> replace
<<<<<<< find
    all: Listing,
    /// For each reader entry, in the hand-off file's order, the files whose extensions it takes.
=======
    all: Listing,
    /// The working tree the list was read from.
    work: WorkTree,
    /// For each reader entry, in the hand-off file's order, the files whose extensions it takes.
>>>>>>> replace
<<<<<<< find
    let mut notices = Vec::new();
    let all = files::list(&project.root, &mut notices).map_err(|stop| stop.text().to_owned())?;
    let handed = HandOff {
=======
    let mut notices = Vec::new();
    let work = WorkTree::open(project.root.clone(), &mut notices);
    let all = files::list(&work, &mut notices).map_err(|stop| stop.text().to_owned())?;
    let handed = HandOff {
>>>>>>> replace
<<<<<<< find

    Ok(Listed { all, taken })
}
=======

    Ok(Listed { all, work, taken })
}
>>>>>>> replace
<<<<<<< find
        listing: &listed.all,
    });
=======
        listing: &listed.all,
        work: &listed.work,
    });
>>>>>>> replace
<<<<<<< find
            listing: taken,
        });
=======
            listing: taken,
            work: &listed.work,
        });
>>>>>>> replace
```

```rust edit path=src/readers/built_in.rs
<<<<<<< find

        match reading::store(&handed, request.listing.clone()) {
            Ok(reading) => Outcome::Read(facts(&reading)),
=======

        match reading::store(&handed, request.work.clone(), request.listing.clone()) {
            Ok(reading) => Outcome::Read(facts(&reading)),
>>>>>>> replace
```

```markdown edit path=README.md
<<<<<<< find

To read a project it needs `git` 2.15 or later on the `PATH`: it asks git for the files and for
what git ignores, and stops with one line naming both versions when the git it finds is older.
An audit with `--base` in a partial clone needs git 2.44 or later, the first that reads a
commit's files without fetching what the clone left out.

=======

It reads a checkout's files itself, as git would list them, and what git ignores, so a command
that reads only the working tree (`graph`, `entry-points`, `complexity`, `duplication`, the
`explain` commands and the MCP tools that answer them) starts no git and needs none. Reading a commit needs `git` 2.15 or
later on the `PATH`: an audit reads its base, and it stops with one line naming both versions
when the git it finds is older. An audit with `--base` in a partial clone needs git 2.44 or
later, the first that reads a commit's files without fetching what the clone left out.

A repository it cannot be sure it reads as git would (a split or sparse index, an index that
fails its checksum, a format it does not know) is read through git as before, with a
`read-through-git` notice saying why, and with git's needs above. `YAK_ANALYZER_READ_THROUGH_GIT=1`
makes every run read through git. One known limit: the system settings file is read only where
`GIT_CONFIG_SYSTEM` names it, or at `/etc/gitconfig` on Linux and macOS, so a `core.excludesFile`
set only in git for Windows' or Homebrew's own system file is not seen. Name that file in
`GIT_CONFIG_SYSTEM`, or read through git.

>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --release --locked --bin yak-analyzer work_tree && cargo test --release --locked --test working-tree --test file-list --test resolve --test tsconfig --test entries`
Expected: PASS.

Run: `yak stack format && yak stack check`
Expected: no change, and every gate passes (the whole suite, clippy, fmt, cspell).

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml Cargo.lock README.md src tests
git commit -m "feat(files): read the working tree in-process, as git would"
```
Expected: one commit.

### Task 2: The checkout check in-process

**Implements:** WHERE-1, SAME-5, SAME-6

**Test:** `cargo test --release --locked --test serve`

**Files:**
- Modify: `src/work_tree.rs`, `src/serve/checkout.rs`
- Test: `tests/serve.rs`

**Interfaces:**
- Consumes: Task 1's `repository`, `place` and `through_git`; `git::prefix`, `git::top`, `git::worktrees`.
- Produces: `work_tree::Checkout { prefix: String, top: PathBuf, worktrees: Vec<String> }` with
  `Checkout::of(root: &Path, notices: &mut Vec<Notice>) -> Result<Checkout, Stop>`.

- [ ] **Step 1: Write the failing tests**

SAME-5's two worktrees, one removed from disk, started from the main checkout, the linked one, through a
link (Linux and macOS) and in other letter case (Windows and macOS), each compared with git's answers;
and SAME-6's `entry_points` tool with no git on the `PATH`.

```rust edit path=tests/serve.rs
<<<<<<< find
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, ExitStatus, Stdio};

=======
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};

>>>>>>> replace
<<<<<<< find

use project::{Project, notices, printed};

=======

use project::{Project, READ_THROUGH_GIT, notices, printed};

>>>>>>> replace
<<<<<<< find
    fn bare(project: &Project, hand_off: Option<&str>) -> Self {
        let mut binary = project.binary("serve");
=======
    fn bare(project: &Project, hand_off: Option<&str>) -> Self {
        Self::changed(project, hand_off, |_| {})
    }

    /// Starts `serve` in the checkout, with the hand-off file given or with none, after the change the test
    /// asks for, without the handshake.
    fn changed(project: &Project, hand_off: Option<&str>, change: impl FnOnce(&mut Command)) -> Self {
        let mut binary = project.binary("serve");
>>>>>>> replace
<<<<<<< find
            binary.args(["--hand-off", file]);
        }

        let mut child = binary
=======
            binary.args(["--hand-off", file]);
        }

        change(&mut binary);

        let mut child = binary
>>>>>>> replace
<<<<<<< find
    fn start(project: &Project, hand_off: Option<&str>) -> Self {
        let mut session = Self::bare(project, hand_off);
        let answer = session.request(
=======
    fn start(project: &Project, hand_off: Option<&str>) -> Self {
        Self::shaken(Self::bare(project, hand_off))
    }

    /// Makes the handshake with a server started bare, at the protocol version `2025-11-25`.
    fn shaken(mut session: Self) -> Self {
        let answer = session.request(
>>>>>>> replace
<<<<<<< find
    );

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}
=======
    );

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn the_checkout_check_answers_in_process_as_git_answers_wherever_the_server_starts() {
    let project = Project::new("serve-where");
    let linked = project.home.join("linked");
    let gone = project.home.join("gone");

    project.write("app/src/main.ts", "").commit();
    project.git(&["worktree", "add", "--quiet", "-b", "linked", &text(&linked)]);
    project.git(&["worktree", "add", "--quiet", "-b", "gone", &text(&gone)]);
    // A worktree removed from disk without `git worktree remove` is still one git lists.
    fs::remove_dir_all(&gone).expect("the worktree's folder can be removed");

    let mut starts = vec![project.root.join("app"), linked.join("app")];

    #[cfg(unix)]
    {
        let through_link = project.home.join("through-link");

        std::os::unix::fs::symlink(&project.root, &through_link).expect("a link can be made");
        starts.push(through_link.join("app"));
    }

    // Where the file system ignores letter case, the same folder spelled otherwise.
    if cfg!(any(windows, target_os = "macos")) {
        starts.push(project.root.join("APP"));
    }

    for start in starts {
        let answers = |through_git: &str| {
            let mut session = Session::shaken(Session::changed(&project, None, |binary| {
                binary.current_dir(&start).env(READ_THROUGH_GIT, through_git);
            }));
            let document = session.document("entry_points", &json!({}));
            let refused = session.refusal("entry_points", &json!({ "checkout": text(&project.home) }));
            let (status, error) = session.end();

            assert_eq!(status.code(), Some(0), "{error}");

            (document, refused)
        };
        let (in_process, in_process_refused) = answers("0");
        let (through_git, through_git_refused) = answers("1");

        assert!(!notices(&in_process).contains(&"read-through-git"), "{in_process}");
        assert_eq!(
            notices(&through_git)
                .iter()
                .filter(|kind| **kind == "read-through-git")
                .count(),
            1,
            "{through_git}"
        );
        assert_eq!(in_process["checkout"], through_git["checkout"], "{}", start.display());
        assert_eq!(in_process["place"], through_git["place"], "{}", start.display());
        assert_eq!(in_process_refused, through_git_refused, "{}", start.display());
        // A checkout gone from disk is one git lists, and the refusal leaves it out either way.
        assert!(!in_process_refused.contains("gone"), "{in_process_refused}");
    }
}

#[test]
fn the_entry_points_tool_answers_with_no_git_on_the_path() {
    let project = Project::new("serve-no-git");
    let empty = project.home.join("empty-path");

    fs::create_dir_all(&empty).expect("the folder can be made");
    project
        .write("package.json", r#"{ "name": "web", "main": "src/main.ts" }"#)
        .write("src/main.ts", "")
        .commit();

    let answer = |change: &dyn Fn(&mut Command)| {
        let mut session = Session::shaken(Session::changed(&project, None, change));
        let document = session.document("entry_points", &json!({}));
        let (status, error) = session.end();

        assert_eq!(status.code(), Some(0), "{error}");

        document
    };

    assert_eq!(
        answer(&|binary| {
            binary.env("PATH", &empty);
        }),
        answer(&|_| {})
    );
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --release --locked --test serve`
Expected: FAIL: `the_entry_points_tool_answers_with_no_git_on_the_path`, since the checkout check
starts git.

- [ ] **Step 3: Answer the checkout check in-process**

```rust edit path=src/work_tree.rs
<<<<<<< find
//! The working tree read in-process, as git would read it, without starting git: the file list's records,
//! whether git ignores a path, what git says of a path above the root, and the root's spelling (entry points at
//! fallow's time spec WT-1 to WT-9).
//!
=======
//! The working tree read in-process, as git would read it, without starting git: the file list's records,
//! whether git ignores a path, what git says of a path above the root, the root's spelling, and the checkout's
//! place, top and worktrees (entry points at fallow's time spec WT-1 to WT-9, WHERE-1).
//!
>>>>>>> replace
<<<<<<< find
            None => git::above(&self.root, path),
        }
=======
            None => git::above(&self.root, path),
        }
    }
}

/// The checkout a root is in, as git gives it: the root's place, the checkout's top, and the top of each of the
/// repository's checkouts, the main one first (spec WHERE-1; MCP server spec CHK-1, CHK-2, CHK-4).
pub struct Checkout {
    /// The root's folder from the checkout's top, ending in `/`, or empty at the top.
    pub prefix: String,
    /// The checkout's top folder, as `git rev-parse --show-toplevel` prints it.
    pub top: PathBuf,
    /// The top folder of each checkout, as `git worktree list` prints them.
    pub worktrees: Vec<String>,
}

impl Checkout {
    /// The checkout the root is in, worked out each time it is asked (MCP server spec SRV-7). Where the reader
    /// cannot be sure it reads the repository as git would, git answers, and the notice is added (spec WHERE-1).
    pub fn of(root: &Path, notices: &mut Vec<Notice>) -> Result<Self, Stop> {
        match repository(root) {
            Ok(repo) => Ok(Self {
                prefix: place(&repo, root),
                top: shown(repo.workdir().unwrap_or_else(|| repo.git_dir())).into(),
                worktrees: worktrees(&repo),
            }),
            Err(reason) => {
                through_git(&reason, notices);

                Ok(Self {
                    prefix: git::prefix(root)?,
                    top: git::top(root)?,
                    worktrees: git::worktrees(root)?,
                })
            }
        }
>>>>>>> replace
<<<<<<< find

/// A path from the root as a path from the top of the work tree, with `.` and `..` worked out, or none where it
=======

/// The top folder of each of the repository's checkouts, as `git worktree list` prints them: the main checkout
/// first, then each linked one in the order its folder under the common folder's `worktrees` is read, one whose
/// folder is gone included (spec WHERE-1).
fn worktrees(repo: &gix::Repository) -> Vec<String> {
    let common = repo.common_dir();
    let main = shown(common);
    let mut found = vec![main.strip_suffix("/.git").map_or_else(|| main.clone(), str::to_owned)];
    let Ok(linked) = fs::read_dir(common.join("worktrees")) else {
        return found;
    };

    for entry in linked.filter_map(Result::ok) {
        let Ok(written) = fs::read_to_string(entry.path().join("gitdir")) else {
            continue;
        };
        let written = written.trim_end();

        if written.is_empty() {
            continue;
        }

        let top = written.strip_suffix("/.git").unwrap_or(written);

        found.push(if Path::new(top).is_absolute() {
            top.to_owned()
        } else {
            shown(&entry.path().join(top))
        });
    }

    found
}

/// A path as git prints it: made real where it can be, with forward slashes, and on Windows without the `\\?\`
/// the system adds.
fn shown(path: &Path) -> String {
    let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let text = real.to_string_lossy();
    let text = text.strip_prefix(r"\\?\").unwrap_or(&text);

    if cfg!(windows) {
        text.replace('\\', "/")
    } else {
        text.to_owned()
    }
}

/// A path from the root as a path from the top of the work tree, with `.` and `..` worked out, or none where it
>>>>>>> replace
```

```rust edit path=src/serve/checkout.rs
<<<<<<< find

use crate::git;
use crate::notice::Notice;
=======

use crate::notice::Notice;
>>>>>>> replace
<<<<<<< find
use crate::stop::Stop;

=======
use crate::stop::Stop;
use crate::work_tree::Checkout;

>>>>>>> replace
<<<<<<< find
pub fn asked(hand_off: Option<&Path>, checkout: Option<&str>) -> Result<Asked, Stop> {
    let own = reading::start(hand_off)?;
    let place = git::prefix(&own.root)?;
    let own_top = canonical(&git::top(&own.root)?)?;
    let tops: Vec<(String, PathBuf)> = git::worktrees(&own.root)?
        .into_iter()
=======
pub fn asked(hand_off: Option<&Path>, checkout: Option<&str>) -> Result<Asked, Stop> {
    let mut own = reading::start(hand_off)?;
    let Checkout {
        prefix: place,
        top,
        worktrees,
    } = Checkout::of(&own.root, &mut own.notices)?;
    let own_top = canonical(&top)?;
    let tops: Vec<(String, PathBuf)> = worktrees
        .into_iter()
>>>>>>> replace
<<<<<<< find
    if let Some(file) = sibling(handed.siblings.as_deref(), &wanted, &tops)? {
        let start = reading::start(Some(&file))?;
        let found = git::prefix(&start.root)?;

=======
    if let Some(file) = sibling(handed.siblings.as_deref(), &wanted, &tops)? {
        let mut start = reading::start(Some(&file))?;
        let found = Checkout::of(&start.root, &mut start.notices)?.prefix;

>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --release --locked --test serve`
Expected: PASS.

Run: `yak stack format && yak stack check`
Expected: no change, and every gate passes.

- [ ] **Step 5: Commit**

```bash
git add src tests
git commit -m "feat(serve): answer the checkout check in-process"
```
Expected: one commit.

### Task 3: Measure against fallow's bar

**Implements:** BAR-1, BAR-2, BAR-3, BAR-4, BAR-5, DEP-1, PR-2

**Files:** none in the repository; the judged list in
`<git common dir>/yak-reports/2026-12-12-mcp-entry-points-resident-cache/`.

**Interfaces:**
- Consumes: Tasks 1 and 2's build; fallow at the version yakshaver's pack pins on the day; the MCP server
  item's six roots and pinned commits.
- Produces: the judged list's times and judgments.

**Check:** On the owner's Linux and Windows machines, `entry_points` is timed beside fallow's
`project_info` (with `entry_points: true`) as PACE-1 and PACE-2 time a pair, on the MCP server item's
roots and commits, and each first-call and warm median is at most 1.1 times fallow's, a near pair timed
once more (BAR-1, BAR-2); a root that misses is written with its `YAK_ANALYZER_TIMINGS=1` stage timings
and brought to the owner (BAR-3). In the same sitting, `audit`, `complexity` and `duplicates` are timed
with this build and with a build of plan 1's branch, and none is slower by more than a tenth after a
retime (BAR-4). The release workflow's builds give the build time and binary size gix adds on the four
targets beside Linux x64 (DEP-1). Everything goes in the judged list, never the repository (BAR-5).
