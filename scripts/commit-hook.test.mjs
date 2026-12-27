import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { ROOT } from './lib/run.mjs';

test('the root package is private, depends on the commit config alone, pinned exactly, and turns its hooks on when installed (commit-config spec SETUP-1, SETUP-2, HOOK-1)', () => {
  const root = JSON.parse(readFileSync(join(ROOT, 'package.json'), 'utf8'));

  assert.equal(root.private, true);
  assert.equal(root.scripts.prepare, 'dabay6-commit-config hooks');
  assert.equal(root.dependencies, undefined);
  assert.deepEqual(Object.keys(root.devDependencies), ['@dabay6/commit-config']);
  assert.match(root.devDependencies['@dabay6/commit-config'], /^\d+\.\d+\.\d+$/u);
});
