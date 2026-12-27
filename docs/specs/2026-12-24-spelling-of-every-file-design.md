# Check the spelling of every file

<!-- This spec quotes words the check refuses. cspell:ignore spelt labelled cancelled colour isinstance println elif -->

**Status:** draft.

**Work item:** `2026-12-18-spelling-in-rust-test-files`. No issue. The item began as the spelling of the Rust
code alone; the owner widened it in the brainstorm.

**Amends:**

- `docs/specs/2026-11-11-skeleton-and-release-pipeline-design.md`: GATE-2, whose gates gain one (GATE-1 here).
- `docs/specs/2026-12-14-conventional-commits-check-design.md` (**the commits spec** below): CHECK-1, whose job
  gains a step (CI-1 here), PIN-1, whose packages now also check files and whose test stops naming versions (PKG-2
  here), PIN-3, whose updates leave out two packages' major versions (PKG-3 here), and DOC-1, whose guide says the
  packages are for the commit check only (GUIDE-2 here).

A **gate** is one of the commands `CONTRIBUTING.md` lists that must pass before a change is reviewable.
**Dependabot** is GitHub's service that opens pull requests to update pinned packages.

**Builds from:** no requirement of the analyzer's design spec,
`docs/specs/2026-11-10-in-house-code-analyzer-design.md` in the yakshaver repository.

How to read the marks: **owner** marks what the owner decided in this item's brainstorm, which is on the work
item's record (`yak work brainstorm-show --item 2026-12-18-spelling-in-rust-test-files`). Everything else is the
**session's call**: the session that wrote this spec decided it, and the owner has not ruled on it.

## Intent

`@dabay6/commit-config` is the npm package the owner's repositories share. It holds rules for commitlint, which
checks commit messages, and settings for cspell, a spell checker, with a list of British spellings to refuse and
the American one to use for each. This repository uses it for commit messages only. Its files are checked by
nothing here, so spelling errors build up in them.

They then stop unrelated work. The work here is planned with yakshaver, the owner's tool that keeps each work item's
spec and plan and has the owner approve both. When a plan is handed to it for approval, it runs cspell over the
whole of each file the plan changes, and refuses the plan for any error it finds, however old. Pull request 125,
which moved some test helpers, first had to settle 60 old errors in files it changed by a few lines.

The owner's answer is to use the package as their other projects do: to check the spelling of the files too, so
that an error cannot be merged.

### What the check finds today

Measured on 2026-12-24 at commit `22722b9`, with commit-config 1.2.2 and cspell 10.7.0, over the files git tracks
less those FILE-3 leaves out. cspell reports a word at most five times in one file, and at most 100 problems in one
file; both caps were lifted here.

| Files | Places | British spellings among them |
|---|---|---|
| `src/` and `tests/` | 113 | 34 |
| Everything else outside `docs/specs/` and `docs/plans/` | 114 | 16 |
| `docs/specs/` | 140 | 41 |
| `docs/plans/` | 2,000 | 108 |

Most places hold a correct word cspell does not know. In the specs and plans many are words of a programming
language, such as `isinstance`, `elif` and `println`, which cspell knows in a source file but not in a Markdown
one. With its language dictionaries turned on for those two folders, the specs fall to 109 places and the plans to
1,073, and most of what is left is the names of crates.

## Goals, non-goals and anti-goals

**Goals:**

- A misspelling, or a British spelling on the package's list, in a file a person writes cannot be merged to `main`
  (owner).
- An old spelling error never again stops a plan that has nothing to do with it.
- New releases of the package can arrive as Dependabot's pull requests, which today always fail (PKG-2).

**Non-goals:**

- A spelling check in a git hook. The hook goes on checking the message only; CI already stops the merge (owner).
- Changing the package's rules or its British list. They belong to the package.
- Changing what the analyzer finds. Only the wording of three messages changes (WORD-3).

**Anti-goals,** failures even if it technically works:

- Unknown words added to the word list in bulk, unread. Some are real mistakes.
- A file left out of the check because it was tedious to settle.
- A correction in an approved document that changes what it says.

## The pull requests

The work lands as two pull requests, in this order (owner). The requirements call them the first and the second.

1. **The check, and every file outside `docs/specs/` and `docs/plans/`:** PKG, FILE, WORD, GATE, CI and GUIDE.
2. **The specs and plans:** DOCS.

The owner chose two because the trouble came from code files while about nine in ten of the places are in the
documents, and one pull request would hold the small useful part behind a very large diff.

## Requirements

### The package

- **PKG-1** `@dabay6/commit-config` moves from 1.0.0 to 1.2.2, or to the newest 1.x release when the first pull
  request is built. `cspell` moves from 10.3.3 to 10.7.0 and `@commitlint/cli` from 21.2.0 to 21.3.0, or to the
  newest releases on the major versions the package asks for (10 and 21). Each stays pinned to one exact version,
  with `package-lock.json` committed. This does what Dependabot's open pull request 124 proposes, which Dependabot
  closes by itself once `main` has the newer versions.
