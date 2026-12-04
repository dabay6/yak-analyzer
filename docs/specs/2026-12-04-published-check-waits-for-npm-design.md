# The check of a published release waits long enough for npm to serve the new version

**Status:** draft.

**Work item:** `2026-11-13-published-check-waits-for-npm`. It answers no issue.

**Amends:** `docs/specs/2026-11-11-skeleton-and-release-pipeline-design.md`, its requirement PUB-9
(section "Releasing"), where it says the check "waits and tries again for a few minutes while
npmjs.com catches up". This spec replaces that wait. Everything else PUB-9 and PUB-15 say stays.

**Builds from:** the skeleton spec above. This spec covers no requirement of the analyzer's design
spec: it changes how a release is checked after it is published, not what the analyzer does or how it
is shipped.

How to read the marks: **owner** marks what the owner decided in this item's brainstorm, which is on
the work item's record: the log yakshaver keeps of each question, answer and decision of the
brainstorm (`yak work brainstorm-show --item 2026-11-13-published-check-waits-for-npm`). Everything
else is the **session's call**: the session that wrote this spec decided it, and the owner has not
ruled on it. **The owner** is the person who maintains this repository and approves its specs and
pull requests; **the builder** is whoever plans and carries out this spec.

Terms used below:

- **The check** is `scripts/check-published.mjs`, run by the five `Published <target>` jobs of
  `.github/workflows/ci.yml` (job id `check-published`), one per target, after a release is
  published. It installs the main package, `@dabay6/yak-analyzer`, at the release's version from
  npmjs.com into an empty folder, runs the launcher's `--version`, and then reads that the main
  package and the runner's platform package carry provenance (PUB-9, PUB-15).
- **The platform package** is the one of the five `@dabay6/yak-analyzer-<target>` packages that holds
  the binary for the runner's operating system and processor. The main package names all five as
  optional dependencies, so npm installs only the one that fits and skips the others.
- **ETARGET** is the error code npm gives when a package exists but no version matching what was
  asked for is listed. Right after a publish, npmjs.com can go on serving a package's listing without
  the new version for some minutes; an install of that version then fails with ETARGET though the
  version is published and sound.
- **The lag** is that window: from when npmjs.com records a new version to when it serves it to every
  install.

## Intent

Today the check tries the install 10 times, 30 seconds apart: it gives up about 4.5 minutes after its
first try, and the job goes red. Twice the lag has outlasted that:

- **0.2.0, 2026-11-13:** the five checks began installing at 20:24:39, npmjs.com recorded the main
  package at 20:25:44, and the installs kept failing with ETARGET past the last try. Re-running the
  checks later passed.
- **0.10.0, 2026-11-19:** the publishing job ended at 02:10:35, npmjs.com recorded the main package
  at 02:12:40, and installs still failed with ETARGET until at least 02:15:39. A re-run of the failed
  checks then passed.

Each time the packages were fine and the release's own run was red, and the only cure was to re-run
the checks by hand. A red run after a release says "deprecate this version and ship a fix" (PUB-9),
so a false red costs the owner an investigation each release.

