# The check of a published release waits long enough for npm: implementation plan

**Goal:** Make the `Published <target>` jobs keep trying the install for up to 15 minutes while npm answers
ETARGET or leaves out the platform package, fail at once on anything else, and run only after this run's publish
or when all six packages were already there.

**Architecture:** The deciding goes into a new module, `scripts/lib/published.mjs`, which starts no process and
never waits by itself: it reads npm's error code, judges each try, and runs the retry loop over a clock, a sleep
and a try that it is handed. `scripts/check-published.mjs` hands it the real ones, so the new
`scripts/check-published.test.mjs` tests the module with a fake clock and npm's recorded ETARGET answer, without
the network. The `check-published` job in `.github/workflows/ci.yml` gets a narrower `if:` and a time limit.

**Spec:** docs/specs/2026-12-04-published-check-waits-for-npm-design.md

**Implements:** WAIT-*

## Global constraints

- The check keeps trying for up to 15 minutes from the start of its first try, 30 seconds after each try ends; no
  try starts once the 15 minutes are up, and no wait that would end after them is begun (WAIT-6).
- Only ETARGET and an install that left out the platform package are retried; every other failure, and a failure
  with no code, fails at once (WAIT-3, WAIT-4). Network faults are not retried (owner).
- Every try passes `--prefer-online` (WAIT-2) and starts from a new, empty folder (WAIT-1).
- The install uses the runner's own npm, the one bundled with Node 22.18.0, which is npm 10.9.3 (WAIT-12).
- The `check-published` job's `timeout-minutes` is 25 (WAIT-7).
- The scripts need nothing beyond Node 22.18 itself (`CONTRIBUTING.md`, Toolchain).
- No committed file names a machine or a user (`CONTRIBUTING.md`, "No private names"; WAIT-13).

## Decisions

These are the plan's calls, on what the spec leaves to the builder.

- **npm's plain error line, not `--json`.** The recording (WAIT-13) shows npm 10.9.3 writes
  `npm error code ETARGET` to standard error with or without `--json`, and `--json` would put a JSON document in
  the log in place of npm's usual lines. So the install keeps npm's plain output, and the check reads the code from
  the line `npm error code <code>` on standard error, whatever its line ending.
- **The recording.** It was made on Windows, through the `npm()` helper of `scripts/lib/run.mjs` and so through
  `cmd.exe`, with Node 22.19.0. Node 22.19.0 bundles npm 10.9.3, as Node 22.18.0 does (nodejs.org's release index,
  `https://nodejs.org/dist/index.json`), so it is the same npm the runners use. Being made on Windows, it needs no
  second try there. The path of npm's debug log, under the recording machine's home folder, is written as
  `<home>`. It is `scripts/fixtures/npm-etarget.json`.
- **A module of its own.** The deciding goes in `scripts/lib/published.mjs`, not in `scripts/lib/run.mjs`, which
  holds what several scripts share; only the check uses this. It is not shared with `isPublished`, which reads a
  different thing, the JSON `npm view` prints.
- **No time limit of its own on a try.** A hung install is ended by the job's 25 minutes (WAIT-7). On Windows a
  per-try limit would end only `cmd.exe` (the spec's Left to the builder), and nothing so far has hung.
- **npm's output is written to the log after each try,** standard output and standard error each to its own
  stream (WAIT-8). A try lasts seconds.
- **The messages.** A retry prints `try <n> failed after <m> minutes: <why>; trying again in 30 seconds`, where
  `<why>` is `npm answered ETARGET` or `the install left out <platform package>` (WAIT-9). Giving up says
  `npmjs.com still did not serve <package>@<version> after <m> minutes of trying; on the last try <why>. Re-run the
  failed Published jobs later to check again` (WAIT-10). Another code says `npm could not install
  <package>@<version> from npmjs.com: it answered <code>, which is not the wait for a new version, so it is not
  tried again`, and no code says `npm could not install <package>@<version> from npmjs.com and gave no error code,
  so it is not tried again` (WAIT-11). `<m>` is minutes since the first try began, to one decimal.

## Review focus

- **A spawn that fails before npm runs** (`spawnSync` sets `status` to `null` and may leave `stdout` and `stderr`
  `null`). `attempt` in `scripts/check-published.mjs` turns a missing stream into `''`; the module's side, a
  `null` status with empty standard error failing at once with no code, is pinned by Task 1's test "a try with no
  code npm wrote fails at once".
- **The job's condition,** which no test runs: GitHub's own evaluation of `needs.publish.result` and
  `needs.release-facts.outputs.publish`. Task 2's test pins the text; the cases are a release run (publish
  `success`), a re-run with all six packages there (publish `skipped`, `publish` output `false`), and a failed
  packing step on a tagged commit (publish `skipped`, `publish` output `true`), where the job must not run.
