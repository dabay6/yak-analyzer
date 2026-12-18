# A release with a brand-new package needs no re-run: implementation plan


**Goal:** the published check waits out a new package's E404, to its install and to the read of its
provenance; the publishing job's failure says where to look; and `CONTRIBUTING.md` names the token setting a
first release needs.

**Architecture:** `scripts/lib/published.mjs` keeps the check's decisions, tested without npm: `judge` now
retries E404 as it retries ETARGET, its loop becomes one `keepTrying` that both the install's wait and a new
provenance wait use, and `judgeProvenance` and `provenanceArgs` take the read out of
`scripts/check-published.mjs`, which only wires them to npm. The publishing job's message moves into
`publishFailed` in `scripts/lib/run.mjs`, so a test reads it. Two recordings of npm's real E404 answers sit
beside `npm-etarget.json`.

**Spec:** docs/specs/2026-12-17-new-package-release-needs-no-rerun-design.md

**Implements:** LAG-1, LAG-2, LAG-3, LAG-3a, LAG-4, LAG-5, LAG-6, LAG-7, LAG-8

## Global constraints

- A retried code is ETARGET or E404 and nothing else; any other code, or none, fails at once (LAG-1, WAIT-3).
- Each wait is 30 seconds between tries and at most 15 minutes from its own first try (WAIT-6, LAG-3).
- The provenance read retries only an E404 read from npm's `--json` error output; an answer without
  provenance fails at once (LAG-3).
- The `check-published` job's `timeout-minutes` is 40 (LAG-3a).
- The publishing job reads nothing from npm's output (LAG-5).
- Fixtures hold no path under a home folder: such a path is written `<home>` (LAG-4, WAIT-13).
- Scripts are plain `.mjs` run by Node 22.18.0 with no build step, tested with `node --test`.

## The decisions this plan makes

1. **One loop, two waits.** The install's loop in `waitForInstall` is lifted into an internal `keepTrying`,
   which takes a try that returns its own verdict (`retry` with a reason, or anything else, which ends the
   loop) and returns that verdict or a `timeout`. `waitForInstall` keeps its signature and its messages
   word for word, so the Dec 4 tests pass unchanged; `waitForProvenance` is the second user. Each call
   starts its own clock (LAG-3).
2. **The retry line names the code.** `judge`'s reason is already `npm answered <code>`, so E404's line reads
   `npm answered E404` and the time-up message names the last try's reason as it does today (LAG-2). The
   provenance read's reason is `npm answered E404 to the read of <package>@<version>'s provenance`, so its
   line names the package (LAG-3).
3. **The provenance verdict keeps today's failure text.** Anything but provenance or E404 fails with the
   message `carriesProvenance` gives today, `<package>@<version> carries no provenance on npmjs.com: <npm's
   output>`; only the time-up message is new (LAG-3).
4. **The recordings** were made on 2026-12-18, on Linux with Node 22.19.0, through the `npm()` helper and the
   check's own arguments, for the never-published name `@dabay6/yak-analyzer-never-published` at
   `0.0.0-missing`: the install with npm 10.9.3 (`npm-e404.json`) and the read with the pinned `npm@11.21.2`
   (`npm-view-e404.json`). The npm 10 install's E404 lines match the runner's own in the 2026-12-11 check.
   Each fixture is written whole in its task.
5. **The publish message is one function,** `publishFailed(wanted)` in `scripts/lib/run.mjs`, joined from
   sentences, called where `dry-run-publish.mjs` failed before. Its test also reads that `CONTRIBUTING.md`
   still has the heading the message names, so the two cannot drift apart (LAG-5).
6. **The guide's new lines are pinned by `scripts/contributing.test.mjs`:** both token steps name "Read and
   write (publish and stage)", neither says "write to `@dabay6`" any more, and the new failure lines are
   there (LAG-6, LAG-7).

## Review focus

- A try whose npm output has no `npm error code` line at all still fails at once: the Dec 4 test "a try with
  no code npm wrote fails at once" pins it, and Task 1 leaves it unchanged.
- A provenance read whose stdout is not JSON (npm crashed) fails at once with npm's output: Task 2's test
  "anything else fails the read at once" pins it with a plain-text answer.
- A provenance read answering `null` stdout (npm never started): `judgeProvenance` reads `stdout ?? ''`;
  Task 2's test feeds `stdout: null`.
- The install and the read each get a full 15 minutes: Task 2's time-up test starts the read's clock at 0
  however long the install took, since each `waitForProvenance` call owns its clock.

### Task 1: The check waits out E404 on an install

**Implements:** LAG-1, LAG-2, LAG-4, LAG-8

**Test:** `node --test scripts/check-published.test.mjs`

**Files:**
- Modify: `scripts/lib/published.mjs`, `scripts/check-published.mjs`, `.cspell/project-words.txt`
- Create: `scripts/fixtures/npm-e404.json`
- Test: `scripts/check-published.test.mjs`

**Interfaces:**
- Consumes: `errorCode`, `judge`, `waitForInstall`, `INSTALL_ARGS` as they are.
- Produces: `judge` answering `{ kind: 'retry', why: 'npm answered E404' }` for an E404 install.

- [ ] **Step 1: Write the failing test**

npm's code ETARGET, which the check's files already name, goes into the project's word list first, so the
spelling check reads them.

```text edit path=.cspell/project-words.txt
<<<<<<< find
EDITMSG
=======
EDITMSG
ETARGET
>>>>>>> replace
```

```js edit path=scripts/check-published.test.mjs
<<<<<<< find
/** What npm 10.9.3 answered an install of a version that does not exist, through the check's own arguments. */
const recorded = JSON.parse(readFileSync(join(ROOT, 'scripts', 'fixtures', 'npm-etarget.json'), 'utf8'));
=======
/** What npm 10.9.3 answered an install of a version that does not exist, through the check's own arguments. */
const recorded = JSON.parse(readFileSync(join(ROOT, 'scripts', 'fixtures', 'npm-etarget.json'), 'utf8'));

