/**
 * How the check of a published release, `scripts/check-published.mjs`, waits for npmjs.com to serve a new version
 * (spec WAIT-2 to WAIT-11) or a new package (spec LAG-1, LAG-2). Right after a publish, npmjs.com can go on serving a
 * package's listing without the new version for some minutes, and npm answers an install of it with ETARGET; a
 * package published for the first time is not listed at all for those minutes, and npm answers E404. Nothing here
 * starts a process or waits by itself: the check hands it the try, the clock and the sleep, so the tests can hand it
 * others.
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

/**
 * The codes npm gives while npmjs.com has not caught up with a publish: a version not listed yet, and a package not
 * listed yet (spec WAIT-3, LAG-1).
 */
const LAGGING = ['ETARGET', 'E404'];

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
 * Says what one try's install means (spec WAIT-3 to WAIT-5, LAG-1).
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

  return LAGGING.includes(code) ? { kind: 'retry', why: `npm answered ${code}` } : { code, kind: 'fail' };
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
