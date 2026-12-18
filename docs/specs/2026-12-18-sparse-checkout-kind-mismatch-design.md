# Read a sparse checkout through git where the disk holds what the index marks as left out

**Status:** draft.

**Work item:** `2026-12-14-sparse-checkout-kind-mismatch`. It answers no issue. It was queued on
2026-12-14 from a review of the entry-points spec below, which named its two cases as known gaps.

**Amends:** `docs/specs/2026-12-13-entry-points-at-fallow-time-design.md` (**the entry-points spec**):

- WT-8, the reasons to read a working tree through git, gains one (SWT-1).
- WT-2's "An entry marked skip-worktree (sparse checkout) ... is missing" holds for what the reader
  reads itself; where git would not take such an entry as missing, the reader now falls back (SWT-1).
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
- **A sparse checkout** is a checkout that leaves some tracked files off the disk on purpose. `git
  sparse-checkout` makes one: it turns the setting `core.sparseCheckout` on, and marks each left-out
  file's entry in the index **skip-worktree**. A person can also set the mark by hand, with `git
  update-index --skip-worktree` and the setting off, often to keep a private edit of a tracked file.
- **What git does with the mark** depends on that setting. With it off, a marked file is missing to
  git, whatever the disk holds. With it on, git drops the mark, in memory, from each marked entry whose
  path it finds on disk, and lists that entry as any tracked file; one it does not find is missing.
  (The setting `sparse.expectFilesOutsideOfPatterns` turns that off again.) The reader takes a marked
  file as missing in every case (WT-2).
- **A sparse index** is another thing: an index that holds one entry for a whole left-out folder. The
  reader already falls back on one, so this spec is about sparse checkouts whose index is an ordinary
  one, which is git's default.
- **A submodule entry** is an index entry for another repository's folder (mode `160000`).

## Intent

The owner's rule for the reader is that its list never differs from git's, even once. Two cases, A and
B below, were known to break it. This item's idea review found B's links, and its spec review found C.
All were reproduced on Linux on 2026-12-18, with git 2.56.1 and the analyzer built from this branch. In
each, `dir/a.md` is a tracked file marked skip-worktree:

| Case | On disk | Git lists | The reader today |
|---|---|---|---|
| A | `dir/a.md` is a folder holding `x.ts` | `dir/a.md/x.ts`, untracked | leaves it out |
| B | `dir` is a file | `dir`, untracked | leaves it out, and gives a `paths-not-read` notice for `dir/` that git has no match for |
| B, link | `dir` is a symbolic link to a folder `other` holding `o.ts` | the link `dir` | follows the link and lists `dir/o.ts`, a file git does not list there |
| B, link | `dir` is a symbolic link to nothing | the link `dir` | leaves it out, with the same wrong notice |
| C | `dir/a.md` is there as a file, and `core.sparseCheckout` is on | `dir/a.md`, tracked | leaves it out, with no notice |

With `core.sparseCheckout` on, git lists the entry `dir/a.md` too in case A, and in the first link case
when `other` holds an `a.md`. Case C is the likeliest of all: a tool, an editor or a person writes a
left-out file back.

The cause of A and B is in gix's walk. The reader marks skip-worktree entries up to date in memory, since
without that mark gix leaves out untracked files git lists (PRES-6). With it, gix takes the kind of
such a path, file or folder, from the index and not from the disk. The cause of C is that the reader
does not read `core.sparseCheckout`.

Nobody is known to have met this: the owner has never used a sparse checkout, and nothing yakshaver
runs the analyzer on is known to be one. So the fix is the smallest that keeps the rule: when one of
these cases is on the disk, read that checkout through git (owner, for A and B; the session proposes the
same for C, which SWT-1 marks as waiting for the owner).

## Goals, non-goals and anti-goals

**Goals:**

- In each case above, the run lists what git lists, and one notice says it read through git and why
  (owner, for A and B; proposed for C).
- Every other sparse checkout, and every other checkout with files marked by hand, is still read
  in-process (owner), apart from the few SWT-1a, SWT-2, SWT-3 and SWT-4 name.

**Non-goals:**

- Changing gix's walk, or which entries the reader marks up to date (owner).
- Anything else about sparse checkouts.

**Anti-goals,** failures even if it technically works:

- Falling back for an ordinary sparse checkout, whose left-out files and folders are simply not on
  the disk.
- Any added look at the disk in a repository with no skip-worktree entry.

## Requirements

### The check

- **SWT-1** The reader falls back (WT-8) when the index holds a skip-worktree entry for which any of
  these is true on disk, looked at without following a symbolic link:
  - **(A)** the entry's own path is a folder, and the entry is not a submodule entry;
  - **(B)** a path above the entry, from the top of the work tree down, is there but is not a folder:
    a file, a symbolic link or anything else. This holds for submodule entries too;
  - **(C)** `core.sparseCheckout` is on, the entry's own path is there, whatever it is, and the entry is
    not a submodule entry.

  A and B, the cases of the entry-points spec, are the owner's decision; taking links into (B) is the
  session's call, from the idea review. (C) is the session's proposal, from the spec review, and waits
  for the owner's answer: the decision named A and B alone.
- **SWT-1a** `core.sparseCheckout` is read from the configuration as WT-4 reads it, the
  `config.worktree` file among it, where `git sparse-checkout` may write it.
  `sparse.expectFilesOutsideOfPatterns` is not read: a checkout that sets it falls back on (C) though
  the reader and git agree there (session's call: the setting is rare, and falling back is never
  wrong). A `core.sparseCheckout` set only in a system file the reader does not see (WT-4's exception) is
  missed, and C with it; accepted, since `git sparse-checkout` writes it in the repository (session's
  call).
- **SWT-2** (A) does not look inside the folder: an empty one, or one that is a repository of its own,
  falls back too, though with `core.sparseCheckout` off the reader and git list those alike (session's
  call: telling them apart means reading the folder, to save a rare checkout a start of git). Submodule
  entries are left out of (A) and (C) because a submodule's path is a folder in the ordinary case, and
  `graph` was seen to print the same for a skip-worktree one both ways, with `core.sparseCheckout` on
  and off, whether the disk holds its checkout, a folder with no `.git`, an empty folder, a file, a
  symbolic link or nothing (session's call).
- **SWT-3** The check covers every skip-worktree entry in the index, not only those under the root
  being read, with each path taken from the top of the work tree. What the reader says of a path above
  the root (WT-6) comes from the same index and walk, so it would be wrong in the same way (session's
  call).
- **SWT-4** A look that fails because nothing is there means none of the cases, and so does one that
  fails because the system does not allow such a name, as Windows does not allow `what?.md`: nothing
  can be there. Leaving such files out is a reason to use a sparse checkout on Windows, so falling back
  for them would break the first anti-goal (session's call, from the spec review). A look that fails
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
  - the first path that meets SWT-1 or SWT-4's fallback ends the check.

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
  - (C): `` `dir/a.md` is on disk, where the index marks it left out of the sparse checkout ``;
  - a failed look (SWT-4): `` `dir/a.md`, which the index marks skip-worktree, cannot be looked at
    (Permission denied (os error 13)) ``.

  The README's sentence that lists what is read through git (the paragraph that begins "A repository
  it cannot be sure it reads as git would") gains this reason. As with every fallback, the run then
  needs git on the `PATH`, which that paragraph already says.

### Proof

Each fixture is a made-up project in `tests/working-tree.rs`, in the style of those there.

- **SWT-7** A fixture for each row of Intent's table marks the file skip-worktree and changes the disk
  as the row says, A and B by hand with `core.sparseCheckout` off, and C with `git sparse-checkout`.
  Each expects, written in the test, the paths git lists and the `read-through-git` notice with its
  reason and path, from a run without `YAK_ANALYZER_READ_THROUGH_GIT=1`, and no `paths-not-read`
  notice. The two link rows expect the link as `graph` reports any link, left out of its files with a
  `links-left-out` notice, and run on Linux and macOS, where a test can make a link. One fixture more
  has case A beside the root, with the root a sub-folder (SWT-3); another has case A with
  `core.sparseCheckout` on, where the entry is listed too; and another has case B for a skip-worktree
  submodule, in a folder the disk holds as a file.
- **SWT-7a** A fixture on Linux and macOS shows SWT-4's fallback: a skip-worktree file in a folder that
  cannot be entered (mode `000`) gives the `read-through-git` notice naming the file and the error.
  Like the existing fixture for a folder the walk cannot open, it checks nothing where the test's user
  can open the folder anyway.
- **SWT-7b** A fixture on Windows holds a skip-worktree entry whose name Windows does not allow, put in
  the index alone, beside a file that is on disk, and expects no `read-through-git` notice (SWT-4).
- **SWT-8** Fixtures show that the check does not fire where it should not: no `read-through-git`
  notice, and the same list both ways. Existing ones already show it, and pass unchanged: the sparse
  checkout without a sparse index; the file marked by hand and still on disk, with
  `core.sparseCheckout` off (`docs/left.ts` in `tests/working-tree.rs`), which must not be taken for
  (C); and PRES-8's folders whose files are all skip-worktree. A new one holds a skip-worktree
  submodule in each state on disk that SWT-2 names, with `core.sparseCheckout` on, the link on Linux
  and macOS.
- **SWT-9** A unit test expects the number of looks, as PRES-4's does, on an index with several
  skip-worktree files in nested folders under one folder that is not on disk, and two files, left
  off the disk, in one folder that is: four looks, one for each of the two folders and one for each of
  those two files. It
  also expects none on an index with no skip-worktree entry. The output is the same however
  many looks are made, so only a count catches SWT-5 breaking.

## Alternatives considered

- **Make the reader list these cases as git does.** Keeps such a checkout in-process. Rejected (owner,
  for A and B; session's proposal for C): leaving the up-to-date mark off a mismatched entry looks to be
  enough for A, and dropping the skip-worktree mark as git does for C, but B needs the walk's results
  corrected by hand, since gix leaves out a folder whose entries are all skip-worktree and none up to
  date. That is three ways of handling entries, each to be kept equal to git's, for a checkout nobody
  here has.
- **Fall back for any index with a skip-worktree entry.** One line, and no look at the disk. Rejected
  (owner): every sparse checkout would lose the in-process reading, and the skip-worktree handling
  that exists and is tested would never run.
- **Read A and B through git, and leave C a known gap.** Follows the owner's first decision to the
  letter. Not proposed: C is likelier than A or B, gives no notice, and costs no look the check does
  not already make.
- **Leave all the gaps.** Rejected (owner): the rule is that the list never differs from git's.
- **Compare what the walk reports with the index afterwards,** and fall back then. Rejected (session's
  call): in case A the walk reports nothing to compare, and WT-8 asks for the choice before anything
  is listed.

## Risks

- **Another case like these is still unknown.** Reviews found two more than were known, so a further
  one is possible. Handling: with `core.sparseCheckout` on, anything on disk at a marked file's path
  falls back; (B) takes anything that is not a folder; SWT-4 falls back on an error it cannot read. So
  the check errs towards git. A case outside both would be a new reason under WT-8, as WT-3a already
  provides.
- **The check slows a large sparse checkout.** Handling: SWT-5's bound, held by SWT-9. The case it does
  not bound by folders is many skip-worktree files in folders that are on disk, one look each. No
  timing is asked for, since no such checkout is at hand (session's call).
- **The disk changes between the check and the walk.** Then the list can be wrong in the old way for
  that run. Accepted: the reader reads a disk that can change under it everywhere, and the next run
  checks again.
- **Git is missing or too old.** A checkout in one of these cases now stops with the line any run that
  needs git gives, where before it gave a wrong list. Accepted, as for every fallback (WT-11).
- **A run that succeeded now stops.** With `core.sparseCheckout` on, case A on a script makes git list
  the script as present, and `graph` stops on it, as it cannot read a folder as a file (PRES-7).
  Accepted: that is what reading as git does means, and the line names the file.
- **Windows' reserved names.** A left-out file named `nul`, `aux.c` or `notes.` may resolve on Windows
  to a device or another file, so the checkout may fall back for a file that is not there. Accepted:
  the list is still git's, at the cost of the notice and a start of git (session's call; not tried, as
  no Windows machine was at hand).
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
- How Rust reports a name Windows does not allow (SWT-4), to be checked against the pinned toolchain;
  SWT-7b's fixture shows it on CI's Windows runner.
- The tests' names, and whether SWT-7's rows are one test or several.
