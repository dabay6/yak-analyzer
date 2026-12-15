# A release pull request that is merged and left untagged: tag it, and never miss one again

**Status:** draft.

**Work item:** `2026-12-14-unblock-releases-untagged-0-18-1`. No issue.

**Amends:** `docs/specs/2026-11-11-skeleton-and-release-pipeline-design.md` (**the pipeline spec**
below): PUB-1 and PUB-2, which speak of one release pull request, now one per package (SPLIT-1); and
CI-1, whose jobs on a push to `main` gain one (CATCH-1). Where they say "the release pull request", read "a package's
release pull request"; this spec is the record of the change, and their text is not rewritten.

**Builds from:** the analyzer's design spec, `docs/specs/2026-11-10-in-house-code-analyzer-design.md`
in the yakshaver repository: REL-1 and REL-2 (the npm packages and where they are published). This
item changes none of its requirements; it makes releasing them work again.

How to read the marks: **owner** marks what the owner decided in this item's brainstorm, which is on
the work item's record (`yak work brainstorm-show --item 2026-12-14-unblock-releases-untagged-0-18-1`).
Everything else is the **session's call**: the session that wrote this spec decided it, and the owner
has not ruled on it. **The builder** is whoever writes this item's plan and code from this spec.

## Intent

Release pull request #97, version 0.18.1 of the analyzer, was merged on 2026-12-12 (merge commit
`e423a71`) and never tagged. release-please marks the release pull request it opens with the label
`autorelease: pending`; after the merge, on the run of the merge commit, it finds the merged pull
requests with that label, makes each one's tag and GitHub release, and relabels it
`autorelease: tagged`. Before it opens or updates a release pull request, it looks for merged ones
still labeled pending, and when it finds one it stops. #97 still carries the label; v0.18.1 is neither a
tag, a GitHub release nor an npm version. On every push to `main` since, release-please logs "There
are untagged, merged release PRs outstanding - aborting" and does nothing else, and its job still
ends green. So nothing merged after #97 (#99, #100, #101) can be released, and nobody was told.

