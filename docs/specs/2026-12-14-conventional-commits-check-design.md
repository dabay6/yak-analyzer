# Conventional Commits, checked when a commit is made and on each pull request

**Status:** draft.

**Work item:** `2026-12-13-ci-conventional-commits-check`. No issue.

**Amends:** `docs/specs/2026-11-11-skeleton-and-release-pipeline-design.md` (**the skeleton spec**
below): CI-1 and CI-2, whose list of jobs that run on a pull request gains one (CHECK-1); PUB-7,
whose list of pins Dependabot moves gains the npm packages (PIN-3); PROT-1, whose required checks
gain one (CHECK-5). GATE-4's "The launcher's tests need no package beyond Node itself" stays true
and is not amended: only the commit check needs npm packages (PIN-1).

**Builds from:** no requirement of the analyzer's design spec,
`docs/specs/2026-11-10-in-house-code-analyzer-design.md` in the yakshaver repository. This item
guards the release notes and versions release-please makes, which the skeleton spec set up.

How to read the marks: **owner** marks what the owner decided in this item's brainstorm, which is on
the work item's record (`yak work brainstorm-show --item 2026-12-13-ci-conventional-commits-check`).
Everything else is the **session's call**: the session that wrote this spec decided it, and the
owner has not ruled on it.

**Order (owner):** the build starts only once the work item
`2026-12-14-unblock-releases-untagged-0-18-1` has merged. Both may touch
`release-please-config.json`, and NOTE-1 is checked against a release that works.

## Intent

`CONTRIBUTING.md` asks for [Conventional Commits](https://www.conventionalcommits.org/):
`type(scope): description`. release-please reads those types to choose the next version and to
write the release notes: a `feat` raises the minor version and is listed under Features, a `fix` is
listed under Bug Fixes, and a commit with no type is left out of both, without a word. Nothing
checks the rule: no hook refuses a bad message when the commit is made, and no CI job reads a pull
request's commits.

It held for 588 commits on `main` by habit. Then pull requests #96 and #98 (2026-12-11 and 12)
brought in 28 commits with no type, such as "List every direct use of a change with --direct". So
#98's `--direct` feature is in no release notes, and 0.18.1 was a patch release that should have
been a minor one. The cause: AI coding sessions on one of the owner's machines had no instruction
to write Conventional Commits, and those on the other apparently did, from a setting that is not
synced between machines. `CLAUDE.md` points at `CONTRIBUTING.md`, which states the rule, and that
was not enough.

So the rule becomes a check, in two places (owner):

- **When a commit is made,** a git `commit-msg` hook refuses a message that breaks a rule, before
  the commit exists, and says which rule and how to fix it. The hook's refusal is the instruction a
  session lacked.
- **On each pull request,** a CI job checks every commit from the pull request's base to its head,
  with the same rules, and `main` cannot take the pull request until it passes. It catches what the
  hook cannot: a checkout where the hook is not set up, `git commit --no-verify` (or husky's
  `HUSKY=0`), and a commit made on GitHub's website.

The rules are the owner's own, the ones the owner uses in other projects (owner), so the check is
the real `commitlint`, with `cspell` for spelling, installed from npm (owner). The owner's
JavaScript repositories, yakshaver among them, share one commitlint setup; the owner's .NET
repositories check commits with a different set of rules in Husky.Net, a hook runner for .NET: the
types `wip` and `deps`, a subject of at least 4 characters with no trailing period or white space,
and body lines of 4 to 80 characters (RULE-2, RULE-4 to RULE-6 carry each of them). Where this spec
cites yakshaver's files (`commitlint.config.mjs`, `cspell.json`, `package.json`), it means those at
the root of yakshaver's `main` branch on 2026-12-14. The rules here are the two sets together
(owner), and are written so that those other repositories can
take them later (owner): the config here is shaped like a package of its own, and making it one is a
separate work item.

Terms:

- **Header:** a commit message's first line, `type(scope)!: subject`; the scope and the `!` are
  optional.
- **Subject:** what follows `type(scope)!: ` on the header.
- **Body lines:** every line after the header, the body's and the footer's alike.
- **Merge commit:** a commit git or GitHub writes to join two branches, such as "Merge pull request
  #97 from …" or "Merge remote-tracking branch 'origin/main' into …". Pull requests here are merged
  with a merge commit or a rebase, never a squash (`CONTRIBUTING.md`), and a branch takes `main` in
  by merging it.
- **The extraction item:** the separate work item, not yet opened, that lifts the commit config
  into a package of its own and moves the owner's other repositories onto it. It is queued once
  this item merges (owner).
- **The commit config:** the commitlint configuration, its custom rules and the shared cspell
  settings, kept together in one folder (CONF-1).

## Goals, non-goals and anti-goals

**Goals:**

- A commit message that breaks a rule is refused when it is written, with the rule it broke and the
  fix.
- A pull request with such a commit cannot be merged into `main`.
- The rules are the owner's own two sets, together, and nothing looser.
- The commit config is kept apart from everything of this project's (CONF-1), so another repository,
  JavaScript or .NET, can take it later. Whether a .NET repository can run it as it is, is the
  extraction item's to prove, not this one's.

**Non-goals:**

- Rewriting the 28 commits already on `main`. They stay as they are (owner).
- Restoring `--direct` in the release notes. It belongs in the 0.18.1 release, written by hand when
  the work item `2026-12-14-unblock-releases-untagged-0-18-1` fixes that stuck release (session's
  call).
- Publishing the commit config as a package, or moving the owner's other repositories onto it: a
  separate work item, queued once this one merges (owner).
- A commit-message rule in `.claude/rules/yak/`. Those rules come from yakshaver's pack and never
  name a project; the hook's refusal is the instruction (session's call).
