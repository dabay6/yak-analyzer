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
- **The launcher** is the main package's `bin` file, `npm/yak-analyzer/bin/yak-analyzer.js`: a Node
  script that finds the platform package's binary and runs it. Its `--version` answer,
  `yak-analyzer <version>`, shows the installed packages work together.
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

The times come from those runs' job logs and from npmjs.com's record of when each version was
published, as the owner and the session read them at the time; they are on the work item's record.
Why the 0.2.0 checks began before npmjs.com recorded the version is not known, and does not change
what this spec asks for. So the lag has run at least 3 minutes past when npmjs.com recorded the version, and the installs
failed for at least 5 minutes after the publishing job ended. Neither measure shows when the lag
ended, only that it outlasted the check. Each time the packages were fine and the release's own run was red, and the only cure was to re-run
the checks by hand. A red run after a release says "deprecate this version and ship a fix" (PUB-9),
so a false red costs the owner an investigation each release.

This work makes the check wait out the lag: it keeps trying for up to 15 minutes, and only while npm's
answer is the lag's own (owner). It also asks npmjs.com afresh on every try, since a re-run on a new
runner passing fits npm on the runner answering from its own cached listing (owner, on two idea
reviewers' suspicion: before this spec was written, three fresh readers reviewed the idea, and two of
them raised it). Any other failure still fails at once, so a real fault is not hidden behind a
long wait.

## Goals, non-goals and anti-goals

**Goals:**

- A release whose packages are fine gets a green run from its own `Published <target>` jobs, without
  a re-run, when npmjs.com serves the new version before the check's last try starts (WAIT-6).
- A real fault other than the lag, and other than a platform package missing after an install that
  succeeded (WAIT-4), still fails the check at once, with npm's reason in the log.
- While the check waits, the log says so on every try, so the job never looks stuck.

**Non-goals:**

- The publishing job's own wait for the platform packages before it publishes the main package
  (PUB-16: `scripts/dry-run-publish.mjs`, 20 tries 15 seconds apart). It asks `npm view`, not an
  install, and it has not failed so far (session's call: the session put it to the owner in its
  summary of the work, and the owner raised no objection).
- Retrying a network fault: a dropped connection, a timeout, a server error from npmjs.com. These are
  not the known lag and fail visibly (owner).
