import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import {
  errorCode,
  GAP,
  INSTALL_ARGS,
  judge,
  judgeProvenance,
  LIMIT,
  PLATFORMS_LIMIT,
  provenanceArgs,
  waitForInstall,
  waitForPlatforms,
  waitForProvenance,
} from './lib/published.mjs';
import { ROOT } from './lib/run.mjs';

/** What npm 10.9.3 answered an install of a version that does not exist, through the check's own arguments. */
const recorded = JSON.parse(readFileSync(join(ROOT, 'scripts', 'fixtures', 'npm-etarget.json'), 'utf8'));

/** What npm 10.9.3 answered an install of a package that does not exist, through the check's own arguments. */
const gone = JSON.parse(readFileSync(join(ROOT, 'scripts', 'fixtures', 'npm-e404.json'), 'utf8'));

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
const PLATFORM = '@dabay6/yak-analyzer-linux-x64';

/** The package and version the tests ask for. */
const WANTED = '@dabay6/yak-analyzer@1.2.3';

/** A try npm answered with ETARGET, as it was recorded. */
const notListed = { hasPlatform: false, status: recorded.status, stderr: recorded.stderr };

/** The same try, its line ends written as Windows writes them. */
const notListedCrlf = { ...notListed, stderr: recorded.stderr.replaceAll('\n', '\r\n') };

/** A try npm answered with E404, as it was recorded. */
const notThere = { hasPlatform: false, status: gone.status, stderr: gone.stderr };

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
  assert.deepEqual(recorded.args.slice(0, -1), INSTALL_ARGS);
  assert.equal(recorded.args.at(-1), '@dabay6/yak-analyzer@0.0.0-missing');
  assert.ok(INSTALL_ARGS.includes('--prefer-online'));
});

test('the E404 recording was made with the arguments the check passes, for a package never published (spec LAG-4)', () => {
  assert.deepEqual(gone.args.slice(0, -1), INSTALL_ARGS);
  assert.equal(gone.args.at(-1), '@dabay6/yak-analyzer-never-published@0.0.0-missing');
  assert.equal(errorCode(gone.stderr), 'E404');
  assert.equal(errorCode(gone.stderr.replaceAll('\n', '\r\n')), 'E404');
});

test('npm\'s code is read from its error line, whichever line end it has (spec WAIT-13)', () => {
  assert.equal(errorCode(notListed.stderr), 'ETARGET');
  assert.equal(errorCode(notListedCrlf.stderr), 'ETARGET');
  assert.equal(errorCode(''), undefined);
});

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

/**
 * Runs the publishing job's wait for the platform packages, on a clock that only the waits move.
 *
 * @param {Record<string, number>} shownAt - The second npmjs.com starts to show each package, in the order they are asked.
 * @returns {{ asked: string[], clock: number, result: object, said: string[] }} The packages asked for, in order, when
 *   the wait ended, what it returned, and the lines it printed.
 */
const platforms = (shownAt) => {
  let clock = 0;
  const asked = [];
  const said = [];
  const result = waitForPlatforms({
    isShown: (name) => {
      asked.push(name);

      return clock >= shownAt[name];
    },
    now: () => clock,
    say: (line) => {
      said.push(line);
    },
    sleep: (seconds) => {
      clock += seconds;
    },
    version: '1.2.3',
    wanted: Object.keys(shownAt),
  });

  return { asked, clock, result, said };
};

test('the publishing job waits for platform packages npmjs.com shows 12 minutes after the publish, as 0.23.0\'s were (spec PUB-16)', () => {
  const { clock, result } = platforms({ a: 157, b: 12 * 60, c: 449 });

  assert.deepEqual(result, { shown: true });
  assert.equal(clock, 12 * 60);
});

test('the publishing job asks again only for the platform packages not shown yet, and says which (spec PUB-16)', () => {
  const { asked, result, said } = platforms({ a: 0, b: GAP, c: 2 * GAP });

  assert.deepEqual(result, { shown: true });
  assert.deepEqual(asked, ['a', 'b', 'c', 'b', 'c', 'c']);
  assert.deepEqual(said, [
    'try 1 failed after 0.0 minutes: npmjs.com does not show version 1.2.3 of b, c; trying again in 30 seconds',
    'try 2 failed after 0.5 minutes: npmjs.com does not show version 1.2.3 of c; trying again in 30 seconds',
  ]);
});

test('the platform packages share one wait of 20 minutes, and one still not shown stops the main package (spec PUB-16)', () => {
  const { clock, result } = platforms({ a: 15 * 60, b: Infinity });

  assert.equal(PLATFORMS_LIMIT, 20 * 60);
  assert.equal(clock, PLATFORMS_LIMIT - GAP);
  assert.deepEqual(result, {
    message:
      'after 19.5 minutes of asking, npmjs.com does not show version 1.2.3 of b, so the main package is not published; run the job again later',
    shown: false,
  });
});
