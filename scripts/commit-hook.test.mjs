import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

import { ROOT } from './lib/run.mjs';

/** The hook's script, which husky's runner starts with the message file. */
const HOOK = join(ROOT, '.husky', 'commit-msg');

/** Why the hook's own runs are skipped on Windows, whose runner's Node may find no `sh` on its path. */
const WINDOWS = process.platform === 'win32' && 'git for Windows runs hooks with its own sh';

/**
 * Runs the hook in a scratch folder standing in for a worktree.
 *
 * @param {(folder: string) => void} [prepare] - Puts what the worktree holds into the folder.
 * @returns {{ status: number | null, stderr: string, folder: string }} How the hook ended.
 */
const run = (prepare) => {
  const folder = mkdtempSync(join(tmpdir(), 'commit-hook-'));

  writeFileSync(join(folder, 'COMMIT_EDITMSG'), 'fix: add the missing check\n');
  prepare?.(folder);

  const ran = spawnSync('sh', ['-e', HOOK, 'COMMIT_EDITMSG'], { cwd: folder, encoding: 'utf8' });

  return { status: ran.status, stderr: ran.stderr, folder };
};

test('the hook refuses the commit and names npm ci where commitlint is not installed (commits spec HOOK-2)', { skip: WINDOWS }, () => {
  const { status, stderr, folder } = run();

  try {
    assert.equal(status, 1);
    assert.match(stderr, /run `npm ci` here/u);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test("the hook runs the worktree's own commitlint on the message file, and nothing else (HOOK-1, HOOK-4)", { skip: WINDOWS }, () => {
  const { status, stderr, folder } = run((root) => {
    const bin = join(root, 'node_modules', '.bin');

    mkdirSync(bin, { recursive: true });
    writeFileSync(join(bin, 'commitlint'), '#!/bin/sh\nprintf "%s " "$@" > called.txt\n');
    chmodSync(join(bin, 'commitlint'), 0o755);
  });

  try {
    assert.equal(status, 0, stderr);
    assert.equal(readFileSync(join(folder, 'called.txt'), 'utf8').trim(), '--edit COMMIT_EDITMSG');
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test('the root package is private, pins each package exactly, and turns the hook on when installed (PIN-1, HOOK-3; spelling spec PKG-2)', () => {
  const root = JSON.parse(readFileSync(join(ROOT, 'package.json'), 'utf8'));

  assert.equal(root.private, true);
  assert.equal(root.scripts.prepare, 'husky');
  assert.deepEqual(Object.keys(root.devDependencies).sort(), [
    '@commitlint/cli',
    '@dabay6/commit-config',
    'cspell',
    'husky',
  ]);

  for (const [name, version] of Object.entries(root.devDependencies)) {
    assert.match(version, /^\d+\.\d+\.\d+$/u, name);
  }
});