- **The real lag on a release.** Nothing but a release shows npmjs.com's behaviour. The first release after this
  merges, the owner reads one `Published` job's log: a retry line per failed try, then the launcher's answer.

### Task 1: The check retries only npm's lag, for up to 15 minutes

**Implements:** WAIT-1 to WAIT-6, WAIT-8 to WAIT-14

**Test:** `node --test scripts/check-published.test.mjs`

**Files:**
- Create: `scripts/check-published.test.mjs`
- Create: `scripts/fixtures/npm-etarget.json`
- Create: `scripts/lib/published.mjs`
- Modify: `scripts/check-published.mjs`

**Interfaces:**
- Consumes: `REGISTRY`, `npm()`, `sleep()`, `fail()`, `manifest()`, `MAIN_DIR`, `PLATFORM_DIR`, `PUBLISHER` and
  `ROOT` from `scripts/lib/run.mjs`.
- Produces: `scripts/lib/published.mjs` exporting `LIMIT` (900), `GAP` (30), `INSTALL_ARGS`, `errorCode(stderr)`,
  `judge(tried, platform)` and `waitForInstall({ attempt, now, platform, say, sleep, wanted })`, which returns
  `{ installed: true }` or `{ installed: false, message }`.

- [ ] **Step 1: Write the failing test**

