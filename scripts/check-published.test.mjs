import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { errorCode, GAP, INSTALL_ARGS, judge, LIMIT, waitForInstall } from './lib/published.mjs';
import { ROOT } from './lib/run.mjs';

/** What npm 10.9.3 answered an install of a version that does not exist, through the check's own arguments. */
const recorded = JSON.parse(readFileSync(join(ROOT, 'scripts', 'fixtures', 'npm-etarget.json'), 'utf8'));

/** What npm 10.9.3 answered an install of a package that does not exist, through the check's own arguments. */
const gone = JSON.parse(readFileSync(join(ROOT, 'scripts', 'fixtures', 'npm-e404.json'), 'utf8'));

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
