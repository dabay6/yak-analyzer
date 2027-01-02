/**
 * The hook Claude Code runs when a session is started or resumed here (`.claude/settings.json`): it reminds the owner
 * of each release that waits for their approval (pull request's build spec WAIT-10 to WAIT-14). It only reads, ends
 * within its limit, and never stops a session.
 */
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';

import { hookOutput, reminder, uncheckedOutput } from './lib/waiting.mjs';

/** The repository whose releases it asks about, whatever a clone calls its remotes. */
const REPOSITORY = 'dabay6/yak-analyzer';

/** When it gives up, in milliseconds: soon enough to say so within the hook's own limit of 5 seconds. */
const LIMIT = 4000;

/** Stops every question still open at the limit. */
const signal = AbortSignal.timeout(LIMIT);

/**
 * Why the check failed, in a few words.
 *
 * @param {Error & { code?: number | string, stderr?: string }} error - What went wrong.
 * @returns {string} The reason.
 */
const reason = (error) => {
  if (signal.aborted) {
    return `GitHub did not answer within ${LIMIT / 1000} seconds.`;
  }

  return error.code === 'ENOENT' ? 'gh is not installed.' : (error.stderr?.trim().split('\n')[0] || error.message);
};

try {
  const lines = await reminder({
    ask: async (path) => {
      const { stdout } = await promisify(execFile)('gh', ['api', `repos/${REPOSITORY}/${path}`], {
        env: { ...process.env, GH_PROMPT_DISABLED: '1' },
        maxBuffer: 64 * 1024 * 1024,
        signal,
      });

      return JSON.parse(stdout);
    },
    latest: async (name) => {
      const answer = await fetch(`https://registry.npmjs.org/${name.replace('/', '%2f')}/latest`, { signal });

      if (!answer.ok) {
        throw new Error(`npmjs.com answered ${answer.status}`);
      }

      return (await answer.json()).version;
    },
    now: Date.now,
  });

  process.stdout.write(hookOutput(lines));
} catch (error) {
  process.stdout.write(uncheckedOutput(reason(error)));
}
