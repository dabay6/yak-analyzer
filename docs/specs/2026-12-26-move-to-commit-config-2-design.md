# Move to commit-config 2.0.0

**Status:** draft.

**Work item:** `2026-12-27-move-to-commit-config-2`. It answers no issue.

**Amends:**

- `docs/specs/2026-12-24-spelling-of-every-file-design.md` (**the spelling spec**): its non-goal "A spelling check in a
  git hook" and the matching rejected alternative, which HOOK-1 here reverses; PKG-2, PKG-3, FILE-1 to FILE-3, FILE-5,
  GATE-1, CI-1, CI-2, GUIDE-1, WORD-1, WORD-2, WORD-4, CI-3 and DOCS-2 to DOCS-4, whose files and commands this work
  replaces; and DOCS-1, which allowed only spelling to change in an approved document (NAME-2 here).
- `docs/specs/2026-12-14-conventional-commits-check-design.md` (**the commits spec**): HOOK-1 to HOOK-5, CHECK-1,
  CHECK-4, CONF-1 to CONF-5, PIN-1, PIN-3, RULE-9, DOC-1 to DOC-3, TEST-1, TEST-1a, TEST-4 and TEST-5, for the same
  reason.

**Builds from:** no requirement of the analyzer's design spec, which is about the analyzer alone.

**Terms:**

- **The package** is `@dabay6/commit-config`, the owner's public npm package that checks commit messages and spelling.
  **The README** is the package's, at 2.0.0:
  <https://github.com/dabay6/commit-config/blob/commit-config-v2.0.0/README.md>.
- **The check** is `npx --no-install dabay6-commit-config check`. It checks the package's setup, the spelling of every
  file git tracks, and, in a pull request's CI run, the messages of its commits.
- **commitlint** checks a commit message's form, and **cspell** checks spelling; the package runs both. **husky** turns
  on git hooks, and the package does without it.
- **The settings file** is `commit-config.jsonc`, at the repository's root. In it, `words` allows words in every file
  and message; `britishWords` allows a word on the package's list of British spellings, which `words` cannot; `skip`
  names files that are not checked; and an **exception** allows words, British words or cspell's own dictionaries in
  the files it names, and never in a message.
- **The guide** is `CONTRIBUTING.md`. **A gate** is one of the seven commands it lists that must pass before a change
  is reviewable. **release-please** is the tool that makes this repository's releases from its commits.
- **yak** is the command of yakshaver, the owner's work-item tool. Its **carry setting**, kept on each machine in
  the main checkout's `yak.json`, names the ignored files it copies into a new worktree, or never offers to.
  **Dependabot** is GitHub's service that opens pull requests to update pinned packages.
- **The trial** is this move made in a throwaway clone of `main` at 8efc1e7 on 2026-12-26, before this spec.

Choices marked **owner** are the owner's, from this item's brainstorm. Every other choice is the **session's call**:
made by the session that wrote this spec, for the owner to check.

## Intent

This repository is on version 1.2.2 of the package, with its own copy of everything around it: a commitlint config, a
cspell config, two word lists, a husky hook, two npm scripts, three CI steps, and tests of all of these. Each of the
owner's repositories had such a copy, and the copies grew apart. Version 2.0.0 brings all of it itself, and leaves a
repository one file to edit.

The owner asked for the move because 2.0.0 "simplifies configuration", and two of their other repositories have
already made it. Their rule is that every repository on the same version uses the package one way.

The move also brings out an older problem. This repository is public, and a pattern in `cspell.json` hides the names of
private repositories from the check. 2.0.0 has no patterns, and the owner wants the names gone, not allowed.

## Goals, non-goals and anti-goals

**Goals:**

- This repository uses the package as the README sets it up (owner).
- Every file checked today is still checked, old specs and plans included (owner), but for `.gitignore`, which the
  package always skips.
- No tracked file names a private repository other than yakshaver, but for the synced brand files, which NAME-4 leaves
  to the owner (owner).

**Non-goals:**

- Removing yakshaver's name. The guide's exception for it stands, because this repository exists for yakshaver and
  yakshaver goes public soon (owner).
- Rewriting git history, where the removed names remain.
- Changing the package, or anything the analyzer or its readers do.

**Anti-goals,** failures even if it technically works:

- A wrapper, script or setting of this repository's own outside the settings file (owner).
- An edit to an approved document that changes what it says.
- This work itself publishing a name it removes: in this spec, its plan, a commit, a branch or the pull request.

## Requirements

### Setup

- **SETUP-1** The root `package.json` has one development dependency, `@dabay6/commit-config`, pinned to exactly
  `2.0.0`. `@commitlint/cli`, `cspell` and `husky` go, and so do the scripts `spell` and `test:commits`. The
  `description` says what that dependency is for. `package-lock.json` is updated with it and committed.
- **SETUP-2** Once 2.0.0 is installed, what `npx --no-install dabay6-commit-config setup` writes is committed as
  written: `cspell.config.mjs`, `.githooks/commit-msg`, `.githooks/pre-commit`, `.githooks/.gitattributes`, and the
  `prepare` script `dabay6-commit-config hooks`. It also writes a first, empty settings file, which WORD-1 to WORD-5
  fill in.
- **SETUP-3** `commitlint.config.mjs`, `cspell.json`, `.cspell/` and `.husky/commit-msg` are deleted (owner).
- **SETUP-4** The settings file sets no `helpUrl`. A refused message then links to the README's section on fixing it.

### Hooks

- **HOOK-1** Both of the package's hooks are on: `commit-msg` checks the message, as today, and `pre-commit`, new here,
  spell-checks the files in the commit (owner).

### Allowed words

- **WORD-1** `words` holds the words of `.cspell/project-words.txt`, without `dabay`, which the trial found neither the
  files nor a message need any more.
- **WORD-2** One exception for `docs/plans/**` and `docs/specs/**` holds the words of `.cspell/document-words.txt`, and
  the dictionaries `csharp`, `css`, `node`, `python`, `rust` and `sql`. The other four named today add nothing.
- **WORD-3** Each entry under `overrides` in `cspell.json` that names single files becomes an exception for the same
  files: its `ignoreWords` as `britishWords`, its `words` as `words`, with the comment that says why. The entry with a
  pattern has no successor (NAME-1). Nor has the pattern at the top of `cspell.json`, for `cancelled()` and
  `is_cancelled()`, names that GitHub's workflows and a Rust library control: the package always allows both.
- **WORD-4** The MCP server spec, `docs/specs/2026-12-12-mcp-server-design.md`, belongs to work still open, so it is not
  edited, and WORD-3 keeps its British spellings allowed (owner). The comment on its exception still says that once that
  work has merged, the spellings are corrected and only the one that is part of a name of MCP's own stays allowed.
- **WORD-5** `skip` holds the three places skipped today because they are copied from elsewhere and corrected only
  there: `docs/brand/**`, `tests/hand-off/hand-off-1.schema.json` and `tests/sarif/sarif-schema-2.1.0.json`. The
  package always skips the rest of today's `ignorePaths` that git tracks.
- **WORD-6** The `cspell:ignore` comments already in files stay. The README allows them.

### Names of private repositories