- Retrying the provenance read. It runs once, after a successful install of the version (session's
  call). The install makes it likely, though not certain, that npmjs.com answers the read with the
  version too; see Risks.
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
  (session's call). Every folder is removed before the check ends, including when it fails at once
  from inside the retrying. Today's `fail()` in `scripts/lib/run.mjs` ends the process at once,
  skipping any `finally`, so the check removes a try's folder before it calls `fail()`.
- **WAIT-2** Every try tells npm to check npmjs.com for the package's listing instead of answering
  from the runner's cached copy, with npm's `--prefer-online` setting (owner).
- **WAIT-3** A try whose install fails is retried only when npm's error code is `ETARGET` (owner). A
  try that fails with any other code, or with no code the check can read, fails the check at once
  (owner): network faults included, which today are retried (owner, accepting that trade-off).
- **WAIT-4** A try whose install succeeds but left out the platform package is retried, as the same
  lag. The check tells it was left out as it does today: the folder
  `node_modules/<the platform package's name>` is not there after the install (owner, taking the session's suggestion: PUB-16 already makes a never-published platform package
  unlikely). The owner accepts that a platform package that truly is missing waits out the full limit
  before the check fails.
- **WAIT-5** A try whose install succeeds with the platform package ends the retrying. The launcher's
  `--version` check and the provenance reads then run once, unchanged from today (PUB-9, PUB-15): a
  wrong answer from the launcher fails at once.

### How long

- **WAIT-6** The check retries for up to 15 minutes, counted from the start of its first try (owner,
  who prefers that to 10 minutes and finding it is not enough; the installs have failed for at least 5
  minutes after a publishing job ended). Tries start 30 seconds after the previous one ended
  (session's call). No try starts once the 15 minutes are up; a try that started before then runs to
  its end. When the 30-second wait would end after the 15 minutes, the check does not wait: it fails
  at once as WAIT-10 says (session's call).
- **WAIT-6a** ETARGET also answers a version that was never published, so the check must not run when
  this run's publish did not happen. The `check-published` job runs only when the tag is on this
  commit and either the publishing job succeeded in this run, or `release-facts` found all six
  packages already published (its `publish` output is `false`), which is the case of running the
  checks again. Today it also runs when the publishing job was skipped because a job it needs
  (`pack-main`, `target`, `rehearse`) failed; with this spec's wait, each of the five checks would
  then wait 15 minutes for a version nobody published. The run is already red from the failed job
  in that case (session's call).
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
  names the package and version and npm's code, or says npm gave none (session's call). A try ended
  by a time limit of its own, if the builder gives tries one, says that instead of "no code".

### Telling ETARGET apart

- **WAIT-12** The install keeps using the runner's own npm, the one bundled with the job's Node
  22.18.0 (an npm 10 release), as a user's npm would install it; not the pinned publishing npm,
  `npm@11.21.2`, that `isPublished` in `scripts/lib/run.mjs` uses (session's call).
- **WAIT-13** Before the check relies on a way of reading npm's error code, the builder runs that npm,
  the one bundled with Node 22.18.0, against a version of `@dabay6/yak-analyzer` that does not exist,
  which npm answers with ETARGET, and records what it prints on each stream and its exit status. The
  run uses the argument list the check passes on every try, `--prefer-online` included, and `--json`
  exactly when the check passes it, with one difference: the package asked for is the missing
  version, not the release's. If the builder later changes that list, the recording is made again.
  Before the fixture is committed, any path under the recording machine's home folder (npm prints
  where it wrote its debug log, for one) is replaced with a placeholder, so no user or machine name
  goes into the repository. The run goes through the same `npm()` helper in `scripts/lib/run.mjs` the check uses,
  so on Windows it passes through `cmd.exe` as the check's tries will. The recording is committed as
  a fixture file under `scripts/fixtures/` holding the argument list, the two streams, the exit
  status, the operating system and the npm version (`npm --version`) it came from; its name and
  layout are the builder's. It is what the tests of WAIT-14, a new
  `scripts/check-published.test.mjs`, feed the check, and one of those tests fails when the fixture's
  argument list differs from the check's in anything but the package asked for. The check reads the code the way that run showed, without
  depending on line endings (`\n` or `\r\n`) or on what else npm prints around the code, since the
  five runners run three operating systems and the recording comes from one (session's call). Two ways are acceptable: npm's `--json` error output, as `isPublished`
  reads `E404`, or npm's plain error lines (`npm error code ETARGET`). If `--json` is added to the
  install, npm prints JSON in place of its usual lines on every try; that JSON still goes to the log
  (WAIT-8), and it carries npm's error message.

### Tests

- **WAIT-14** The decision the check makes after each try (pass, retry, or fail at once, and with
  which message) and the 15-minute limit are covered by tests that run under `node --test` with the
  repository's other script tests, with no network and without waiting real minutes. They cover at
  least: ETARGET retried, from the fixture of WAIT-13 as recorded and with its line endings turned to
  `\r\n`; another code failing at once; no readable code failing at once; an install without the
  platform package retried; a successful install ending the retries; no try started once the limit is
  up. Loading the code these tests use runs no install and reaches no network: today
  `scripts/check-published.mjs` does all its work when it is loaded, so the builder moves what the
  tests need out of the code that runs on load.

## Alternatives considered

- **A larger try count instead of a time limit.** Raising `TRIES`, the try count at the top of
  `scripts/check-published.mjs`, from 10 to 30 is a one-line change,
  but how long 30 tries take depends on how long each install runs, so the limit the owner chose, 15
  minutes, would be only roughly kept. A deadline says what the owner decided (session's call).
- **Retrying every failure, as today, only for longer.** Simplest, but a real fault (a broken package,
  a bad manifest) would wait out the full 15 minutes before going red. The owner chose to retry only
  ETARGET.
- **Also retrying network faults.** A brief blip would then not fail a release's check. The owner
  declined: ETARGET is the known lag, a network fault is an unknown and should be seen.
- **Failing at once when the platform package is left out, as today.** It keeps the retry rule to one
  case, but npm treats a failed optional dependency as one to leave out and still exits 0, so the lag
  may show up this way too. That is the session's understanding of npm's documented handling of
  optional dependencies; no run has shown it for this lag, and the retry costs nothing when it does
  not happen. The owner took the session's suggestion to retry it.
- **Waiting a fixed time before the first try.** Sleeping, say, 10 minutes after the publish would
  slow every release, quick ones included, and still fail a lag longer than the sleep.
- **Asking `npm view` for the version until it answers, then installing once.** `npm view` and an
  install can be answered by different caches on npmjs.com's side, so a version `npm view` lists can
  still fail to install; only the install shows what a user's npm will get.
- **A fresh npm cache folder (`--cache`) per try instead of `--prefer-online`.** It rules out the
  runner's cache more thoroughly, but downloads everything again on each try; `--prefer-online` is one
  setting that makes npm check npmjs.com's listing while still using cached package files.

## Risks

- **The runner's npm may not report ETARGET in a form the check can read.** If the check cannot read
  the code, WAIT-3 fails every lag at once, which is worse than today. Handled by WAIT-13: the builder
  confirms the real output of the runner's npm before relying on it, and WAIT-14's tests are fed that
  output, with Windows line endings too. The recording comes from one operating system: the check
  runs npm through the same helper the recording did and reads the code without depending on line
  endings or the text around the code. If the builder records on a machine other than Windows, the
check's reading is also tried once on Windows against the same missing version before the work is
done, so a difference `cmd.exe` makes is seen before a release depends on it. A later Node or npm upgrade (the job's Node is
  pinned by hand in `ci.yml`, and the fixture names the npm it came from) that changes the output is
  caught the first time a release hits the lag; the failure message (WAIT-11) names what npm gave,
  and re-running the checks still works.
- **The lag might show itself as another code.** Both lags seen so far gave ETARGET. If npmjs.com
  ever lists the version but cannot yet hand out its file (an E404 on the package file, say), the
  check now fails at once where today's loop would retry. WAIT-11's message names the code, so the
  first time it happens shows whether the retry rule needs a second code; the owner chose to retry
  only the known one (WAIT-3).
- **The lag may outlast 15 minutes.** The check then fails as today, with a message saying to re-run
  later (WAIT-10). The owner accepted 15 minutes; in the two lags seen so far, installs failed for at least 5
  minutes after the publishing job ended.
- **A brief network fault fails the check at once,** where today it would be retried. Accepted by the
  owner (WAIT-3); re-running the failed jobs checks again, as today.
- **A platform package that truly is missing waits the full 15 minutes** before the check fails.
  Accepted by the owner (WAIT-4). PUB-16 already stops the publishing job before the main package when
  a platform package is not there. npm can also leave out a platform package that is there but
  unusable: a broken package file, or `os`/`cpu` fields that do not fit the runner. Those also wait
  the full 15 minutes and then fail with WAIT-10's message naming the platform package. The packed
  files are installed on every target before any publish (PKG-9 in the skeleton spec), which makes either unlikely to
  reach a release.
- **The provenance read could meet the lag too.** It asks `npm view`, which npmjs.com may answer from
  a different cache than the install's. It runs only after a successful install of that version, so
  the version is very likely served by then, but that is not certain; if the read fails, the check
  fails as today, its message shows what npm answered, and a re-run checks again. Neither lag seen so
  far reached the provenance read.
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
  the log after each try. A try usually lasts seconds, so output shown at its end keeps the log from
  looking stuck; streaming it as it comes is the builder's choice.
- Whether the job-level `timeout-minutes` (WAIT-7) goes on the job or on its step, as long as it
  bounds the check; and whether each try also gets its own time limit (through the `timeout` option
  `npm()` in `scripts/lib/run.mjs` already passes on to `spawnSync`), so a hung install ends with
  WAIT-11's message rather than being cut off by the job's limit. On Windows such a limit ends the
  `cmd.exe` that `npm()` starts, which may leave npm itself running; the job's limit stays the
  backstop there.
- Whether reading npm's JSON error code is shared with `isPublished` in `scripts/lib/run.mjs`, which
  reads `E404` the same way, or kept in the check.
- Updating the comments in `scripts/check-published.mjs` and above the `check-published` job in
  `ci.yml` that describe the old wait.
