import assert from 'node:assert/strict';
import { test } from 'node:test';

import {
  asCopies,
  compare,
  groupsOf,
  identity,
  isScript,
  judgment,
  matches,
  moved,
  outsideScript,
  pick,
  sampled,
  seeded,
} from './lib/sample.mjs';

/**
 * A group with the copies given, as `groupsOf` gives one.
 *
 * @param {string} kind - Its kind.
 * @param {[string, number, number][]} copies - Its copies.
 * @param {number} [tokens] - Its size in tokens.
 * @returns {import('./lib/sample.mjs').Group} The group.
 */
const group = (kind, copies, tokens = 60) => {
  return { copies: asCopies(copies), fingerprint: `${kind}-${tokens}`, kind, length: 2, lines: 6, tokens };
};

test('two groups match when two copies of each share lines with two different copies of the other (YARD-2)', () => {
  const sample = group('statements', [
    ['src/a.ts', 10, 20],
    ['src/b.ts', 30, 40],
  ]);
  const inside = group('properties', [
    ['src/a.ts', 12, 15],
    ['src/b.ts', 32, 35],
  ]);
  const oneSide = group('properties', [
    ['src/a.ts', 12, 15],
    ['src/c.ts', 32, 35],
  ]);
  const bothOnOne = group('properties', [
    ['src/a.ts', 11, 12],
    ['src/a.ts', 18, 19],
  ]);

  assert.equal(matches(sample, inside), true);
  assert.equal(matches(inside, sample), true);
  assert.equal(matches(sample, oneSide), false);
  assert.equal(matches(sample, bothOnOne), false);
});

test('reads a run, sorting each group by place and taking a group with no kind as one of statements', () => {
  const [read] = groupsOf({
    groups: [
      {
        copies: [
          { endLine: 9, path: 'src/b.ts', startLine: 4 },
          { endLine: 7, path: 'src/a.ts', startLine: 2 },
        ],
        fingerprint: 'f',
        lines: 6,
        tokens: 55,
      },
    ],
  });

  assert.deepEqual(read, {
    copies: [
      { end: 7, path: 'src/a.ts', start: 2 },
      { end: 9, path: 'src/b.ts', start: 4 },
    ],
    fingerprint: 'f',
    kind: 'statements',
    length: null,
    lines: 6,
    tokens: 55,
  });
});

test('a group of statements whose size changed is removed and added, and pieces are counted apart (SAMPLE-3)', () => {
  const kept = group('statements', [
    ['src/a.ts', 1, 9],
    ['src/b.ts', 1, 9],
  ]);
  const grown = group('statements', [
    ['src/c.ts', 1, 9],
    ['src/d.ts', 1, 9],
  ]);
  const regrown = group(
    'statements',
    [
      ['src/c.ts', 1, 9],
      ['src/d.ts', 1, 9],
    ],
    70
  );
  const piece = group('children', [
    ['src/a.ts', 2, 4],
    ['src/b.ts', 2, 4],
  ]);
  const apart = group('properties', [
    ['src/e.ts', 2, 4],
    ['src/f.ts', 2, 4],
  ]);

  const compared = compare([kept, grown], [kept, regrown, piece, apart]);

  assert.deepEqual(compared.removed, [identity(grown)]);
  assert.deepEqual(compared.added, [identity(regrown)]);
  assert.equal(compared.statements, 2);
  assert.deepEqual(compared.pieces, [piece, apart]);
  assert.equal(compared.beside, 1);
});

test('a group of pieces the run before found too is neither a removed group of statements nor added', () => {
  const kept = group('statements', [
    ['src/a.ts', 1, 9],
    ['src/b.ts', 1, 9],
  ]);
  const old = group('properties', [
    ['src/e.ts', 2, 4],
    ['src/f.ts', 2, 4],
  ]);
  const fresh = group('children', [
    ['src/g.ts', 2, 4],
    ['src/h.ts', 2, 4],
  ]);

  const compared = compare([kept, old], [kept, old, fresh]);

  assert.deepEqual(compared.removed, []);
  assert.deepEqual(compared.added, []);
  assert.deepEqual(compared.pieces, [fresh]);
});

test('the same groups before and after give nothing removed or added', () => {
  const kept = group('statements', [
    ['src/a.ts', 1, 9],
    ['src/b.ts', 1, 9],
  ]);

  assert.deepEqual(compare([kept], [kept]), {
    added: [],
    beside: 0,
    gone: [],
    pieces: [],
    removed: [],
    statements: 1,
  });
});

