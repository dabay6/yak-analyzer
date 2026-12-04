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
