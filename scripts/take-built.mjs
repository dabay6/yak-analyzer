/**
 * Takes the packed files the merged pull request's run built into `dist/` (pull request's build spec TAKE-1 to
 * TAKE-4), and hands the workflow that run's address as `built`. It never builds: when the files cannot be had, or
 * the run built anything other than what was merged, it fails.
 */
import { spawnSync } from 'node:child_process';
import { closeSync, mkdirSync, mkdtempSync, openSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { DIST, fail, git, output, sleep, thisCommit } from './lib/run.mjs';
import { failure, find, persist, unanswered } from './lib/taken.mjs';

/** Where a downloaded artifact waits to be unpacked. */
const scratch = mkdtempSync(join(tmpdir(), 'take-built-'));

process.on('exit', () => {
  rmSync(scratch, { force: true, recursive: true });
});

/**
 * Runs a program, and throws when it fails.
 *
 * @param {string} program - The program.
 * @param {readonly string[]} args - Its arguments.
 * @param {import('node:child_process').StdioOptions} [stdio] - Where its output goes.
 * @returns {string} What it printed, when its output is kept.
 */
const run = (program, args, stdio = 'pipe') => {
  const ended = spawnSync(program, args, { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024, stdio });

  if (ended.status !== 0) {
    throw new Error(`${program} ${args.join(' ')} failed: ${ended.error?.message ?? ended.stderr.trim()}`);
  }

  return ended.stdout;
};

/**
 * Downloads an artifact and unpacks it into a folder.
 *
 * @param {import('./lib/taken.mjs').Artifact} artifact - The artifact.
 * @param {string} folder - The folder.
 */
const unpack = ({ id, name }, folder) => {
  const zip = join(scratch, `${name}.zip`);
  const file = openSync(zip, 'w');

  try {
    run('gh', ['api', `repos/{owner}/{repo}/actions/artifacts/${id}/zip`], ['ignore', file, 'pipe']);
  } finally {
    closeSync(file);
  }

  run('unzip', ['-o', '-q', zip, '-d', folder]);
};

/** The artifacts to take and the run that made them, or what is wrong. */
const found = find(thisCommit(), git(['rev-parse', 'HEAD^{tree}']), {
  ask: (path) => {
    return JSON.parse(run('gh', ['api', `repos/{owner}/{repo}/${path}`]));
  },
  readTree: (artifact) => {
    unpack(artifact, scratch);

    return readFileSync(join(scratch, 'tree.txt'), 'utf8').trim();
  },
  wait: sleep,
});

if ('wrong' in found) {
  fail(failure(found.wrong));
}

mkdirSync(DIST, { recursive: true });

for (const artifact of found.artifacts) {
  try {
    persist(() => {
      unpack(artifact, DIST);
    }, sleep);
  } catch (error) {
    fail(failure(unanswered(error)));
  }

  console.log(`took ${artifact.name}`);
}

output('built', found.url);
