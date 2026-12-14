# Take tracked files' presence from the walk: implementation plan

**Goal:** The in-process reader learns which tracked files are on disk from the folder walk it already
makes, with one look on disk a folder rather than one a file, and stops marking the index's entries up
to date, so the Windows listing meets fallow's bar and a tracked file the disk holds as a folder lists as
git lists it.

**Architecture:** `Reader::records` in `src/work_tree.rs` walks first, with gix's `emit_tracked` turned
on, and keeps the tracked paths the walk reports in `Walked::tracked`. Each index entry is then decided:
skip-worktree first (missing); a reported entry whose folder's first look succeeded is present with no
look; any other is looked at as the second pull request looks at it. A private `Reader::listed` returns
the records with the number of looks, which the unit test reads (PRES-4); `records` keeps its signature.
`index` sets `UPTODATE` only on skip-worktree entries and clears `ASSUME_VALID`, in memory, so gix's
walk takes every other path's kind from the disk (PRES-6).
The walk WT-6 makes for a path above the root keeps `emit_tracked` off.

**Spec:** docs/specs/2026-12-13-entry-points-at-fallow-time-design.md

**Implements:** PRES-1 to PRES-9, PR-3

## Global constraints

- The list, its notices and every other output stay the second pull request's on every fixture, run
  both ways, apart from PRES-7's case, which becomes git's (PRES-2, PRES-7; SAME-1 to SAME-3).
- A skip-worktree entry is missing whatever the walk reports (PRES-1; WT-2).
- A tracked file whose presence cannot be checked is listed as missing and counted in `paths-not-read`
  (PRES-3).
- No dependency is added (PR-3; DEP-1). The reader still starts no program and writes nothing (DEP-1).
- Times and private repository names go in the item's report folder, never in the repository (BAR-5).
- clippy pedantic with `-D warnings`; no `unwrap` outside tests (CONTRIBUTING.md).

## The decisions this plan makes

1. **The look for a folder is the look of its first reported entry,** in index order, kept in a
   `HashMap<&str, bool>` from the entry's folder (its path before the last `/`, or empty at the root) to
   whether that look succeeded (PRES-1). A failed first look makes every reported entry of that folder
   take its own look, so a folder that can be listed but not entered keeps today's answer.
2. **`Walked::tracked` is a `HashSet<BString>` of paths from the top of the work tree,** matched against
   `entry.path(&self.index)`, which is also from the top, byte for byte (PRES-1). `Delegate::emit`
   inserts an entry whose status is `Tracked`; a tracked folder gix reports is inserted too and matches
   no index entry, which is harmless.
3. **`walk` takes a `tracked: bool`,** true from `listed` and false from `above` (PRES-1, WT-6).
4. **The look count lives in a private `Reader::listed`,** which `records` calls and drops the count of,
   so no caller outside the module changes (PRES-4). The unit test builds its repository with git, with
   no user or system settings, as `tests/working-tree.rs` does.
5. **The fixtures follow the Rust test-file rules** (`src/work_tree/tests.rs`, `tests/working-tree.rs`).
   The plan format's test globs match neither (yakshaver's open item
   `2026-12-12-plan-format-rust-test-globs`), so the engine records no red run for them; the Test line
   still fails before the code, since `Reader::listed` does not exist and PRES-7's fixture gives
   the second pull request's list, not git's.
6. **The permission fixtures check only where the permissions hold** (Linux and macOS, not as root), as
   `a_folder_that_cannot_be_opened_is_left_out_and_said_as_git_warns` does; the letter-case fixture runs
   only on Windows and macOS (PRES-2).
7. **The timing is a live check (Task 2),** as plan 2's was: it needs fallow, the six roots and the
   owner's two machines (PRES-5).

## Review focus

- **A walk that stops reporting tracked entries** after a gix update: the output stays the same, so only
  `a_tracked_file_the_walk_reports_is_present_after_one_look_per_folder`'s count of 5 catches it (PRES-4).
