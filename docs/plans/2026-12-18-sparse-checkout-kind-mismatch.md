# Read a sparse checkout through git where the disk holds what the index marks as left out: implementation plan

<!-- The find texts quote two old spellings they replace. cspell:ignore repositorys honoured -->

**Goal:** A working tree whose index marks a path skip-worktree, where the disk holds something at that
path or above it that git lists otherwise than the in-process reader, is read through git, with a notice
naming the path.

**Architecture:** A new private type, `LeftOut` in `src/work_tree.rs`, looks on disk for each skip-worktree
entry. `index`, which already refuses a split or sparse index when the reader opens, runs it once and
returns its reason, so `WorkTree::open` falls back and gives the `read-through-git` notice as it does for
every other reason. Nothing else in the reader changes.

**Spec:** docs/specs/2026-12-18-sparse-checkout-kind-mismatch-design.md

**Implements:** SWT-1 to SWT-9, SWT-1a, SWT-7a, SWT-7b

## Global constraints

- The list is git's in every case of SWT-1, and one notice says why git was asked.
- No fallback for a sparse checkout whose left-out files and folders are not on the disk, and none for a
  file marked by hand that is still on disk as a file, with `core.sparseCheckout` off (SWT-8).
- No look at the disk in a repository with no skip-worktree entry (SWT-5).
- gix's walk and the marks the reader puts on entries stay as they are (Non-goals).
- No dependency is added. clippy pedantic with `-D warnings`; no `unwrap` outside tests
  (CONTRIBUTING.md).

## The decisions this plan makes

1. **The check is a pass of its own in `index`,** just before the loop that marks entries, and not in that
   loop: the loop changes the entries while it goes, and the check borrows their paths. It ends at the
   first reason, and passes over every entry that is not skip-worktree.
2. **A folder at a left-out file's path is reported as case (A)** even where `core.sparseCheckout` is on and
   (C) is true as well: "is a folder" says more than "is on disk".
3. **`ErrorKind::InvalidFilename` counts as nothing there** (SWT-4). Rust 1.100.1, the pinned toolchain, gives
   that kind for Windows' `ERROR_INVALID_NAME` and `ERROR_BAD_PATHNAME` (read in its source), and for a
   name too long for the system, which cannot be there either.
4. **`LeftOut` counts its looks in a field,** which only the unit test reads for SWT-9.
5. **A `core.sparseCheckout` that is not a boolean** is taken as off. git stops on such a setting, so no
   run that needs git goes on there.
6. **SWT-7b's fixture runs on every system,** not on Windows alone: elsewhere the name is allowed and the
   file is simply not there, which gives the same answer. CI's Windows run is what proves SWT-4.
7. **The code was tried in a scratch copy** on Linux, outside the repository and never committed: the
   seven fixtures that expect a fallback fail without it, and with it every Rust test and clippy pass.

8. **The spell check reads whole files.** The shared commit setup brought cspell to this repository, and it
   covers every word of a file a change touches, so three files written before it have to pass now. The git
   settings, gix and Rust names they hold go on the project's word list. One British spelling in a comment
   becomes American, one test is renamed, and the words the tests' escapes make (`\tignorecase`) are
   named in an ignore line in that file, since they are no words of the project. None of it changes what
   the code does.

## Review focus

- **Windows** (SWT-4): a name the system does not allow must not cause a fallback. No Windows machine was
  at hand, so `a_left_out_file_whose_name_windows_does_not_allow_is_not_there_and_is_read_in_process`
  proves it first in CI.
- **`core.sparseCheckout` written to `config.worktree`** (SWT-1a): `git sparse-checkout` may put it there.
  `a_file_left_out_of_a_sparse_checkout_that_is_back_on_disk_is_read_through_git` uses that command, so it
  fails if the reader misses where the installed git writes it.
- **A check that looks more than it must** (SWT-5): the output is the same, so only the unit test's count
  of 4 shows it.
- **A check that fires too often**: the existing fixtures of SWT-8 fail with a `read-through-git` notice.
- **A pipe, socket or device above a left-out file**: it takes the "is not a folder" wording, which no
  test covers, since making one needs a program the tests do not use.