/** What npm 10.9.3 answered an install of a package that does not exist, through the check's own arguments. */
const gone = JSON.parse(readFileSync(join(ROOT, 'scripts', 'fixtures', 'npm-e404.json'), 'utf8'));
>>>>>>> replace
<<<<<<< find
/** A try whose install brought the platform package. */
=======
/** A try npm answered with E404, as it was recorded. */
const notThere = { hasPlatform: false, status: gone.status, stderr: gone.stderr };

/** A try whose install brought the platform package. */
>>>>>>> replace
<<<<<<< find
test('npm\'s code is read from its error line, whichever line end it has (spec WAIT-13)', () => {
=======
test('the E404 recording was made with the arguments the check passes, for a package never published (spec LAG-4)', () => {
  assert.deepEqual(gone.args.slice(0, -1), INSTALL_ARGS);
  assert.equal(gone.args.at(-1), '@dabay6/yak-analyzer-never-published@0.0.0-missing');
  assert.equal(errorCode(gone.stderr), 'E404');
  assert.equal(errorCode(gone.stderr.replaceAll('\n', '\r\n')), 'E404');
});

test('npm\'s code is read from its error line, whichever line end it has (spec WAIT-13)', () => {
>>>>>>> replace
<<<<<<< find
test('a try is installed only with the platform package; ETARGET and a left-out platform package are retried', () => {
  assert.deepEqual(judge(installed, PLATFORM), { kind: 'installed' });
  assert.deepEqual(judge(notListed, PLATFORM), { kind: 'retry', why: 'npm answered ETARGET' });
  assert.deepEqual(judge(leftOut, PLATFORM), { kind: 'retry', why: `the install left out ${PLATFORM}` });
  assert.deepEqual(judge({ hasPlatform: false, status: 1, stderr: 'npm error code E404\n' }, PLATFORM), {
    code: 'E404',
    kind: 'fail',
  });
});
=======
test('a try is installed only with the platform package; ETARGET, E404 and a left-out platform package are retried (spec LAG-1)', () => {
  assert.deepEqual(judge(installed, PLATFORM), { kind: 'installed' });
  assert.deepEqual(judge(notListed, PLATFORM), { kind: 'retry', why: 'npm answered ETARGET' });
  assert.deepEqual(judge(notThere, PLATFORM), { kind: 'retry', why: 'npm answered E404' });
  assert.deepEqual(judge(leftOut, PLATFORM), { kind: 'retry', why: `the install left out ${PLATFORM}` });
  assert.deepEqual(judge({ hasPlatform: false, status: 1, stderr: 'npm error code E403\n' }, PLATFORM), {
    code: 'E403',
    kind: 'fail',
  });
});

test('E404 is tried again, naming the code, until the install works (spec LAG-1, LAG-2)', () => {
  const { result, said, slept, tries } = run([notThere, notListed, installed]);

  assert.deepEqual(result, { installed: true });
  assert.equal(tries, 3);
  assert.deepEqual(slept, [GAP, GAP]);
  assert.deepEqual(said, [
    'try 1 failed after 0.0 minutes: npm answered E404; trying again in 30 seconds',
    'try 2 failed after 0.5 minutes: npm answered ETARGET; trying again in 30 seconds',
  ]);
});

test('when the 15 minutes are up on E404, the message names it (spec LAG-2, WAIT-10)', () => {
  const { result, tries } = run([notThere]);

  assert.equal(tries, LIMIT / GAP);
  assert.deepEqual(result, {
    installed: false,
    message: `npmjs.com still did not serve ${WANTED} after 14.5 minutes of trying; on the last try npm answered E404. Re-run the failed Published jobs later to check again`,
  });
});
>>>>>>> replace
```

- [ ] **Step 2: Run the test to see it fail**

```bash
node --test scripts/check-published.test.mjs
```

Expected: FAIL, the test file cannot read `scripts/fixtures/npm-e404.json`, which is not there yet.

- [ ] **Step 3: Write the fixture, the retry and the comments**

```json path=scripts/fixtures/npm-e404.json
{
  "about": "What npm answered an install of a package of @dabay6 that has never been published, through the check's own arguments and the npm() helper of scripts/lib/run.mjs (spec LAG-4, as WAIT-13 says for npm-etarget.json). The path of npm's debug log under the recording machine's home folder is written as <home>. Record it again when INSTALL_ARGS in scripts/lib/published.mjs changes.",
  "npm": "10.9.3",
  "node": "v22.19.0",
  "platform": "linux",
  "args": [
    "install",
    "--ignore-scripts",
    "--no-audit",
    "--no-fund",
    "--no-update-notifier",
    "--prefer-online",
    "--@dabay6:registry=https://registry.npmjs.org/",
    "@dabay6/yak-analyzer-never-published@0.0.0-missing"
  ],
  "status": 1,
  "stdout": "",
  "stderr": "npm error code E404\nnpm error 404 Not Found - GET https://registry.npmjs.org/@dabay6%2fyak-analyzer-never-published - Not found\nnpm error 404\nnpm error 404  '@dabay6/yak-analyzer-never-published@0.0.0-missing' is not in this registry.\nnpm error 404\nnpm error 404 Note that you can also install from a\nnpm error 404 tarball, folder, http url, or git url.\nnpm error A complete log of this run can be found in: <home>/.npm/_logs/2026-12-18T01_30_41_328Z-debug-0.log\n"
}
```

```js edit path=scripts/lib/published.mjs
<<<<<<< find
 * How the check of a published release, `scripts/check-published.mjs`, waits for npmjs.com to serve a new version
 * (spec WAIT-2 to WAIT-11). Right after a publish, npmjs.com can go on serving a package's listing without the new
 * version for some minutes, and npm answers an install of it with ETARGET. Nothing here starts a process or waits by
 * itself: the check hands it the try, the clock and the sleep, so the tests can hand it others.
=======
 * How the check of a published release, `scripts/check-published.mjs`, waits for npmjs.com to serve a new version
 * (spec WAIT-2 to WAIT-11) or a new package (spec LAG-1, LAG-2). Right after a publish, npmjs.com can go on serving a
 * package's listing without the new version for some minutes, and npm answers an install of it with ETARGET; a
 * package published for the first time is not listed at all for those minutes, and npm answers E404. Nothing here
 * starts a process or waits by itself: the check hands it the try, the clock and the sleep, so the tests can hand it
 * others.
>>>>>>> replace
<<<<<<< find
/** The code npm gives when a package is there but the version asked for is not listed yet (spec WAIT-3). */
const NOT_LISTED = 'ETARGET';
=======
/**
 * The codes npm gives while npmjs.com has not caught up with a publish: a version not listed yet, and a package not
 * listed yet (spec WAIT-3, LAG-1).
 */
const LAGGING = ['ETARGET', 'E404'];
>>>>>>> replace
<<<<<<< find
 * Says what one try's install means (spec WAIT-3 to WAIT-5).
=======
 * Says what one try's install means (spec WAIT-3 to WAIT-5, LAG-1).
>>>>>>> replace
<<<<<<< find
  return code === NOT_LISTED ? { kind: 'retry', why: `npm answered ${NOT_LISTED}` } : { code, kind: 'fail' };
=======
  return LAGGING.includes(code) ? { kind: 'retry', why: `npm answered ${code}` } : { code, kind: 'fail' };
>>>>>>> replace
```

```js edit path=scripts/check-published.mjs
<<<<<<< find
 * yak-graph Python spec REL-2). While
 * npmjs.com has not caught up with the publish, each install is tried again for up to 15 minutes, as
 * `lib/published.mjs` decides (spec WAIT-1 to WAIT-12).
=======
 * yak-graph Python spec REL-2). While
 * npmjs.com has not caught up with the publish, each install is tried again for up to 15 minutes, as
 * `lib/published.mjs` decides (spec WAIT-1 to WAIT-12): while npm answers ETARGET for a new version, or E404 for a
 * new package (spec LAG-1).
>>>>>>> replace
```

- [ ] **Step 4: Run the test to see it pass**

```bash
node --test scripts/check-published.test.mjs
```

Expected: PASS, every test.

- [ ] **Step 5: Commit**

```bash
git add .cspell/project-words.txt scripts/lib/published.mjs scripts/check-published.mjs scripts/fixtures/npm-e404.json scripts/check-published.test.mjs
git commit -m "ci(release): wait out a new package's 404 in the published check"
```

Expected: one commit; the commit-msg hook passes.

### Task 2: The provenance read waits out E404 on its own clock

**Implements:** LAG-3, LAG-3a, LAG-4, LAG-8

**Test:** `node --test scripts/check-published.test.mjs scripts/workflow.test.mjs`

**Files:**
- Modify: `scripts/lib/published.mjs`, `scripts/check-published.mjs`, `.github/workflows/ci.yml`
- Create: `scripts/fixtures/npm-view-e404.json`
- Test: `scripts/check-published.test.mjs`, `scripts/workflow.test.mjs`

**Interfaces:**
- Consumes: `PUBLISHER`, `REGISTRY` from `scripts/lib/run.mjs`; `GAP`, `LIMIT`.
- Produces: `provenanceArgs(wanted): string[]`; `judgeProvenance({ status, stderr, stdout }, wanted)`
  answering `{ kind: 'carries' } | { kind: 'retry', why } | { kind: 'fail', message }`;
  `waitForProvenance({ ask, now, say, sleep, wanted })` answering `{ carries: true } | { carries: false,
  message }`; `waitForInstall` unchanged in signature and messages.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/check-published.test.mjs
<<<<<<< find
import { errorCode, GAP, INSTALL_ARGS, judge, LIMIT, waitForInstall } from './lib/published.mjs';
=======
import {
  errorCode,
  GAP,
  INSTALL_ARGS,
  judge,
  judgeProvenance,
  LIMIT,
  provenanceArgs,
  waitForInstall,
  waitForProvenance,
} from './lib/published.mjs';
>>>>>>> replace
<<<<<<< find
/** A platform package's name. */
=======
/** What the pinned publishing npm answered the read of the provenance of a package that does not exist. */
const viewGone = JSON.parse(readFileSync(join(ROOT, 'scripts', 'fixtures', 'npm-view-e404.json'), 'utf8'));

/** A read of provenance npm answered with E404, as it was recorded. */
const readGone = { status: viewGone.status, stderr: viewGone.stderr, stdout: viewGone.stdout };

/** A read whose version carries provenance. */
const carries = {
  status: 0,
  stderr: '',
  stdout: JSON.stringify({ provenance: { predicateType: 'https://slsa.dev/provenance/v1' } }),
};

/** A platform package's name. */
>>>>>>> replace
<<<<<<< find
test('the recording was made with the arguments the check passes, but for the version it asked for (spec WAIT-13)', () => {
=======
/**
 * Runs the provenance wait over the reads given, on a clock that only the reads and the waits move.
 *
 * @param {Array<{ status: number | null, stderr: string | null, stdout: string | null }>} answers - Each read's
 *   outcome, in order; the last one repeats.
 * @returns {{ result: object, said: string[], slept: number[], tries: number }} What the wait returned, the lines
 *   it printed, the waits it asked for, and how many reads it made.
 */
const read = (answers) => {
  let clock = 0;
  let tries = 0;
  const said = [];
  const slept = [];
  const result = waitForProvenance({
    ask: () => {
      const answer = answers[Math.min(tries, answers.length - 1)];

      tries += 1;

      return answer;
    },
    now: () => clock,
    say: (line) => {
      said.push(line);
    },
    sleep: (seconds) => {
      slept.push(seconds);
      clock += seconds;
    },
    wanted: WANTED,
  });

  return { result, said, slept, tries };
};

test('the provenance recording was made with the arguments the check reads with, for a package never published (spec LAG-4)', () => {
  assert.deepEqual(viewGone.args, provenanceArgs('@dabay6/yak-analyzer-never-published@0.0.0-missing'));
  assert.equal(JSON.parse(viewGone.stdout).error.code, 'E404');
});

test('a read carries provenance only with a SLSA statement; E404 is retried, naming the package (spec LAG-3)', () => {
  assert.deepEqual(judgeProvenance(carries, WANTED), { kind: 'carries' });
  assert.deepEqual(judgeProvenance(readGone, WANTED), {
    kind: 'retry',
    why: `npm answered E404 to the read of ${WANTED}'s provenance`,
  });
});