- **gix's walk without `UPTODATE`** may make a disk access of its own for a tracked entry; on Linux the
  `files` stage went from 15 ms to 9 ms on the largest root, and Task 2 times Windows (PRES-5, PRES-6).
- **The known gaps of PRES-9** (a skip-worktree path the disk holds as the other kind) stay as the
  second pull request has them; no fixture pins them, and `2026-12-14-sparse-checkout-kind-mismatch`
  is queued for them.
- **A path the walk reports in a different letter case from the index** (Windows, macOS): it matches
  nothing and takes its own look; only CI's Windows and macOS runs execute that fixture.

### Task 1: Presence from the walk

**Implements:** PRES-1, PRES-2, PRES-3, PRES-4, PRES-6, PRES-7, PRES-8, PRES-9, PR-3

**Test:** `cargo test --release --locked --bin yak-analyzer work_tree && cargo test --release --locked --test working-tree`

**Files:**
- Modify: `src/work_tree.rs`
- Test: `src/work_tree/tests.rs`, `tests/working-tree.rs`

**Interfaces:**
- Consumes: `Reader::open`, `Reader::records`, `Reader::walk`, `files::Record`; gix's
  `dirwalk_options().emit_tracked`, `entry::Status::Tracked`.
- Produces: `Reader::listed(&self, root: &Path, notices: &mut Vec<Notice>) -> Result<(Vec<Record>, usize), Stop>`
  (private); `Reader::walk(&self, from_top: &str, tracked: bool)`; `Walked::tracked`. `Reader::records`
  keeps its signature.

- [ ] **Step 1: Write the failing tests**

The look count of PRES-4 on a repository with folders, an ignored folder, a deleted file and a
skip-worktree file; and the fixtures of PRES-2, PRES-7 and PRES-8, each run both ways by the harness.

```rust edit path=src/work_tree/tests.rs
<<<<<<< find
use std::path::PathBuf;

use super::{THROUGH_GIT, as_git, opened, place, repository, through_git};
=======
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{Reader, THROUGH_GIT, as_git, opened, place, repository, through_git};
use crate::files::Record;
>>>>>>> replace
<<<<<<< find
    );
}
=======
    );
}

/// Runs git in the folder, with no settings of the user's or the system's, and checks that it succeeded.
fn git(folder: &Path, args: &[&str]) {
    let ran = Command::new("git")
        .args(["-c", "user.name=test", "-c", "user.email=test@example.invalid"])
        .args(args)
        .current_dir(folder)
        .env("GIT_CONFIG_GLOBAL", folder.join(".git/none"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git starts");

    assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stderr));
}

#[test]
fn a_tracked_file_the_walk_reports_is_present_after_one_look_per_folder() {
    let path = std::env::temp_dir().join(format!("yak-analyzer-looks-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    let folder = Folder(path);

    for file in [
        "a.ts",
        "src/b.ts",
        "src/c.ts",
        "src/d.ts",
        "vendor/kept.ts",
        "gone.ts",
        "held.md",
    ] {
        let file = folder.0.join(file);

        fs::create_dir_all(file.parent().expect("a file has a folder")).expect("the folder can be made");
        fs::write(file, "").expect("the file can be written");
    }

    git(&folder.0, &["init", "--quiet", "--initial-branch", "main"]);
    git(&folder.0, &["add", "."]);
    git(&folder.0, &["commit", "--quiet", "--message", "the files"]);
    git(&folder.0, &["update-index", "--skip-worktree", "src/d.ts"]);
    fs::write(folder.0.join(".gitignore"), "vendor/\n").expect("the file can be written");
    fs::remove_file(folder.0.join("gone.ts")).expect("the file can be removed");
    fs::remove_file(folder.0.join("held.md")).expect("the file can be removed");
    fs::create_dir(folder.0.join("held.md")).expect("the folder can be made");

    let reader = Reader::open(&folder.0).expect("the reader opens the repository");
    let mut notices = Vec::new();
    let (records, looks) = reader.listed(&folder.0, &mut notices).expect("the files are listed");
    let missing: Vec<&str> = records
        .iter()
        .filter_map(|record| match record {
            Record::Tracked {
                name, missing: true, ..
            } => Some(name.as_str()),
            _ => None,
        })
        .collect();

    // One look for each of the three folders holding tracked files the walk reported (the top, `src` and the
    // ignored `vendor`), one each for the deleted file and the file the disk holds as a folder, which it could
    // not report, and none for the skip-worktree file.
    assert_eq!(looks, 5);
    assert_eq!(missing, ["gone.ts", "src/d.ts"]);
    assert_eq!(notices, [] as [crate::notice::Notice; 0]);
}
>>>>>>> replace
```

