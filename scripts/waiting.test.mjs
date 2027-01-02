import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { ROOT } from './lib/run.mjs';
import { hookOutput, reminder, uncheckedOutput } from './lib/waiting.mjs';

/** The time it is, in these tests. */
const NOW = Date.parse('2027-02-03T12:00:00Z');

/**
 * A run that waits, as GitHub gives it.
 *
 * @param {number} id - Its number, which its commit and its address are made from.
 * @param {string} startedAt - When it started.
 * @returns {Record<string, any>} The run.
 */
const run = (id, startedAt) => {
  return { head_sha: `commit-${id}`, html_url: `https://github.com/run/${id}`, id, run_started_at: startedAt };
};

/**
 * Asks for the reminder's lines with GitHub and npm answering as given.
 *
 * @param {object} given - The answers.
 * @param {Record<string, any>[]} given.runs - The runs that wait.
 * @param {Record<string, number>} [given.tags] - Each tag, and the number of the run whose commit it is on.
 * @param {boolean} [given.canApprove] - Whether the signed-in account can approve them.
 * @param {string} [given.environment] - The environment they wait for.
 * @param {() => Promise<string>} [given.latest] - npm's answer.
 * @returns {Promise<string[]>} The lines.
 */
const lines = ({ canApprove = true, environment = 'npm', latest = async () => '0.21.0', runs, tags = {} }) => {
  return reminder({
    ask: async (path) => {
      if (path.startsWith('actions/workflows/ci.yml/runs?')) {
        return { workflow_runs: runs };
      }

      if (path === 'git/matching-refs/tags/') {
        return Object.entries(tags).map(([tag, id]) => {
          return { object: { sha: `commit-${id}` }, ref: `refs/tags/${tag}` };
        });
      }

      assert.match(path, /^actions\/runs\/\d+\/pending_deployments$/u);

      return [{ current_user_can_approve: canApprove, environment: { name: environment } }];
    },
    latest,
    now: () => NOW,
  });
};

test('nothing is said when nothing waits (spec WAIT-12)', async () => {
  assert.deepEqual(await lines({ runs: [] }), []);
  assert.equal(hookOutput([]), '');
});

test('a release that waits is named, with how long it has waited and where to approve it (spec WAIT-10)', async () => {
  assert.deepEqual(await lines({ runs: [run(1, '2027-02-01T11:00:00Z')], tags: { 'v0.21.0': 9, 'v0.22.0': 1 } }), [
    'v0.22.0 has been waiting for your approval for 2 days: https://github.com/run/1',
  ]);
});

test('the wait is told in its largest whole unit', async () => {
  for (const [startedAt, said] of [
    ['2027-02-03T11:59:50Z', 'for 1 minute:'],
    ['2027-02-03T11:15:00Z', 'for 45 minutes:'],
    ['2027-02-03T10:30:00Z', 'for 1 hour:'],
    ['2027-02-02T12:00:00Z', 'for 1 day:'],
  ]) {
    const [line] = await lines({ runs: [run(1, startedAt)], tags: { 'v0.22.0': 1 } });

    assert.ok(line.includes(said), line);
  }
});

test('every release tagged on one commit is named', async () => {
  const told = await lines({
    latest: async () => '0.1.0',
    runs: [run(1, '2027-02-01T11:00:00Z')],
    tags: { 'yak-reader-csharp-v0.3.0': 1, 'yak-reader-sql-v0.2.0': 1 },
  });

  assert.equal(told.length, 2);
  assert.ok(told[0].startsWith('yak-reader-csharp-v0.3.0 has been waiting'));
  assert.ok(told[1].startsWith('yak-reader-sql-v0.2.0 has been waiting'));
});