### Task 1: The check for left-out paths on disk

**Implements:** SWT-1 to SWT-9, SWT-1a, SWT-7a, SWT-7b

**Test:** `cargo test --release --locked --bin yak-analyzer work_tree && cargo test --release --locked --test working-tree`

**Files:**
- Modify: `src/work_tree.rs`, `README.md`, `.cspell/project-words.txt`
- Test: `src/work_tree/tests.rs`, `tests/working-tree.rs`

**Interfaces:**
- Consumes: `index(repo: &gix::Repository) -> Result<gix::index::State, String>`, whose error becomes the
  notice's reason in `WorkTree::open`; `Reader::open`, `Reader::index`; the fixtures' `Project::run`,
  `sentence`, `record` and `in_process`.
- Produces (private to `src/work_tree.rs`): `LeftOut::new(top: &Path, sparse: bool)`,
  `LeftOut::check(&mut self, index: &gix::index::State) -> Result<(), String>` and the field
  `LeftOut::looks: usize`. No signature outside the new type changes.

- [ ] **Step 1: Write the failing tests**

The count of looks (SWT-9), then a fixture for each case, for the root beside the mismatch, for the folder
that cannot be entered, and for the two that must stay in-process (SWT-7 to SWT-8).

```rust edit path=src/work_tree/tests.rs
<<<<<<< find
//! leaves to git (entry points at fallow's time spec WT-4, WT-8, DEP-1, SAME-6).

=======
//! leaves to git (entry points at fallow's time spec WT-4, WT-8, DEP-1, SAME-6).

// The escapes below run into the words after them, as in `\trepositoryformatversion`, and one setting is made up.
// cspell:ignore trepositoryformatversion tignorecase tfsmonitor newthing

>>>>>>> replace
<<<<<<< find
use super::{Reader, THROUGH_GIT, as_git, opened, place, repository, through_git};
=======
use super::{LeftOut, Reader, THROUGH_GIT, as_git, opened, place, repository, through_git};
>>>>>>> replace
<<<<<<< find
fn the_pinned_settings_win_over_the_repositorys_own() {
=======
fn the_pinned_settings_win_over_those_of_the_repository() {
>>>>>>> replace
<<<<<<< find
    assert_eq!(notices, [] as [crate::notice::Notice; 0]);
}
=======
    assert_eq!(notices, [] as [crate::notice::Notice; 0]);
}

#[test]
fn the_look_for_left_out_paths_on_disk_takes_each_folder_once_and_none_under_one_that_is_not_there() {
    let path = std::env::temp_dir().join(format!("yak-analyzer-left-out-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    let folder = Folder(path);
    let left = [
        "docs/deep/deeper/one.md",
        "docs/deep/two.md",
        "docs/three.md",
        "src/four.ts",
        "src/five.ts",
    ];

    for file in left.iter().chain(&["src/kept.ts"]) {
        let file = folder.0.join(file);

        fs::create_dir_all(file.parent().expect("a file has a folder")).expect("the folder can be made");
        fs::write(file, "").expect("the file can be written");
    }

    git(&folder.0, &["init", "--quiet", "--initial-branch", "main"]);
    git(&folder.0, &["add", "."]);
    git(&folder.0, &["commit", "--quiet", "--message", "the files"]);

    let looks = || {
        let reader = Reader::open(&folder.0).expect("the reader opens the repository");
        let mut left_out = LeftOut::new(&folder.0, true);

        assert_eq!(left_out.check(&reader.index), Ok(()));

        left_out.looks
    };

    assert_eq!(looks(), 0);

    fs::remove_dir_all(folder.0.join("docs")).expect("the folder can be removed");
    fs::remove_file(folder.0.join("src/four.ts")).expect("the file can be removed");
    fs::remove_file(folder.0.join("src/five.ts")).expect("the file can be removed");
    git(
        &folder.0,
        &[&["update-index", "--skip-worktree"], left.as_slice()].concat(),
    );

    // One look for `docs`, which is not there and settles the three files under it, one for `src`, and one for
    // each of the two files left out of it.
    assert_eq!(looks(), 4);
}
>>>>>>> replace
```