```rust edit path=tests/working-tree.rs
<<<<<<< find
        assert!(!ran.exists(), "{command} started git");
    }
=======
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
fn a_tracked_name_whose_letter_case_differs_on_disk_is_present_and_its_spelling_untracked() {
    let project = Project::new("tree-letter-case");

    project.write("src/main.ts", "").write("Name.ts", "").commit();
    fs::rename(project.root.join("Name.ts"), project.root.join("name.ts")).expect("the file can be renamed");

    let document = in_process(&project, |_| {});

    assert_eq!(paths(&document), ["Name.ts", "name.ts", "src/main.ts"]);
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
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test --release --locked --bin yak-analyzer work_tree && cargo test --release --locked --test working-tree`
Expected: FAIL. The unit tests do not build, since `Reader::listed` does not exist.

- [ ] **Step 3: Take presence from the walk, and stop marking entries up to date**

```rust edit path=src/work_tree.rs
<<<<<<< find
use std::collections::BTreeSet;
=======
use std::collections::{BTreeSet, HashMap, HashSet};
>>>>>>> replace
<<<<<<< find
    /// Its index, each entry marked up to date, so the walk takes every entry for tracked as git does.
=======
    /// Its index, with no entry marked assume-unchanged and only skip-worktree entries marked up to date, so the
    /// walk takes every other path's kind from the disk, as git does (spec PRES-6).
>>>>>>> replace
<<<<<<< find
        let mut records = Vec::new();
        let mut unopened: Vec<String> = Vec::new();
=======
        self.listed(root, notices).map(|(records, _)| records)
    }

    /// The file list's records, as [`Reader::records`] gives them, with how many paths were looked at on disk
    /// to find whether a tracked entry is there (spec PRES-1, PRES-4).
    fn listed(&self, root: &Path, notices: &mut Vec<Notice>) -> Result<(Vec<Record>, usize), Stop> {
        let mut records = Vec::new();
        let mut unopened: Vec<String> = Vec::new();
        let walked = self.walk(self.prefix.trim_end_matches('/'), true)?;
        // Whether each folder the walk reported a tracked entry in can be gone into, from a look at the first.
        let mut folders: HashMap<&str, bool> = HashMap::new();
        let mut looks = 0;
>>>>>>> replace
<<<<<<< find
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
=======
            // A skip-worktree entry is missing whatever the disk holds, as git's `S` letter makes it, and whatever
            // the walk reports. An entry the walk reported is there when its folder can be gone into, which a
            // look at the folder's first such entry says; any other is looked at, and is missing when it cannot
            // be, as git's `R` makes it, which says so when nothing is there.
            let missing = entry.flags.contains(Flags::SKIP_WORKTREE) || {
                let reported = walked.tracked.contains(entry.path(&self.index));
                let folder = name.rsplit_once('/').map_or("", |(folder, _)| folder);

                if reported && folders.get(folder) == Some(&true) {
                    false
                } else {
                    looks += 1;

                    let looked = fs::symlink_metadata(root.join(name));

                    if reported {
                        folders.entry(folder).or_insert(looked.is_ok());
                    }

                    match looked {
                        Ok(_) => false,
                        Err(error) => {
                            if !matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) {
                                unopened.push(name.to_owned());
                            }

                            true
                        }
                    }
                }
            };
>>>>>>> replace
<<<<<<< find
        let walked = self.walk(self.prefix.trim_end_matches('/'))?;

        for (path, kind) in walked.untracked {
=======
        for (path, kind) in &walked.untracked {
>>>>>>> replace
<<<<<<< find
            records.push(match kind {
=======
            records.push(match *kind {
>>>>>>> replace
<<<<<<< find
        Ok(records)
=======
        Ok((records, looks))
>>>>>>> replace
<<<<<<< find
        if self.holds(&from_top) || !self.walk(&from_top)?.untracked.is_empty() {
=======
        if self.holds(&from_top) || !self.walk(&from_top, false)?.untracked.is_empty() {
>>>>>>> replace
<<<<<<< find
    /// does not ignore, and the folders under it the walk could not open.
    fn walk(&self, from_top: &str) -> Result<Walked, Stop> {
        let options = self
            .repo
            .dirwalk_options()
            .map_err(|error| reader_fault(&error))?
            .emit_tracked(false)
=======
    /// does not ignore, the folders under it the walk could not open, and, when asked, the tracked entries it
    /// found on disk (spec PRES-1).
    fn walk(&self, from_top: &str, tracked: bool) -> Result<Walked, Stop> {
        let options = self
            .repo
            .dirwalk_options()
            .map_err(|error| reader_fault(&error))?
            .emit_tracked(tracked)
>>>>>>> replace
<<<<<<< find
    /// Every folder the walk went into.
=======
    /// The tracked entries the walk found on disk, by their path from the top of the work tree, when it was asked
    /// for them.
    tracked: HashSet<BString>,
    /// Every folder the walk went into.
>>>>>>> replace
<<<<<<< find
        }

        Action::Continue(())
=======
        } else if entry.status == entry::Status::Tracked {
            self.tracked.insert(entry.rela_path.into_owned());
        }

        Action::Continue(())
>>>>>>> replace
<<<<<<< find
    for entry in state.entries_mut() {
        entry.flags.insert(Flags::UPTODATE);
=======
    // gix's walk takes the kind of an entry marked up to date or assume-unchanged from the index, where git takes
    // it from the disk, so a file the disk holds as a folder would not be walked into: only a skip-worktree entry,
    // missing whatever the disk holds, is marked up to date, which keeps gix from taking a folder whose tracked
    // files are all skip-worktree for one outside the sparse checkout (spec PRES-6). The reader never writes the
    // index, and no answer it gives reads either mark.
    for entry in state.entries_mut() {
        entry.flags.remove(Flags::ASSUME_VALID);
        entry
            .flags
            .set(Flags::UPTODATE, entry.flags.contains(Flags::SKIP_WORKTREE));
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --release --locked --bin yak-analyzer work_tree && cargo test --release --locked --test working-tree`
Expected: PASS.