test('anything else fails the read at once, as the check failed it before (spec LAG-3, PUB-15)', () => {
  for (const [answer, output] of [
    [{ status: 0, stderr: '', stdout: '' }, ''],
    [{ status: 0, stderr: '', stdout: '{"provenance":{"predicateType":"https://example.com/other"}}' }, '{"provenance":{"predicateType":"https://example.com/other"}}'],
    [{ status: 1, stderr: 'npm error code E403\n', stdout: '{"error":{"code":"E403"}}' }, '{"error":{"code":"E403"}}npm error code E403'],
    [{ status: 1, stderr: 'npm crashed\n', stdout: 'not json\n' }, 'not json\nnpm crashed'],
    [{ status: null, stderr: null, stdout: null }, ''],
  ]) {
    const { result, slept, tries } = read([answer]);

    assert.deepEqual(result, { carries: false, message: `${WANTED} carries no provenance on npmjs.com: ${output}` });
    assert.equal(tries, 1);
    assert.deepEqual(slept, []);
  }
});

test('an E404 read is tried again, 30 seconds after each, until it carries provenance (spec LAG-3)', () => {
  const { result, said, slept, tries } = read([readGone, readGone, carries]);

  assert.deepEqual(result, { carries: true });
  assert.equal(tries, 3);
  assert.deepEqual(slept, [GAP, GAP]);
  assert.deepEqual(said, [
    `try 1 failed after 0.0 minutes: npm answered E404 to the read of ${WANTED}'s provenance; trying again in 30 seconds`,
    `try 2 failed after 0.5 minutes: npm answered E404 to the read of ${WANTED}'s provenance; trying again in 30 seconds`,
  ]);
});