```js path=scripts/check-published.test.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { errorCode, GAP, INSTALL_ARGS, judge, LIMIT, waitForInstall } from './lib/published.mjs';
import { ROOT } from './lib/run.mjs';

/** What npm 10.9.3 answered an install of a version that does not exist, through the check's own arguments. */
const recorded = JSON.parse(readFileSync(join(ROOT, 'scripts', 'fixtures', 'npm-etarget.json'), 'utf8'));

/** A platform package's name. */
const PLATFORM = '@dabay6/yak-analyzer-linux-x64';

/** The package and version the tests ask for. */
const WANTED = '@dabay6/yak-analyzer@1.2.3';

/** A try npm answered with ETARGET, as it was recorded. */
const notListed = { hasPlatform: false, status: recorded.status, stderr: recorded.stderr };

/** The same try, its line ends written as Windows writes them. */
const notListedCrlf = { ...notListed, stderr: recorded.stderr.replaceAll('\n', '\r\n') };

/** A try whose install brought the platform package. */
const installed = { hasPlatform: true, status: 0, stderr: '' };

/** A try whose install worked but left the platform package out. */
const leftOut = { hasPlatform: false, status: 0, stderr: '' };

/**
 * Runs the wait over the tries given, on a clock that only the tries and the waits move.
 *
 * @param {Array<{ hasPlatform: boolean, status: number | null, stderr: string }>} answers - Each try's outcome, in
 *   order; the last one repeats.
 * @param {number} [took] - The seconds each try takes.
 * @returns {{ result: object, said: string[], slept: number[], tries: number }} What the wait returned, the lines
 *   it printed, the waits it asked for, and how many tries it made.
 */
const run = (answers, took = 0) => {
  let clock = 0;
  let tries = 0;
  const said = [];
  const slept = [];
  const result = waitForInstall({
    attempt: () => {
      const answer = answers[Math.min(tries, answers.length - 1)];

      tries += 1;
      clock += took;

      return answer;
    },
    now: () => clock,
    platform: PLATFORM,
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

test('the recording was made with the arguments the check passes, but for the version it asked for (spec WAIT-13)', () => {
  assert.deepEqual(recorded.args.slice(0, -1), INSTALL_ARGS);
  assert.equal(recorded.args.at(-1), '@dabay6/yak-analyzer@0.0.0-missing');
  assert.ok(INSTALL_ARGS.includes('--prefer-online'));
});

test('npm\'s code is read from its error line, whichever line end it has (spec WAIT-13)', () => {
  assert.equal(errorCode(notListed.stderr), 'ETARGET');
  assert.equal(errorCode(notListedCrlf.stderr), 'ETARGET');
  assert.equal(errorCode(''), undefined);
});

test('a try is installed only with the platform package; ETARGET and a left-out platform package are retried', () => {
  assert.deepEqual(judge(installed, PLATFORM), { kind: 'installed' });
  assert.deepEqual(judge(notListed, PLATFORM), { kind: 'retry', why: 'npm answered ETARGET' });
  assert.deepEqual(judge(leftOut, PLATFORM), { kind: 'retry', why: `the install left out ${PLATFORM}` });
  assert.deepEqual(judge({ hasPlatform: false, status: 1, stderr: 'npm error code E404\n' }, PLATFORM), {
    code: 'E404',
    kind: 'fail',
  });
});

test('ETARGET is tried again, 30 seconds after each try, until the install works (spec WAIT-3, WAIT-6, WAIT-9)', () => {
  const { result, said, slept, tries } = run([notListed, notListedCrlf, installed]);

  assert.deepEqual(result, { installed: true });
  assert.equal(tries, 3);
  assert.deepEqual(slept, [GAP, GAP]);
  assert.deepEqual(said, [
    'try 1 failed after 0.0 minutes: npm answered ETARGET; trying again in 30 seconds',
    'try 2 failed after 0.5 minutes: npm answered ETARGET; trying again in 30 seconds',
  ]);
});

test('an install that left out the platform package is tried again (spec WAIT-4)', () => {
  const { result, said, tries } = run([leftOut, installed]);

  assert.deepEqual(result, { installed: true });
  assert.equal(tries, 2);
  assert.deepEqual(said, [`try 1 failed after 0.0 minutes: the install left out ${PLATFORM}; trying again in 30 seconds`]);
});

test('another code fails at once, naming it (spec WAIT-3, WAIT-11)', () => {
  const { result, slept, tries } = run([
    { hasPlatform: false, status: 1, stderr: 'npm error code ECONNRESET\r\nnpm error network aborted\r\n' },
  ]);

  assert.deepEqual(result, {
    installed: false,
    message: `npm could not install ${WANTED} from npmjs.com: it answered ECONNRESET, which is not the wait for a new version, so it is not tried again`,
  });
  assert.equal(tries, 1);
  assert.deepEqual(slept, []);
});

test('a try with no code npm wrote fails at once (spec WAIT-3, WAIT-11)', () => {
  for (const answer of [
    { hasPlatform: false, status: 1, stderr: 'something went wrong\n' },
    { hasPlatform: false, status: null, stderr: '' },
  ]) {
    const { result, tries } = run([answer]);

    assert.deepEqual(result, {
      installed: false,
      message: `npm could not install ${WANTED} from npmjs.com and gave no error code, so it is not tried again`,
    });
    assert.equal(tries, 1);
  }
});

test('no try starts, and no wait begins, once the 15 minutes would be up (spec WAIT-6, WAIT-10)', () => {
  const { result, said, slept, tries } = run([notListed]);

  assert.equal(LIMIT, 15 * 60);
  assert.equal(tries, LIMIT / GAP);
  assert.equal(slept.length, tries - 1);
  assert.equal(said.length, tries - 1);
  assert.deepEqual(result, {
    installed: false,
    message: `npmjs.com still did not serve ${WANTED} after 14.5 minutes of trying; on the last try npm answered ETARGET. Re-run the failed Published jobs later to check again`,
  });
});

test('a try that ends past the limit is the last (spec WAIT-6)', () => {
  const { result, slept, tries } = run([leftOut], LIMIT + 60);

  assert.equal(tries, 1);
  assert.deepEqual(slept, []);
  assert.deepEqual(result, {
    installed: false,
    message: `npmjs.com still did not serve ${WANTED} after 16.0 minutes of trying; on the last try the install left out ${PLATFORM}. Re-run the failed Published jobs later to check again`,
  });
});
```