- **PKG-2** The test in `scripts/commit-hook.test.mjs` on the root package checks that every development
  dependency is pinned to an exact version, and that the four packages are the ones expected, but no longer which
  version each is at. Today it names the versions, so it fails every update Dependabot proposes, 124 among them.
- **PKG-3** Dependabot no longer proposes a new major version of `cspell` or `@commitlint/cli`. The package names
  the major versions it works with, and a file could pass and a message fail if cspell's differed from the package's
  own. A person moves them with the package release that asks for it.


### The files checked

- **FILE-1** `npm run spell`, a script of the root `package.json`, checks the repository's files with cspell and
  `cspell.json`. It exits with a failure when any word is refused, and names every place with its file, line and
  word, with cspell's two caps lifted: five reports of one word in a file, and 100 problems in a file. It uses
  nothing that ties it to one system. It is tried on Linux, where CI runs it, and not on macOS or Windows.
- **FILE-2** cspell is given git's own list of tracked files (`git ls-files`). So files and folders whose names
  start with a dot, such as `.github/`, are read; an untracked file never changes the result; and a new file is
  checked once `git add` has added it.
- **FILE-3** These are left out for good, by `ignorePaths` in `cspell.json`, and nothing else is:
  - `Cargo.lock` and `package-lock.json`, which tools write;
  - the four `CHANGELOG.md` files, which release-please, the tool that makes the releases, writes from commit
    messages and writes again over any correction. The commit message check skips text in backticks and this one
    does not, so a changelog could otherwise fail a release pull request nobody can fix by hand;
  - files copied here from elsewhere, which are corrected only where they are made:
    - `docs/brand/`, made in another repository, whose weekly sync puts the files back over any edit;
    - `tests/sarif/sarif-schema-2.1.0.json` and `tests/hand-off/hand-off-1.schema.json`, whose tests compare each
      with the digest of its original. The first holds a misspelling of its publisher's;
  - `cspell.json` and `.cspell/`, which hold the allowed words themselves.

  `cspell.json` may keep the entries it has today for folders git does not track. Files that are not text, such as
  images, are skipped by cspell itself.
- **FILE-4** In the first pull request, `cspell.json` also leaves out the specs and plans that are on `main` when
  that pull request is built, and no later ones, in entries whose comment says the second pull request removes them
  (cspell reads comments in `cspell.json`). So this spec, its plans and every later document are checked from the
  start.
- **FILE-5** From the first pull request on, for `docs/specs/` and `docs/plans/` and for no other file, `cspell.json`
  turns on:
  - cspell's own dictionaries for the programming languages the documents quote;
  - a second word list in `.cspell/`, for correct words only the documents use, most of them names of crates.
    Commit messages are not checked against it.

  The later documents of FILE-4 need both at once. The second pull request fills the list for the others.

### Settling the words

- **WORD-1** Each refused word is read, then settled in one of these ways:
  - a misspelling or a British spelling is corrected;
  - a correct word that more than one file uses, or that a commit message is likely to use, goes on a line of its
    own in `.cspell/project-words.txt`, which commit messages are checked against too;
  - a correct word that only one file uses, or that means something only there, such as a made-up name in a test,
    goes in a `cspell:ignore` comment near the top of that file, as the test files already do;
  - where the file cannot hold a comment, as with most JSON files or `LICENSE`, the word goes in an entry for that
    file under `overrides` in `cspell.json`;
  - in the specs and plans, a correct word goes in the documents' own list (FILE-5) even when one document uses it,
    unless the project's list holds it already.
- **WORD-2** In every file, a British spelling stays only where it is a name someone else controls, where the text is
  about the word itself, as this spec's is, or where it quotes someone else. A word list cannot allow one: cspell
  refuses a word on the package's British list even when a list holds it. It is allowed for that file alone, by a
  `cspell:ignore` comment in it or, where the file cannot hold one or is an approved document, by `ignoreWords` in
  its `overrides` entry. The two functions of WORD-4 are allowed everywhere, by a pattern.
- **WORD-3** Three messages the analyzer prints or sends are corrected, each with the tests that compare it:
  - "the root … is spelt" in `src/files.rs` becomes "is spelled". `tests/file-list.rs` holds a copy, and its
    `cspell:ignore spelt` comment goes;
  - "for a labelled checkout" in `src/hand_off/store.rs` becomes "labeled". `src/hand_off/store/tests.rs` holds two
    copies;
  - "the call was cancelled, or the server is ending" in `src/serve.rs` becomes "canceled".

  yakshaver's repository was searched on 2026-12-24 and matches none of the three. They are wording, not part of
  the interface version `CONTRIBUTING.md` describes, so that version does not change. They land in a commit of type
  `fix`, so the release notes tell them.