test('the read has 15 minutes of its own, and then says npmjs.com did not serve the version (spec LAG-3)', () => {
  const { result, tries } = read([readGone]);

  assert.equal(tries, LIMIT / GAP);
  assert.deepEqual(result, {
    carries: false,
    message: `npmjs.com still did not serve ${WANTED} after 14.5 minutes of asking for its provenance; on the last try npm answered E404 to the read of ${WANTED}'s provenance. Re-run the failed Published jobs later to check again`,
  });
});

test('the recording was made with the arguments the check passes, but for the version it asked for (spec WAIT-13)', () => {
>>>>>>> replace
```

```js edit path=scripts/workflow.test.mjs
<<<<<<< find
test('the check of the published packages stops after 25 minutes (spec WAIT-7)', () => {
  assert.match(workflow, /\n {4}name: Published \$\{\{ matrix\.target \}\}\r?\n(?: {4}\S.*\r?\n)*? {4}timeout-minutes: 25\r?\n/u);
});
=======
test('the check of the published packages stops after 40 minutes (spec WAIT-7, LAG-3a)', () => {
  assert.match(workflow, /\n {4}name: Published \$\{\{ matrix\.target \}\}\r?\n(?: {4}\S.*\r?\n)*? {4}timeout-minutes: 40\r?\n/u);
});
>>>>>>> replace
```

- [ ] **Step 2: Run the test to see it fail**

```bash
node --test scripts/check-published.test.mjs scripts/workflow.test.mjs
```

Expected: FAIL, `judgeProvenance` is not exported by `./lib/published.mjs`, and the workflow test finds
`timeout-minutes: 25`.

- [ ] **Step 3: Write the fixture, the shared loop, the read's wait and the time limit**

```json path=scripts/fixtures/npm-view-e404.json
{
  "about": "What the pinned publishing npm answered the read of the provenance of a package of @dabay6 that has never been published, through the arguments of provenanceArgs in scripts/lib/published.mjs and the npm() helper of scripts/lib/run.mjs (spec LAG-4). The path of npm's debug log under the recording machine's home folder is written as <home>. Record it again when provenanceArgs or PUBLISHER changes.",
  "npm": "11.21.2",
  "node": "v22.19.0",
  "platform": "linux",
  "args": [
    "--yes",
    "npm@11.21.2",
    "view",
    "@dabay6/yak-analyzer-never-published@0.0.0-missing",
    "dist.attestations",
    "--json",
    "--@dabay6:registry=https://registry.npmjs.org/"
  ],
  "status": 1,
  "stdout": "{\n  \"error\": {\n    \"code\": \"E404\",\n    \"summary\": \"Not Found - GET https://registry.npmjs.org/@dabay6%2fyak-analyzer-never-published - Not found\",\n    \"detail\": \"The requested resource '@dabay6/yak-analyzer-never-published@0.0.0-missing' could not be found or you do not have permission to access it.\\n\\nNote that you can also install from a\\ntarball, folder, http url, or git url.\"\n  }\n}\n",
  "stderr": "npm error code E404\nnpm error 404 Not Found - GET https://registry.npmjs.org/@dabay6%2fyak-analyzer-never-published - Not found\nnpm error 404\nnpm error 404  The requested resource '@dabay6/yak-analyzer-never-published@0.0.0-missing' could not be found or you do not have permission to access it.\nnpm error 404\nnpm error 404 Note that you can also install from a\nnpm error 404 tarball, folder, http url, or git url.\nnpm error A complete log of this run can be found in: <home>/.npm/_logs/2026-12-18T01_30_45_197Z-debug-0.log\n"
}
```

```js edit path=scripts/lib/published.mjs
<<<<<<< find
 * package published for the first time is not listed at all for those minutes, and npm answers E404. Nothing here
 * starts a process or waits by itself: the check hands it the try, the clock and the sleep, so the tests can hand it
 * others.
 */
import { REGISTRY } from './run.mjs';
=======
 * package published for the first time is not listed at all for those minutes, and npm answers E404, to an install
 * and to the read of its provenance alike (spec LAG-3). Nothing here starts a process or waits by itself: the check
 * hands it the try, the clock and the sleep, so the tests can hand it others.
 */
import { PUBLISHER, REGISTRY } from './run.mjs';
>>>>>>> replace
<<<<<<< find
const LAGGING = ['ETARGET', 'E404'];
=======
const LAGGING = ['ETARGET', 'E404'];

/** The code npm's `view` gives for a package or version npmjs.com does not serve (spec LAG-3). */
const NOT_THERE = 'E404';

/** How the kind of a provenance statement begins: SLSA's (spec PUB-15). */
const PROVENANCE = 'https://slsa.dev/provenance/';
>>>>>>> replace
<<<<<<< find
/**
 * Tries the install until it brings the platform package, until npm answers with a failure that is not the lag, or
 * until the next try would start after the limit (spec WAIT-6, WAIT-9 to WAIT-11). It prints a line before each wait.
 *
 * @param {object} how - What it is handed.
 * @param {() => { hasPlatform: boolean, status: number | null, stderr: string }} how.attempt - Makes one try.
 * @param {() => number} how.now - The time, in seconds.
 * @param {string} how.platform - The platform package's name.
 * @param {(line: string) => void} how.say - Prints a line to the log.
 * @param {(seconds: number) => void} how.sleep - Waits.
 * @param {string} how.wanted - The package and version, as `<name>@<version>`.
 * @returns {{ installed: true } | { installed: false, message: string }} Whether a try installed it, and why not.
 */
export function waitForInstall({ attempt, now, platform, say, sleep, wanted }) {
  const start = now();

  for (let tries = 1; ; tries += 1) {
    const verdict = judge(attempt(), platform);

    if (verdict.kind === 'installed') {
      return { installed: true };
    }

    if (verdict.kind === 'fail') {
      return {
        installed: false,
        message:
          verdict.code === undefined
            ? `npm could not install ${wanted} from npmjs.com and gave no error code, so it is not tried again`
            : `npm could not install ${wanted} from npmjs.com: it answered ${verdict.code}, which is not the wait for a new version, so it is not tried again`,
      };
    }

    const elapsed = now() - start;
    const minutes = (elapsed / 60).toFixed(1);

    if (elapsed + GAP >= LIMIT) {
      return {
        installed: false,
        message: `npmjs.com still did not serve ${wanted} after ${minutes} minutes of trying; on the last try ${verdict.why}. Re-run the failed Published jobs later to check again`,
      };
    }

    say(`try ${tries} failed after ${minutes} minutes: ${verdict.why}; trying again in ${GAP} seconds`);
    sleep(GAP);
  }
}
=======
/**
 * Makes one try after another, `GAP` seconds apart, until a try's verdict is not to try again, or until the next try
 * would start after the limit, counted from this call's first try (spec WAIT-6, WAIT-9, LAG-3). It prints a line
 * before each wait.
 *
 * @template {{ kind: string }} T
 * @param {object} how - What it is handed.
 * @param {() => T | { kind: 'retry', why: string }} how.attempt - Makes one try, and says what it means.
 * @param {() => number} how.now - The time, in seconds.
 * @param {(line: string) => void} how.say - Prints a line to the log.
 * @param {(seconds: number) => void} how.sleep - Waits.
 * @returns {T | { kind: 'timeout', minutes: string, why: string }} The first verdict that is not to try again, or how
 *   long it tried and why its last try failed.
 */
function keepTrying({ attempt, now, say, sleep }) {
  const start = now();

  for (let tries = 1; ; tries += 1) {
    const verdict = attempt();

    if (verdict.kind !== 'retry') {
      return verdict;
    }

    const elapsed = now() - start;
    const minutes = (elapsed / 60).toFixed(1);

    if (elapsed + GAP >= LIMIT) {
      return { kind: 'timeout', minutes, why: verdict.why };
    }

    say(`try ${tries} failed after ${minutes} minutes: ${verdict.why}; trying again in ${GAP} seconds`);
    sleep(GAP);
  }
}

/**
 * Tries the install until it brings the platform package, until npm answers with a failure that is not the lag, or
 * until the next try would start after the limit (spec WAIT-6, WAIT-9 to WAIT-11). It prints a line before each wait.
 *
 * @param {object} how - What it is handed.
 * @param {() => { hasPlatform: boolean, status: number | null, stderr: string }} how.attempt - Makes one try.
 * @param {() => number} how.now - The time, in seconds.
 * @param {string} how.platform - The platform package's name.
 * @param {(line: string) => void} how.say - Prints a line to the log.
 * @param {(seconds: number) => void} how.sleep - Waits.
 * @param {string} how.wanted - The package and version, as `<name>@<version>`.
 * @returns {{ installed: true } | { installed: false, message: string }} Whether a try installed it, and why not.
 */
export function waitForInstall({ attempt, now, platform, say, sleep, wanted }) {
  const ended = keepTrying({
    attempt: () => {
      return judge(attempt(), platform);
    },
    now,
    say,
    sleep,
  });

  if (ended.kind === 'installed') {
    return { installed: true };
  }

  if (ended.kind === 'fail') {
    return {
      installed: false,
      message:
        ended.code === undefined
          ? `npm could not install ${wanted} from npmjs.com and gave no error code, so it is not tried again`
          : `npm could not install ${wanted} from npmjs.com: it answered ${ended.code}, which is not the wait for a new version, so it is not tried again`,
    };
  }

  return {
    installed: false,
    message: `npmjs.com still did not serve ${wanted} after ${ended.minutes} minutes of trying; on the last try ${ended.why}. Re-run the failed Published jobs later to check again`,
  };
}

/**
 * The read of a package's provenance at a version, as `npx` arguments: the pinned publishing npm's `view` of the
 * version's attestations, as JSON (spec PUB-15). `scripts/fixtures/npm-view-e404.json` was recorded with them, and is
 * recorded again when they change (spec LAG-4).
 *
 * @param {string} wanted - The package and version, as `<name>@<version>`.
 * @returns {string[]} The arguments.
 */
export function provenanceArgs(wanted) {
  return ['--yes', PUBLISHER, 'view', wanted, 'dist.attestations', '--json', REGISTRY];
}

/**
 * Says what one read of a package's provenance means (spec PUB-15, LAG-3): the version carries provenance; npm
 * answered E404, which npmjs.com gives while it has not caught up with a new package; or anything else, which fails
 * at once with npm's output, a version published without provenance included.
 *
 * @param {{ status: number | null, stderr: string | null, stdout: string | null }} asked - How npm ended, and what it
 *   wrote.
 * @param {string} wanted - The package and version, as `<name>@<version>`.
 * @returns {{ kind: 'carries' } | { kind: 'retry', why: string } | { kind: 'fail', message: string }} What the check
 *   does next.
 */
export function judgeProvenance({ status, stderr, stdout }, wanted) {
  let answer;

  try {
    answer = JSON.parse(stdout ?? '');
  } catch {
    answer = undefined;
  }

  // npm prints nothing for a version that carries no provenance.
  const kind = status === 0 ? answer?.provenance?.predicateType : undefined;

  if (typeof kind === 'string' && kind.startsWith(PROVENANCE)) {
    return { kind: 'carries' };
  }

  if (status !== 0 && answer?.error?.code === NOT_THERE) {
    return { kind: 'retry', why: `npm answered ${NOT_THERE} to the read of ${wanted}'s provenance` };
  }

  return {
    kind: 'fail',
    message: `${wanted} carries no provenance on npmjs.com: ${`${stdout ?? ''}${stderr ?? ''}`.trim()}`,
  };
}

/**
 * Reads a package's provenance until the version carries it, until npm answers with a failure that is not the lag, or
 * until the next read would start 15 minutes after this call's first (spec LAG-3). It prints a line before each wait.
 *
 * @param {object} how - What it is handed.
 * @param {() => { status: number | null, stderr: string | null, stdout: string | null }} how.ask - Makes one read.
 * @param {() => number} how.now - The time, in seconds.
 * @param {(line: string) => void} how.say - Prints a line to the log.
 * @param {(seconds: number) => void} how.sleep - Waits.
 * @param {string} how.wanted - The package and version, as `<name>@<version>`.
 * @returns {{ carries: true } | { carries: false, message: string }} Whether a read found provenance, and why not.
 */
export function waitForProvenance({ ask, now, say, sleep, wanted }) {
  const ended = keepTrying({
    attempt: () => {
      return judgeProvenance(ask(), wanted);
    },
    now,
    say,
    sleep,
  });

  if (ended.kind === 'carries') {
    return { carries: true };
  }

  if (ended.kind === 'fail') {
    return { carries: false, message: ended.message };
  }

  return {
    carries: false,
    message: `npmjs.com still did not serve ${wanted} after ${ended.minutes} minutes of asking for its provenance; on the last try ${ended.why}. Re-run the failed Published jobs later to check again`,
  };
}
>>>>>>> replace
```

```js edit path=scripts/check-published.mjs
<<<<<<< find
 * new package (spec LAG-1). It then reads from npmjs.com that each package it installed
 * carries provenance at that version (spec PUB-15).
=======
 * new package (spec LAG-1). It then reads from npmjs.com that each package it installed
 * carries provenance at that version (spec PUB-15), reading again for up to 15 minutes of its own while npm answers
 * E404 (spec LAG-3).
>>>>>>> replace
<<<<<<< find
import { INSTALL_ARGS, waitForInstall } from './lib/published.mjs';
=======
import { INSTALL_ARGS, provenanceArgs, waitForInstall, waitForProvenance } from './lib/published.mjs';
>>>>>>> replace
<<<<<<< find
  PLATFORM_DIR,
  PUBLISHER,
  REGISTRY,
  RELEASES,
=======
  PLATFORM_DIR,
  RELEASES,
>>>>>>> replace
<<<<<<< find
/**
 * Stops unless a package carries provenance on npmjs.com at the version.
 *
 * @param {string} name - The package.
 * @param {string} version - Its version.
 */
const carriesProvenance = (name, version) => {
  const asked = npm('npx', ['--yes', PUBLISHER, 'view', `${name}@${version}`, 'dist.attestations', '--json', REGISTRY]);
  let kind;

  try {
    kind = JSON.parse(asked.stdout).provenance?.predicateType;
  } catch {
    kind = undefined;
  }

  // npm prints nothing for a version that carries no provenance.
  if (asked.status !== 0 || typeof kind !== 'string' || !kind.startsWith('https://slsa.dev/provenance/')) {
    fail(`${name}@${version} carries no provenance on npmjs.com: ${`${asked.stdout}${asked.stderr}`.trim()}`);
  }

  console.log(`${name}@${version} carries provenance`);
};
=======
/**
 * Stops unless a package carries provenance on npmjs.com at the version, reading again while npmjs.com has not caught
 * up with a new package, as `lib/published.mjs` decides (spec PUB-15, LAG-3).
 *
 * @param {string} name - The package.
 * @param {string} version - Its version.
 */
const carriesProvenance = (name, version) => {
  const wanted = `${name}@${version}`;
  const read = waitForProvenance({
    ask: () => {
      return npm('npx', provenanceArgs(wanted));
    },
    now: () => {
      return Date.now() / 1000;
    },
    say: (line) => {
      console.log(line);
    },
    sleep,
    wanted,
  });

  if (!read.carries) {
    fail(read.message);
  }

  console.log(`${wanted} carries provenance`);
};
>>>>>>> replace
```

```yaml edit path=.github/workflows/ci.yml
<<<<<<< find
  # provenance (spec PUB-9, PUB-15; yak-graph spec VERS-2; yak-graph Python spec REL-2). It waits up to 15 minutes for npmjs.com to serve the new version
  # (spec WAIT-6). It runs when a release's tag is on this commit and this run published, or every package was
=======
  # provenance (spec PUB-9, PUB-15; yak-graph spec VERS-2; yak-graph Python spec REL-2). It waits up to 15 minutes for npmjs.com to serve the new version
  # (spec WAIT-6), or a new package, which npm answers with E404 meanwhile, and as long again for each read of
  # provenance that npm answers with E404 (spec LAG-1, LAG-3); 40 minutes stops a job whose npm hangs, or whose
  # waits pile up past one install's and one read's (spec LAG-3a). It runs when a release's tag is on this commit and this run published, or every package was
>>>>>>> replace
<<<<<<< find
    needs: [release-facts, publish]
    timeout-minutes: 25
=======
    needs: [release-facts, publish]
    timeout-minutes: 40
>>>>>>> replace
```

- [ ] **Step 4: Run the test to see it pass**

```bash
node --test scripts/check-published.test.mjs scripts/workflow.test.mjs
```

Expected: PASS, every test, the Dec 4 install tests among them unchanged.

- [ ] **Step 5: Commit**

```bash
git add scripts/lib/published.mjs scripts/check-published.mjs scripts/fixtures/npm-view-e404.json scripts/check-published.test.mjs scripts/workflow.test.mjs .github/workflows/ci.yml
git commit -m "ci(release): wait out a new package's 404 when reading provenance"
```

Expected: one commit; the commit-msg hook passes.

### Task 3: The publishing job's failure says where to look

**Implements:** LAG-5

**Test:** `node --test scripts/publishing.test.mjs`

**Files:**
- Modify: `scripts/lib/run.mjs`, `scripts/dry-run-publish.mjs`
- Test: `scripts/publishing.test.mjs`

**Interfaces:**
- Consumes: the heading `### The readers' releases` in `CONTRIBUTING.md`.
- Produces: `publishFailed(wanted: string): string` in `scripts/lib/run.mjs`.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/publishing.test.mjs
<<<<<<< find
import { readdirSync } from 'node:fs';
=======
import { readdirSync, readFileSync } from 'node:fs';
>>>>>>> replace
<<<<<<< find
import { MAIN_DIR, manifest, npm, PACKAGE_DIRS, PUBLISHER, REGISTRY, releaseLines, RELEASES, ROOT, TARGETS } from './lib/run.mjs';
=======
import {
  MAIN_DIR,
  manifest,
  npm,
  PACKAGE_DIRS,
  PUBLISHER,
  publishFailed,
  REGISTRY,
  releaseLines,
  RELEASES,
  ROOT,
  TARGETS,
} from './lib/run.mjs';
>>>>>>> replace
<<<<<<< find
test('the publishing way is refused outside the publishing job, before anything is read or sent (spec CI-5)', () => {
=======
test('a failed publish points at npm\'s reason, the token a new package needs, and a refusal as already published (spec LAG-5)', () => {
  const message = publishFailed('@dabay6/yak-reader-python@0.1.0');

  for (const said of [
    'npm could not publish @dabay6/yak-reader-python@0.1.0;',
    'npm\'s reason is in the lines above',
    'the usual cause is a token not allowed to publish it',
    'under "The readers\' releases" in CONTRIBUTING.md',
    'already published',
    'run the job again some minutes later',
    'fix the release in the next version',
    'put it right and run the job again',
  ]) {
    assert.ok(message.includes(said), said);
  }

  assert.ok(readFileSync(join(ROOT, 'CONTRIBUTING.md'), 'utf8').includes('\n### The readers\' releases'));
});

test('the publishing way is refused outside the publishing job, before anything is read or sent (spec CI-5)', () => {
>>>>>>> replace
```

- [ ] **Step 2: Run the test to see it fail**

```bash
node --test scripts/publishing.test.mjs
```

Expected: FAIL, `publishFailed` is not exported by `./lib/run.mjs`.

- [ ] **Step 3: Write the message and use it**

```js edit path=scripts/lib/run.mjs
<<<<<<< find
/**
 * Asks npmjs.com whether a package's version is there for anyone to install.
=======
/**
 * The publishing job's message when npm fails to publish a package (spec LAG-5). It reads nothing from npm's output,
 * so it says where npm's reason is and names the usual causes, for any package, without claiming one.
 *
 * @param {string} wanted - The package and version, as `<name>@<version>`.
 * @returns {string} The message.
 */
export function publishFailed(wanted) {
  return [
    `npm could not publish ${wanted}; npm's reason is in the lines above.`,
    'When the package is new (a reader\'s first release), the usual cause is a token not allowed to publish it:',
    'the paragraph on a reader\'s first release under "The readers\' releases" in CONTRIBUTING.md says how to make',
    'the token.',
    'When npm answers that the version is already published, an earlier run most likely published it and npmjs.com',
    'has not caught up yet: run the job again some minutes later. If it is still refused once the Published jobs\'',
    '15-minute wait would be over, the version number was used before, so fix the release in the next version.',
    'Otherwise, put it right and run the job again.',
  ].join(' ');
}

/**
 * Asks npmjs.com whether a package's version is there for anyone to install.
>>>>>>> replace
```

```js edit path=scripts/dry-run-publish.mjs
<<<<<<< find
  packedFile,
  PUBLISHER,
=======
  packedFile,
  publishFailed,
  PUBLISHER,
>>>>>>> replace
<<<<<<< find
    fail(`npm could not publish ${name}@${version}; put it right and run the job again`);
=======
    fail(publishFailed(`${name}@${version}`));
>>>>>>> replace
```

- [ ] **Step 4: Run the test to see it pass**

```bash
node --test scripts/publishing.test.mjs
```

Expected: PASS, every test.

- [ ] **Step 5: Commit**

```bash
git add scripts/lib/run.mjs scripts/dry-run-publish.mjs scripts/publishing.test.mjs
git commit -m "ci(release): say where to look when a publish fails"
```

Expected: one commit; the commit-msg hook passes.

### Task 4: The guide names the token setting and the check's wait

**Implements:** LAG-6, LAG-7

**Test:** `node --test scripts/contributing.test.mjs`

**Files:**
- Modify: `CONTRIBUTING.md`
- Test: `scripts/contributing.test.mjs`

**Interfaces:**
- Consumes: nothing new.
- Produces: the guide's token steps and failure lines, read by Task 3's message.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
test('the guide names the commands, and says how a fixture is written and run (spec DOC-1, OUT-2)', () => {
=======
test('the guide names the token setting a first release needs, and says the check waits for npmjs.com (spec LAG-6, LAG-7)', () => {
  const text = guide.replaceAll('\r\n', '\n');

  assert.equal(text.split('"Read and write (publish and stage)"').length - 1, 2);
  assert.ok(!text.includes('write to `@dabay6`'));

  for (const said of [
    'not "Read and write (stage only)"',
    'refused by npm as already published',
    '- **A `Published` job runs long.**',
    'The check waits up to 15 minutes for npmjs.com',
    'its time limit of 40 minutes',
  ]) {
    assert.ok(text.includes(said), said);
  }
});

test('the guide names the commands, and says how a fixture is written and run (spec DOC-1, OUT-2)', () => {
>>>>>>> replace
```

- [ ] **Step 2: Run the test to see it fail**

```bash
node --test scripts/contributing.test.mjs
```

Expected: FAIL, `0 !== 2` in the new test.

- [ ] **Step 3: Write the guide's lines**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
with a token, before npm stops publishing with tokens in January 2027: make an access token that can
write to `@dabay6`, with "Bypass 2FA" chosen and a life of days, and store it as the secret
=======
with a token, before npm stops publishing with tokens in January 2027: make an access token that can
publish to `@dabay6`, with "Read and write (publish and stage)" chosen under "Packages and scopes",
not "Read and write (stage only)", which cannot publish a new package, with "Bypass 2FA" chosen
and a life of days, and store it as the secret
>>>>>>> replace
<<<<<<< find
  publishes the rest. It never publishes the main package before all five platform packages are
  there.
=======
  publishes the rest. It never publishes the main package before all five platform packages are
  there. Run again soon after, it may be refused by npm as already published for a package the
  failed run published, while npmjs.com catches up: run it again some minutes later.
>>>>>>> replace
<<<<<<< find
  access token that can write to `@dabay6`, with "Bypass 2FA" chosen and a life of days, store it
  as the secret `NPM_TOKEN` of the environment `npm`, and run the job again.
=======
  access token that can publish to `@dabay6`, with "Read and write (publish and stage)" chosen
  under "Packages and scopes", "Bypass 2FA" chosen and a life of days, store it as the secret
  `NPM_TOKEN` of the environment `npm`, and run the job again.
>>>>>>> replace
<<<<<<< find
- **A published package cannot be installed.** One of the five check jobs fails.
=======
- **A `Published` job runs long.** The check waits up to 15 minutes for npmjs.com to serve a new
  version or a new package, to its install and again to the read of its provenance, so a job that
  runs long after a release is waiting, not stuck. When it still fails after the wait, or GitHub
  stops it at its time limit of 40 minutes, run the failed `Published` jobs again later.
- **A published package cannot be installed.** One of the five check jobs fails.
>>>>>>> replace
```

- [ ] **Step 4: Run the test to see it pass**

```bash
node --test scripts/contributing.test.mjs
```

Expected: PASS, every test.

- [ ] **Step 5: Commit**

```bash
git add CONTRIBUTING.md scripts/contributing.test.mjs
git commit -m "docs(contributing): name the token setting a first release needs"
```

Expected: one commit; the commit-msg hook passes.
