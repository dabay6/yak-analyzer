# Read a sparse checkout through git where the disk holds another kind of path than the index

**Status:** draft.

**Work item:** `2026-12-14-sparse-checkout-kind-mismatch`. It answers no issue. It was queued on
2026-12-14 from a review of the entry-points spec below, which named its two cases as known gaps.

**Amends:** `docs/specs/2026-12-13-entry-points-at-fallow-time-design.md` (**the entry-points spec**):

- WT-8, the reasons to read a working tree through git, gains one (SWT-1).
- PRES-9, which left two cases as known gaps with no fixture, is replaced: both are now read through
  git, and fixtures pin them (SWT-1, SWT-7). PRES-6's "PRES-9 names those cases as known gaps" then
  points here.

It covers no requirement of the analyzer's design spec of its own: it closes a gap in how the
entry-points spec's WT-1 ("the same list as today's", which was git's) is carried out.

The requirement IDs are this spec's own. WT, PRES and SAME IDs are the entry-points spec's. **Owner**
marks what the owner decided in this item's brainstorm, which is on the work item's record (`yak work
brainstorm-show --item 2026-12-14-sparse-checkout-kind-mismatch`). **Session's call** marks a choice
the Claude session that wrote this spec made, which the owner rules on by approving it. **The
builder** is whoever plans and carries out this spec.

## Terms

- **The reader** is the in-process working-tree reader, `src/work_tree.rs`. It lists a checkout's
  files from git's index and a walk of the disk, both through the `gix` library, without starting git.
- **Falling back** is what a run does when the reader cannot be sure it reads a repository as git
  would (WT-8): the run reads the whole working tree through git instead, and gives one notice of the
  kind `read-through-git` that says why. The yak-graph store's reading falls back too, but prints no
  notices, as WT-8 says; nothing here changes that.
- **Both ways** means once in-process and once with `YAK_ANALYZER_READ_THROUGH_GIT=1`, which makes a
  run fall back whatever it finds (SAME-1).
- **A sparse checkout** is a checkout that leaves some tracked files off the disk on purpose. Git
  marks each such file's entry in the index **skip-worktree**. A person can also set the mark by hand,
  with `git update-index --skip-worktree`. Git treats a marked file as missing, whatever the disk
  holds, and so does the reader (WT-2).
- **A sparse index** is another thing: an index that holds one entry for a whole left-out folder. The
  reader already falls back on one, so this spec is about sparse checkouts whose index is an ordinary
  one, which is git's default.
- **A submodule entry** is an index entry for another repository's folder (mode `160000`).

## Intent

The owner's rule for the reader is that its list never differs from git's, even once. Two cases in a
sparse checkout were known to break it, and this item's idea review found a third. All three were
reproduced on Linux on 2026-12-18, with git 2.56.1 and the analyzer built from this branch. In each,
`dir/a.md` is a tracked file marked skip-worktree:

| Case | On disk | Git lists | The reader today |
|---|---|---|---|
| A | `dir/a.md` is a folder holding `x.ts` | `dir/a.md/x.ts`, untracked | leaves it out |
| B | `dir` is a file | `dir`, untracked | leaves it out, and gives a `paths-not-read` notice for `dir/` that git has no match for |
| B, link | `dir` is a symbolic link to a folder `other` holding `o.ts` | the link `dir` | follows the link and lists `dir/o.ts`, a file git does not list there |
| B, link | `dir` is a symbolic link to nothing | the link `dir` | leaves it out, with the same wrong notice |

The cause is in gix's walk. The reader marks skip-worktree entries up to date in memory, since
without that mark gix leaves out untracked files git lists (PRES-6). With it, gix takes the kind of
such a path, file or folder, from the index and not from the disk.

Nobody is known to have met this: the owner has never used a sparse checkout, and nothing yakshaver
runs the analyzer on is known to be one. So the fix is the smallest that keeps the rule: when one of
these cases is on the disk, read that checkout through git (owner).

## Goals, non-goals and anti-goals