- [ ] **Step 2: Run it to see it fail**

```bash
node --test scripts/check-published.test.mjs
```

Expected: it fails, because `scripts/lib/published.mjs` does not exist (`ERR_MODULE_NOT_FOUND`).

- [ ] **Step 3: Write the recording, the module and the check**

```json path=scripts/fixtures/npm-etarget.json
{
  "about": "What npm answered an install of a version of @dabay6/yak-analyzer that does not exist, through the check's own arguments and the npm() helper of scripts/lib/run.mjs (spec WAIT-13). The path of npm's debug log under the recording machine's home folder is written as <home>. Record it again when INSTALL_ARGS in scripts/lib/published.mjs changes.",
  "npm": "10.9.3",
  "node": "v22.19.0",
  "platform": "win32",
  "args": [
    "install",
    "--ignore-scripts",
    "--no-audit",
    "--no-fund",
    "--no-update-notifier",
    "--prefer-online",
    "--@dabay6:registry=https://registry.npmjs.org/",
    "@dabay6/yak-analyzer@0.0.0-missing"
  ],
  "status": 1,
  "stdout": "",
  "stderr": "npm error code ETARGET\nnpm error notarget No matching version found for @dabay6/yak-analyzer@0.0.0-missing.\nnpm error notarget In most cases you or one of your dependencies are requesting\nnpm error notarget a package version that doesn't exist.\nnpm error A complete log of this run can be found in: <home>\\AppData\\Local\\npm-cache\\_logs\\2026-12-04T17_32_38_690Z-debug-0.log\n"
}
```

```js path=scripts/lib/published.mjs
/**
 * How the check of a published release, `scripts/check-published.mjs`, waits for npmjs.com to serve a new version
 * (spec WAIT-2 to WAIT-11). Right after a publish, npmjs.com can go on serving a package's listing without the new
 * version for some minutes, and npm answers an install of it with ETARGET. Nothing here starts a process or waits by
 * itself: the check hands it the try, the clock and the sleep, so the tests can hand it others.
 */
import { REGISTRY } from './run.mjs';

/** How long the check keeps trying, in seconds, from the start of its first try (spec WAIT-6). */
export const LIMIT = 15 * 60;

/** How long it waits after a try ends before the next one starts, in seconds (spec WAIT-6). */
export const GAP = 30;

/**
 * The install's arguments, before the package asked for. `--prefer-online` makes npm ask npmjs.com for the listing on
 * every try, not answer from its own cached copy (spec WAIT-2). `scripts/fixtures/npm-etarget.json` was recorded with
 * them, and is recorded again when they change (spec WAIT-13).
 */
export const INSTALL_ARGS = [
  'install',
  '--ignore-scripts',
  '--no-audit',
  '--no-fund',
  '--no-update-notifier',
  '--prefer-online',
  REGISTRY,
];

/** The code npm gives when a package is there but the version asked for is not listed yet (spec WAIT-3). */
const NOT_LISTED = 'ETARGET';

/**
 * Reads npm's error code from what it wrote to standard error: its line `npm error code <code>`, whichever line end it
 * was written with (spec WAIT-13).
 *
 * @param {string} stderr - What npm wrote to standard error.
 * @returns {string | undefined} The code, or nothing when npm wrote none.
 */
export function errorCode(stderr) {
  return /^npm error code (\S+)\r?$/mu.exec(stderr)?.[1];
}

/**
 * Says what one try's install means (spec WAIT-3 to WAIT-5).
 *
 * @param {{ hasPlatform: boolean, status: number | null, stderr: string }} tried - How npm ended, what it wrote to
 *   standard error, and whether the platform package is in the try's folder.
 * @param {string} platform - The platform package's name.
 * @returns {{ kind: 'installed' } | { kind: 'retry', why: string } | { kind: 'fail', code: string | undefined }} What
 *   the check does next.
 */
export function judge({ hasPlatform, status, stderr }, platform) {
  if (status === 0) {
    return hasPlatform ? { kind: 'installed' } : { kind: 'retry', why: `the install left out ${platform}` };
  }

  const code = errorCode(stderr);

  return code === NOT_LISTED ? { kind: 'retry', why: `npm answered ${NOT_LISTED}` } : { code, kind: 'fail' };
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
```