- Checking pushes to `main`. Every change reaches `main` by a pull request (PROT-1), so the pull
  request is where commits are checked (owner).

**Anti-goals,** failures even if it technically works:

- A hook that lets a commit through without checking it, because the tools are not installed.
- A check that refuses Dependabot's pull requests, or release-please's, so that the pins and the
  releases stall or people learn to override the check.
- A spell check that refuses this project's ordinary words (`oxc`, `clippy`, `glibc`, spec IDs),
  so that `--no-verify` becomes the habit.
- npm packages installed in a job whose files are published.

## Requirements

### The rules

- **RULE-1** The commit config extends `@commitlint/config-conventional`, and changes it only as
  RULE-2 to RULE-8 say (owner).
- **RULE-2** The type is one of `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`,
  `chore`, `ci`, `build`, `revert`, `wip` and `deps` (owner). `wip` is allowed locally and in CI
  alike: parking a work item makes WIP commits on its branch, and refusing them in CI would force a
  history rewrite before every merge. The owner accepts the risk that a feature committed as `wip`
  misses the release notes (owner).
- **RULE-3** The scope, when there is one, is in kebab-case (owner).
- **RULE-4** The subject is from 4 to 72 characters long, counted after `type(scope)!: ` (owner).
  The plain limit on the whole header's length is off (owner), since a long scope would otherwise
  eat into the subject.
- **RULE-5** The subject is not in PascalCase or in upper case, and does not end in a period or in
  white space (owner). Any other case is allowed, sentence case among them ("fix: Add the check"),
  as in the owner's JavaScript repositories; this replaces config-conventional's own subject-case
  rule (owner).
- **RULE-6** Every body line is from 4 to 80 characters long, or empty (owner). Lines that begin
  with `#`, git's comment lines, are skipped, and so is every line from git's scissors line
  (`# ------------------------ >8 ------------------------`) to the end (owner).
- **RULE-7** cspell checks the spelling of the type, the scope, the subject, the header, the body
  and the footer (owner), with the settings of CONF-3 and the word list of CONF-4. Like RULE-6, it
  skips git's comment lines and everything from the scissors line on, so the status block git writes
  into the editor, and the diff `git commit -v` adds, are never spell-checked.
- **RULE-8** A merge commit is not checked (owner): commitlint's default ignores stay on, as in the
  owner's JavaScript repositories, and they skip merge commits. They also skip `fixup!`, `squash!`
  and `amend!` commits, meant to be folded into another before merge, and git's own `Revert "…"`
  messages (session's call: the owner's rules keep these ignores, and turning them off would refuse
  `git commit --fixup` locally). Nor is a commit Dependabot made, known by its `Signed-off-by:
  dependabot[bot] <support@github.com>` line (owner). Dependabot writes its own bodies, with lines
  over 80 characters, three-character `---` and `...` lines and crate names no word list holds, and
  nobody can change them from the pull request. Its headers follow the convention already
  (`chore(deps): bump regex from 1.13.1 to 1.13.2`). release-please's commit, `chore: release main`
  with no body, passes every rule and is checked like any other.