Run: `cargo fmt --check && cargo clippy --release --locked --all-targets -- -D warnings && cargo test --release --locked`
Expected: no change, no warning, and the whole suite passes.

- [ ] **Step 5: Commit**

```bash
git add src tests
git commit -m "perf(files): take tracked files' presence from the walk"
```
Expected: one commit.

### Task 2: Measure against fallow's bar again

**Implements:** PRES-5

**Files:** none in the repository; the judged list in
`<git common dir>/yak-reports/2026-12-12-mcp-entry-points-resident-cache/`.

**Interfaces:**
- Consumes: Task 1's build; fallow at the version yakshaver's pack pins on the day; the MCP server item's
  six roots and pinned commits; the scripts of the second pull request's Linux and Windows runs.
- Produces: the judged list's times and judgments for the third pull request.

**Check:** On the owner's Linux and Windows machines, `entry_points` is timed beside fallow's
`project_info` as BAR-1 and BAR-2 say, on the MCP server item's roots and commits, and each first-call
and warm median is at most 1.1 times fallow's, a near pair timed once more; a root that still misses is
written with its stage timings and brought to the owner (BAR-3). In the same sitting, `audit`,
`complexity` and `duplicates` are timed with this build and with a build of the commit the first pull
request is stacked on, and none is slower by more than a tenth after a retime (BAR-4). Everything goes
in the judged list, never the repository (BAR-5). Once the bar is met, the second and third pull
requests are marked ready together (PRES-5).
