/**
 * Fails while a merged release pull request is still waiting for its tag (untagged spec CATCH-1 to CATCH-5). It
 * runs after this run's release-please job, lists the merged pull requests still labeled pending, keeps those
 * merged on this run's commit or before it, reads each of them again, and fails naming those still pending.
 */
import { spawnSync } from 'node:child_process';

import { fail, thisCommit } from './lib/run.mjs';
import { failure, passed, PENDING, untagged } from './lib/untagged.mjs';

/** The fields asked of each pull request. */
const FIELDS = 'number,title,mergeCommit,labels';

/**
 * Runs gh and reads what it printed as JSON.
 *
 * @param {readonly string[]} args - gh's arguments.
 * @returns {any} What it printed.
 */
const gh = (args) => {
  const ended = spawnSync('gh', args, { encoding: 'utf8' });

  if (ended.status !== 0) {
    fail(`gh ${args.join(' ')} failed: ${ended.error?.message ?? ended.stderr}`);
  }

  return JSON.parse(ended.stdout);
};

/** The commit this run built. */
const commit = thisCommit();

/**
 * Whether a commit is this run's commit or in its history. The checkout is full, so a commit the clone lacks was
 * merged after it and is not. Each git command answers 0 for yes and 1 for no (cat-file: the clone has it or lacks
 * it); anything else stops the job rather than hide a pull request.
 *
 * @param {string} merged - The commit.
 * @returns {boolean} True when it is.
 */
const isInHistory = (merged) => {
  const found = spawnSync('git', ['cat-file', '-e', merged], { encoding: 'utf8' });

  if (found.status === 1) {
    return false;
  }

  if (found.status !== 0) {
    fail(`git cat-file -e ${merged} failed: ${found.error?.message ?? found.stderr}`);
  }

  const ended = spawnSync('git', ['merge-base', '--is-ancestor', merged, commit], { encoding: 'utf8' });

  if (ended.status !== 0 && ended.status !== 1) {
    fail(`git merge-base --is-ancestor ${merged} ${commit} failed: ${ended.error?.message ?? ended.stderr}`);
  }

  return ended.status === 0;
};

/** The merged pull requests still labeled pending, as the list has them. */
const listed = gh(['pr', 'list', '--state', 'merged', '--label', PENDING, '--limit', '100', '--json', FIELDS]);

/** Those that count, and those left out, from the list. */
const first = untagged(listed, isInHistory);

/** Those that count once each is read again from the pull request itself (untagged spec CATCH-3a). */
const { counted } = untagged(
  first.counted.map(({ number }) => {
    return gh(['pr', 'view', String(number), '--json', FIELDS]);
  }),
  isInHistory
);

if (counted.length > 0) {
  fail(failure(counted, process.env.RELEASE_PLEASE_RESULT ?? 'unknown'));
}

console.log(passed(listed.length, first.later));