test('a group of pieces before that is gone or changed after is named, and groups of markup and rules are added (SAMPLE-3)', () => {
  const kept = group('properties', [
    ['src/a.ts', 2, 4],
    ['src/b.ts', 2, 4],
  ]);
  const gone = group('children', [
    ['src/c.tsx', 2, 4],
    ['src/d.tsx', 2, 4],
  ]);
  const grown = group('properties', [
    ['src/e.ts', 2, 4],
    ['src/f.ts', 2, 4],
  ]);
  const regrown = group(
    'properties',
    [
      ['src/e.ts', 2, 4],
      ['src/f.ts', 2, 4],
    ],
    70
  );
  const markup = group('markup', [
    ['src/A.vue', 2, 8],
    ['src/B.vue', 2, 8],
  ]);
  const rules = group('rules', [
    ['src/a.css', 1, 9],
    ['src/b.css', 1, 9],
  ]);

  const compared = compare([kept, gone, grown], [kept, regrown, markup, rules]);

  assert.deepEqual(compared.gone, [identity(gone), identity(grown)]);
  assert.deepEqual(compared.pieces, [regrown, markup, rules]);
  assert.deepEqual(compared.removed, []);
});

test('a judged key whose place now holds another group, or no group it was judged on, is named', () => {
  const first = {
    key: 'root:p1',
    ...group('properties', [
      ['src/a.ts', 2, 4],
      ['src/b.ts', 2, 4],
    ]),
  };
  const second = {
    key: 'root:p2',
    ...group('children', [
      ['src/c.ts', 2, 4],
      ['src/d.ts', 2, 4],
    ]),
  };
  const shifted = { ...second, key: 'root:p1' };

  assert.deepEqual(moved([first, second], [first, second], { 'root:p1': {}, 'root:p2': {} }), []);
  assert.deepEqual(moved([first, second], [shifted], { 'root:p1': {}, 'root:p2': {} }), ['root:p1', 'root:p2']);
  assert.deepEqual(moved([], [first], { 'root:p1': {} }), ['root:p1']);
  assert.deepEqual(moved([first], [shifted], {}), []);
});

test("reads the owner's sample from its headings", () => {
  const text = '# The sample\r\n\r\n## S4. root:233 (fallow-only)\r\n\r\ntext\r\n## S14. root:87 (analyzer-only)\n';

  assert.deepEqual(sampled(text), [
    { key: 'root:233', kind: 'fallow-only', number: 'S4' },
    { key: 'root:87', kind: 'analyzer-only', number: 'S14' },
  ]);
});

test("tells a Vue file's script lines from its template and style lines", () => {
  const vue = ['<template>', '  <p>a</p>', '</template>', '<script setup>', 'const a = 1;', '</script>', '<style>'];

  assert.equal(outsideScript(vue.join('\n'), 2), true);
  assert.equal(outsideScript(vue.join('\n'), 5), false);
  assert.equal(outsideScript(vue.join('\n'), 7), true);
});

test('a group is script code only where no copy is in a style sheet or outside a Vue script', () => {
  const read = () => {
    return '<template>\n<p>a</p>\n</template>\n<script>\nconst a = 1;\n</script>\n';
  };

  assert.equal(isScript(asCopies([['src/a.ts', 1, 3]]), read), true);
  assert.equal(isScript(asCopies([['src/a.vue', 5, 5]]), read), true);
  assert.equal(isScript(asCopies([['src/a.vue', 2, 2]]), read), false);
  assert.equal(isScript(asCopies([['src/a.scss', 1, 3]]), read), false);
});

test('picks all entries where there are few, and otherwise the same sample across every bucket each time', () => {
  const entries = Array.from({ length: 30 }, (_, at) => {
    return { bucket: at < 25 ? 'large' : 'small', key: `k${at}` };
  });
  const bucketOf = (entry) => {
    return entry.bucket;
  };

  assert.deepEqual(pick(entries.slice(0, 4), bucketOf, 10, seeded(25)), entries.slice(0, 4));

  const first = pick(entries, bucketOf, 10, seeded(25));
  const again = pick(entries, bucketOf, 10, seeded(25));

  assert.equal(first.length, 10);
  assert.deepEqual(first, again);
  assert.equal(new Set(first.map(bucketOf)).size, 2);
  assert.equal(new Set(first).size, 10);
});

test('reads a judgment, and refuses one with no reason or for a group there is none of', () => {
  const keys = new Set(['root:p1']);

  assert.deepEqual(judgment('{"key":"root:p1","candidate":true,"shape":"zod","reason":"same fields"}', keys), {
    candidate: true,
    key: 'root:p1',
    reason: 'same fields',
    shape: 'zod',
  });
  assert.throws(() => {
    judgment('{"key":"root:p1","candidate":true,"shape":"zod","reason":""}', keys);
  }, /a shape and a reason/u);
  assert.throws(() => {
    judgment('{"key":"root:p2","candidate":false,"shape":"zod","reason":"r"}', keys);
  }, /there is none of/u);
});