**Goals:**

- In each case above, the run lists what git lists, and one notice says it read through git and why
  (owner).
- Every other sparse checkout is still read in-process (owner), apart from the few SWT-2 and SWT-4
  name.

**Non-goals:**

- Changing gix's walk, or which entries the reader marks up to date (owner).
- Anything else about sparse checkouts.

**Anti-goals,** failures even if it technically works:

- Falling back for an ordinary sparse checkout, whose left-out files and folders are simply not on
  the disk.
- Any added look at the disk in a repository with no skip-worktree entry.

## Requirements

### The check

- **SWT-1** The reader falls back (WT-8) when the index holds a skip-worktree entry for which either
  is true on disk, looked at without following a symbolic link:
  - **(A)** the entry's own path is a folder, and the entry is not a submodule entry;
  - **(B)** a path above the entry, from the top of the work tree down, is there but is not a folder:
    a file, a symbolic link or anything else. This holds for submodule entries too.

  The two cases of the entry-points spec are the owner's decision; taking links into (B) is the
  session's call, from the idea review.
- **SWT-2** (A) does not look inside the folder: an empty one, or one that is a repository of its own,
  falls back too, though the reader and git list those alike (session's call: telling them apart means
  reading the folder, to save a rare checkout a start of git). Submodule entries are left out of (A)
  because a submodule's path is a folder in the ordinary case, and the reader and git were seen to
  list a skip-worktree one alike whether the disk holds its checkout, a folder with no `.git`, an
  empty folder or a file (session's call).
- **SWT-3** The check covers every skip-worktree entry in the index, not only those under the root
  being read, with each path taken from the top of the work tree. What the reader says of a path above
  the root (WT-6) comes from the same index and walk, so it would be wrong in the same way (session's
  call).
- **SWT-4** A look that fails because nothing is there means neither (A) nor (B). A look that fails
  for any other reason falls back, with a reason that names the path and the error (session's call:
  the reader cannot be sure, which is WT-8's own test). The usual one is a folder above the entry that
  the user may not enter (no search permission, on Linux and macOS), so that nothing in it can be
  looked at. Such a sparse checkout then gets git's `git-warning` notice in place of WT-3b's
  `paths-not-read`, as any fallback does (WT-9). A folder that can be entered but not listed does not
  make a look fail, and stays WT-3b's, read in-process as today.
- **SWT-5** The check looks at no more of the disk than it needs:
  - with no skip-worktree entry in the index, it looks at nothing;
  - the folders above an entry are looked at from the top down, and each folder once in a run's check,
    however many entries it holds;
  - a folder that is not on disk settles every entry under it, with no further look;
  - an entry whose folder is on disk costs one look of its own, and a submodule entry none;
  - the first path that meets (A), (B) or SWT-4 ends the check.

  So a sparse checkout that leaves out whole folders costs one look for each left-out folder whose
  parent is on disk, and one for each folder on disk above one, however many files were left out
  (session's call, from the idea review: sparse checkouts are made of large repositories, and the
  check runs at every command and every MCP tool call that reads).

### What a person sees

- **SWT-6** The notice is WT-8's, `The working tree is read through git, since <reason>.`, and the
  reason names the first path that set it off, from the top of the work tree, what the disk holds
  there or why that cannot be seen, and that the index marks it, or a file under it, skip-worktree.
  The exact words are the builder's, in the sense of these:
  - (A): `` `dir/a.md` is a folder on disk, where the index holds a file marked skip-worktree ``;
  - (B): `` `dir` is a file on disk, where the index holds files marked skip-worktree under it ``, or
    "a symbolic link", or "not a folder" for anything else;
  - a failed look (SWT-4): `` `dir/a.md`, which the index marks skip-worktree, cannot be looked at
    (Permission denied (os error 13)) ``.

  The README's sentence that lists what is read through git (the paragraph that begins "A repository
  it cannot be sure it reads as git would") gains this reason. As with every fallback, the run then
  needs git on the `PATH`, which that paragraph already says.

### Proof

Each fixture is a made-up project in `tests/working-tree.rs`, in the style of those there.

- **SWT-7** A fixture for each row of Intent's table marks the file skip-worktree and changes the disk
  as the row says. Each expects, written in the test, the paths git lists and the `read-through-git`
  notice with its reason and path, from a run without `YAK_ANALYZER_READ_THROUGH_GIT=1`, and no
  `paths-not-read` notice. The two link rows expect the link as `graph` reports any link, left out of
  its files with a `links-left-out` notice, and run on Linux and macOS, where a test can make a link.
  One fixture more has case A beside the root, with the root a sub-folder (SWT-3).
- **SWT-7a** A fixture on Linux and macOS shows SWT-4's fallback: a skip-worktree file in a folder that
  cannot be entered (mode `000`) gives the `read-through-git` notice naming the file and the error.
  Like the existing fixture for a folder the walk cannot open, it checks nothing where the test's user
  can open the folder anyway.
- **SWT-8** Fixtures show that the check does not fire where it should not: no `read-through-git`
  notice, and the same list both ways. The existing fixtures for a sparse checkout without a sparse
  index, for a skip-worktree file still on disk, and for PRES-8's folders whose files are all
  skip-worktree already show it, and pass unchanged. A new one holds a skip-worktree submodule whose
  folder is on disk.
- **SWT-9** A unit test expects the number of looks, as PRES-4's does, on an index with several
  skip-worktree files in nested folders under one folder that is not on disk, and one file, left off
  the disk, in a folder that is: three looks, one for each of the two folders and one for that file. It
  also expects none on an index with no skip-worktree entry. The output is the same however
  many looks are made, so only a count catches SWT-5 breaking.

## Alternatives considered

- **Make the reader list these cases as git does.** Keeps such a checkout in-process. Rejected
  (owner): the cause is inside gix's walk and the up-to-date mark, whose last change is what left
  these cases; it would take correcting the walk's results by hand, for a checkout nobody here has.
- **Fall back for any index with a skip-worktree entry.** One line, and no look at the disk. Rejected
  (owner): every sparse checkout would lose the in-process reading, and the skip-worktree handling
  that exists and is tested would never run.
- **Leave the gaps.** Rejected (owner): the rule is that the list never differs from git's.
- **Compare what the walk reports with the index afterwards,** and fall back then. Rejected (session's
  call): in case A the walk reports nothing to compare, and WT-8 asks for the choice before anything
  is listed.

## Risks

- **Another case like these is still unknown.** Handling: SWT-1's (B) takes anything that is not a
  folder, and SWT-4 falls back on any error, so the check errs towards git. A case outside both would
  be a new reason under WT-8, as WT-3a already provides.
- **The check slows a large sparse checkout.** Handling: SWT-5's bound, held by SWT-9. The case it does
  not bound by folders is many skip-worktree files in folders that are on disk, one look each. No
  timing is asked for, since no such checkout is at hand (session's call).
- **The disk changes between the check and the walk.** Then the list can be wrong in the old way for
  that run. Accepted: the reader reads a disk that can change under it everywhere, and the next run
  checks again.
- **Git is missing or too old.** A checkout in one of these cases now stops with
  the line any run that needs git gives, where before it gave a wrong list. Accepted, as for every
  fallback (WT-11).
- **Data and security.** The check only looks at paths under the work tree, writes nothing, and starts
  nothing but the fallback's git. It removes one way the reader followed a link, possibly out of the
  checkout.

## Left to the builder

- Where the check sits, as long as it runs once when the reader opens, before anything is listed. The
  function `index` in `src/work_tree.rs` already refuses split and sparse indexes there and goes
  through every entry for the skip-worktree mark, so the same loop is the natural place.
- How the looks are counted for SWT-9.
- How an index path becomes a path on disk where it is not valid UTF-8. Where it cannot be turned into
  one, the reader falls back.
- The tests' names, and whether SWT-7's rows are one test or several.
