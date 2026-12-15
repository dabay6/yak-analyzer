/**
 * Which merged release pull requests release-please has left untagged (untagged spec CATCH-3 to CATCH-5).
 * release-please labels a release pull request `autorelease: pending` until, on a run after its merge, it makes
 * the tag and relabels it `autorelease: tagged`. Each run's release-please job tags every merged pull request it
 * finds pending, not only the one its own commit merged, so one still pending after that job, and merged on this
 * run's commit or before it, is one release-please had its chance at and left.
 */

/** The label release-please gives a release pull request until it has tagged it. */
export const PENDING = 'autorelease: pending';

/** The title of the guide's entry that says how to fix one, under "When a release fails" (untagged spec DOCS-2). */
export const ENTRY = 'A merged release pull request is not tagged';

/**
 * A merged pull request, as `gh pr list` and `gh pr view` give it with `--json number,title,mergeCommit,labels`.
 *
 * @typedef {object} PullRequest
 * @property {number} number - Its number.
 * @property {string} title - Its title.
 * @property {{ oid: string }} mergeCommit - Its merge commit.
 * @property {{ name: string }[]} labels - Its labels.
 */

/**
 * Sorts the merged pull requests still labeled pending: those that count, merged on this run's commit or in its
 * history, and those left out, merged after it, which a later run's release-please has yet to see.
 *
 * @param {readonly PullRequest[]} pulls - The merged pull requests.
 * @param {(commit: string) => boolean} isInHistory - Whether a commit is this run's commit or in its history.
 * @returns {{ counted: PullRequest[], later: PullRequest[] }} Those that count, and those left out.
 */
export function untagged(pulls, isInHistory) {
  const pending = pulls.filter(({ labels }) => {
    return labels.some(({ name }) => {
      return name === PENDING;
    });
  });

  return {
    counted: pending.filter(({ mergeCommit }) => {
      return isInHistory(mergeCommit.oid);
    }),
    later: pending.filter(({ mergeCommit }) => {
      return !isInHistory(mergeCommit.oid);
    }),
  };
}

/**
 * The message of a failing run: each pull request that counts, what this run's release-please job did, and where
 * the fix is written.
 *
 * @param {readonly PullRequest[]} counted - The pull requests that count.
 * @param {string} result - How this run's release-please job ended, as GitHub says it, or `unknown`.
 * @returns {string} The message.
 */
export function failure(counted, result) {
  const ended = result === 'success' ? 'passed' : `ended as ${result}`;
  const next =
    result === 'failure'
      ? "This run's release-please job failed: run it again, and it tags them as usual."
      : `This run's release-please job ${ended}, and left them untagged.`;

  return [
    ...counted.map(({ mergeCommit, number, title }) => {
      return `#${number} ${title} (merge commit ${mergeCommit.oid}) was merged and never tagged.`;
    }),
    next,
    `See "${ENTRY}" under "When a release fails" in CONTRIBUTING.md.`,
  ].join('\n');
}

/**
 * What a passing run prints, so a run that checked nothing can be told from one that found nothing.
 *
 * @param {number} listed - How many merged pull requests the list held still marked pending.
 * @param {readonly PullRequest[]} later - Those left out, merged after this run's commit.
 * @returns {string} The lines.
 */
export function passed(listed, later) {
  return [
    `Checked ${listed} merged release pull request${listed === 1 ? '' : 's'} still marked pending: none is left untagged.`,
    ...later.map(({ number, title }) => {
      return `Left out #${number} ${title}: merged after this commit, for a later run's release-please.`;
    }),
  ].join('\n');
}