**The cause.** In this repository release-please groups every package into one release pull request,
on the branch `release-please--branches--main`. #97 was the first such pull request to hold the
analyzer alone, with no reader. Its notes had one section, headed `0.18.1` with no component, since
the analyzer's tags carry none (`include-component-in-tag: false`). When release-please reads back a
merged pull request whose notes hold a single release with no component, it takes the pull request
for a one-package pull request and matches the release to a package by the component in the
branch's name: a branch `release-please--branches--main--components--<name>` names the component
`<name>`, and the release goes to the package whose component is `<name>`. The grouped branch names
none, the analyzer's component is its `package-name`,
`yak-analyzer`, so nothing matched (its log: "PR component: undefined does not match configured
component", once per package) and no tag was made. Earlier grouped pull requests (#85, #93) held a
reader too, had a component on every section, and were read back correctly. This was found in
release-please 17.6.0's source (`strategies/base.js`, `buildRelease`), which the pinned action v5.0.0
ships, and is unchanged in 17.12.0, the latest; upgrading does not fix it.

Before the readers had release components, the analyzer's release pull request was on the branch
`release-please--branches--main--components--yak-analyzer` and was read back correctly. With one
release pull request per package, every package's pull request is on a branch that names its
component again.

The work does three things, in an order that matters (UNBLOCK-1):

1. It fixes the cause, so a release pull request holding only the analyzer is tagged on its own
   (owner: fix the cause if it is known, not only detect it).
2. It makes a merged release pull request left untagged show as a red run on `main` (owner), and
   writes down the hand fix that run points to.
3. It releases 0.18.1 by hand once, published to npm (owner), with the `--direct` feature from #98 in
   its notes, so that the next release pull request can carry #99 to #101.

## Goals, non-goals and anti-goals

**Goals:**

- #99 to #101 can be released, through a release pull request of their own (owner: the priority).
- A merged release pull request that is still `autorelease: pending` is impossible to miss: every
  CI run on `main` is red while it lasts (owner: a red run; session's call: every run, not only the
  merge's).
- A release pull request holding only the analyzer is tagged by release-please, with no step by hand.
- 0.18.1 is tagged, has a GitHub release and is on npm (owner), with `--direct` in its notes.

**Non-goals:**

- Upgrading release-please or its action: it does not change the cause.
- Making commits that are not Conventional Commits show up in release notes. That is the work item
  `2026-12-13-ci-conventional-commits-check`; here `--direct` is added to 0.18.1's notes by hand,
  once.
- Telling the owner anywhere but a failed run, which GitHub already mails to whoever pushed.

**Anti-goals,** failures even if it technically works:

- A check that goes red on a healthy release, such as when two runs on `main` overlap and one of them
  is still tagging the pull request it merged. A check that cries wolf gets ignored, which is how #97
  went unseen.
- A check that is skipped, and so looks green, because the release-please job before it failed.
- A fix that changes the analyzer's tags from `v0.x.y`, which the publishing job and every earlier
  release depend on (pipeline spec PUB-2a).
- Doing the hand release before the fix lands: release-please would then open another grouped pull
  request holding only the analyzer, and the same thing would happen to it.

## Requirements

### One release pull request per package

- **SPLIT-1** `release-please-config.json` sets `"separate-pull-requests": true` at its top level, so
  release-please opens one release pull request per package that has something to release: the
  analyzer's on `release-please--branches--main--components--yak-analyzer`, and each reader's on a
  branch naming its component (owner: separate pull requests are acceptable). Every package's
  settings stay as they are; in particular the analyzer's tag stays `v` and the version.
- **SPLIT-2** `scripts/release-settings.test.mjs` asserts SPLIT-1's setting, so that removing it
  fails a test that names why.

### A red run while a release pull request waits for its tag

- **CATCH-1** A job of its own in `.github/workflows/ci.yml` runs on every push to `main`, after the
  release-please job, and runs when that job failed but not when the run was cancelled. It lists the
  merged pull requests that still carry the label `autorelease: pending`, and fails when one counts
  under CATCH-3. It covers every package's release pull requests, not only the analyzer's.
- **CATCH-2** The job uses the workflow's own token, outside any environment, with two rights, both
  to read: the repository's contents, and pull requests. It has no right to write; it never uses
  `RELEASE_PLEASE_TOKEN`, which the release-please job alone holds (pipeline spec PUB-1a). It is not
  a check a pull request needs to merge, since it does not run on pull requests.
- **CATCH-3** A merged pull request still labeled `autorelease: pending` counts when its merge
  commit is this run's commit or in its history. This run's release-please job, which finished
  before the job starts, tags every merged pull request it finds pending, not only the one its own
  commit merged; so a pull request in this run's history that is still pending is one release-please
  has had its chance at and left. A pull request merged after this run's commit is left out: a later
  run's release-please has yet to see it. This needs no fact about another run, so overlapping runs
  on `main`, and a merge whose run GitHub is still creating, cannot turn it red.
- **CATCH-3a** Before a pull request counts, the job reads its labels again from the pull request
  itself, not from the list, so a list that lags behind release-please's relabel cannot turn a
  healthy release red.
- **CATCH-4** The rule that decides which pull requests count is code a test runs without GitHub,
  from a list of pull requests and the commits in this run's history given to it.
- **CATCH-5** When the job fails, its message names each pull request that counts, by number, title
  and merge commit, says it was merged and never tagged, says whether this run's release-please job
  failed or passed, and points to the entry "A merged release pull request is not tagged" under
  "When a release fails" in `CONTRIBUTING.md` (DOCS-2). When it passes it prints what it checked:
  the number of merged pull requests still marked pending, and any it left out under CATCH-3, so a
  run that checked nothing can be told from one that found nothing. A pull request's title reaches
  the message only from what `gh` returns at run time, never through an expression the workflow
  file expands, so a title cannot inject a command.
- **CATCH-6** `scripts/workflow.test.mjs` asserts CATCH-1's and CATCH-2's shape: it runs only on a
  push, after the release-please job when that job passed or failed but not on a cancelled run, with
  CATCH-2's rights and no others, and without `RELEASE_PLEASE_TOKEN` or an environment.
- **CATCH-7** `scripts/contributing.test.mjs` asserts the entry's bold title, "A merged release
  pull request is not tagged", under "### When a release fails", so CATCH-5's message never points at
  an entry that is gone.

### The written fix

- **DOCS-1** "Releasing" in `CONTRIBUTING.md` says that each package has a release pull request of
  its own, the analyzer's and each reader's, and that merging one releases that package alone. Each
  merge is its own commit and its own run on `main`, whose publishing job publishes only the releases
  tagged on that commit (pipeline spec PUB-2a), so each release waits for its own approval. "The readers' releases"
  says a reader's release pull request is its own, where it now says a reader has an entry in the
  release pull request.
- **DOCS-2** "When a release fails" in `CONTRIBUTING.md` gains the entry "A merged release pull
  request is not tagged", for when CATCH-1's job is red. When the red run's release-please job
  failed, the fix is to run that job again, which tags the pull request as usual. Only when it
  passed and the pull request is still pending does the entry give the hand fix, done by the owner,
  an administrator. Pipeline spec PROT-1a lets only the release-please job create a release tag; the
  ruleset that enforces it, `.github/rulesets/release-tags.json`, lets the repository's
  administrators bypass it (asserted in `scripts/workflow.test.mjs`), and this hand fix is the one
  use of that bypass this spec makes. The steps, with `gh` as the administrator: make the package's
  tag and GitHub release together, on the pull request's merge commit, with
  `gh release create <tag> --target <merge commit> --title <title> --notes-file <file>`, which makes
  the same lightweight tag release-please makes. The tag and title are release-please's: `v0.18.1`
  for the analyzer, and `yak-reader-csharp-v0.2.0` with the title `yak-reader-csharp: v0.2.0` for a
  reader. The notes are that version's section of the package's `CHANGELOG.md`, which is also its
  section of the pull request's body. Then relabel the pull request with
  `gh pr edit <number> --remove-label "autorelease: pending" --add-label "autorelease: tagged"`;
  release-please then no longer finds it, and stops aborting; then run again every
  job of the merge commit's CI run, which publishes through the usual approval (pipeline spec
  PUB-2a), and push to `main` or run the release-please job again so the next release pull request
  opens. It says to find the cause before the next release, since the next release pull request may
  meet it too.
- **DOCS-3** `CHANGELOG.md`'s 0.18.1 section gains a `### Features` heading before its
  `### Bug Fixes`, as release-please orders them, holding this one line for `--direct` from #98:
  `* **impact:** list every direct use of a change with --direct ([64ff400](https://github.com/dabay6/yak-analyzer/commit/64ff400a60230665d26e949d010fe567cd28e43f))`. #98 was merged before #97, so the feature is in
  `e423a71` and is part of 0.18.1; its commits were not Conventional Commits, so release-please left
  it out.

### The hand release of 0.18.1, once

- **UNBLOCK-1** The steps happen in this order (owner):
  1. The pull request holding SPLIT-1 to DOCS-3 merges. Its own run on `main` is red under CATCH-1,
     since #97 is still pending, and release-please still aborts: both are expected.
  2. The owner makes the tag and GitHub release `v0.18.1` on `e423a71`, with the notes of 0.18.1
     as DOCS-3 leaves them in `CHANGELOG.md`, and relabels #97 `autorelease: tagged`, as DOCS-2
     says.
  3. The owner runs every job of `e423a71`'s CI run again, and approves the publishing job, which
     publishes 0.18.1 to npm (owner); the `release-notes` job then adds its line to the release's
     notes.
  4. Step 3's release-please job, reading `main` with SPLIT-1 in place, opens the analyzer's own
     release pull request on SPLIT-1's branch, with #99 to #101 in it; the next push to `main` does
     it if not, and its CATCH-1 job is green.
- **UNBLOCK-2** The pull request for this work says, in its description, the steps of UNBLOCK-1 that
  follow its merge. No grouped release pull request is open, and none can open while #97 is pending,
  since release-please aborts before opening one; so none needs closing.

## Alternatives considered

- **Upgrading release-please.** The read-back that failed is the same in 17.12.0, the latest, as in
  the 17.6.0 the pinned action ships. It cannot fix the cause.
- **`include-component-in-tag: true` on the analyzer.** Every section in a grouped pull request would
  carry a component, and #97 would have been read back. But the analyzer's tags would become
  `yak-analyzer-v0.x.y`: the publishing job finds a release by `v` and the version (pipeline spec
  PUB-2a), the tag rule, the notes job and every earlier release use that form, and users see it.
  Too much moves to fix a read-back.
- **Dropping the analyzer's `package-name`.** With no component name for the root, a componentless
  section might match it. It rests on how release-please's rust strategy falls back to reading
  `Cargo.toml` for a name, which nothing here controls or tests, and on behavior the source does not
  promise.
- **Detecting only, and tagging by hand each time.** The owner asked for the cause to be fixed when
  it is known (owner). It is known, and the fix is one setting.
- **Making the release-please job itself fail when it logs "aborting".** It would read a third-party
  action's log text, which can change with any release, and it would not name the pull request or
  the fix. A job that asks GitHub for the pending pull requests rests on the label release-please
  documents.
- **A red run only on the merge's own run.** One red run that the next push turns green is how #97
  went unseen for two days (session's call).
- **A scheduled check, or a mail or issue opened by a workflow.** A red run on `main` already mails
  whoever pushed, and it sits where the owner looks (owner).

## Risks

- **Two runs on `main` overlap.** A later run's check counts a pull request only after its own
  release-please job has had its chance at it (CATCH-3), and reads the label again first (CATCH-3a);
  CATCH-4 makes the rule testable. A narrow window remains: both runs' release-please jobs act on the
  same pull request at once, and the later check reads the label between one making the tag and
  relabeling. That run goes red once, its message says the release-please job passed, and the next
  push is green; it is accepted as too rare to build against (session's call).
- **The check never runs.** A failed release-please job would skip a job that depends on it; CATCH-1
  runs it when that job failed, and CATCH-6 pins it. A passing run prints what it checked
  (CATCH-5).
- **Separate pull requests read back wrongly in some other way.** The analyzer's branch is the one it
  had before the readers existed, whose pull requests were all read back correctly. The first grouped ones (#85, #93) were read back
correctly too, because each held a reader; only #97 failed. A
  reader's pull request has always carried its component. If one still goes untagged, CATCH-1 turns
  `main` red and DOCS-2 gives the fix.
- **Running `e423a71`'s CI run again publishes something unintended.** It publishes only what
  PUB-2a's facts allow: the tag for the version in the tree, 0.18.1, on that very commit, and the
  readers at that commit are already on npm, so nothing else. The publishing job still waits for the
  owner's approval. A run made again uses the workflow file of its own commit, `e423a71`; that file,
  `scripts/release-facts.mjs` and `scripts/lib/run.mjs` are the same there as on `main` when this
  spec was written, so the facts are checked as today. Its release-please job reads its settings and
  manifest from `main` through GitHub's API, not from the commit, so it acts on `main` as it is then,
  with SPLIT-1 in place, which is what step 4 of UNBLOCK-1 wants.
- **The next release pull request gathers commits from too far back.** release-please finds each
  package's last release from the GitHub releases, not from release pull requests: it walks the
  releases, maps a tag with no component to the analyzer (whose tags carry none), and takes the
  release whose version is the manifest's, 0.18.1, and its tag's commit as where the next release
  starts (release-please 17.6.0, `manifest.js`, `buildPullRequests`; tags alone are its fallback).
  So the hand-made release `v0.18.1` on `e423a71` is enough: the analyzer's next pull request holds
  only what came after it, #99 to #101, though #97 is never read back.
- **0.18.1 lists a feature though it is a patch release.** Under `bump-minor-pre-major` a feature
  would have made it 0.19.0, had release-please seen `--direct`. The version is already 0.18.1 in the
  tree and in the merged pull request, and `--direct` shipped in that commit, so the notes say what
  0.18.1 holds rather than renumbering it (session's call).
- **0.18.1 is published two days late, and 0.18.1's notes differ from what release-please wrote.**
  Both are by the owner's choice; DOCS-3 puts the same line in `CHANGELOG.md` as in the GitHub
  release, so they agree.
- **A change to `release-please-config.json` is read by the release-please on `main`, not on the pull
  request.** It cannot be tried before it merges. The merge's own run aborts on #97 anyway, so the
  first run that exercises SPLIT-1 is UNBLOCK-1's step 4, which the owner watches.

## Left to the builder

- How the job learns this run's history for CATCH-3 (a checkout deep enough to hold the merge
  commits, or `git merge-base --is-ancestor`), never by how long ago a pull request was merged,
  since a guess at a time is what makes a check cry wolf.
- Whether the rule lives in a script under `scripts/` with its own test, or in an existing one, and
  how the job lists the pull requests. What exists to build on: `RELEASES`, `taggedCommit` and
  `thisCommit` in `scripts/lib/run.mjs`, as `scripts/release-facts.mjs` uses them, and the `gh` calls
  with the workflow's own token in the `release-notes` job of `ci.yml`. `docs/plans/2026-11-11-skeleton-3-first-release.md` uses
  `gh pr list --label "autorelease: pending"`, which lists open pull requests only; the job needs
  the merged ones (`--state merged`).
- The job's key and name, and the wording of its messages, within CATCH-5.
- The wording of DOCS-1 to DOCS-3, in the voice `CONTRIBUTING.md` already has.
