import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { ROOT } from './lib/run.mjs';

test('rustfmt reads the edition and a 120-column width from rustfmt.toml (spec FMT-1)', () => {
  const settings = readFileSync(join(ROOT, 'rustfmt.toml'), 'utf8').replaceAll('\r\n', '\n');

  assert.equal(settings, 'edition = "2024"\nmax_width = 120\n');
});