```js path=scripts/check-published.mjs
/**
 * Installs the published main package by its name and version from npmjs.com into a new folder, as a user's npm
 * will, and runs the launcher's version answer (spec PUB-9). While npmjs.com has not caught up with the publish, it
 * tries again for up to 15 minutes, as `lib/published.mjs` decides (spec WAIT-1 to WAIT-12). It then reads from
 * npmjs.com that the main package and this machine's platform package carry provenance at that version (spec
 * PUB-15). It needs no secret.
 */
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { INSTALL_ARGS, waitForInstall } from './lib/published.mjs';
import { fail, MAIN_DIR, manifest, npm, PLATFORM_DIR, PUBLISHER, REGISTRY, sleep } from './lib/run.mjs';

/** The main package's name, version and `bin` map. */
const { bin, name, version } = manifest(MAIN_DIR);

/** This machine's platform package. */
const platform = manifest(PLATFORM_DIR).name;

/** The line the binary prints for its version (spec BIN-1). */
const expected = `yak-analyzer ${version}\n`;

/** The folder of the try whose install brought the platform package, once one has. */
let folder;

/**
 * Makes one try. It installs the main package with the runner's own npm into a new, empty folder, writes npm's output
 * to the log, and removes the folder unless the install brought the platform package (spec WAIT-1, WAIT-8, WAIT-12).
 *
 * @returns {{ hasPlatform: boolean, status: number | null, stderr: string }} How npm ended, what it wrote to standard
 *   error, and whether the platform package is there.
 */
const attempt = () => {
  const into = mkdtempSync(join(tmpdir(), 'yak-analyzer-published-'));

  // The folder needs a manifest of its own, or npm installs into the nearest folder above that has one.
  writeFileSync(join(into, 'package.json'), '{"private":true}\n');

  const installed = npm('npm', [...INSTALL_ARGS, `${name}@${version}`], { cwd: into });
  const stderr = installed.stderr ?? '';

  process.stdout.write(installed.stdout ?? '');
  process.stderr.write(stderr);

  const hasPlatform = installed.status === 0 && existsSync(join(into, 'node_modules', platform));

  if (hasPlatform) {
    folder = into;
  } else {
    rmSync(into, { force: true, recursive: true });
  }

  return { hasPlatform, status: installed.status, stderr };
};

/** How the waiting for npmjs.com ended. */
const waited = waitForInstall({
  attempt,
  now: () => {
    return Date.now() / 1000;
  },
  platform,
  say: (line) => {
    console.log(line);
  },
  sleep,
  wanted: `${name}@${version}`,
});

/** What went wrong, if anything did. */
let problem = waited.installed ? undefined : waited.message;

if (folder !== undefined) {
  try {
    // yak starts a tool by running its `bin` file with Node, through no wrapper script.
    const answered = spawnSync(process.execPath, [join(folder, 'node_modules', name, bin['yak-analyzer']), '--version'], {
      encoding: 'utf8',
    });

    if (answered.status !== 0 || answered.stdout !== expected) {
      problem = `the installed launcher answered ${JSON.stringify(answered.stdout)} and exited ${answered.status} (${answered.stderr.trim()}); expected ${JSON.stringify(expected)}`;
    }
  } finally {
    rmSync(folder, { force: true, recursive: true });
  }
}

if (problem !== undefined) {
  fail(problem);
}

console.log(`${name}@${version}, installed from npmjs.com, answers ${expected.trim()}`);

for (const published of [name, platform]) {
  const asked = npm('npx', ['--yes', PUBLISHER, 'view', `${published}@${version}`, 'dist.attestations', '--json', REGISTRY]);
  let kind;

  try {
    kind = JSON.parse(asked.stdout).provenance?.predicateType;
  } catch {
    kind = undefined;
  }

  // npm prints nothing for a version that carries no provenance.
  if (asked.status !== 0 || typeof kind !== 'string' || !kind.startsWith('https://slsa.dev/provenance/')) {
    fail(`${published}@${version} carries no provenance on npmjs.com: ${`${asked.stdout}${asked.stderr}`.trim()}`);
  }

  console.log(`${published}@${version} carries provenance`);
}
```

