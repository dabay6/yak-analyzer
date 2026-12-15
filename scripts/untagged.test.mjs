import assert from 'node:assert/strict';
import { test } from 'node:test';

import { ENTRY, failure, passed, PENDING, untagged } from './lib/untagged.mjs';

/** The commits in a run's history, in these tests: #97's merge and the one before it. */
const history = new Set(['e423a71c01c652fbeb18d067c7364e47e655d29b', 'fc6ee7813a8216b47215d8b3c8e79485d6540655']);

/**
 * Whether a commit is in the run's history, as the script asks git.
 *
 * @param {string} commit - The commit.
 * @returns {boolean} True when it is.
 */
const isInHistory = (commit) => {
  return history.has(commit);
};

/**
 * A merged pull request, as `gh` gives it.
 *
 * @param {number} number - Its number.
 * @param {string} oid - Its merge commit.
 * @param {string[]} labels - Its labels.
 * @returns {import('./lib/untagged.mjs').PullRequest} The pull request.
 */
const pull = (number, oid, labels) => {
  return {
    labels: labels.map((name) => {
      return { name };
    }),
    mergeCommit: { oid },
    number,
    title: `chore(main): release ${number}`,
  };
};

test('a pull request still pending and merged on this commit or before it counts (untagged spec CATCH-3)', () => {
  const stuck = pull(97, 'e423a71c01c652fbeb18d067c7364e47e655d29b', [PENDING]);

  assert.deepEqual(untagged([stuck], isInHistory), { counted: [stuck], later: [] });
});

test('a pull request merged after this commit is left out, for a later run (untagged spec CATCH-3)', () => {
  const later = pull(102, 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa', [PENDING]);

  assert.deepEqual(untagged([later], isInHistory), { counted: [], later: [later] });
});

test('a pull request relabeled tagged by the time it is read again is left out (untagged spec CATCH-3a)', () => {
  const tagged = pull(97, 'e423a71c01c652fbeb18d067c7364e47e655d29b', ['autorelease: tagged']);

  assert.deepEqual(untagged([tagged], isInHistory), { counted: [], later: [] });
});

test('the failure names each pull request, says the release-please job passed, and points to the guide (untagged spec CATCH-5)', () => {
  const message = failure([pull(97, 'e423a71c01c652fbeb18d067c7364e47e655d29b', [PENDING])], 'success');

  assert.ok(message.includes('#97 chore(main): release 97'));
  assert.ok(message.includes('merge commit e423a71c01c652fbeb18d067c7364e47e655d29b'));
  assert.ok(message.includes('was merged and never tagged'));
  assert.ok(message.includes("This run's release-please job passed"));
  assert.ok(message.includes(`"${ENTRY}" under "When a release fails" in CONTRIBUTING.md`));
});

test('when the release-please job failed, the failure says to run it again (untagged spec CATCH-5)', () => {
  const message = failure([pull(97, 'e423a71c01c652fbeb18d067c7364e47e655d29b', [PENDING])], 'failure');

  assert.ok(message.includes("This run's release-please job failed: run it again"));
});

test('when the release-please job neither passed nor failed, the failure says how it ended (untagged spec CATCH-5)', () => {
  const message = failure([pull(97, 'e423a71c01c652fbeb18d067c7364e47e655d29b', [PENDING])], 'unknown');

  assert.ok(message.includes("This run's release-please job ended as unknown, and left them untagged."));
});

test('a passing run says what it checked, and what it left out (untagged spec CATCH-5)', () => {
  const lines = passed(1, [pull(102, 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa', [PENDING])]);

  assert.ok(lines.includes('Checked 1 merged release pull request still marked pending'));
  assert.ok(lines.includes('Left out #102 chore(main): release 102: merged after this commit'));
  assert.ok(passed(0, []).includes('Checked 0 merged release pull requests still marked pending'));
});