This work makes the check wait out the lag: it keeps trying for up to 15 minutes, and only while npm's
answer is the lag's own (owner). It also asks npmjs.com afresh on every try, since a re-run on a new
runner passing fits npm on the runner answering from its own cached listing (owner, on two idea
reviewers' suspicion). Any other failure still fails at once, so a real fault is not hidden behind a
long wait.

## Goals, non-goals and anti-goals

**Goals:**

- A release whose packages are fine gets a green run from its own `Published <target>` jobs, without
  a re-run, when npmjs.com serves the new version within 15 minutes of the check's first try.
- A real fault, anything other than the lag, still fails the check at once, with npm's reason in the
  log.
- While the check waits, the log says so on every try, so the job never looks stuck.

**Non-goals:**

- The publishing job's own wait for the platform packages before it publishes the main package
  (PUB-16: `scripts/dry-run-publish.mjs`, 20 tries 15 seconds apart). It asks `npm view`, not an
  install, and it has not failed so far (session's call, raised in the playback with no objection
  from the owner).
- Retrying a network fault: a dropped connection, a timeout, a server error from npmjs.com. These are
  not the known lag and fail visibly (owner).
- Retrying the provenance read. It runs once, after a successful install has shown npmjs.com serves
  the version (session's call).
- Making the check faster when npmjs.com is quick: a check that passes on its first try takes as long
  as it does today.

**Anti-goals,** failures even if it technically works:

- A check that waits 15 minutes before reporting a fault that has nothing to do with the lag.
- A check that turns green when the version is not installable, by treating an install that left out
  the platform package, or a launcher that answers wrongly, as a pass.
- A log that goes quiet for minutes, or that loses npm's own explanation of a failure.

## Requirements

### What is retried

- **WAIT-1** One try is an install of the main package at the release's version into a new, empty
  folder that holds only a `{"private":true}` manifest, as today. Each try starts from its own empty
  folder, so nothing a failed try left behind (a lockfile, a partial `node_modules`) shapes the next
  (session's call). Every folder is removed before the check ends.
- **WAIT-2** Every try tells npm to check npmjs.com for the package's listing instead of answering
  from the runner's cached copy, with npm's `--prefer-online` setting (owner).
- **WAIT-3** A try whose install fails is retried only when npm's error code is `ETARGET` (owner). A
  try that fails with any other code, or with no code the check can read, fails the check at once
  (owner): network faults included, which today are retried (owner, accepting that trade-off).
- **WAIT-4** A try whose install succeeds but left out the platform package is retried, as the same
  lag (owner, taking the session's suggestion: PUB-16 already makes a never-published platform package
  unlikely). The owner accepts that a platform package that truly is missing waits out the full limit
  before the check fails.
- **WAIT-5** A try whose install succeeds with the platform package ends the retrying. The launcher's
  `--version` check and the provenance reads then run once, unchanged from today (PUB-9, PUB-15): a
  wrong answer from the launcher fails at once.

### How long

- **WAIT-6** The check retries for up to 15 minutes, counted from the start of its first try (owner,
  who prefers that to 10 minutes and finding it is not enough; the slowest lag seen so far was over 5
  minutes). Tries start 30 seconds after the previous one ended (session's call). No try starts once
  the 15 minutes are up; a try that started before then runs to its end (session's call).
- **WAIT-7** The `check-published` job sets `timeout-minutes` to 25, above the 15-minute limit plus a
  try's own time and the steps before it, so a hung npm cannot hold a runner for GitHub's default of
  six hours (session's call).

### What the log shows

- **WAIT-8** npm's own output from every try still reaches the job's log, even where the check
  captures it to read the error code (session's call).
- **WAIT-9** Before each retry the check prints one line naming the try that failed, the minutes since
  the first try began, and why it is retrying: npm answered ETARGET, or the install left out the
  platform package by name (session's call).
- **WAIT-10** When the 15 minutes are up, the check fails with a message that names the package and
  version, how long it tried, that npmjs.com still did not serve the version (or the platform
  package), and that re-running the failed `Published` jobs later checks again (session's call).
- **WAIT-11** When a try fails with a code that is not retried, the check fails with a message that
  names the package and version and npm's code, or says npm gave none (session's call).

### Telling ETARGET apart

- **WAIT-12** The install keeps using the runner's own npm, the one bundled with the job's Node
  22.18.0 (npm 10.x), as a user's npm would install it; not the pinned publishing npm,
  `npm@11.21.2`, that `isPublished` in `scripts/lib/run.mjs` uses (session's call).
- **WAIT-13** Before the check relies on a way of reading npm's error code, the builder runs that npm
  against a version of `@dabay6/yak-analyzer` that does not exist, which npm answers with ETARGET,
  and records what it prints and on which stream. The check reads the code the way that run showed
  (for example from npm's `--json` error output, as `isPublished` reads `E404`), and the recorded
  output is what the tests of WAIT-14 feed it.

### Tests

- **WAIT-14** The decision the check makes after each try (pass, retry, or fail at once, and with
  which message) and the 15-minute limit are covered by tests that run under `node --test` with the
  repository's other script tests, with no network and without waiting real minutes. They cover at
  least: ETARGET retried; another code failing at once; no readable code failing at once; an install
  without the platform package retried; a successful install ending the retries; no try started once
  the limit is up.

## Alternatives considered

- **A larger try count instead of a time limit.** Raising `TRIES` from 10 to 30 is a one-line change,
  but how long 30 tries take depends on how long each install runs, so the limit the owner chose, 15
  minutes, would be only roughly kept. A deadline says what the owner decided (session's call).
- **Retrying every failure, as today, only for longer.** Simplest, but a real fault (a broken package,
  a bad manifest) would wait out the full 15 minutes before going red. The owner chose to retry only
  ETARGET.
- **Also retrying network faults.** A brief blip would then not fail a release's check. The owner
  declined: ETARGET is the known lag, a network fault is an unknown and should be seen.
- **Failing at once when the platform package is left out, as today.** It keeps the retry rule to one
  case, but npm skips an optional dependency whose version is not yet served and still exits 0, so the
  lag can show up this way too. The owner took the session's suggestion to retry it.
- **Waiting a fixed time before the first try.** Sleeping, say, 10 minutes after the publish would
  slow every release, quick ones included, and still fail a lag longer than the sleep.
- **Asking `npm view` for the version until it answers, then installing once.** `npm view` and an
  install can be answered by different caches on npmjs.com's side, so a version `npm view` lists can
  still fail to install; only the install shows what a user's npm will get. It would also add a second
  npm the check depends on.
- **A fresh npm cache folder (`--cache`) per try instead of `--prefer-online`.** It rules out the
  runner's cache more thoroughly, but downloads everything again on each try; `--prefer-online` is one
  setting that makes npm check npmjs.com's listing while still using cached package files.

## Risks

- **The runner's npm may not report ETARGET in a form the check can read.** If the check cannot read
  the code, WAIT-3 fails every lag at once, which is worse than today. Handled by WAIT-13: the builder
  confirms the real output of the runner's npm before relying on it, and WAIT-14's tests are fed that
  output. A later Node or npm upgrade that changes the output is caught the first time a release hits
  the lag; the failure message (WAIT-11) names what npm gave, and re-running the checks still works.
- **The lag may outlast 15 minutes.** The check then fails as today, with a message saying to re-run
  later (WAIT-10). The owner accepted 15 minutes; the two lags measured so far were each over 5.
- **A brief network fault fails the check at once,** where today it would be retried. Accepted by the
  owner (WAIT-3); re-running the failed jobs checks again, as today.
- **A platform package that truly is missing waits the full 15 minutes** before the check fails.
  Accepted by the owner (WAIT-4). PUB-16 already stops the publishing job before the main package when
  a platform package is not there, so this needs npmjs.com to drop a version after PUB-16 saw it.
- **The provenance read could meet the lag too.** It runs only after a successful install of that
  version from npmjs.com, so npmjs.com is serving it by then; if it still fails, the check fails as
  today and a re-run checks again.
- **The run takes longer when the lag happens:** up to 15 minutes more on each of five runners. Only
  release runs reach this job, and only when the lag happens.
- **`--prefer-online` may not be the cause or the cure.** The deadline does not depend on it: if the
  lag is all on npmjs.com's side, the check still waits it out.

## Left to the builder

- How the check's pieces are split so WAIT-14 can test the decision and the deadline without npm and
  without real waiting: for example, a function that classifies one try's outcome and a loop that
  takes the clock and the sleep as arguments, in `scripts/check-published.mjs` or in
  `scripts/lib/run.mjs`.
- The exact wording of the lines in WAIT-9, WAIT-10 and WAIT-11, within what those requirements say
  they name.
- How npm's output is both captured and shown (WAIT-8): for example, capturing it and writing it to
  the log after each try.
- Whether the job-level `timeout-minutes` (WAIT-7) goes on the job or on its step, as long as it
  bounds the check.
- Updating the comments in `scripts/check-published.mjs` and above the `check-published` job in
  `ci.yml` that describe the old wait.
