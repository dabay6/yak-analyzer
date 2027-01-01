# Publish the pull request's own build on merge

**Status:** draft.

**Work item:** `2027-01-01-publish-the-pull-requests-build`. No issue.

**Amends:** `docs/specs/2026-11-11-skeleton-and-release-pipeline-design.md` (**the pipeline spec**
below). This spec is the record of the change; the pipeline spec's text is not rewritten.

- CI-1: a push to `main` no longer runs the jobs that lint, test, build and pack.
- PUB-2: the release run no longer builds. It publishes the files the merged pull request's run built.
- PUB-2a: the published files are no longer built from the tagged commit itself, but from a commit with
  the same content (TAKE-3). The two facts that decide whether to publish stay: a tag
  for the version is on this run's commit, and that version is not yet whole on npm.
- PUB-3: a target's job can no longer fail on the release run. DOC-1 says what replaces the steps.
- PUB-12: while a release waits for approval, it is the pull request's target jobs that have passed.
- PUB-10 and PUB-17: on a push to `main` the dry run is over the pull request's files (TAKE-5).

PROT-2, the owner's approval of the publishing job, stays as it is (owner).

**Builds from:** the analyzer's design spec, `docs/specs/2026-11-10-in-house-code-analyzer-design.md`
in the yakshaver repository: REL-2 (publishing to npm with provenance) and REL-4 (every released
binary was tested on its own platform). This item changes neither.

How to read the marks: **owner** marks what the owner decided in this item's brainstorm. Everything
else is the **session's call**: the owner has not ruled on it one by one. **The builder** is whoever
writes this item's plan and code.

## Intent

The analyzer is published for five **targets**, each an operating system and processor, as five platform
packages and a main one. The C#, SQL and Python **readers**, programs the analyzer starts to read those
languages, are npm packages of their own. release-please, a GitHub action, keeps a **release pull
request** open for each package with something to release. Merging one makes the tag and the GitHub
release, and a job in the same workflow run then publishes to npm once the owner approves it.

Today that run on `main` first lints, tests and builds everything again on five platforms, though the
pull request's run just did so on the same content. The approval only comes up when that is done, 13 to
20 minutes after the merge in recent runs (52842723766, 53145233879, 53033276363). By then the owner has
moved on to something else and forgets it (owner): the run for 0.20.4 (52815463938) stayed open for 43
hours. The second build also adds a way to fail: 0.20.3 never reached npm, because its Windows job on
`main` hung until GitHub stopped it after 6 hours (run 52168427995).

So the release run stops building. It publishes the files the pull request built and tested (owner), and
the approval comes up while the owner is still there. For an approval forgotten all the same, a
reminder shows when a Claude Code session starts in this repository (owner).

## Goals, non-goals and anti-goals

**Goals:**

- Lint, test and build run on the pull request, for each platform, and nowhere else (owner).
- The files published to npm are the ones the merged pull request's run built (owner).
- The approval is ready within about 3 minutes of the merge.
- The owner is told of a release that waits for a forgotten approval (owner).

**Non-goals:**

- Publishing with no approval. The owner first asked for it, then chose to keep the approval for now.
- Publishing a version that was skipped. Each version is built from everything on `main`, so the next
  version of the same package holds what the skipped one did (owner: that is enough).
- Finding why the Windows job hung. CI-10 only bounds the cost.
- A reminder of a release whose run failed before the approval. That run is red, and GitHub mails it.
- A reminder outside a Claude Code session in this repository (owner: accepted).

**Anti-goals,** failures even if it technically works:

- Publishing files whose content is not exactly what was merged.
- Building on `main` as a fallback, which would bring the wait back unseen.
- A reminder that shows when nothing waits, or that stops a session, or noticeably delays one while
  GitHub answers.

## Requirements

### What runs where

- **CI-10** The jobs that pack the main package, pack the readers, build and test each target, and
  rehearse the publishing run on pull requests only (owner). Their names stay, since the rule on `main`
  requires them by name. Each target's job stops after 60 minutes; the slowest of three recent
  runs took 21 (`darwin-x64`; runs 53145642204, 53033644877 and 52986323800).
