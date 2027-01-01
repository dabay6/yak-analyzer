import { spawnSync } from 'node:child_process';
import { appendFileSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

import { READERS } from './readers.mjs';

/** The repository's root. */
export const ROOT = join(import.meta.dirname, '..', '..');

/** Where the packed files go. */
export const DIST = join(ROOT, 'dist');

/** This machine's target, as Node names the operating system and the processor. */
export const TARGET = `${process.platform}-${process.arch}`;

/** The targets a platform package exists for. */
export const TARGETS = ['win32-x64', 'darwin-arm64', 'darwin-x64', 'linux-x64', 'linux-arm64'];

/** The main package's folder. */
export const MAIN_DIR = join(ROOT, 'npm', 'yak-analyzer');

/** The folder of this machine's platform package. */
export const PLATFORM_DIR = join(ROOT, 'npm', 'platforms', TARGET);

/**
 * Every package's folder in the order the packages are published: the platform packages first and the main
 * package last, so a main package never exists without its platform packages (spec PUB-4).
 */
export const PACKAGE_DIRS = [
  ...TARGETS.map((target) => {
    return join(ROOT, 'npm', 'platforms', target);
  }),
  MAIN_DIR,
];

/**
 * Each release and its packages' folders, in the order they are published: the analyzer's, whose tag is `v` and
 * the version, then each reader's, released on its own with a tag of its component's name, `-v` and the version
 * (spec PUB-2a; yak-graph spec VERS-2).
 */
export const RELEASES = [
  { dirs: PACKAGE_DIRS, tag: `v${manifest(MAIN_DIR).version}` },
  ...READERS.map(({ component, dir }) => {
    return { dirs: [dir], tag: `${component}-v${manifest(dir).version}` };
  }),
];

/** The binary's file name on this machine. */
export const BINARY = process.platform === 'win32' ? 'yak-analyzer.exe' : 'yak-analyzer';

/** The release build of the binary. */
export const BUILT = join(ROOT, 'target', 'release', BINARY);

/**
 * The npm that publishes, fetched by `npx` at this exact version (spec CI-5). Trusted publishing needs 11.5.1 or
 * later, and npm 12 does not run on Node 22.18. It is moved by hand.
 */
export const PUBLISHER = 'npm@11.21.2';

/** Where the packages are published, said on each command so that a machine's own settings cannot change it. */
export const REGISTRY = '--@dabay6:registry=https://registry.npmjs.org/';

/**
 * Reads a package's manifest.
 *
 * @param {string} dir - The package's folder.
 * @returns {{ bin?: Record<string, string>, name: string, version: string }} Its `package.json`.
 */
export function manifest(dir) {
  return JSON.parse(readFileSync(join(dir, 'package.json'), 'utf8'));
}

/**
 * The file `npm pack` writes for a package: its name without the `@`, with `/` as `-`, then its version.
 *
 * @param {string} dir - The package's folder.
 * @returns {string} The packed file, in `dist/`.
 */
export function packedFile(dir) {
  const { name, version } = manifest(dir);

  return join(DIST, `${name.replace('@', '').replace('/', '-')}-${version}.tgz`);
}

/**
 * Runs git and gives what it printed.
 *
 * @param {readonly string[]} args - git's arguments.
 * @returns {string} Its standard output, trimmed.
 */
export function git(args) {
  const ended = spawnSync('git', args, { encoding: 'utf8' });

  if (ended.status !== 0) {
    fail(`git ${args.join(' ')} failed: ${ended.error?.message ?? ended.stderr}`);
  }

  return ended.stdout.trim();
}

/**
 * The commit this run built.
 *
 * @returns {string} Its hash.
 */
export function thisCommit() {
  return process.env.GITHUB_SHA ?? git(['rev-parse', 'HEAD']);
}

/**
 * The commit a tag points at as the repository on GitHub has it, through a tag object when there is one. A tag
 * is still on its commit when a job is run again, so it says whether a release was made there (spec PUB-2a).
 *
 * @param {string} tag - The tag.
 * @returns {string | undefined} The commit's hash, or nothing when there is no such tag.
 */
export function taggedCommit(tag) {
  const listed = git(['ls-remote', '--tags', 'origin', `refs/tags/${tag}`, `refs/tags/${tag}^{}`])
    .split('\n')
    .filter((line) => {
      return line.length > 0;
    })
    .map((line) => {
      const [sha, ref] = line.split('\t');

      return { ref, sha };
    });

  return (listed.find(({ ref }) => ref.endsWith('^{}')) ?? listed[0])?.sha;
}

/**
 * Runs npm or npx and waits for it. Both are batch files on Windows, which Node starts only through a shell, and
 * the shell splits an argument at its spaces unless it is quoted.
 *
 * @param {'npm' | 'npx'} program - The program.
 * @param {readonly string[]} args - Its arguments.
 * @param {import('node:child_process').SpawnSyncOptions} [options] - Where to run it, and where its output goes.
 * @returns {import('node:child_process').SpawnSyncReturns<string>} How it ended.
 */
export function npm(program, args, options = {}) {
  const shell = process.platform === 'win32';
  const quoted = args.map((arg) => {
    return shell && arg.includes(' ') ? `"${arg}"` : arg;
  });

  return spawnSync(program, quoted, { encoding: 'utf8', shell, ...options });
}

/**
 * Stops the script with one line.
 *
 * @param {string} message - What went wrong, and what to do.
 * @returns {never}
 */
export function fail(message) {
  console.error(message);
  process.exit(1);
}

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
 * Asks npmjs.com whether a package's version is there for anyone to install. npm answers a version that is not
 * there, and a package that is not there, with the code E404; anything else is a failure of the question itself.
 *
 * @param {string} name - The package.
 * @param {string} version - The version.
 * @returns {boolean} True when it is published.
 */
export function isPublished(name, version) {
  const asked = npm('npx', ['--yes', PUBLISHER, 'view', `${name}@${version}`, 'version', '--json', REGISTRY]);

  if (asked.status === 0) {
    return true;
  }

  let code;

  try {
    code = JSON.parse(asked.stdout).error?.code;
  } catch {
    code = undefined;
  }

  if (code !== 'E404') {
    fail(`npmjs.com could not be asked about ${name}@${version}: ${`${asked.stderr}${asked.stdout}`.trim()}`);
  }

  return false;
}

/**
 * Waits, without starting a process.
 *
 * @param {number} seconds - How long.
 */
export function sleep(seconds) {
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, seconds * 1000);
}