- **WORD-4** The project's own name `cancelled`, a field, variables and a test's name in `src/serve.rs` and
  `src/serve/`, becomes `canceled`, with the comments beside it. The `rmcp` crate's `is_cancelled()` and GitHub's
  workflow function `cancelled()` keep their spelling, allowed by the pattern in `cspell.json`'s
  `ignoreRegExpList`. Today that pattern matches only the second; it changes to match both.
- **WORD-5** Outside WORD-3, nothing the analyzer or the readers (the programs in `readers/` that read Python, C#
  and SQL for it) print, read or return changes. The gates pass, and the names and results of all the tests are
  compared before and after the corrections: the only differences are the names WORD-4 or a corrected British
  spelling changes.

### The gate and CI

- **GATE-1** `npm run spell` is the seventh gate in `CONTRIBUTING.md`, after the six there now. It is the only gate
  that needs `npm ci` to have run, and the guide says so beside it.
- **CI-1** The job `Commit messages` in `.github/workflows/ci.yml` runs `npm run spell` as a step of its own. That
  job already installs the packages, runs on every pull request, and is one of the checks `main` requires, so a
  refused word blocks the merge with no change to the repository's rules on GitHub. The job keeps its name, since
  the required check is known by it. One system is enough: the files are the same on all five targets.
- **CI-2** Once the packages are installed, the job's three checks (the spelling, the commit config's tests and the
  commit messages) each run and report even when another fails, so one push shows every problem. Any of them failing
  fails the job.
- **CI-3** The tests in `scripts/workflow.test.mjs` and `scripts/contributing.test.mjs` check the new step and the
  new gate as they check the present ones, and `scripts/dependabot.test.mjs` checks PKG-3's entry, without needing
  the npm packages.

### The guide

- **GUIDE-1** `CONTRIBUTING.md` says, in one place that its commit message section points to:
  - that `npm run spell` checks every tracked file, that a new file is checked only once added to git, and that
    `npm ci` comes first;
  - what to do with a refused word, as WORD-1 and WORD-2 say;
  - that a new spec or plan is checked before its approval is asked for, and how a word refused in an approved one
    is settled later, as DOCS-4 says;
  - that when an update of the package refuses text that passed before, the update's own pull request settles it.
- **GUIDE-2** What the first pull request makes untrue is corrected with it, and with the tests that look for it:
  "Six commands", that CI runs all the gates on all five targets, that the npm packages are for the commit check
  only, the description in the root `package.json`, and the comments that call the packages the commit check's
  alone in `.github/dependabot.yml` and above the `Commit messages` job in `.github/workflows/ci.yml`.

### The specs and plans, in the second pull request

- **DOCS-1** The approved specs and plans whose work has merged are corrected, for spelling only (owner). Spelling is
  the one exception to yakshaver's rule that a document is never rewritten once the owner has approved it. No
  meaning, requirement ID, decision or number changes. A plan's work has merged when its pull request has; a spec's
  has when its whole work item has, which `yak work show --item <id>` says, and the document's own "Status" line
  does not. Code quoted in a plan is corrected like the rest, so it can differ in spelling from
  the code as it was merged.
- **DOCS-2** A British word that WORD-2 lets stay, such as the commits spec's `colour->color`, is allowed by
  `ignoreWords` in an `overrides` entry for that document.
- **DOCS-3** An approved document whose work is still open when the second pull request is built is not edited. Its
  British words are allowed as DOCS-2 says, and its other correct words go in the documents' list. A misspelling in
  it is allowed by its own `overrides` entry too, never by a list, where it would hide the same mistake elsewhere.
  The entry's comment says that it goes, and the spelling is corrected as DOCS-4 says, once the work has merged. On
  2026-12-25 the only such document on `main` is the MCP server item's spec,
  `docs/specs/2026-12-12-mcp-server-design.md`. Its two plans have merged, so DOCS-1 covers them.
- **DOCS-4** After the second pull request, a misspelling or a British spelling that the check comes to refuse in an
  approved document, as after an update of the package, is settled by whether the document's work has merged
  (owner):
  - once it has, the spelling alone is corrected, in an ordinary commit, and nothing else in the document changes;
  - while it is still open, the document needs the owner's correction, which `yak work correct` asks for. An update
    of the package that refuses such a document waits until the correction has merged.

  A correct word the check does not know is allowed as WORD-1 and DOCS-2 say, with no edit to the document. A draft
  is edited like any other file.
- **DOCS-5** The entries of FILE-4 are gone from `cspell.json`, and `npm run spell` passes.

### Done

- **DONE-1** For each pull request, the files cspell reads are compared with those git tracks. They differ only by
  what FILE-3 names and, for the first, FILE-4.