- **RULE-9** A refused message prints, for each broken rule, what the rule asks and what was found:
  the rule's name as commitlint prints it (such as `type-enum` or `scope-case`), and for a length
  rule the limit. The rules of the plugin (CONF-1) also print the length found, and RULE-6's the
  line's number (session's call). commitlint's own length rules print the limit only; that is
  enough for them. The output then names the two ways out, or points to DOC-2's section
  of `CONTRIBUTING.md` that names them: rewrite the message (`git commit --amend` for the last
  commit), or, for a word cspell does not know that belongs to this project, add it to the word
  list of CONF-4.

### The hook

- **HOOK-1** A `commit-msg` hook runs the commit config on the message being written, and git makes
  no commit when it refuses (owner). It runs through husky, as in the owner's JavaScript
  repositories (owner): the hook's script is the committed `.husky/commit-msg`, and husky's
  generated folder, `.husky/_/`, which git ignores, is what git calls.
- **HOOK-2** The hook fails closed (owner): where the tools it runs are not installed, in a fresh
  worktree or a checkout where `npm ci` has not run, it refuses the commit and prints one line
  saying to run `npm ci` in that folder. `.husky/commit-msg` is a POSIX `sh` script, as husky runs
  it on every target. It knows by finding `node` on the path and commitlint's own file in that
  worktree's `node_modules/.bin/`, and runs that file, never `npx`, which could fetch a package from
  the registry instead of failing. On a branch that holds `.husky/commit-msg`, in a worktree with
  `.husky/_/`, it never lets a commit through unchecked (see Risks for a worktree or branch without
  them). One install per worktree is the accepted cost (owner). An install that is there but broken
  makes commitlint itself fail, which refuses the commit with commitlint's own error: closed still,
  if less plain.
- **HOOK-3** The hook runs in every worktree yak makes once `npm ci` has run in any worktree of the
  clone (owner). `npm ci` runs the root `package.json`'s `prepare` script, `husky`, which writes
  `.husky/_/` and points the clone's shared git config at it (`core.hooksPath`, a path relative to
  each worktree's root); CI's `--ignore-scripts` skips it. A new worktree has no `.husky/_/` of its
  own, since git ignores it, so this repository's `yak.json` gains `/.husky/_/` in its `carry` list,
  and yak copies the folder into each worktree it makes (owner). `yak.json` is committed, so the
  setting holds on every machine. Whether yakshaver should carry husky's folder the same way, for
  every project, is a decision for yakshaver, outside this item (owner).
- **HOOK-4** The hook holds no rule. It only runs commitlint on the message file, so the rules live
  in the commit config alone (owner, for CONF-2).

### The CI job