- [ ] **Step 4: Run it to see it pass, with the other script tests**

```bash
node --test scripts/check-published.test.mjs
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
```

Expected: both pass, the first with 9 tests.

- [ ] **Step 5: Commit**

```bash
git add scripts/check-published.mjs scripts/check-published.test.mjs scripts/fixtures/npm-etarget.json scripts/lib/published.mjs
git commit -m "ci(release): wait up to 15 minutes for npm to serve a release"
```

Expected: one commit with the four files.

### Task 2: The check runs only after this run's publish, within 25 minutes

**Implements:** WAIT-6a, WAIT-7

**Test:** `node --test scripts/workflow.test.mjs`

**Files:**
- Modify: `scripts/workflow.test.mjs`
- Modify: `.github/workflows/ci.yml`

**Interfaces:**
- Consumes: the `release-facts` job's `tagged` and `publish` outputs, and the `publish` job's result.
- Produces: the `check-published` job's new `if:` and its `timeout-minutes: 25`.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/workflow.test.mjs
<<<<<<< find
  const checked = [...workflow.matchAll(/- \{ target: ([\w-]+), runner: [\w.-]+ \}/gu)].map(([, target]) => target);

  assert.deepEqual(checked, TARGETS);
});
=======
  const checked = [...workflow.matchAll(/- \{ target: ([\w-]+), runner: [\w.-]+ \}/gu)].map(([, target]) => target);

  assert.deepEqual(checked, TARGETS);
});

test('the published packages are checked only after this run published them, or when all six were there (spec WAIT-6a)', () => {
  assert.equal(
    count(
      "    if: always() && needs.release-facts.outputs.tagged == 'true' && (needs.publish.result == 'success' || (needs.publish.result == 'skipped' && needs.release-facts.outputs.publish == 'false'))"
    ),
    1
  );
});

test('the check of the published packages stops after 25 minutes (spec WAIT-7)', () => {
  assert.match(workflow, /\n {4}name: Published \$\{\{ matrix\.target \}\}\r?\n(?: {4}\S.*\r?\n)*? {4}timeout-minutes: 25\r?\n/u);
});
>>>>>>> replace
```

- [ ] **Step 2: Run it to see it fail**

```bash
node --test scripts/workflow.test.mjs
```

Expected: the two new tests fail; the others pass.

- [ ] **Step 3: Change the job**

```yaml edit path=.github/workflows/ci.yml
<<<<<<< find
  # back their provenance (spec PUB-9, PUB-15). It runs whenever the tag is on this commit, so running it again
  # checks again.
  check-published:
    name: Published ${{ matrix.target }}
    if: always() && needs.release-facts.outputs.tagged == 'true' && (needs.publish.result == 'success' || needs.publish.result == 'skipped')
    needs: [release-facts, publish]
=======
  # back their provenance (spec PUB-9, PUB-15). It waits up to 15 minutes for npmjs.com to serve the new version
  # (spec WAIT-6). It runs when the tag is on this commit and this run published, or all six packages were already
  # there, so running it again checks again; never when a failed job stopped the publish, since npm answers a
  # version nobody published as it answers one it has not served yet (spec WAIT-6a).
  check-published:
    name: Published ${{ matrix.target }}
    if: always() && needs.release-facts.outputs.tagged == 'true' && (needs.publish.result == 'success' || (needs.publish.result == 'skipped' && needs.release-facts.outputs.publish == 'false'))
    needs: [release-facts, publish]
    timeout-minutes: 25
>>>>>>> replace
```

- [ ] **Step 4: Run it to see it pass, with the other script tests**

```bash
node --test scripts/workflow.test.mjs
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
```

Expected: both pass.

- [ ] **Step 5: Commit**

```bash
git add .github/workflows/ci.yml scripts/workflow.test.mjs
git commit -m "ci(release): check a release only after this run published it"
```

Expected: one commit with the two files.
