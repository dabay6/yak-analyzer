# A release with a brand-new package needs no re-run

<!-- cspell:words ETARGET -->

**Status:** draft.

**Work item:** `2026-12-06-check-published-new-package-404`. It answers no issue.

**Amends:** `docs/specs/2026-12-04-published-check-waits-for-npm-design.md`, its sections "What is
retried" (WAIT-3: E404 is now retried as ETARGET is; WAIT-5: the provenance reads no longer run only
once), "How long" (WAIT-7: the job's time limit is raised), "What the log shows" (WAIT-9 and WAIT-10
name E404 too) and its non-goal "Retrying the provenance read", which this spec drops. Everything else
in that spec stays.

**Builds from:** the spec above, and the release steps in `CONTRIBUTING.md`. This spec covers no
requirement of the analyzer's design spec: it changes how a release is published and checked, not
what the analyzer does.

How to read the marks: **owner** marks what the owner decided in this item's brainstorm, which is on
the work item's record (`yak work brainstorm-show --item 2026-12-06-check-published-new-package-404`).
Everything else is the **session's call**: the session that wrote this spec decided it, and the owner
has not ruled on it. **The owner** is the person who maintains this repository and approves its specs;
**the builder** is whoever plans and carries out this spec.

Terms used below:

- **The publish job** is the `publish` job of `.github/workflows/ci.yml` ("Publish to npm"), which runs
  `scripts/dry-run-publish.mjs --all --publish`. It publishes each package of each release tagged on
  the commit, in order, skipping one already on npmjs.com, and stops at the first that fails.
- **The check** is `scripts/check-published.mjs`, run by the five `Published <target>` jobs after the
  publish job. For each package released on the commit it installs the package from npmjs.com, runs
  it, and reads that it carries provenance (`carriesProvenance`, an `npm view … dist.attestations`).
  Whether a failed install is waited out is decided by `judge` and `waitForInstall` in
  `scripts/lib/published.mjs`.
- **`release-facts`** is the job of `ci.yml` ("Is there something to publish") that decides, from
  the release tags on the commit and from `isPublished` in `scripts/lib/run.mjs`, whether the publish
  job runs. **The release-notes job** ("Say how it was published") then adds one line to each
  release's notes on GitHub naming the packages that run of the publish job published (PUB-13).
- **Staging** is npm's area where a version can be uploaded without being published. An npmjs.com
  access token can be given read and write rights for staging only, or the right to publish; npm
  answers an upload from a staging-only token of a new package with the notice `E_STAGE_REQUIRED` and
  the code E404.
- **A new package** is one whose first version this release publishes, as each new reader's first
  release does (`@dabay6/yak-reader-csharp` and `-sql` on 2026-12-06, `-python` on 2026-12-11).
- **ETARGET** is npm's code for "the package is listed, but not this version". **E404** is its code
  for "this package is not there at all".
- **The lag** is the minutes after a publish during which npmjs.com does not yet serve what was
  published. For a package that already had versions, an install shows it as ETARGET;
  for a new package, which npmjs.com does not list at all yet, as E404. An `npm view` of the version
  answers E404 in both cases, as `isPublished` in `scripts/lib/run.mjs` reads it.

## Intent

The Dec 4 spec made the check wait up to 15 minutes while npm answers ETARGET, and fail at once on any
other code. It named the risk that the lag might show as another code. That has now happened on every
release with a new package, and only on those (owner and session, from the release runs since
2026-12-04; releases that only bumped existing packages passed first time):