```rust edit path=tests/working-tree.rs
<<<<<<< find
    assert_eq!(paths(&document), ["kept.md", "kept.md/inner.ts", "src/main.ts"]);
}
=======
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
>>>>>>> replace
```

- [ ] **Step 2: See them fail**

```bash
cargo test --release --locked --bin yak-analyzer work_tree && cargo test --release --locked --test working-tree
```

Expected: the unit tests do not compile, as `LeftOut` does not exist. Run alone, `--test working-tree`
fails its seven new fixtures that expect a fallback; the two that expect none pass already.

- [ ] **Step 3: Add the check**

```rust edit path=src/work_tree.rs
<<<<<<< find
use std::fs;
=======
use std::fs::{self, FileType};
>>>>>>> replace
<<<<<<< find
use gix::bstr::{BString, ByteSlice as _};
=======
use gix::bstr::{BStr, BString, ByteSlice as _};
>>>>>>> replace
<<<<<<< find
        return Err("the index is a sparse index".to_owned());
    }

=======
        return Err("the index is a sparse index".to_owned());
    }

    if let Some(top) = repo.workdir() {
        let sparse = repo.config_snapshot().boolean("core.sparseCheckout") == Some(true);

        LeftOut::new(top, sparse).check(&state)?;
    }

>>>>>>> replace
<<<<<<< find
/// The root's folder from the top of its work tree, ending in `/`, or empty at the top, as `git rev-parse
=======
/// The looks on disk for the paths the index marks skip-worktree, which git and gix's walk take differently where
/// the disk holds something else there than a checkout that left them out (sparse checkout spec SWT-1, SWT-5).
struct LeftOut<'a> {
    /// The top of the work tree.
    top: &'a Path,
    /// Whether `core.sparseCheckout` is on, with which git takes a marked file it finds on disk as any tracked one.
    sparse: bool,
    /// Whether each folder looked at so far, from the top, is there.
    folders: HashMap<&'a BStr, bool>,
    /// How many paths were looked at.
    looks: usize,
}

impl<'a> LeftOut<'a> {
    /// No look made yet, for the work tree with the top given.
    fn new(top: &'a Path, sparse: bool) -> Self {
        Self {
            top,
            sparse,
            folders: HashMap::new(),
            looks: 0,
        }
    }

    /// Looks for every skip-worktree entry of the index, or says why the reader cannot be sure it lists the first
    /// one it would list otherwise than git (sparse checkout spec SWT-1 to SWT-6).
    fn check(&mut self, index: &'a gix::index::State) -> Result<(), String> {
        for entry in index.entries() {
            if entry.flags.contains(Flags::SKIP_WORKTREE) {
                self.entry(entry.path(index), entry.mode == Mode::COMMIT)?;
            }
        }

        Ok(())
    }

    /// Looks for one skip-worktree entry: at each folder above it from the top down, up to one that is not there,
    /// and then at its own path, unless it is a submodule, which git and the walk take alike whatever is there.
    fn entry(&mut self, path: &'a BStr, submodule: bool) -> Result<(), String> {
        for end in path.find_iter("/") {
            if !self.folder(path[..end].as_bstr())? {
                return Ok(());
            }
        }

        if submodule {
            return Ok(());
        }

        match self.look(path)? {
            Some(kind) if kind.is_dir() => Err(format!(
                "`{path}` is a folder on disk, where the index holds a file marked skip-worktree"
            )),
            Some(_) if self.sparse => Err(format!(
                "`{path}` is on disk, where the index marks it left out of the sparse checkout"
            )),
            _ => Ok(()),
        }
    }

    /// Whether a folder above a skip-worktree entry is there, from one look however often it is asked, or that the
    /// disk holds something else at its path.
    fn folder(&mut self, folder: &'a BStr) -> Result<bool, String> {
        if let Some(there) = self.folders.get(folder) {
            return Ok(*there);
        }

        let found = self.look(folder)?;

        if let Some(kind) = found.filter(|kind| !kind.is_dir()) {
            let held = if kind.is_file() {
                "a file"
            } else if kind.is_symlink() {
                "a symbolic link"
            } else {
                "not a folder"
            };

            return Err(format!(
                "`{folder}` is {held} on disk, where the index holds files marked skip-worktree under it"
            ));
        }

        self.folders.insert(folder, found.is_some());

        Ok(found.is_some())
    }

