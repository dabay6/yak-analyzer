import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { MAIN_DIR, manifest, ROOT } from './lib/run.mjs';

/** The README's text. */
const readme = readFileSync(join(ROOT, 'README.md'), 'utf8').replaceAll('\r\n', '\n');

test('the README says how to install and run the released binary (spec DOC-1)', () => {
  assert.ok(readme.includes('\n## Install\n'));
  assert.ok(readme.includes(`npm install ${manifest(MAIN_DIR).name}\n`));
  assert.ok(readme.includes('npx yak-analyzer --version\n'));
});

test('its status says the analyzer reports the five dead-code kinds, new or inherited (dead-code spec DOC-1)', () => {
  assert.ok(readme.includes('`yak-analyzer audit` reports the five dead-code kinds'));
  assert.ok(readme.includes('marks each finding new or unchanged'));
  assert.ok(readme.includes('`yak-analyzer graph` prints what it read'));
  assert.ok(!readme.includes('no findings yet'));
});

test('it says that duplication reads Vue template markup and plain CSS besides TypeScript and JavaScript (Vue templates and CSS spec TELL-6)', () => {
  assert.ok(readme.includes('**TypeScript and JavaScript,** and for duplication Vue template markup and plain CSS'));
  assert.ok(!readme.includes('TypeScript and JavaScript only'));
});

test('it names the oldest git the analyzer reads a project with, and a base in a partial clone (spec DEP-2, dead-code COMMIT-2)', () => {
  assert.ok(readme.includes('`git` 2.15 or later on the `PATH`'));
  assert.ok(readme.includes('a partial clone needs git 2.44 or later'));
});

test('it says a run that reads only the working tree starts no git, when it reads through git, and the system file it does not read (entry points at fallow\'s time spec WT-4, WT-8, WT-11)', () => {
  assert.ok(readme.includes('MCP tools that answer them) starts no git and needs none.'));
  assert.ok(readme.includes('`YAK_ANALYZER_READ_THROUGH_GIT=1`\nmakes every run read through git.'));
  assert.ok(readme.includes('One known limit: the system settings file is read only where'));
});

test('it says what to remove on a machine that maps the scope to another registry (spec NAME-2a)', () => {
  assert.ok(readme.includes('npm config delete @dabay6:registry --location=user\n'));
});

test('it says the analyzer reads other languages through readers, and what it trusts them with (yak-graph spec AMD-1)', () => {
  assert.ok(readme.includes('through reader programs for other\nlanguages'));
  assert.ok(readme.includes('The programs it may start are `git` and the reader programs a store\'s hand-off file\n  names.'));
  assert.ok(readme.includes('A reader it starts is trusted not to run the project\'s code or use the network'));
  assert.ok(readme.includes('the file is trusted as yakshaver\'s tool installs are'));
  assert.ok(!readme.includes('- Analyze other languages.'));
  assert.ok(!readme.includes('The one program it may start is `git`.'));
});

test('it names Python among the languages a store is read in, through a reader (yak-graph Python spec DOC-1)', () => {
  assert.ok(readme.includes('in C#, SQL\nand Python as well as TypeScript and JavaScript'));
  assert.ok(readme.includes('such as the C#, SQL and Python readers in `readers/`'));
});

test('it opens with the logo, light or dark to match the reader\'s theme, from the synced brand files (brand-assets item)', () => {
  const top = readme.slice(0, readme.indexOf('\n## '));

  assert.ok(top.includes('<picture>'));
  assert.ok(top.includes('<source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo/yak-mark-dark.svg">'));
  assert.ok(top.includes('src="docs/brand/logo/yak-mark-light.svg"'));
  assert.match(top, /<img [^>]*alt="[^"]+"/u);
});

test('its license section says the brand files are not under the MIT license and points to their notice (brand spec LIC-3)', () => {
  const license = readme.slice(readme.indexOf('\n## License\n'));

  assert.ok(license.includes('[docs/brand/NOTICE.md](docs/brand/NOTICE.md)'));
});