/**
 * The line each release's notes get from one run of the publishing job: the packages of that release the run
 * published, whether a token was stored for it (spec PUB-13), and the pull request's run that built them, which npm's
 * provenance does not name (pull request's build spec TAKE-7).
 *
 * @param {Map<string, string[]>} published - The packages the run published, by the tag of their release.
 * @param {boolean} stored - Whether a token was stored for the run.
 * @param {string} built - The address of the run that built the packages.
 * @returns {Record<string, string>} Each release's line, by its tag.
 */
export function releaseLines(published, stored, built) {
  const way = stored
    ? 'A token was stored for this run, so it does not show which way npm took.'
    : 'No token was stored for this run, so they were published by trusted publishing.';

  return Object.fromEntries(
    [...published].map(([tag, names]) => {
      return [tag, `Published to npm by one run of the job: ${names.join(', ')}. ${way} They were built and tested by ${built}.`];
    })
  );
}

/**
 * Hands a value to the workflow's later jobs. It does nothing outside a workflow.
 *
 * @param {string} name - The output's name.
 * @param {string} value - Its value, on one line.
 */
export function output(name, value) {
  console.log(`${name}=${value}`);

  if (process.env.GITHUB_OUTPUT !== undefined) {
    appendFileSync(process.env.GITHUB_OUTPUT, `${name}=${value}\n`);
  }
}
