import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { ROOT } from './lib/run.mjs';

/**
 * Reads a JSON file of the repository's root, whose comments each have a line of their own.
 *
 * @param {string} name - The file's name.
 * @returns {Record<string, any>} What it holds.
 */
const read = (name) => JSON.parse(readFileSync(join(ROOT, name), 'utf8').replaceAll(/^\s*\/\/.*$/gmu, ''));

/** cspell's settings for this repository. */
const settings = read('cspell.json');

test("the spelling check reads git's own list of tracked files, and names every place (spelling spec FILE-1, FILE-2)", () => {
  assert.equal(
    read('package.json').scripts.spell,
    'git -c core.quotePath=false ls-files | cspell lint --no-progress --file-list stdin',
  );
  assert.ok(settings.maxDuplicateProblems >= 100_000);
  assert.ok(settings.maxNumberOfProblems >= 100_000);
});

test('the files left out of the check are the ones the spec names, and no spec or plan (spelling spec FILE-3, DOCS-5)', () => {
  assert.deepEqual(settings.ignorePaths, [
    '**/node_modules/**',
    '/target/**',
    '/dist/**',
    'package-lock.json',
    'Cargo.lock',
    '**/CHANGELOG.md',
    '/docs/brand/**',
    '/tests/hand-off/hand-off-1.schema.json',
    '/tests/sarif/sarif-schema-2.1.0.json',
    '.cspell/**',
    'cspell.json',
  ]);
});

test('a British spelling is allowed in one named file at a time, and every file an entry names exists (spelling spec DOCS-2, DOCS-3)', () => {
  assert.equal(settings.ignoreWords, undefined);

  for (const { filename, ignoreWords } of settings.overrides) {
    const named = [filename].flat().filter((file) => !file.includes('*'));

    if (ignoreWords !== undefined) {
      assert.deepEqual(named, [filename]);
    }

    for (const file of named) {
      assert.ok(existsSync(join(ROOT, file)), file);
    }
  }
});

test("only the specs and plans use the documents' own word list, which commit messages are not checked against (spelling spec FILE-5)", () => {
  const using = settings.overrides.filter(({ dictionaries }) => dictionaries?.includes('yak-analyzer-documents'));

  assert.deepEqual(
    using.map(({ filename }) => filename),
    ['/docs/{plans,specs}/**'],
  );
  assert.deepEqual(settings.dictionaries, ['yak-analyzer']);
  assert.ok(settings.dictionaryDefinitions.some(({ path }) => path === './.cspell/document-words.txt'));
});