- **2026-12-06** (the C# and SQL readers' first versions): the publish job succeeded; the five checks
  failed at once with E404 on the new packages; a re-run of them passed.
- **2026-12-11** (the Python reader's first version): the first run's publish job failed with E404 on
  its upload. npm's notice just before it read "This token can only publish to a staging area. If this
  is a new package, use `npm stage publish` to stage its first version. (E_STAGE_REQUIRED)". The owner
  had given the token read and write rights for staging, not for publishing, and fixed that by hand.
  The second run published, and its five checks failed at once with
  `npm error code E404 … '@dabay6/yak-reader-python@0.1.0' is not in this registry.` A third run
  passed.

The owner's goal is that a release carrying a new package needs no re-run (owner). The check's E404
is the lag, and waiting it out removes it. The publish job's E404 was a setup fault no wait can fix;
for that, this work makes the fault quicker to put right before the re-run, and the token steps in
`CONTRIBUTING.md` precise enough that it is not made again (owner).

## Goals, non-goals and anti-goals

**Goals:**

- The next release with a new package gets a green run from its own `Published <target>` jobs, without
  a re-run, given a token with the right to publish and a lag under the check's 15 minutes.
- When the publish job fails, its message tells whoever reads it the likely cause for a new package
  and where the steps to fix it are.
- `CONTRIBUTING.md` says what the token for a first release must be allowed to do, so the Dec 11 fault
  is not repeated.

**Non-goals:**

- Retrying the publish job's upload. Its Dec 11 failure was a token without the right to publish,
  which no wait cures (owner).
- Reading npm's `E_STAGE_REQUIRED` notice. The publish's output goes straight to the log today, and
  the notice's wording rests on one log; a reworded message for every failure costs nothing to keep
  right (owner, choosing it over matching the notice).
- A partial release when the publish job fails part of the way. The packages before the failing one
  are out; the re-run publishes the rest, and the release-notes job's line for that release then names only
  what the re-run published. Accepted (owner, the session agreeing): a token fault should be rare once the
  token steps are right, and finding out before publishing whether the token may create a package
  would need npm to answer that without publishing.
- Whether `isPublished` (`scripts/lib/run.mjs`), which `release-facts` and the publish job use, meets
  the lag. See Risks.

**Anti-goals,** failures even if it technically works:

- A check that turns green when a package is not installable.
- A check that waits 15 minutes before failing on a fault that is not E404 or ETARGET.
- A publish failure message that states as fact a cause the script has not seen.

## Requirements

### The check waits out a new package's lag

- **LAG-1** An install that fails with npm's code E404 is retried exactly as one that fails with
  ETARGET is: the same 15-minute limit, the same 30-second gap and the same line before each retry
  (WAIT-6, WAIT-9). This holds for every package the check installs, not only new ones: the check runs
  only after the publish job succeeded in the run, or when every package was already published
  (WAIT-6a), so in the check an E404 is the lag (owner, taking the session's suggestion). Telling new
  packages apart would mean asking npmjs.com, which is what lags, and on a re-run of only the checks
  the publish job hands nothing on. This replaces WAIT-3's "only when npm's error code is ETARGET";
  any other code, or none, still fails at once.
- **LAG-2** The line before each retry (WAIT-9) names the code npm answered, E404 or ETARGET, and the
  failure message when the 15 minutes are up (WAIT-10) names the code npm answered on the last try.
- **LAG-3** The provenance read gets a wait of its own. When `npm view` for a package's provenance
  fails with E404, read from its `--json` error output as `isPublished` in `scripts/lib/run.mjs`
  already reads it, the check retries the read 30 seconds later, for up to 15 minutes counted from the
  read's first try, with a line before each retry. Each `npm view` call (the main package's, the
  platform package's, each reader's) has its own clock. Then it fails, naming what npm answered.
  Any other failure of the read, and an answer without provenance, fails at once, as today, so a
  version published without provenance is not waited on (session's call). This drops the Dec 4 spec's
  non-goal of not retrying it. No run has shown the read meeting the lag: in every run so far, the
  install failed first. But the read is an `npm view`, which a new package's lag answers with E404 as
  the install does, and once the install waits, the read is the one place left where the lag could
  still cost the owner a re-run. Its own clock, rather than the install's, keeps the two waits apart
  (session's call, after the first stage of this spec's review). The owner chose to keep it, taking
  the session's suggestion: the read runs through the pinned publishing npm with its own cache, so an
  install that passed does not prove the read will.
  The line before each retry names the package, the minutes since the read's first try, and that npm
  answered E404; when the 15 minutes are up the check fails saying npmjs.com still did not serve the
  package at that version after that time, not, as today's message does, that it carries no
  provenance.
- **LAG-3a** The `check-published` job's time limit (WAIT-7) rises from 25 to 40 minutes, so one
  install's full wait and one read's full wait fit with the steps around them. A run in which more
  than one wait runs to its full limit is cut off by GitHub, which marks the job as timed out
  without WAIT-10's message, and checked again by a re-run, as a lag past one wait is today; LAG-7
  says so in `CONTRIBUTING.md`. The limit is a backstop for a hung npm, not a measure of the lag: the lags seen so far
  lasted at least 5 minutes, and ended before a re-run by hand, which is all the runs show (session's
  call).
- **LAG-4** The test that today shows E404 failing at once (`scripts/check-published.test.mjs`) is
  turned into one that shows E404 retried; another code still fails at once. The E404 case is fed
  npm's own output for it: the runner's npm wrote, in the 2026-12-11 check, `npm error code E404`
  followed by `npm error 404 Not Found - GET https://registry.npmjs.org/@dabay6%2fyak-reader-python -
  Not found` and `… is not in this registry.` The builder records that output as a fixture under
  `scripts/fixtures/`, beside `npm-etarget.json`, as WAIT-13 says for ETARGET: by running the check's
  install against a package name of `@dabay6` that has never been published, through the `npm()`
  helper, with any path under the home folder replaced by `<home>` (session's call). The same is done
  for the provenance read of LAG-3: the pinned publishing npm's `npm view <package>@<version>
  dist.attestations --json`, as `carriesProvenance` runs it, against the same never-published name,
  at a version such as `0.0.0-missing`, recorded as a second fixture; a test fails when its argument
  list differs from `carriesProvenance`'s in anything but the package asked for. The tests of LAG-3 are fed it, and use no network and no real
  waiting.

### The publish job's failure says where to look

- **LAG-5** When npm fails to publish a package, the publish job's message (today `npm could not
  publish <name>@<version>; put it right and run the job again`) names the package and version, says
  that npm's reason is in the lines above, and says to run the job again once it is put right. It also
  says that when the package is new (a reader's first release), the usual cause is a token not allowed
  to publish it, and points at the paragraph on a reader's first release under "The readers' releases" in
  `CONTRIBUTING.md`, which says
  how to make that token (LAG-6). It reads nothing from npm's output: the same message is given for
  every failure, the main and platform packages' included, whose cause the "when the package is new"
  leaves open (owner). It also says that when npm's reason is that the version is already published,
  most likely an earlier run published it and npmjs.com has not caught up yet, so the job is run again
  some minutes later; and that if it is still refused once the `Published` jobs' wait would be over,
  the version number was used before (npm never takes a version number twice, even after an
  unpublish), so the release is fixed in the next version (session's call; see Risks).

### The token steps in CONTRIBUTING.md

- **LAG-6** Both places in `CONTRIBUTING.md` that say how to make the token (a reader's first release,
  in the releasing section, and "Trusted publishing fails" under "When a release fails") say the
  token must be allowed to publish to `@dabay6`, not only to stage, naming the setting by its label on
  npmjs.com's page for making a token: under "Packages and scopes", Permissions "Read and write
  (publish and stage)", not "Read and write (stage only)", whose own notice on that page says a
  stage-only token cannot publish new package versions directly (owner, from the page), and keep what they say today
  ("Bypass 2FA" chosen, a life of days, stored as the secret `NPM_TOKEN` of the environment `npm`,
  deleted afterwards). Today they say "can write to `@dabay6`", which a token with read and write
  rights for staging only also fits; that is the token the Dec 11 run had (owner, the session
  proposing the wording).
- **LAG-7** "When a release fails" in `CONTRIBUTING.md` says that the check waits up to 15 minutes for
  npmjs.com to serve a new version or a new package, so a `Published` job that runs long after a
  release is waiting, not stuck, and that one which still fails after the wait is re-run later as
  WAIT-10's message says, as is one GitHub cut off at its time limit (LAG-3a). Its "The publishing
  job fails part of the way" item says that a re-run soon after may be refused by npm as already
  published, while npmjs.com catches up, and is run again some minutes later (session's call).
- **LAG-8** The comments that describe the wait (in `scripts/lib/published.mjs`,
  `scripts/check-published.mjs` and above the `check-published` job in `ci.yml`) say E404 is waited
  out too.

## Alternatives considered

- **Retrying E404 only for a package whose first version this run published** (the work item's own
  first wording). A real 404 on an old package would then fail at once. Rejected (owner, taking the
  session's suggestion): knowing which packages are new means asking npmjs.com, which is what lags, or
  reading the publish job's outputs, which a re-run of only the checks after a skipped publish does
  not have; and in the check a 404 can only be the lag (WAIT-6a).
- **Reading `E_STAGE_REQUIRED` from the publish's output and naming the token fault only then.**
  More exact, but it needs the publish's output captured as well as shown, and the notice's text rests
  on one log with no fixture; a message that names the likely cause for every failure is enough for
  someone reading the log, who also sees npm's own lines (owner).
- **Treating npm's "already published" refusal of a real upload as published.** The dry run already
  matches npm's text for it (`ALREADY_PUBLISHED` in `scripts/dry-run-publish.mjs`), so a re-run of the
  publish job during the lag could skip such a package instead of failing. Rejected (session's call):
  it needs the real upload's output captured as well as streamed, the cost the owner declined for
  `E_STAGE_REQUIRED`; it helps only a re-run, which already follows a fault this work does not
  prevent; and a version number taken by an earlier unpublish would be skipped as if published, which
  only the check would catch.
- **Telling a new package apart by its release's version** (a reader's first release being 0.1.0).
  Rejected (session's call): a version says nothing of whether npmjs.com had the package, and a
  reader could start at another version.
- **Retrying the publish's upload.** It would not have cured Dec 11, and an upload retried after a
  refusal npm meant is noise (owner).
- **Checking before publishing anything that the token may create each new package.** It would stop
  a partial release, but npm offers no way the scripts use today to ask that without publishing
  (owner, leaving it out).
- **A separate, longer wait for new packages.** No run has shown a new package's lag outlasting an old
  one's; one limit keeps one rule (session's call).

## Risks

- **Tokens end in January 2027.** `CONTRIBUTING.md` says npm stops publishing with tokens then, and a
  reader's first release is the one release made with a token. LAG-5's pointer and LAG-6's steps
  serve until then; how a new package is first published after that is not this work, and goes to a
  work item of its own when the next reader is planned (session's call).
- **Runner minutes.** In the worst case each of the five `Published` jobs runs to its 40-minute limit
  (LAG-3a), about 200 runner minutes more than a release with no lag; only release runs reach these
  jobs, and only while npmjs.com lags.

- **A real E404 in the check waits 15 minutes before failing.** Accepted (owner): the check runs only
  after a successful publish (WAIT-6a), and the five targets' packed files are installed before any
  publish (PKG-9 of the skeleton spec, `docs/specs/2026-11-11-skeleton-and-release-pipeline-design.md`). A dependency added later that is not on npmjs.com would also
  answer E404 and wait out the limit on all five runners; the packages' only dependencies today are
  the main package's platform packages, listed as optional dependencies, which PUB-16 of the same spec makes sure are published first.
- **The lag outlasts 15 minutes.** The check then fails with WAIT-10's message, as for ETARGET, and a
  re-run checks again. The runs show only that the lags lasted at least 5 minutes and were over by the
  time a re-run was started by hand.
- **A re-run of the publish job during the lag.** When the publish job fails part of the way, the
  new packages it already published may still be in their lag when it is run again. `isPublished`
  reads the lag's E404 as not published, so the re-run uploads them again, npm refuses a version that
  is already there, and the job fails once more. The same holds for a re-run of the whole workflow.
  Handled by words, not code (session's call, keeping the owner's choice not to read npm's output):
  LAG-5's message and LAG-7's line in `CONTRIBUTING.md` say that when npm answers that the version is
  already published, most likely the earlier run published it and npmjs.com has not caught up, so
  wait some minutes and run the job again.
- **The E404 fixture comes from one machine.** The check reads the code from the line
  `npm error code E404`, which the runner's npm wrote in that form on Linux in the 2026-12-11 check;
  the reading already ignores line endings (WAIT-13), and the Windows runner's npm gave the ETARGET
  line in the same form.
- **The reworded publish message may point at the token when the cause is something else.** It says
  "usually", for a new package, and npm's own reason is in the lines above it.

## Left to the builder

- The exact wording of the messages of LAG-2 and LAG-5, within what they say they name.
- Whether the provenance read's retry (LAG-3) reuses the loop of `waitForInstall` or has its own, and
  whether the E404 reading is shared with `isPublished` or repeated.
- The fixture's file name and how its stderr is turned into the tests' cases.
- The wording of the `CONTRIBUTING.md` lines of LAG-6 and LAG-7, around the setting's label.
- How `carriesProvenance` and its retry are moved out of the code `scripts/check-published.mjs` runs
  when it is loaded, as the Dec 4 work moved the install's decision into `scripts/lib/published.mjs`,
  so the tests of LAG-3 and LAG-4 can load them without network or waiting.