- **CI-11** The pull request's run also keeps a record of the git tree it built: the hash git gives to
  the whole content of the checkout (`HEAD^{tree}`), as an artifact of its own. The job that rehearses
  the publishing keeps it, since that job runs only when every packing job passed. An **artifact** is a
  file a run stores on GitHub, kept 90 days here. The jobs check out GitHub's trial merge of the pull
  request into `main`, not the branch itself, so the run has to say what it built.

### Taking the pull request's files

- **TAKE-1** On every push to `main`, release or not, one new job finds the merged pull request's run,
  checks it and brings its packed files into this run. Running on every push means a real release is
  never its first use.
- **TAKE-2** The job asks GitHub for the pull request whose merge commit is this run's commit. It takes
  the newest run of `ci.yml`, started by the `pull_request` event on that pull request's last commit,
  that passed as a whole. It does not look at the commit's parents, since a rebase merge has no second
  one. GitHub can take a moment to link a commit to its pull request or to record a run's result, and
  can fail to answer, so the job asks again for up to a minute before it fails.
- **TAKE-3** The tree that run recorded must equal the tree of this run's commit. This is what stands in
  for PUB-2a's "built from the tagged commit": the content is the same, though the commit's hash is not.
  One trace of that stays: the debug files (`.pdb`) of the C# and SQL readers link to their sources at
  the commit they were built from, so they will name the trial merge. That was read from the files of
  run 53145642204. It is accepted, since that commit's content is the same and only a debugger follows
  the link.
- **TAKE-4** When there is no such pull request or run, when its files have expired or are incomplete,
  when the trees differ, or when GitHub does not answer, the job fails, and nothing is published. Its
  message says which of these it was, names the pull request and the run where it has them, and points
  to the steps in `CONTRIBUTING.md` (DOC-1). It never builds.
- **TAKE-5** The job then runs the publishing's dry run, npm's publish without sending anything
  (`scripts/dry-run-publish.mjs --all`), over all the files. That is also what checks that none is
  missing, and it takes under half a minute. It then uploads the files again as this run's own artifacts
  under the same names, and the publishing job downloads them as it does today. So the publishing job
  needs no new rights, and the files last 90 days from the merge. The new job can read the repository,
  its runs and its pull requests, and can write nothing.
- **TAKE-6** The publishing job waits for the new job and for the job that decides whether there is
  something to publish. Its approval, its environment, its order and its skipping of what is already
  published stay. So do release-please, the check for an untagged release, the release notes and the
  checks that install from npm.
- **TAKE-7** The line the run adds to a release's notes also links the pull request's run that built the
  files. npm's provenance, its public record of where a package came from, names the run on `main` that
  published them, so this link is what leads to the build.

### The reminder

- **WAIT-10** When a Claude Code session is started or resumed in this repository or one of its
  worktrees, a hook checked in with the repository asks GitHub for the runs on `main` waiting for the
  publishing job's approval. For each release tagged on such a run's commit, the owner sees one line
  with the tag, how long it has waited and the address to approve it: "v0.22.0 has been waiting for your
  approval for 2 days: <address>" (owner).
- **WAIT-11** Claude gets the same lines, and is told to repeat them in its first reply (owner).
- **WAIT-12** When nothing waits, the hook shows nothing (owner). Nor does it when GitHub says the
  signed-in account cannot approve the run, as for anyone else who works on a clone. Someone with no
  signed-in `gh` does get WAIT-14's line, since silence would hide a broken reminder from the owner too.
- **WAIT-13** When a newer version of the same package is waiting too, or is already on npm, the older
  one is not offered for approval. Its line says that the newer version includes it and that its run can
  be rejected. A newer version that is only tagged does not count: its files may be impossible to
  publish (TAKE-4), and the older one is then still worth approving. Approving an older version after
  the newer one is published does no harm: npm refuses to publish a version lower than the latest (tried
  on 2027-01-01 with the npm the job uses, 11.21.2).
- **WAIT-14** The whole hook takes at most 5 seconds. One such question to GitHub took 0.4 seconds on
  2027-01-01, so only a network that does not answer comes near the limit. When it cannot ask GitHub,
  because `gh` is missing, not signed in or offline, or has no answer in that time, it shows the owner
  one line saying that it could not check and why, and the session goes on. Claude is not told to repeat
  that line. When GitHub
  answered and only npm did not, or not in time, a waiting release is offered for approval as usual. The hook only reads.