- **DONE-2** `npm run spell` is seen to fail, naming the place, on a British spelling in a Rust file, on an unknown
  word in a file under `.github/`, and on one in a new document in `docs/specs/`. Each is tried on a scratch copy,
  never committed.
- **DONE-3** The first pull request's `Commit messages` job is seen to run the spelling step and pass, and to fail on
  a refused word. The failure is shown on a throwaway pull request, closed without merging.
- **DONE-4** In a scratch copy, PKG-2's test is seen to pass with one package at another exact version, and to fail
  with one at a range such as `^1.2.2`.
- **DONE-5** For the second pull request, every pair of old and new words in the specs and plans is listed from the
  diff, each different pair once. Each is one word and its corrected spelling, and nothing else in them changed.

## Alternatives considered

- **Settle the Rust code's errors once, with no check,** as the item first said. Rejected by the owner: nothing
  would stop the errors building up again.
- **Leave the approved specs and plans out for good.** They hold about nine in ten of the places, and editing them
  bends a rule. Rejected by the owner, whose other project corrected its own.
- **One pull request for everything.** Rejected by the owner, for the reason given under The pull requests.
- **Have yakshaver's plan check report only the changed lines.** It would end the blocked plans at their source.
  Rejected here because it is a change to another repository, and errors would still build up in these files.
- **Let cspell find the files itself, by `--gitignore` and `--dot`,** as another of the owner's projects does. It
  would check a new file before `git add`. Rejected because stray untracked files would then fail the check on one
  machine and not in CI, which sees only what git tracks.
- **Leave approved documents alone after the second pull request,** and allow each word refused later in that one
  document, as one of the owner's projects does. The documents would stay as they were approved. Rejected by the
  owner, who chose the rule another of their projects has (DOCS-4). `cspell.json` also needs fewer exceptions.
- **Skip the code quoted in specs and plans.** Far fewer words would need allowing. Rejected because a plan's code is
  what gets written into the source files, so a British spelling there would only be refused later.
- **A pre-commit hook as well.** It would refuse a word sooner. Rejected: every commit would wait for it, and CI
  stops the merge anyway.
- **A CI job of its own for the spelling.** Its name would say what it does. Rejected because it stops nothing until
  the owner adds it to the required checks on GitHub, and it would install the same packages a second time.
- **The spelling step in the five target jobs, like the other gates.** Rejected: five runs of one answer, with an
  npm install in jobs that need none today, two of which run in containers.
- **Every correct word in the one word list.** It is the least to write. Rejected because the list also allows its
  words in every file and every commit message, where a made-up name would hide a real mistake.

## Risks

- **A correction changes what a program does,** where a British word is a value and not only text. WORD-5 compares
  the tests before and after, and the only such words known are in WORD-3 and WORD-4.
- **Something outside this repository compares one of the three messages.** yakshaver's code was searched and does
  not. Any other reader of them would see the new wording, which the release notes tell.
- **A real mistake is allowed in a hurry.** The second pull request leaves some 160 different words to read in the
  plans. WORD-1 asks for each to be read, and the lists' new words are in the diff the owner reviews.
- **A correction changes the meaning of an approved document.** DOCS-1 limits it to spelling, and the second pull
  request's diff shows each one. yakshaver keeps the text of a spec as it was approved, and refuses to add
  an amendment to a spec whose text has changed since. That does not matter for a finished item, whose later work is
  a new item with its own spec. DOCS-3 and DOCS-4 keep ordinary corrections away from work still open.
- **An update of the package refuses text that passed before,** in approved documents too. This is expected: its
  own pull request shows it, and GUIDE-1 and DOCS-4 say how it is settled. An approved document whose work is open
  can hold the update up until the owner corrects it, which DOCS-4 accepts. Dependabot's own commits are not
  checked, so a commit message meets the new words only on the next commit.
- **The longer British list refuses the messages of commits already written.** The British list grew from 55 words
  to more than 4,000 between 1.0.0 and 1.2.2. The branches open on 2026-12-24 are all Dependabot's, whose commits
  are not checked. A branch opened before the first pull request merges may need a message reworded.

## Left to the builder

- The exact text of the `spell` script, the layout of `cspell.json`, and how FILE-4 names today's documents.
- Which of WORD-1's places each word goes in, where two would do.
- Which of cspell's language dictionaries FILE-5 turns on, chosen by what the documents quote.
- How the corrections are split into commits. A commit that changes what a reader is built from must touch that
  reader's own folder, or the `Pack the readers` job fails (`scripts/check-reader-commits.mjs`). `fix` is only for
  WORD-3; the other commits take types that release nothing, such as `refactor`, `test`, `docs`, `build` and `ci`.
- Whether the second pull request's branch is stacked on the first or starts from `main` after it merges.