    /// What the disk holds at a path, a link not followed, or none where nothing is there or the system allows no
    /// such name; or why it cannot be looked at (sparse checkout spec SWT-4).
    fn look(&mut self, path: &BStr) -> Result<Option<FileType>, String> {
        let unseen = |error: &dyn std::fmt::Display| {
            format!(
                "`{path}` cannot be looked at ({error}), where the index marks it, or a file under it, skip-worktree"
            )
        };
        let on_disk = gix::path::from_bstr(path).map_err(|error| unseen(&error))?;

        self.looks += 1;

        match fs::symlink_metadata(self.top.join(on_disk)) {
            Ok(found) => Ok(Some(found.file_type())),
            Err(error)
                if matches!(
                    error.kind(),
                    ErrorKind::NotFound | ErrorKind::NotADirectory | ErrorKind::InvalidFilename
                ) =>
            {
                Ok(None)
            }
            Err(error) => Err(unseen(&error)),
        }
    }
}

/// The root's folder from the top of its work tree, ending in `/`, or empty at the top, as `git rev-parse
>>>>>>> replace
<<<<<<< find
    // and the like) are not honoured: git is started without them, so the root decides the repository.
=======
    // and the like) are not honored: git is started without them, so the root decides the repository.
>>>>>>> replace
```

- [ ] **Step 4: Name the reason in the README**

```markdown edit path=README.md
<<<<<<< find
A repository it cannot be sure it reads as git would (a split or sparse index, an index that
fails its checksum, a format it does not know) is read through git as before, with a
`read-through-git` notice saying why, and with git's needs above. `YAK_ANALYZER_READ_THROUGH_GIT=1`
=======
A repository it cannot be sure it reads as git would (a split or sparse index, an index that
fails its checksum, a format it does not know, a sparse checkout where something is on disk at a
path it left out) is read through git as before, with a `read-through-git` notice saying why, and
with git's needs above. `YAK_ANALYZER_READ_THROUGH_GIT=1`
>>>>>>> replace
```

- [ ] **Step 5: Teach the spell check this project's words**

```text path=.cspell/project-words.txt
autorelease
bstr
cacheinfo
callees
clippy
dabay
dirwalk
EDITMSG
ETARGET
fastapi
filetime
fsmonitor
gitdir
ignorecase
lockfiles
manylinux
NOSYSTEM
npmjs
NTFS
objectformat
onbranch
partialclone
pathspec
preciousobjects
precompose
pypa
pyproject
refstorage
reftable
rela
rgignore
rmcp
rsplit
rustup
sarif
slnx
stylesheet
tlsv
unguessed
untimed
UPTODATE
USERPROFILE
usize
worktreeconfig
yakshaver
```

- [ ] **Step 6: See the tests pass**

```bash
cargo test --release --locked --bin yak-analyzer work_tree && cargo test --release --locked --test working-tree
```

Expected: every test passes, 7 and 37.

- [ ] **Step 7: Run the gates and commit**

```bash
cargo fmt --check && cargo clippy --release --all-targets --locked -- -D warnings
dotnet test --solution readers/dotnet/Readers.slnx
python -m unittest discover -s readers/python/tests -t readers/python
cargo test --release --locked
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
```

Expected: all pass with no warning. Commit as
`fix(work-tree): read through git where a left-out path is on disk`.

### Task 2: Live check

**Check:** In a throwaway repository with a few files, leave a folder out with `git sparse-checkout`, and
run `yak-analyzer graph`: the left-out files are not listed and there is no `read-through-git` notice. Write
one left-out file back on disk and run it again: the file is now listed, as `git ls-files -t --cached
--others --exclude-standard` lists it, and one `read-through-git` notice names it. Then put a file, and after
it a link to another folder, where the left-out folder was: each time the files listed are git's, the notice
names the folder, and nothing is listed from behind the link. Last, take all of that away: the notice is
gone.