test('an older release is not offered while a newer one of its package waits (spec WAIT-13)', async () => {
  const told = await lines({
    runs: [run(2, '2027-02-03T10:00:00Z'), run(1, '2027-02-01T11:00:00Z')],
    tags: { 'v0.9.0': 1, 'v0.10.0': 2 },
    latest: async () => '0.8.0',
  });

  assert.deepEqual(told, [
    'v0.10.0 has been waiting for your approval for 2 hours: https://github.com/run/2',
    'v0.9.0 has been waiting for your approval for 2 days, but v0.10.0 includes it, so its run can be rejected: https://github.com/run/1',
  ]);
});

test('nor once a newer one is on npm (spec WAIT-13)', async () => {
  const [line] = await lines({
    latest: async () => '0.23.0',
    runs: [run(1, '2027-02-01T11:00:00Z')],
    tags: { 'v0.22.0': 1 },
  });

  assert.ok(line.includes('but v0.23.0 includes it, so its run can be rejected'), line);
});

test('a newer release that is only tagged, or is of another package, replaces nothing (spec WAIT-13)', async () => {
  const told = await lines({
    runs: [run(1, '2027-02-01T11:00:00Z'), run(2, '2027-02-01T11:00:00Z')],
    tags: { 'v0.22.0': 1, 'v0.23.0': 9, 'yak-reader-csharp-v0.30.0': 2 },
  });

  assert.deepEqual(told, [
    'v0.22.0 has been waiting for your approval for 2 days: https://github.com/run/1',
    'yak-reader-csharp-v0.30.0 has been waiting for your approval for 2 days: https://github.com/run/2',
  ]);
});

test('nothing is said to an account that cannot approve, or of another environment (spec WAIT-12)', async () => {
  const given = { runs: [run(1, '2027-02-01T11:00:00Z')], tags: { 'v0.22.0': 1 } };

  assert.deepEqual(await lines({ ...given, canApprove: false }), []);
  assert.deepEqual(await lines({ ...given, environment: 'release' }), []);
});

test('a release is offered as usual when npm does not answer (spec WAIT-14)', async () => {
  const told = await lines({
    latest: async () => {
      throw new Error('offline');
    },
    runs: [run(1, '2027-02-01T11:00:00Z')],
    tags: { 'v0.22.0': 1 },
  });

  assert.deepEqual(told, ['v0.22.0 has been waiting for your approval for 2 days: https://github.com/run/1']);
});

test('the owner and Claude get the same lines, and Claude is told to repeat them (spec WAIT-10, WAIT-11)', () => {
  const said = JSON.parse(hookOutput(['one', 'two']));

  assert.equal(said.systemMessage, 'one\ntwo');
  assert.equal(said.hookSpecificOutput.hookEventName, 'SessionStart');
  assert.match(said.hookSpecificOutput.additionalContext, /Repeat these lines in your first reply.*\none\ntwo$/u);
});

test('a check that failed is told to the owner alone (spec WAIT-14)', () => {
  assert.deepEqual(JSON.parse(uncheckedOutput('gh is not installed.')), {
    systemMessage: 'Could not check whether a release waits for your approval: gh is not installed.',
  });
});

test('without gh the hook says it could not check, and ends well (spec WAIT-14)', () => {
  const ended = spawnSync(process.execPath, [join(ROOT, 'scripts', 'remind-waiting.mjs')], {
    encoding: 'utf8',
    env: { PATH: '', Path: '' },
  });

  assert.equal(ended.status, 0);
  assert.deepEqual(JSON.parse(ended.stdout), {
    systemMessage: 'Could not check whether a release waits for your approval: gh is not installed.',
  });
});

test('Claude Code runs the hook when a session is started or resumed, for 5 seconds at most (spec WAIT-10, WAIT-14)', () => {
  const { hooks } = JSON.parse(readFileSync(join(ROOT, '.claude', 'settings.json'), 'utf8'));

  assert.deepEqual(hooks.SessionStart, [
    {
      hooks: [{ args: ['${CLAUDE_PROJECT_DIR}/scripts/remind-waiting.mjs'], command: 'node', timeout: 5, type: 'command' }],
      matcher: 'startup|resume',
    },
  ]);
});