The five names to remove are on this item's record (`yak work brainstorm-show --item
2026-12-27-move-to-commit-config-2`, the owner's decisions), and are not repeated here.

- **NAME-1** Each of the five names is removed from every tracked file outside `docs/brand/`, and is put on no list
  (owner). That includes a longer name in the text that is built from one of them, such as a report file's. The files
  are two tests in `scripts/`, one of them on publishing and one on the README, four plans and five specs. The pattern
  quoted in `docs/plans/2026-12-25-spelling-2-the-specs-and-plans.md` stays, since it holds no whole name.
- **NAME-2** In the text, a description takes the name's place, such as "a private repository" or "yakshaver's content
  pack", and a sentence that tells two repositories apart still does. No requirement, ID, decision or number changes.
  The work of all nine documents has merged. The guide's rule that only spelling changes in an approved document gains
  this second case: the name of a private repository.
- **NAME-2a** The plan and the commits do not quote a line that holds one of the names. The plan gives each place by
  file and line number, with its new text. The diff still shows the old lines, as the history does.
- **NAME-3** The check does not prove NAME-1, since it accepts a name made of words it knows: it accepts three of the
  five. A search of the tracked files and their paths, ignoring case, for each of the five names does. The same search
  is run on this branch's name and commit messages before each push, and on the pull request's title and description
  before it is opened.
- **NAME-4** `docs/brand/` is copied here by a sync, which would undo an edit. After the merge the owner changes the
  text of its `README.md` and `NOTICE.md` at the source, along with the title the sync gives its commits and pull
  requests. The pull request's description says so, without the name.

### CI and Dependabot

- **CI-1** The job `commits` in `.github/workflows/ci.yml` runs the check as one step, in place of its three. The check
  always runs its three parts, so one push still shows every problem. Its name stays `Commit messages`, which `main`
  requires (owner). Its steps before that stay as they are, but for the `id` of the install step, which nothing uses
  any more. They are pinned to exact versions as this repository pins every action; they already do what the README's
  do. The comment above it says what it now checks.
- **CI-2** In `.github/dependabot.yml`, the npm entry's `ignore` rules go, as the README says, and so does its group
  `commit-check`, since one package needs no group. Dependabot goes on proposing new versions of the package.

### Tests

- **TEST-1** These tests are deleted, since the package now checks what they check, or what they check is gone (the
  owner agreed to deleting such tests, and approves this list with the spec):
  - `commitlint.config.test.mjs`, the whole file (4 tests);
  - `scripts/spelling.test.mjs`, the whole file (4 tests): a test of the settings file would only be a second copy of
    it;
  - in `scripts/commit-hook.test.mjs`, the two tests that run husky's hook;
  - in `scripts/dependabot.test.mjs`, "Dependabot proposes no new major version of cspell or commitlint";
  - in `scripts/workflow.test.mjs`, "the commit messages job checks the spelling too, …", which is about three steps
    running whatever another found.
- **TEST-2** These tests are changed to say what is now true:
  - in `scripts/commit-hook.test.mjs`, the test on the root package: it is private, the package is its one dependency,
    at an exact version, and `prepare` is the package's. It names no version, so that Dependabot's pull requests pass;
  - in `scripts/workflow.test.mjs`, "the commit messages job checks a pull request's commits …": the one step;
  - in `scripts/release-settings.test.mjs`, the test on what Dependabot moves: no group in the npm entry;
  - in `scripts/contributing.test.mjs`, the tests on how commits are checked and on the spelling gate: the guide's new
    text.

### The guide

- **GUIDE-1** The seventh gate is the check, in place of `npm run spell`. It still needs `npm ci` first, and CI still
  runs it once, in the `Commit messages` job.
- **GUIDE-2** The toolchain section names the one package, and says to run `npm ci` once in each checkout and each new
  worktree, since until it has run, a fresh clone checks no commit and a new worktree refuses every one. It says too
  that `npm ci` runs once more in a checkout from before the move, which otherwise checks no commit. What it says of
  husky goes, and so does the carry setting for husky's folder. The one for `node_modules/` stays. For what happens on
  a branch from before the move, it links to the README.
- **GUIDE-3** The sections on spelling and on commits keep what is this repository's own, and link to the README for the
  rules themselves and for fixing a refused message. What is its own:
  - where an allowed word goes: `words`, the specs' and plans' exception, an exception for one file, or a
    `cspell:ignore` comment;
  - that a British spelling is allowed only for the one file that needs it, by an exception or a comment, and that the
    settings file has no top-level `britishWords`, though the README and the check's own refusal suggest one. A comment
    in the settings file says the same;
  - when an approved document may be edited, with NAME-2's second case;
  - that an update of the package settles in its own pull request what it newly refuses, and that a major one also needs
    `setup` run and its files committed there;
  - what release-please does with each type, and how work reaches `main`;
  - how to check a branch's messages before pushing: the check with `--from origin/main --to HEAD`.
- **GUIDE-4** The guide says how to allow a new word while a spec or plan is being written: with a `cspell:ignore`
  comment in the document. Until a plan is being carried out, yak refuses edits to files that are not Markdown, the
  settings file among them.

### Done

- **DONE-1** The check ends with 0 setup problems and 0 spelling problems, and the other six gates pass.
- **DONE-2** The files the check skips are only those of WORD-5 and those the README says are always skipped. The check
  prints how many it skipped, and that is the number of tracked files on those two lists: 19 in the trial.
- **DONE-3** In a clone where `npm ci` has run, a commit whose message has no type is refused, and so is one that adds a
  file with a British spelling.
- **DONE-4** NAME-3's searches find nothing outside `docs/brand/`. In the diff, every changed line of a spec or plan
  from before this work differs only by NAME-2.
- **DONE-5** The pull request's `Commit messages` job passes with the new step.
- **DONE-6** No commit is of a type that `release-please-config.json` lists without `hidden`, such as `feat`, `fix` or
  `deps`, or is marked as breaking, since nothing changes for users. `build`, `docs`, `ci` and `test` are safe.

## Alternatives considered

- **Stay on 1.2.2.** No work now. Rejected: this repository would be the one that differs, and the package's fixes go
  into 2.x.
- **Allow the private names in an exception for the three documents the check refuses.** The smallest edit. Rejected by
  the owner: a public repository never names a private one, and a list would repeat the names.
- **Skip those documents, or all specs and plans.** Rejected by the owner: they stay checked. A plan's code becomes
  source code, so a spelling missed there is refused later.
- **Leave out the `pre-commit` hook,** as the spelling spec chose. Commits would be faster. Rejected by the owner: the
  hook comes with the package, and the check fails without it.
- **Keep the tests of the word lists, pointed at the settings file.** They would catch a British word allowed too
  widely. Rejected: most would repeat the settings file. One guards a rule instead, that a British word is allowed for
  one file only; its loss is under Risks.
- **Remove the names in a pull request of its own.** Easier to review apart. Rejected: the check refuses two of the five
  names until they are gone, so the move needs part of that work anyway, and the rest is about twenty lines.

## Risks

- **Hooks that go quiet.** Every worktree of a clone shares git's `core.hooksPath` setting. From the first `npm ci` or
  `setup` in this work's own worktree, before anything merges, git looks for hooks in `.githooks/`, which a branch from
  before the move does not have, so its commits are not checked. `npm ci` on such a branch turns the setting back, and
  moved worktrees then run no hooks until `npm ci` runs in one. CI checks each pull request either way. On 2026-12-26
  the clone had no worktree but this work's and the main checkout.
- **Clones from before the move check nothing,** and say nothing, once they pull it: they still look for hooks in
  husky's folder, which finds `.husky/commit-msg` gone and lets every commit through. So after the merge the owner runs
  `npm ci` in the main checkout on each machine, then sees a commit with a bad message refused there. The pull
  request's description says so.
- **A British word allowed everywhere.** No test stops a top-level `britishWords` any more. Accepted: the guide and the
  settings file's comment say not to add one, and a reviewer sees each change to that file.
- **New worktrees refuse commits** until `npm ci` has run there, even commits of documents alone. The hook says what to
  run.
- **A carry setting is left behind.** On each machine, yak goes on carrying `.husky/_/` into new worktrees. It is
  harmless once unused. After the merge the owner may remove it, with `yak project carry-remove /.husky/_/`; the entry
  for `node_modules/` stays, since it keeps yak from offering to copy that folder.
- **A name comes back.** Only the guide's written rule keeps private names out, and it has failed before. The check
  refuses a name made of a word it does not know, now that no pattern hides one, but accepts the others. A test holding
  the names would publish them. Accepted: a reviewer watches for it.
- **Slower commits.** The README measures about 3.4 seconds with both hooks. Accepted by the owner with HOOK-1.
- **An update that refuses more.** A later version can refuse text that passes today. The exact pin and the lockfile
  hold it still until a pull request moves them, whose CI run shows what is refused.
- **yak's own spelling check** of a spec or plan runs the `cspell` command in `node_modules/.bin/`. After the move that
  command is there only because the package depends on cspell, as it was in the trial. If a later version stopped
  bringing it, yak's check would have no cspell; the package's hook and CI would still check the document.
- **The plan's own check may fail** before 2.0.0 is installed here: the plan holds `cspell.config.mjs`, which imports
  what 1.2.2 does not have. This was read in the code, not tried. If it happens, 2.0.0 is installed in this worktree
  first, uncommitted.
- **Going back.** Reverting the pull request brings back 1.2.2 and its files, and the names with them, so NAME-1's edits
  would be kept. Each clone then runs `npm ci` again.

## Left to the builder

- The order of the commits, so that each passes the hooks in force when it is made.
- The words that replace each name, within NAME-2, and how the plan makes those edits, within NAME-2a: for the two
  tests, writing the whole file quotes no old line.
- The wording of the guide, of comments, and of the changed tests.
- The order of the settings file's lists, and which files share an exception.
