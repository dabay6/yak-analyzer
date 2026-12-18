import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { ROOT } from './lib/run.mjs';

test('rustfmt reads the edition and a 120-column width from rustfmt.toml (spec FMT-1)', () => {
  const settings = readFileSync(join(ROOT, 'rustfmt.toml'), 'utf8').replaceAll('\r\n', '\n');

  assert.equal(settings, 'edition = "2024"\nmax_width = 120\n');
});

test('blame skips the commit that only reformatted the crate (spec FMT-3)', () => {
  const listed = readFileSync(join(ROOT, '.git-blame-ignore-revs'), 'utf8')
    .split(/\r?\n/u)
    .filter((line) => line.trim() !== '' && !line.startsWith('#'));

  assert.deepEqual(listed, ['10c0ec2f3fa3abc71f9d4f9650a49015540e1942']);
});

test('Cargo.toml turns on the lints the Rust rules ask for (lint settings spec LINT-1)', () => {
  const manifest = readFileSync(join(ROOT, 'Cargo.toml'), 'utf8').replaceAll('\r\n', '\n');

  assert.ok(
    manifest.includes(
      '\n[lints.rust]\nmissing_docs = "warn"\nunsafe_code = "deny"\n\n' +
        '[lints.clippy]\npedantic = { level = "warn", priority = -1 }\n' +
        'undocumented_unsafe_blocks = "warn"\nunwrap_used = "warn"\n'
    )
  );
});

test('Cargo finds every Rust test file by itself: no name has a second dot, and no list is kept (lint settings spec NAME-1, NAME-2)', () => {
  const manifest = readFileSync(join(ROOT, 'Cargo.toml'), 'utf8');
  const dotted = readdirSync(join(ROOT, 'tests')).filter((name) => /\..*\.rs$/u.test(name));

  assert.deepEqual(dotted, []);
  assert.doesNotMatch(manifest, /^autotests\b/mu);
  assert.doesNotMatch(manifest, /^\[\[test\]\]/mu);
});

test('clippy.toml lets test code unwrap, and sets nothing else (lint settings spec LINT-2)', () => {
  const settings = readFileSync(join(ROOT, 'clippy.toml'), 'utf8').replaceAll('\r\n', '\n');

  assert.equal(settings, 'allow-unwrap-in-tests = true\n');
});