- **CHECK-1** `.github/workflows/ci.yml` gains a job of its own, named `Commit messages`, that runs
  on pull requests only (owner), on `ubuntu-24.04` (session's call). It is not a step in the target
  job, which runs five times, two of them in containers, and not in any job whose files are uploaded
  or published.
- **CHECK-2** The job checks out the repository's whole history (`fetch-depth: 0`), with
  `persist-credentials: false` as every checkout in `ci.yml` has, and checks each commit from the
  base branch as it stands when the job runs (`origin/<base branch>`, from the full history) to the
  pull request's head (`github.event.pull_request.head.sha`), not the merge commit GitHub makes for
  the run, with `commitlint --from origin/<base branch> --to <head>` (session's call). git lists the
  commits the head has and the base branch does not, so a commit that came in from `main` by a
  merge is never checked again, however old the event's own `base.sha` is.
- **CHECK-3** The job installs with `npm ci --ignore-scripts`, from the committed lockfile, on Node
  22.18 as every other job, with `package-manager-cache: false`. `--ignore-scripts` keeps every
  package's install scripts, and the root `prepare` script, from running in CI.
- **CHECK-4** The job also runs the commit config's tests (TEST-1, TEST-1a), so a change to the
  rules is tested on the pull request that makes it.
- **CHECK-5** `Commit messages` is added to the required checks in `.github/rulesets/main.json`,
  and to the live ruleset on GitHub, read back once set (session's call; PROT-3's way for a
  setting that is not a file). A check that is not required stops nothing. The live ruleset gains
  it only once this item's pull request has merged, so that no open pull request is held by a check
  its branch cannot yet run; such a pull request runs the job once it takes `main` in, which the
  ruleset's up-to-date rule already asks of it (session's call).
- **CHECK-6** The job asks for no permission beyond `contents: read`, uses no secret, and pins each
  action to a full commit hash with its version beside it, the hashes `ci.yml` already uses (CI-3,
  CI-4).

### Shaped for reuse

- **CONF-1** The commit config lives in one folder of its own (session's call), laid out as a
  package would be: one entry file whose default export is the commitlint configuration, its custom
  rules as a local commitlint plugin beside it, and the shared cspell settings beside them. Nothing
  in that folder names this project, its files or its words. The folder is not under `npm/` or
  `scripts/`, whose tests the target jobs run without the npm packages (`ci.yml`'s
  `node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"`).
- **CONF-2** The commit config depends on nothing but commitlint, its conventional config, the
  cspell plugin and cspell (owner). A .NET repository's Husky.Net hook can run it with `npx
  commitlint --edit "$1"`, given those packages installed in that repository; the hook runner is
  never part of the rules (owner).
- **CONF-3** The shared cspell settings hold what every one of the owner's projects wants: English,
  and the list of British spellings to refuse that yakshaver uses, its `cspell.json`'s `flagWords`
  (`colour->color`, `cancelled->canceled`, `labelled->labeled`, …), copied as it is, since the
  owner's projects, this one included, write American English (session's call; every message on
  `main` uses American spellings but one). They also skip what is not prose: text in backticks,
  URLs, file paths and commit hashes, through cspell's ignore patterns (owner;
  yakshaver's settings have none, and without them the word list would grow with nearly every
  commit, since messages here quote code and paths).
- **CONF-4** This project's own words live outside the folder of CONF-1, in a word list of this
  project's, joined to the shared settings by a cspell file at the repository's root. The list is
  seeded before the check is turned on (session's call): cspell, with the settings of CONF-3, runs
  over every commit message on `main` that RULE-8 checks, so neither merge commits nor Dependabot's,
  and each word it flags that is a real term of this project (a crate, a tool, a spec ID's prefix, a
  scope, a repository's name) goes on the list. A misspelling found that way does not; the plan lists them.
- **CONF-5** The commit config is a file the repository's root `commitlint` setup loads, by a
  root config file one line long that re-exports it, so lifting the folder into a package later
  changes only that line (session's call).

### Packages and pins

- **PIN-1** The repository gains a root `package.json` marked `"private": true`, holding only the
  packages of CONF-2 and husky as development dependencies, each pinned to one exact version, the
  versions yakshaver's `package.json` pins today (owner): `@commitlint/cli` and
  `@commitlint/config-conventional` 21.2.0, `commitlint-plugin-cspell` 0.9.3 and `cspell` 10.3.3,
  and `husky` 9.1.7 for the hook (HOOK-1), which the commit config itself never needs; and a
  committed `package-lock.json`. The rules of the JavaScript repositories that RULE-1 to RULE-7
  carry over are those of yakshaver's `commitlint.config.mjs`. The launcher, its tests and the
  scripts in `scripts/` still need no package beyond Node itself; only the commit check does.
- **PIN-2** Every package of PIN-1 runs on Node 22.18, the Node every CI job uses: `cspell` 10.3.3
  asks for 22.18.0 or later, both commitlint packages for 22.12.0 or later, and
  `commitlint-plugin-cspell` 0.9.3 names none, and `husky` 9.1.7 asks for 18 or later (read from
  each package's `engines` on 2026-12-14). Should a later pin ask for a newer Node, the `Commit
  messages` job moves to that Node, and the pin stays (session's call): Node 22.18 is a floor kept
  for the launcher (CI-1a), not for the commit check, and the hook runs on whatever Node the machine
  has.
- **PIN-3** `.github/dependabot.yml` gains an `npm` entry for `/`, weekly, with the packages of
  PIN-1 in one group, since commitlint's packages are released together (session's call; amends
  PUB-7). Dependabot keeps writing its commits as it does today with no `commit-message` setting:
  `chore(deps): …` for the Cargo crates and actions, and, as it usually does for development
  dependencies, `chore(deps-dev): …` for these packages; both stay out of the release notes
  (owner).
- **PIN-4** The root `package.json` and `package-lock.json` change nothing the gates, the packing
  or the packed install do: the five target jobs and `Rehearse the publishing` still pass, and no
  packed file holds anything from the root packages.

### Release notes

- **NOTE-1** `release-please-config.json` gains `changelog-sections`, listing release-please's
  default sections as they are, with their names and which are hidden: `feat` "Features", `fix` "Bug
  Fixes", `perf` "Performance Improvements" and `revert` "Reverts", shown; `docs` "Documentation",
  `style` "Styles", `chore` "Miscellaneous Chores", `refactor` "Code Refactoring", `test` "Tests",
  `build` "Build System" and `ci` "Continuous Integration", hidden. The builder checks this list
  against release-please's `DEFAULT_CHANGELOG_SECTIONS` in the release-please version that
  `release-please-action` v5.0.0 runs, and the list there wins. Then one more, `deps`, shown as
  "Dependencies" (owner, for the section; session's call, for keeping the defaults). Setting
  `changelog-sections` replaces the whole default list, so leaving one out would drop it from the
  notes. A `deps` commit raises the version only as release-please's own rules say; the builder
  checks what that is on the release the work item named under **Order** has fixed. A `deps` commit
  is one a person or a session writes when moving a dependency by hand; Dependabot's own commits
  stay `chore(deps)` and `chore(deps-dev)` (PIN-3), which release-please hides, so the section fills
  only from those hand-made commits (owner, over having Dependabot write `deps:`, which would put
  every weekly pin bump in the notes).

### Contributing

- **DOC-1** `CONTRIBUTING.md`'s toolchain section says the repository's root npm packages serve the
  commit check only, and that `npm ci`, run once in each worktree, installs them and turns the hook
  on through husky; that from then on git runs hooks only from husky's folder, not `.git/hooks`; and
  that yak carries husky's folder into each worktree it makes (HOOK-3), while a worktree made
  another way needs `npm ci` before its hook runs at all. Its words "they need no package beyond
  Node itself" stay, for the launcher and the scripts.
- **DOC-2** `CONTRIBUTING.md`'s commits section spells out the rules of RULE-2 to RULE-8, and keeps
  "in the imperative" as a convention no check enforces; gives the command that checks a branch's
  commits before pushing (`npx commitlint --from origin/main`); and says how to fix each kind of
  refusal: a message not yet committed, the last commit (`git commit --amend`), commits already
  pushed (`git rebase -i` to reword them, then `git push --force-with-lease`), a commit made on
  GitHub's website (the same, from a checkout), and a word of this project's that cspell flags (add
  it to the word list of CONF-4, in the same pull request). It also gives the command that runs the
  commit config's tests (TEST-1, TEST-1a), to run after changing the config; they are not among the
  four gates, since only a change to the config can break them, and CI runs them on every pull
  request (CHECK-4).

### Tests

- **TEST-1** The commit config's own tests run with Node's own test runner, beside the config in the
  folder of CONF-1, and check each rule both ways with made-up messages that name nothing of this
  project: RULE-2 to RULE-6, RULE-7 with a misspelling, and RULE-8 with a merge commit and a message
  shaped as Dependabot writes them. They also check that a misspelling inside backticks, a URL, a
  path or a hash passes (CONF-3), that a misspelling in git's comment lines or below the scissors
  line passes (RULE-7), and that a refusal's output names the rule broken and its limit, and for the
  plugin's rules the length found (RULE-9).
- **TEST-1a** This project's tests of the commit config live outside that folder, beside the root
  config of CONF-5, and run it with this project's word list: a project word passes RULE-7; a real
  Dependabot commit's message from this repository's history and release-please's commit message
  pass; and each of three of the 28 untyped commits on `main` is refused. TEST-1 and TEST-1a need
  the packages of PIN-1, so both run in the job of CHECK-1, not in the target jobs, under one
  command DOC-2 gives.
- **TEST-1b** The existing tests in `scripts/` that read the repository's settings as text grow with
  them, and keep needing no npm package, since the target jobs run them: the test of the required
  checks on `main` (`scripts/workflow.test.mjs`) expects eight, `Commit messages` among them; a test
  in the same file checks that the `Commit messages` job runs on pull requests only, checks out the
  whole history, installs with `npm ci --ignore-scripts`, uploads nothing and asks for no permission
  beyond reading (CHECK-1 to CHECK-3, CHECK-6; the existing test that every action is pinned covers
  the rest of CHECK-6); and in `scripts/release-settings.test.mjs`, the test of Dependabot's
  ecosystems (PUB-7) expects `npm` too (PIN-3), and a new test expects the sections of NOTE-1; and a
  test reads `yak.json` and expects `/.husky/_/` in its `carry` list (HOOK-3).
  `scripts/contributing.test.mjs` gains a test that `CONTRIBUTING.md` names `npm ci` and the
  commands of DOC-2 (DOC-1, DOC-2).
- **TEST-2** The plan proves HOOK-2 and HOOK-3 by hand, each read back, in worktrees yak makes
  (`worktree_create`) from a branch that holds this item's files: in a worktree made after
  `npm ci` ran elsewhere and before it runs there, a commit is refused with the `npm ci` line; after
  it runs, a bad message is refused and a good one is committed.
- **TEST-3** The plan proves CHECK-5 on a pull request with a commit that breaks a rule: the
  `Commit messages` check fails, and GitHub shows the pull request cannot be merged. The commit is
  then reworded on the branch, and the check passes.

## Alternatives considered

- **CI only, as the work item first said, with crate-ci's `committed`.** One Rust binary, no npm.
  Rejected (owner): a session learns of a bad message only after pushing, and `committed` has
  neither the spell check nor the owner's other rules.
- **An instruction to agents only,** in `CLAUDE.md` or `.claude/rules/yak/`. `CONTRIBUTING.md`
  already states the rule and `CLAUDE.md` points to it; sessions still missed it. An instruction
  stops nothing (owner, for covering both hook and CI; session's call, for adding no rule file).
- **A Node script with no dependencies,** matching every rule but the spell check. It keeps
  `CONTRIBUTING.md`'s "nothing beyond Node" for the whole repository. Rejected (owner): the owner
  wants the real commitlint and cspell, and the same rules as the other projects.
- **The JavaScript repositories' rules alone,** without Husky.Net's. Rejected (owner): the
  Husky.Net additions are rules the owner means to add to the other projects too.
- **Husky.Net's 80-character subject.** Rejected (owner): commitlint's 72 wins.
- **A committed hook folder without husky,** `core.hooksPath` pointing at it, so every worktree of a
  branch that holds it runs the hook however the worktree was made. Rejected (owner): husky with
  yak's carry closes the same gap for every worktree yak makes, and matches the owner's JavaScript
  repositories.
- **A hook that warns and lets the commit through when the tools are missing,** leaving CI to catch
  it. Rejected (owner): worktrees are where the sessions that caused this commit.
- **A package for the commit config now.** Rejected for this item (owner): it is built here shaped
  like one, and lifted out later.
- **Refusing `wip` in CI.** Rejected (owner): see RULE-2.
- **cspell and the body rule left for the extraction item,** as one reviewer of the idea proposed,
  since the harm shown was missing types, not spelling. Rejected (owner): the rules are the owner's
  full set.

## Risks

- **`core.hooksPath` turns off `.git/hooks`.** Once husky sets it, git runs hooks only from
  `.husky/_/`, in every worktree of the clone; a hook someone kept in `.git/hooks` stops running.
  None is kept there for this repository; DOC-1 says so.
- **`fixup!`, `squash!` and `Revert "…"` commits pass unchecked** (RULE-8) and could reach `main`
  without a type. Accepted: they are rare here, and the owner's other repositories accept the same.
- **A fresh worktree refuses every commit until `npm ci` runs there.** Accepted (owner); HOOK-2's
  message names the command, and DOC-1 says it.
- **A worktree whose branch was cut before this item merged has no `.husky/commit-msg`.** husky's
  runner in `.husky/_/` exits without a word when the hook's script is missing, so on such a branch
  nothing is checked, and HOOK-2's refusal cannot happen there. It lasts until the branch takes
  `main` in; CI catches what it commits meanwhile. Accepted (session's call).
- **Each of the owner's machines has no hook until `npm ci` runs there once.** The machine where
  the untyped commits began is one of them. The plan ends with the owner running `npm ci` in the
  main checkout of each machine's clone, read back by a refused bad message (TEST-2); until then CI
  is the only check there.
- **A worktree yak did not make, or made before the carry entry is on its branch, has no
  `.husky/_/`,** and git runs no hook there at all, without a word, until `npm ci` runs in it. The
  work-items rule makes worktrees only through yak; DOC-1 says it; CI catches what such a worktree
  commits. Accepted (owner).
- **`HUSKY=0` in the environment skips the hook,** as `--no-verify` does. CI catches it.
- **A clone where `npm ci` never ran has no hook.** The setting lives in the clone's git config,
  which only `npm ci` writes. CI catches what such a clone commits (CHECK-1, CHECK-5).
- **The word list misses a word, and an ordinary commit is refused.** CONF-4 seeds it from every
  message on `main`; RULE-9 and DOC-2 name the fix, and the fix is one line in the same pull
  request.
- **A Dependabot body changes shape, or another bot starts committing.** RULE-8 knows Dependabot by
  its sign-off line, which GitHub writes on every Dependabot commit. A new bot's commits fail the
  check until RULE-8 covers it, which the failed check makes plain.
- **Someone adds Dependabot's sign-off line to skip the check.** Only the owner and the owner's
  sessions commit here; accepted.
- **A compromised npm package.** The packages run only in the hook and in a job that uploads
  nothing, with no secret and a read-only token, and with install scripts off in CI (CHECK-3,
  CHECK-6). The lockfile pins every package below the ones PIN-1 names.
- **The root `package.json` changes how npm behaves in the repository's scripts,** such as the
  packing or the dry-run publish. PIN-4 requires the five target jobs and the rehearsal to pass
  unchanged.
- **The live ruleset drifts from `main.json`.** CHECK-5 has it read back once set, as PROT-3 asks
  of every such setting.
- **A .NET repository may not resolve the cspell plugin through `npx` without a `package.json` of
  its own.** CONF-2 promises only that the rules need no JavaScript hook runner; how a .NET
  repository installs the packages is the extraction item's question.
- **`wip` commits reach `main` and miss the release notes.** Accepted (owner).

## Left to the builder

- The folder's name and place for CONF-1, its file names, and the word list's file name and place
  for CONF-4.
- The exact wording of RULE-9's messages and HOOK-2's line.
- Which parts of RULE-4 to RULE-6 use commitlint's own rules (`subject-min-length`,
  `subject-case`, `subject-full-stop` and the like) and which need a custom rule in the plugin of
  CONF-1 (the subject's length after the type and scope, trailing white space, the body lines).
- How RULE-9's last lines are printed: a help link to DOC-2's section, set in the root config of
  CONF-5, or a formatter.
- The group's name in PIN-3.
- Whether the root `package.json` is an ES module package, so long as PIN-4 holds.
- Which three of the 28 untyped commits TEST-1a uses.

## Amendments

### 2026-12-15: yak's carry setting is not a file of the repository

HOOK-3 says this repository's `yak.json` gains `/.husky/_/` in its `carry` list and that `yak.json`
is committed, and TEST-1b has a test in `scripts/` read it. Planning found that `yak.json` is not
committed: yak keeps it out of git through the clone's `.git/info/exclude`, as it does in yakshaver.
A test in `scripts/` that reads it would fail in CI, where the checkout has no `yak.json`. Nor does
anything carry `yak.json` from one of the owner's machines to another today; whether something
should is a decision for yakshaver, outside this item (owner). yak's code reads the carry list only
from the local main checkout's `yak.json` (yakshaver's
`packages/core/src/work/carry/carry-into-worktree.ts`, `mainCarryList`, on yakshaver's `main` on
2026-12-15), so: the entry is added on each machine, and adding it where it is already there changes
nothing.

The hook's reach still rests on a setting outside git, as the Intent's cause did; CI stays the
backstop wherever the setting is missing. The Risks entry on "a worktree yak did not make, or made
before the carry entry is on its branch" now reads: a worktree yak did not make, or made on a
machine whose main checkout's `yak.json` lacks `/.husky/_/`, or made before `npm ci` ran in that
machine's main checkout, even when it ran in another worktree, has no `.husky/_/` and runs no hook,
without a word, until `npm ci` runs in it or yak carries the folder into it when the worktree is
next resumed; CI catches what it commits. Where the entry is missing, yak offers `.husky/_/` and
`node_modules/` when it makes or resumes a worktree; declining `.husky/_/` records `!/.husky/_/`,
which turns the hook off on that machine for good, so it is always accepted, and TEST-4's read-back
of `yak.json` catches a decline. And yak copies a carried folder file by file, writing only the
files a worktree lacks, so after a husky upgrade an older worktree keeps its old files until `npm
ci` runs in it.

Here the **main checkout** is a clone's first working folder: the one that holds the `.git` folder,
and the one `git worktree list` names first; every other worktree of the clone is made from it.
Where Alternatives and DOC-1 say yak's carry reaches every worktree yak makes, read: every worktree
yak makes from a main checkout whose `yak.json` carries `/.husky/_/`, once `npm ci` has run in that
main checkout.

- **HOOK-5** Replaces HOOK-3's sentences on `yak.json`; the rest of HOOK-3 stands. On each of the
  owner's machines, the carry entry `/.husky/_/` is added to the main checkout's `yak.json` with
  yak's own command: the session's tool `project_carry-add`, or `yak project carry-add /.husky/_/`
  at a terminal. So is `!/node_modules/`, which declines `node_modules/`: once `npm ci` has run in
  the main checkout, yak would otherwise offer to copy it into each new worktree, and declining it
  stops that offer, saves copying a large folder that goes stale when the lockfile moves, and leaves
  a fresh worktree without the tools, so TEST-4's refusal shows the carry worked (session's call).
  yak copies each carried path from the main checkout into each worktree it makes (yakshaver's
  `packages/core/src/work/worktrees.ts`, `ensureWorktree`'s call to `carryIntoWorktree` with the
  main checkout's path), so `.husky/_/` reaches a new worktree only once `npm ci` has run in the
  main checkout. This replaces HOOK-3's "once `npm ci` has run in any worktree of the clone": the
  main checkout is the one that must have run it.
- **TEST-4** Replaces TEST-1b's test that reads `yak.json`; the rest of TEST-1b stands. On each of
  the owner's machines, the main checkout's `yak.json` is read back and its `carry` list holds
  `/.husky/_/` and `!/node_modules/`; then, once `npm ci` has run in the main checkout, TEST-2's
  live check is run there: a fresh worktree yak makes has no `node_modules`, so a commit refused
  with the `npm ci` line shows husky's folder was carried into it; had it not been, git would run no
  hook and the commit would go through (session's call).
- **TEST-5** Replaces TEST-2's "in a worktree made after `npm ci` ran elsewhere": the worktree is
  made by yak after `npm ci` ran in the main checkout. TEST-4 and TEST-5 run after this item's pull
  request has merged, in this order on each machine: the main checkout takes `main` in (`git pull`),
  so it holds this item's `package.json`; `npm ci` runs there; then yak makes the worktree. Until
  the merge, the hook is tried only in this item's own worktree, and the `Commit messages` job runs
  on this item's own pull request; that is what the owner validates before review and merge. TEST-4
  and TEST-5 are checks after the merge that the record does not gate, as CHECK-5's live ruleset and
  TEST-3, which needs it, are: they change no file, only each machine's carry setting, so where one
  fails on a machine, the entries are added there and it is run again, with no new pull request
  (session's call).
- **DOC-3** Adds to DOC-1: `CONTRIBUTING.md` says the carry entries are a setting of yak's, in the
  main checkout's `yak.json`, not a file of the repository; that yak copies `.husky/_/` from the
  main checkout, so `npm ci` runs there first; that each machine adds the entries once, with `yak
  project carry-add /.husky/_/` and `yak project carry-add '!/node_modules/'`, and checks them in
  the main checkout's `yak.json`; that `.husky/_/` is never declined when yak offers it; and that
  after a husky upgrade, `npm ci` runs again in each older worktree (session's call).