### The guide and the settings

- **DOC-1** "Releasing" in `CONTRIBUTING.md` says what is now true: the files come from the pull
  request's run, and the approval comes up minutes after the merge. It says what to do in these cases:
  - **GitHub did not answer:** run the failed job on `main` again. The message says when this is the case.
  - **The new job found no run that passed, or files are missing:** run every job of the pull request's
    run again, since running only the failed ones makes no new files for the jobs that passed. Then run
    the failed job on `main` again. GitHub allows this for 30 days after a run first
    started, and the trial merge it builds can still be fetched then: those of #64 and #86 could be on
    2027-01-01, 25 days after they were made.
  - **That is not possible, or the trees differ:** edit the GitHub release to say the version was not
    published to npm. The next version carries its changes. On a merge that released nothing there is
    nothing to put right for npm, and the next push to `main` runs the job afresh.
  - **An approval was forgotten:** approve it late, or, when a newer version of the same package is out or
    about to be, reject it and edit the GitHub release the same way. GitHub fails a run that has waited
    30 days. This holds for a reader too, whose skipped version is made up for only by that reader's own
    next version, never by the analyzer's.

  Of the cases under "When a release fails", these replace "A target's job fails after the merge". The
  others stay.
- **SET-1** The live GitHub rule on `main` does not require "Pack the readers", though
  `.github/rulesets/main.json` lists it (read on 2027-01-01). Before this work's pull request is merged,
  the owner brings the live rule in line with the file, and the builder reads it back. Until then a pull
  request can merge with that job failed: the rehearsal that needs it is then skipped, and GitHub counts a
  skipped job as passed. TAKE-2 refuses the files of such a run.
- **TEST-10** The scripts' tests cover the choice of the run and each failure of TAKE-4. They cover what the
  reminder shows when nothing waits, when one release waits, when a newer version replaces a waiting one
  (WAIT-13), when the account cannot approve (WAIT-12) and when GitHub or npm cannot be asked (WAIT-14).
  None of them asks GitHub or npm. The workflow's and the guide's tests are brought up to date with this
  spec.

## Alternatives considered

- **Publish on merge with no approval.** The owner's first request, as the approval kept being
  forgotten. Whatever can merge as the owner could then publish for good, such as release-please's token
  or a Claude session with the owner's `gh` login. The owner kept the approval once the wait before it,
  which causes the forgetting, was going away.
- **Keep building on `main`, and only add the time limit and the reminder.** Much smaller. It keeps the
  wait that makes the owner forget, and the second build that lost 0.20.3.
- **Compare the merged tree with the pull request's last commit, with no record of the tree.** One
  artifact fewer. It is right only while the rule on `main` requires an up-to-date branch, since the
  jobs build the trial merge.
- **Let the publishing job download from the pull request's run itself.** No second upload. It would
  give the one job that can publish more rights, and the lookup would first run on a real release.
- **Remind through a GitHub issue or a failed scheduled run.** It reaches the owner on days with no
  session. It is one more GitHub notification, which the owner can easily miss.

## Risks

- **The wrong files are published.** Handled by TAKE-2 and TAKE-3, and by the approval. A pull request
  from a fork runs its own copy of the workflow, but only the merged pull request's run is taken, and its
  workflow file is part of the tree that must match.
- **A tag exists and its files cannot be had.** DOC-1's first two cases. Nothing is half published.
- **A release pull request stays open until its files expire.** release-please updates it on most merges,
  which starts a new run, and the rule on `main` makes it current before it merges. TAKE-4 catches the
  rest.
- **The change fails on its first push to `main`.** Its own pull request's run already records the tree,
  so TAKE-1 runs on that merge, which releases nothing.
- **npm stops taking tokens.** npm's page says direct publishing with a token ends in January 2027,
  without a day. 0.20.4 was published by trusted publishing, npm's way without a token, so the analyzer
  does not depend on one. What a new package does instead is outside this item.
- **The owner never opens a session here.** Accepted (owner). The next version makes up for it.

## Left to the builder

- The names of the new job, its script and the artifact of CI-11.
- How the hook hands its lines to the owner and to Claude, checked against Claude Code's current
  documentation.
- The exact wording of messages and of the guide.
