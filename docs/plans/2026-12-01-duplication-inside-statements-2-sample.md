# Duplication inside statements, part 2: the sample run again: implementation plan

**Goal:** the analyzer built by plan 1 is run again on the duplication comparison's pinned roots, before
and after the change, so the owner holds one judged list saying what the groups of pieces find of the
owner's sample, that no group of statements changed, how every new group is judged, and what the change
costs (SAMPLE-1 to SAMPLE-5), and what this item owes yakshaver is filed there (DEBT-1).

**Architecture:** Task 1 adds `scripts/duplication-sample.mjs`, with its pure parts in
`scripts/lib/sample.mjs` and their tests, the one change of code this plan plans: it runs a binary on
every root of a comparison, compares two runs' groups, matches the owner's sample, and writes what the
judges and the owner read. Task 2 builds the binary of `main` this item started from and the binary of
this branch, and runs both with the comparison's chosen defaults on its pinned roots, all in this item's
report folder, which is committed nowhere. Task 3 compares the two runs, matches the groups added against
the owner's sample, judges every group added, and takes the owner's sample of them; a fault it finds is
fixed on this branch with its fixture failing first, or left with the owner's reason. Task 4 measures
`audit --base`, Task 5 writes the judged list, and Task 6 files DEBT-1's entries in the yakshaver item it
names.

**Spec:** docs/specs/2026-11-29-duplication-inside-statements-design.md

**Implements:** SAMPLE-1 to SAMPLE-5, SAMPLE-2a, DEBT-1

The second of the item's two plans, on its own branch, `feat/duplication-inside-statements-sample`,
stacked on plan 1's `feat/duplication-templates-and-expressions` (pull request #57), whose pull request
goes against that branch until #57 merges.

## Global constraints

- Nothing committed names a machine or a repository of the comparison's other than yakshaver: the runs,
  the hand-off files, the judgments, the owner's sample and the judged list stay in this item's report
  folder, `<git common dir>/yak-reports/2026-11-25-duplication-templates-and-expressions/sample/`,
  committed nowhere, and the script takes every root from the hand-off files there (the duplication
  spec's YARD-1; `CONTRIBUTING.md`, "No private names").
- Both runs use the comparison's pinned commits and roots, with the defaults the owner chose there:
  `duplicationIgnore` `[strings]`, `duplicationMinimum` 50, `duplicationMinimumLines` 5,
  `duplicationCopies` 2, and no `duplicationAccepted` (SAMPLE-1).
- A group of pieces is found for a sample group when the two match as the duplication spec's YARD-2
  says: at least two copies of one each share a line with a different copy of the other, in the same
  file (SAMPLE-2).
- No group of statements may be removed or changed, in its fingerprint, copies or size, between the two
  runs: each such difference is a fault (NEST-1, SAMPLE-3).
- Each group added is judged a refactor candidate or not, with a reason; the owner judges at least ten
  per root, or all where there are fewer, and the owner's judgment stands (SAMPLE-3).
- Each fix has a failing fixture of its shape first, stays within EXACT-1, and copies no code from the
  comparison's repositories (SAMPLE-2; TRY-2).
- The script needs nothing beyond Node 22.18 (`CONTRIBUTING.md`, "Toolchain").

## The decisions this plan makes

1. **The script is committed.** The plan's other work is runs and judgments in the report folder, which
   would leave this branch with no change of its own; the owner chose on 2026-12-01 to commit the
   script that does it, so the next sample run, such as the Vue templates and CSS item's, starts from
   it. It is written in Node, as every script in `scripts/` is, in place of the comparison's Python
   scripts, whose YARD-2 match it carries over in `matches`, and whose catalog, judgments and owner's
   sample it reads as they are.
2. **The binaries.** Before: `main` at `eea7a92`, where this item's first branch started, built in a
   scratch worktree. After: this branch's head, which holds plan 1's code and the fixes its review made.
   Both go in the comparison's scratch folder, `$TEMP/yak-cmp-6/bin/`, named by commit, beside the
   comparison's binaries.
3. **The roots reuse the comparison's.** The clean worktrees of the four repositories at their pinned
   commits, `$TEMP/yak-cmp-6/analyzer/`, are still there and clean; Task 2 checks them. The hand-off
   files of the comparison's starting set, its `names` set and its probe set (10 tokens, 1 line) are
   copied into this item's folder, `siblings` pointed at the copy, leaving out the starting set's file
   written for an older binary; each run goes to the folder of its root that the hand-off file names.
4. **Counted per repository, as the comparison counted.** All six roots are run and compared for groups
   of statements, but the groups added are judged on the four repository roots only, a root being one
   when git names its folder as its repository's top folder: the comparison found a repository's
   sub-folder root gave the same groups as the repository's own, and counted each repository once. Each
   sub-folder root's count of groups added is written beside its repository's.
5. **The judging.** The groups added are judged by reading their code, in chunks handed to fresh
   readers, as the comparison's judges were, each answer a line of `{"key", "candidate", "shape",
   "reason"}`. The owner's sample is picked across shapes and both verdicts, seeded, at least ten per
   repository or all where fewer (SAMPLE-3). Where the owner disagrees with a judgment, the session's
   other judgments of that shape are read again.
6. **What a fault is.** A group of statements removed, changed or added between the runs; a group of
   pieces found for a sample group the owner judged no candidate, fallow-only and of script code,
   unless the owner, judging the new group, calls it a candidate; S4 not found; and a shape of group
   added that the owner judges no candidate. Each is fixed on this branch as an amendment with a ruling,
   its fixture failing first in `tests/pieces.rs`, within EXACT-1; or written in the judged list as
   left, with the owner's reason (SAMPLE-2, SAMPLE-3). A fix that would change a requirement is a
   further amendment of the spec, approved before the judged list is final. After a fix, Task 2's after
   run and Task 3's comparison run again with a binary built from the fix.
7. **The count of groups found before choosing** (SAMPLE-4) comes from a measuring build: a scratch
   worktree of the after commit whose grouping writes how many groups each kind found, on standard
   error, before any is chosen. It is built and run once, and never committed; the times and memory come
   from the two binaries of decision 2, unchanged.
8. **The times and memory** are `audit --base` on yakshaver's root, the one with the most files, which
   the comparison's YARD-6 timed, at its pinned commit against its first parent: one warm-up, then five
   warm runs with each binary, each run's wall time and peak working set, the median of each. Peak
   working set is read by polling the running process, so it can miss a peak in the last moments of a
   run; the judged list says so.
9. **The outcome goes on the record** as a ruling on Task 1, the one task with code to apply, since a
   live-check task has none and a ruling can name only an applied task: the counts per repository, S4's
   outcome, the faults and how each was settled, and the measurements.

## Review focus

- **A group of statements that changed unnoticed.** `compare` tells groups of statements apart by
  fingerprint, size and every copy, on all six roots, and the script lists each one removed, changed or
  added, so a difference is never hidden by counts that agree; its test pins a group whose size changed.
  Its first run is checked by hand on one root against five groups read by eye.
- **A sample group matched by the wrong group.** `owner` matches only groups added in the same
  repository, by `matches`, whose test pins both sides and the two cases that are no match: one copy on
  each side shared, and two copies of one group sharing lines with one copy of the other.
- **A run silenced.** Each hand-off file is checked for no `duplicationAccepted` as it is copied, and
  each run's exit and standard error are read before its groups are compared (SAMPLE-1).
- **A sub-folder root's groups counted twice.** Decision 4 judges the four repository roots only; the
  sub-folder roots are compared for groups of statements and counted, not judged.

### Task 1: The sample script

**Implements:** SAMPLE-1, SAMPLE-2, SAMPLE-3

**Test:** `node --test scripts/duplication-sample.test.mjs`

**Files:**
- Create: `scripts/lib/sample.mjs`
- Create: `scripts/duplication-sample.mjs`
- Test: `scripts/duplication-sample.test.mjs`

**Interfaces:**
- Consumes: `fail` from `scripts/lib/run.mjs`; the document `yak-analyzer duplication --all` prints; the
  comparison's `catalog.json`, `judgments.json` and `sample-start.md`, as they are.
- Produces: `overlap`, `matches`, `asCopies`, `groupsOf`, `identity`, `compare`, `sampled`,
  `outsideScript`, `isScript`, `seeded`, `pick` and `judgment` in `scripts/lib/sample.mjs`; and the
  commands `handoffs`, `run`, `diff`, `owner`, `found`, `evidence`, `take` and `pick` of
  `node scripts/duplication-sample.mjs --report <folder> --comparison <folder> <command>`, which Tasks 2
  to 4 run.

- [ ] **Step 1: Write the failing tests**

```js path=scripts/duplication-sample.test.mjs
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

test('the same groups before and after give nothing removed or added', () => {
  const kept = group('statements', [
    ['src/a.ts', 1, 9],
    ['src/b.ts', 1, 9],
  ]);

  assert.deepEqual(compare([kept], [kept]), { added: [], beside: 0, pieces: [], removed: [], statements: 1 });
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
```

- [ ] **Step 2: Run them**

```
node --test scripts/duplication-sample.test.mjs
```

Expected: FAIL, since `scripts/lib/sample.mjs` does not exist yet.

- [ ] **Step 3: Write the pure parts**

```js path=scripts/lib/sample.mjs
/**
 * The pure parts of a duplication sample run: matching groups by place, comparing two runs' groups, reading the
 * owner's sample, telling script code from markup, picking a seeded sample, and checking a judgment (the inside
 * statements spec's SAMPLE-1 to SAMPLE-3, the duplication spec's YARD-2 and YARD-3).
 */

/**
 * A copy of a group: its file, and its first and last line.
 *
 * @typedef {{ path: string, start: number, end: number }} Copy
 */

/**
 * A group as `yak-analyzer duplication --all` lists it, with its copies sorted by place.
 *
 * @typedef {object} Group
 * @property {string} kind - `statements`, `properties` or `children`; `statements` from a binary that names none.
 * @property {number | null} length - The number of statements or pieces in each copy; none from such a binary.
 * @property {number} tokens - Its size in tokens.
 * @property {number} lines - Its size in lines.
 * @property {string} fingerprint - Its fingerprint.
 * @property {Copy[]} copies - Its copies.
 */

/**
 * What two runs' groups say: the groups of statements removed or changed and those added, each by its identity,
 * the groups of pieces, and how many of those match a group of statements.
 *
 * @typedef {object} Comparison
 * @property {string[]} removed - The identity of each group of statements before that is not there after.
 * @property {string[]} added - The identity of each group of statements after that was not there before.
 * @property {number} statements - How many groups of statements there are after.
 * @property {Group[]} pieces - The groups of pieces after.
 * @property {number} beside - How many groups of pieces match a group of statements (spec NEST-3's risk).
 */

/**
 * A group of the owner's sample, as its judged list heads it.
 *
 * @typedef {{ number: string, key: string, kind: string }} Sampled
 */

/**
 * A judgment of a group, as a judge writes it on one line.
 *
 * @typedef {{ key: string, candidate: boolean, shape: string, reason: string }} Judgment
 */

/** A heading of the owner's sample: `## S4. <key> (fallow-only)`. */
const SAMPLE_HEADING = /^## (S\d+)\. (\S+) \((\S+)\)$/u;

/** The style sheets, which are no script code. */
const STYLE_SHEET = /\.(css|scss|less)$/u;

/**
 * Orders copies by file, then first line, then last line.
 *
 * @param {Copy} a - One copy.
 * @param {Copy} b - The other.
 * @returns {number} Below 0 when `a` comes first, above 0 when `b` does.
 */
const byPlace = (a, b) => {
  if (a.path !== b.path) {
    return a.path < b.path ? -1 : 1;
  }

  return a.start - b.start || a.end - b.end;
};

/**
 * Whether two copies share a line in the same file.
 *
 * @param {Copy} a - One copy.
 * @param {Copy} b - The other.
 * @returns {boolean} True when they share a line.
 */
export const overlap = (a, b) => {
  return a.path === b.path && a.start <= b.end && b.start <= a.end;
};

/**
 * Whether two groups match as the duplication spec's YARD-2 says: at least two copies of one each share a line with
 * a different copy of the other, in the same file. The answer is the same from either side.
 *
 * @param {{ copies: Copy[] }} x - One group.
 * @param {{ copies: Copy[] }} y - The other.
 * @returns {boolean} True when they match.
 */
export const matches = (x, y) => {
  const edges = [];

  for (const [i, a] of x.copies.entries()) {
    for (const [j, b] of y.copies.entries()) {
      if (overlap(a, b)) {
        edges.push([i, j]);
      }
    }
  }

  return edges.some(([i1, j1]) => {
    return edges.some(([i2, j2]) => {
      return i1 !== i2 && j1 !== j2;
    });
  });
};

/**
 * The copies of a catalog entry of the comparison, which keeps each as `[path, start, end]`.
 *
 * @param {[string, number, number][]} triples - The copies, as the catalog keeps them.
 * @returns {Copy[]} The copies, sorted by place.
 */
export const asCopies = (triples) => {
  return triples
    .map(([path, start, end]) => {
      return { end, path, start };
    })
    .sort(byPlace);
};

/**
 * The groups of a document `yak-analyzer duplication --all` printed.
 *
 * @param {{ groups: { kind?: string, length?: number, tokens: number, lines: number, fingerprint: string,
 *   copies: { path: string, startLine: number, endLine: number }[] }[] }} document - The document.
 * @returns {Group[]} Its groups.
 */
export const groupsOf = (document) => {
  return document.groups.map((group) => {
    return {
      copies: group.copies
        .map((copy) => {
          return { end: copy.endLine, path: copy.path, start: copy.startLine };
        })
        .sort(byPlace),
      fingerprint: group.fingerprint,
      kind: group.kind ?? 'statements',
      length: group.length ?? null,
      lines: group.lines,
      tokens: group.tokens,
    };
  });
};

/**
 * A group's identity: its fingerprint, its size and every copy, so a group whose copies or size changed is another.
 *
 * @param {Group} group - The group.
 * @returns {string} Its identity.
 */
export const identity = (group) => {
  const copies = group.copies.map((copy) => {
    return `${copy.path}:${copy.start}-${copy.end}`;
  });

  return [group.fingerprint, group.tokens, group.lines, ...copies].join(' ');
};

/**
 * Compares one root's groups before and after the change (spec SAMPLE-3).
 *
 * @param {Group[]} before - The groups the binary before the change found.
 * @param {Group[]} after - The groups the binary after it found.
 * @returns {Comparison} What changed.
 */
export const compare = (before, after) => {
  const statements = after.filter((group) => {
    return group.kind === 'statements';
  });
  const pieces = after.filter((group) => {
    return group.kind !== 'statements';
  });
  const was = new Set(before.map(identity));
  const now = new Set(statements.map(identity));

  return {
    added: [...now].filter((id) => {
      return !was.has(id);
    }),
    beside: pieces.filter((piece) => {
      return statements.some((group) => {
        return matches(piece, group);
      });
    }).length,
    pieces,
    removed: [...was].filter((id) => {
      return !now.has(id);
    }),
    statements: statements.length,
  };
};

/**
 * The groups of the owner's sample, from its judged list's headings.
 *
 * @param {string} text - The sample's Markdown.
 * @returns {Sampled[]} Each group, in order.
 */
export const sampled = (text) => {
  return text.split(/\r?\n/u).flatMap((line) => {
    const found = SAMPLE_HEADING.exec(line.trim());

    return found ? [{ key: found[2], kind: found[3], number: found[1] }] : [];
  });
};

/**
 * Whether a line of a Vue file lies outside its `<script>` blocks, in its template or its style.
 *
 * @param {string} text - The file's text.
 * @param {number} line - The line, from 1.
 * @returns {boolean} True when the line is outside every `<script>` block.
 */
export const outsideScript = (text, line) => {
  let inside = false;

  for (const [at, content] of text.split(/\r?\n/u).entries()) {
    const trimmed = content.trimStart();

    if (trimmed.startsWith('<script')) {
      inside = true;
    }

    if (at + 1 === line) {
      return !inside;
    }

    if (trimmed.startsWith('</script')) {
      inside = false;
    }
  }

  return false;
};

/**
 * Whether every copy is script code: none in a style sheet, and none outside a Vue file's `<script>` blocks.
 *
 * @param {Copy[]} copies - The copies.
 * @param {(path: string) => string} read - Reads a file of the copies' root.
 * @returns {boolean} True when every copy is script code.
 */
export const isScript = (copies, read) => {
  return copies.every((copy) => {
    if (STYLE_SHEET.test(copy.path)) {
      return false;
    }

    return !copy.path.endsWith('.vue') || !outsideScript(read(copy.path), copy.start);
  });
};

/**
 * A seeded source of numbers from 0 up to 1, so a sample picked again is the same sample.
 *
 * @param {number} seed - The seed.
 * @returns {() => number} The next number, each time it is called.
 */
export const seeded = (seed) => {
  let state = seed >>> 0;

  return () => {
    state = (state + 0x6d2b79f5) >>> 0;

    let mixed = Math.imul(state ^ (state >>> 15), state | 1);

    mixed ^= mixed + Math.imul(mixed ^ (mixed >>> 7), mixed | 61);

    return ((mixed ^ (mixed >>> 14)) >>> 0) / 4294967296;
  };
};

/**
 * Picks a sample of entries across their buckets, such as each shape and verdict: all of them where there are no
 * more than asked for, otherwise one from each bucket in turn, the largest bucket first, each bucket shuffled
 * (the duplication spec's YARD-3).
 *
 * @template T
 * @param {T[]} entries - The entries.
 * @param {(entry: T) => string} bucketOf - The bucket an entry belongs to.
 * @param {number} count - How many to pick.
 * @param {() => number} next - The source of numbers that shuffles.
 * @returns {T[]} The entries picked.
 */
export const pick = (entries, bucketOf, count, next) => {
  if (entries.length <= count) {
    return [...entries];
  }

  const buckets = new Map();

  for (const entry of entries) {
    buckets.set(bucketOf(entry), [...(buckets.get(bucketOf(entry)) ?? []), entry]);
  }

  const ordered = [...buckets.values()].sort((a, b) => {
    return b.length - a.length;
  });

  for (const bucket of ordered) {
    for (let at = bucket.length - 1; at > 0; at -= 1) {
      const other = Math.floor(next() * (at + 1));

      [bucket[at], bucket[other]] = [bucket[other], bucket[at]];
    }
  }

  const picked = [];

  while (picked.length < count) {
    for (const bucket of ordered) {
      if (bucket.length > 0 && picked.length < count) {
        picked.push(bucket.pop());
      }
    }
  }

  return picked;
};

/**
 * Reads one judge's line, or throws saying what is wrong with it.
 *
 * @param {string} line - The line, as JSON.
 * @param {Set<string>} keys - The keys of the groups there are to judge.
 * @returns {Judgment} The judgment.
 */
export const judgment = (line, keys) => {
  const read = JSON.parse(line);

  if (!keys.has(read.key)) {
    throw new Error(`a judgment names a group there is none of: ${line}`);
  }

  if (
    typeof read.candidate !== 'boolean' ||
    typeof read.shape !== 'string' ||
    read.shape === '' ||
    typeof read.reason !== 'string' ||
    read.reason === ''
  ) {
    throw new Error(`a judgment needs a candidate that is true or false, a shape and a reason: ${line}`);
  }

  return read;
};
```

- [ ] **Step 4: Write the script**

```js path=scripts/duplication-sample.mjs
/**
 * Runs the analyzer's duplication again on a comparison's pinned roots, before and after a change, and helps judge
 * what it finds (the inside statements spec's SAMPLE-1 to SAMPLE-3). Everything it reads and writes is in two
 * report folders, committed nowhere: the comparison's, which holds its hand-off files, catalog, judgments and the
 * owner's sample, and this run's.
 *
 *   node scripts/duplication-sample.mjs --report <folder> --comparison <folder> <command> [<argument>...]
 *
 *   handoffs <set>...         copy the comparison's hand-off files of each set, `siblings` pointed at the copy
 *   run <binary> <set> <out>  run `duplication --all` with each hand-off file of the set, into `runs/<out>/`
 *   diff [<before> <after>]   compare each root's groups: groups of statements removed, changed or added, and the
 *                             groups of pieces added (`diff.json`, and `added.json` for the repository roots)
 *   owner                     match each group of the owner's sample against the groups added (`owner.json`)
 *   found <run> <S>...        the groups of one run that match the sample groups named (SAMPLE-2a)
 *   evidence <n>              write the groups added and not yet judged, with their code, in n chunks in `judge/`
 *   take <file>...            add judges' lines to `judgments.json`
 *   pick                      pick the owner's sample of the groups added (`sample-pieces.md`)
 */
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, join, resolve } from 'node:path';
import { parseArgs } from 'node:util';

import { asCopies, compare, groupsOf, isScript, judgment, matches, pick, sampled, seeded } from './lib/sample.mjs';
import { fail } from './lib/run.mjs';

/** The most lines of a copy the evidence quotes. */
const QUOTED_LINES = 30;

/** How many groups of each repository the owner's sample holds at the least (the duplication spec's YARD-3). */
const SAMPLE_SIZE = 10;

/** The seed the owner's sample is picked with, so picking it again gives the same sample. */
const SAMPLE_SEED = 25;

/** The suffix of the comparison's hand-off file written for a binary older than its own, which is left out. */
const OLDER_BINARY = '-base-binary.json';

/**
 * Reads the command line, or stops with what was wrong with it.
 *
 * @returns {{ values: { report?: string, comparison?: string }, positionals: string[] }} What it holds.
 */
const commandLine = () => {
  try {
    return parseArgs({
      allowPositionals: true,
      options: { comparison: { type: 'string' }, report: { type: 'string' } },
    });
  } catch (error) {
    return fail(`${error.message}; see the head of scripts/duplication-sample.mjs for what the script takes`);
  }
};

/** The command line: the report folders, then the command and its arguments. */
const { positionals, values } = commandLine();

if (values.report === undefined || values.comparison === undefined || positionals.length === 0) {
  fail('--report, --comparison and a command are needed; see the head of scripts/duplication-sample.mjs');
}

/** This run's report folder. */
const REPORT = resolve(values.report);

/** The comparison's report folder. */
const COMPARISON = resolve(values.comparison);

/**
 * Reads a JSON file, or gives the fallback where there is none.
 *
 * @param {string} path - The file.
 * @param {unknown} [fallback] - What to give where the file is missing.
 * @returns {any} What it holds.
 */
const load = (path, fallback) => {
  return fallback !== undefined && !existsSync(path) ? fallback : JSON.parse(readFileSync(path, 'utf8'));
};

/**
 * Writes a value as JSON, making its folder where it is missing.
 *
 * @param {unknown} value - The value.
 * @param {string} path - The file.
 */
const save = (value, path) => {
  mkdirSync(join(path, '..'), { recursive: true });
  writeFileSync(path, `${JSON.stringify(value, null, 1)}\n`);
};

/**
 * The JSON files of a folder, each by its name without `.json`, sorted.
 *
 * @param {string} folder - The folder.
 * @returns {{ name: string, path: string }[]} Its JSON files.
 */
const jsonFiles = (folder) => {
  return readdirSync(folder)
    .filter((file) => {
      return file.endsWith('.json');
    })
    .sort()
    .map((file) => {
      return { name: basename(file, '.json'), path: join(folder, file) };
    });
};

/**
 * Each root of the starting set, by its hand-off file's name: the folder it runs in, and whether that folder is a
 * repository's own top folder rather than a folder inside one.
 *
 * @returns {Map<string, { folder: string, repository: boolean }>} The roots.
 */
const roots = () => {
  return new Map(
    jsonFiles(join(REPORT, 'hand-off', 'start')).map(({ name, path }) => {
      const folder = load(path).root;
      const top = spawnSync('git', ['rev-parse', '--show-toplevel'], { cwd: folder, encoding: 'utf8' }).stdout.trim();

      return [name, { folder, repository: resolve(top).toLowerCase() === resolve(folder).toLowerCase() }];
    })
  );
};

/**
 * Reads a file of a root, or says why it could not be read.
 *
 * @param {string} folder - The root's folder.
 * @param {string} path - The file, from the root.
 * @returns {string} Its text.
 */
const readRoot = (folder, path) => {
  try {
    return readFileSync(join(folder, path), 'utf8');
  } catch (error) {
    return `(unreadable: ${error.message})`;
  }
};

/**
 * A copy's code, cut after `QUOTED_LINES` lines.
 *
 * @param {string} folder - The root's folder.
 * @param {import('./lib/sample.mjs').Copy} copy - The copy.
 * @returns {string} Its lines.
 */
const quote = (folder, copy) => {
  const lines = readRoot(folder, copy.path)
    .split(/\r?\n/u)
    .slice(copy.start - 1, copy.end);
  const more = lines.length - QUOTED_LINES;

  return lines.slice(0, QUOTED_LINES).join('\n') + (more > 0 ? `\n… (${more} more lines)` : '');
};

/**
 * A group written for a judge or the owner: its copies, and the code of its first two.
 *
 * @param {string} title - Its heading.
 * @param {import('./lib/sample.mjs').Group} group - The group.
 * @param {string} folder - Its root's folder.
 * @returns {string} The Markdown.
 */
const describe = (title, group, folder) => {
  const places = group.copies
    .map((copy) => {
      return `\`${copy.path}\` ${copy.start}-${copy.end}`;
    })
    .join(', ');
  const code = group.copies.slice(0, 2).map((copy) => {
    return `\`${copy.path}\` lines ${copy.start}-${copy.end}:\n\n\`\`\`\`\n${quote(folder, copy)}\n\`\`\`\`\n\n`;
  });

  return (
    `## ${title}\n\n${group.copies.length} copies of a run of ${group.length} ${group.kind}, ${group.lines} lines, ` +
    `${group.tokens} tokens: ${places}\n\n${code.join('')}`
  );
};

/**
 * The owner's sample of the comparison, each group with its catalog entry and its judgment.
 *
 * @returns {{ number: string, kind: string, entry: { key: string, repo: string, copies: [string, number, number][] },
 *   judged: { candidate: boolean, owner?: boolean } }[]} The groups.
 */
const comparisonSample = () => {
  const catalog = new Map(
    load(join(COMPARISON, 'catalog.json')).map((entry) => {
      return [entry.key, entry];
    })
  );
  const judgments = load(join(COMPARISON, 'judgments.json'));

  return sampled(readFileSync(join(COMPARISON, 'sample-start.md'), 'utf8')).map(({ key, kind, number }) => {
    return { entry: catalog.get(key), judged: judgments[key], kind, number };
  });
};

/**
 * Copies the comparison's hand-off files of each set, checking that none accepts a group (spec SAMPLE-1).
 *
 * @param {string[]} sets - The sets.
 */
const handoffs = (sets) => {
  for (const set of sets) {
    for (const { name, path } of jsonFiles(join(COMPARISON, 'hand-off', set))) {
      if (`${name}.json`.endsWith(OLDER_BINARY)) {
        continue;
      }

      const handOff = load(path);
      const accepting = handOff.stacks.some((stack) => {
        return ['project', 'pack'].some((part) => {
          return stack[part]?.duplicationAccepted !== undefined;
        });
      });

      if (accepting) {
        fail(`the ${set} hand-off file ${name} accepts groups, so its run would silence them`);
      }

      handOff.siblings = join(REPORT, 'hand-off', set);
      save(handOff, join(REPORT, 'hand-off', set, `${name}.json`));
      console.log(set, name);
    }
  }
};

/**
 * Runs a binary's `duplication --all` with each hand-off file of a set, from the root each names.
 *
 * @param {string} binary - The binary.
 * @param {string} set - The set.
 * @param {string} out - The folder in `runs/` the runs go to.
 */
const run = (binary, set, out) => {
  mkdirSync(join(REPORT, 'runs', out), { recursive: true });

  for (const { name, path } of jsonFiles(join(REPORT, 'hand-off', set))) {
    const ended = spawnSync(resolve(binary), ['duplication', '--hand-off', path, '--all'], {
      cwd: load(path).root,
      encoding: 'utf8',
      maxBuffer: 256 * 1024 * 1024,
    });

    writeFileSync(join(REPORT, 'runs', out, `${name}.json`), ended.stdout ?? '');
    writeFileSync(join(REPORT, 'runs', out, `${name}.err`), ended.stderr ?? `${ended.error}`);
    console.log(name, ended.status);
  }
};

/**
 * Compares each root's groups before and after, and keeps the groups of pieces of the repository roots.
 *
 * @param {string} before - The runs before.
 * @param {string} after - The runs after.
 */
const diff = (before, after) => {
  const known = roots();
  const report = {};
  const added = [];

  for (const { name, path } of jsonFiles(join(REPORT, 'runs', before))) {
    const old = groupsOf(load(path));
    const compared = compare(old, groupsOf(load(join(REPORT, 'runs', after, `${name}.json`))));
    /**
     * How many groups of pieces of a kind there are after.
     *
     * @param {string} kind - The kind.
     * @returns {number} How many.
     */
    const count = (kind) => {
      return compared.pieces.filter((group) => {
        return group.kind === kind;
      }).length;
    };

    report[name] = {
      'added statements': compared.added,
      before: old.length,
      'beside a group of statements': compared.beside,
      children: count('children'),
      properties: count('properties'),
      'removed or changed': compared.removed,
      statements: compared.statements,
    };

    if (known.get(name)?.repository) {
      for (const [at, group] of compared.pieces.entries()) {
        added.push({ key: `${name}:p${at + 1}`, repo: name, ...group });
      }
    }

    const counts = {
      ...report[name],
      'added statements': compared.added.length,
      'removed or changed': compared.removed.length,
    };

    console.log(name, JSON.stringify(counts));
  }

  save(report, join(REPORT, 'diff.json'));
  save(added, join(REPORT, 'added.json'));
};

/** Matches each group of the owner's sample against the groups added (spec SAMPLE-2, SAMPLE-3). */
const owner = () => {
  const known = roots();
  const added = load(join(REPORT, 'added.json'));
  const outcome = {};

  for (const { entry, judged, kind, number } of comparisonSample()) {
    const copies = asCopies(entry.copies);
    const folder = known.get(entry.repo).folder;
    const found = added
      .filter((group) => {
        return group.repo === entry.repo && matches(group, { copies });
      })
      .map((group) => {
        return group.key;
      });
    const candidate = judged.owner ?? judged.candidate;
    const script = isScript(copies, (path) => {
      return readRoot(folder, path);
    });
    const fault = found.length > 0 && !candidate && kind === 'fallow-only' && script;

    outcome[number] = {
      candidate,
      'fault unless the owner calls it a candidate': fault,
      found,
      key: entry.key,
      kind,
      script,
    };
    console.log(number, kind, candidate ? 'candidate' : 'no candidate', found.join(' '), fault ? 'FAULT?' : '');
  }

  save(outcome, join(REPORT, 'owner.json'));
};

/**
 * Lists the groups of one run that match the sample groups named (spec SAMPLE-2a).
 *
 * @param {string} runName - The run's folder in `runs/`.
 * @param {string[]} numbers - The sample groups, such as `S9`.
 */
const found = (runName, numbers) => {
  for (const { entry, number } of comparisonSample()) {
    if (numbers.includes(number)) {
      const copies = asCopies(entry.copies);
      const hits = groupsOf(load(join(REPORT, 'runs', runName, `${entry.repo}.json`))).filter((group) => {
        return matches(group, { copies });
      });

      console.log(number, JSON.stringify(copies), hits.length > 0 ? JSON.stringify(hits) : 'none');
    }
  }
};

/**
 * Writes the groups added and not yet judged, with their code, in chunks for the judges.
 *
 * @param {number} chunks - How many chunks.
 */
const evidence = (chunks) => {
  const known = roots();
  const judgments = load(join(REPORT, 'judgments.json'), {});
  const todo = load(join(REPORT, 'added.json')).filter((group) => {
    return judgments[group.key] === undefined;
  });
  const size = Math.max(1, Math.ceil(todo.length / chunks));

  mkdirSync(join(REPORT, 'judge'), { recursive: true });

  for (let at = 0; at < chunks; at += 1) {
    const part = todo.slice(at * size, (at + 1) * size);
    const text = part.map((group) => {
      return describe(group.key, group, known.get(group.repo).folder);
    });

    writeFileSync(join(REPORT, 'judge', `chunk-${at + 1}.md`), text.join(''));
    console.log(`judge/chunk-${at + 1}.md`, part.length);
  }
};

/**
 * Adds judges' lines to the judgments.
 *
 * @param {string[]} files - The judges' files, a judgment on each line.
 */
const take = (files) => {
  const judgments = load(join(REPORT, 'judgments.json'), {});
  const keys = new Set(
    load(join(REPORT, 'added.json')).map((group) => {
      return group.key;
    })
  );

  for (const file of files) {
    for (const line of readFileSync(file, 'utf8').split(/\r?\n/u)) {
      if (line.trim() !== '') {
        const { key, ...judged } = judgment(line, keys);

        judgments[key] = { ...judgments[key], ...judged };
      }
    }
  }

  save(judgments, join(REPORT, 'judgments.json'));
  console.log(Object.keys(judgments).length, 'judged of', keys.size);
};

/** Picks the owner's sample of the groups added: at least ten per repository, or all where fewer (spec SAMPLE-3). */
const pickSample = () => {
  const known = roots();
  const judgments = load(join(REPORT, 'judgments.json'));
  const added = load(join(REPORT, 'added.json'));
  const next = seeded(SAMPLE_SEED);
  const repositories = [
    ...new Set(
      added.map((group) => {
        return group.repo;
      })
    ),
  ].sort();
  const picked = repositories.flatMap((repository) => {
    const entries = added.filter((group) => {
      return group.repo === repository;
    });

    /**
     * The bucket a group is picked from: its shape and its verdict.
     *
     * @param {import('./lib/sample.mjs').Group & { key: string }} group - The group.
     * @returns {string} Its bucket.
     */
    const bucketOf = (group) => {
      return `${judgments[group.key].shape} ${judgments[group.key].candidate}`;
    };

    return pick(entries, bucketOf, SAMPLE_SIZE, next);
  });
  const text = picked.map((group, at) => {
    const judged = judgments[group.key];
    const verdict = judged.candidate ? 'refactor candidate' : 'not a candidate';

    return (
      describe(`P${at + 1}. ${group.key}`, group, known.get(group.repo).folder) +
      `**Session:** ${verdict} (${judged.shape}): ${judged.reason}\n\n**Owner:** \n\n`
    );
  });

  writeFileSync(
    join(REPORT, 'sample-pieces.md'),
    `# The owner's sample of the groups of pieces (${picked.length} groups)\n\nFor each group, write \`agree\` or ` +
      `\`disagree\` (and a few words why, if you disagree) after **Owner:**.\n\n${text.join('')}`
  );
  console.log(picked.length, 'picked');
};

/** The command asked for, and its arguments. */
const [command, ...rest] = positionals;

/** Each command, by its name. */
const COMMANDS = {
  diff: () => {
    diff(rest[0] ?? 'before', rest[1] ?? 'after');
  },
  evidence: () => {
    evidence(Number(rest[0]));
  },
  found: () => {
    found(rest[0], rest.slice(1));
  },
  handoffs: () => {
    handoffs(rest);
  },
  owner,
  pick: pickSample,
  run: () => {
    run(rest[0], rest[1], rest[2]);
  },
  take: () => {
    take(rest);
  },
};

if (COMMANDS[command] === undefined) {
  fail(`no command ${command}; see the head of scripts/duplication-sample.mjs`);
}

COMMANDS[command]();
```

- [ ] **Step 5: Run the tests**

```
node --test scripts/duplication-sample.test.mjs
```

Expected: PASS, 9 tests.

- [ ] **Step 6: Commit**

```
yak stack format
yak stack check
git add scripts/lib/sample.mjs scripts/duplication-sample.mjs scripts/duplication-sample.test.mjs
git commit -m "feat(scripts): add a script that runs a duplication sample again"
```

Expected: the format and the check change and report nothing, and the commit is made.

### Task 2: The runs before and after

**Implements:** SAMPLE-1

**Check:** the owner reads, in the judged list, the two commits and the binaries built from them, the
pinned commit of each root, and the settings each run used; and in the report folder's `runs/before/` and
`runs/after/`, one run per root of each binary, each exiting 0.

**Files:**
- None in this repository: the report folder, `<git common dir>/yak-reports/2026-11-25-duplication-templates-and-expressions/sample/`,
  is committed nowhere.

**Interfaces:**
- Consumes: `main` at `eea7a92` and this branch's head; Task 1's script; the comparison's worktrees and
  hand-off files (decision 3).
- Produces: the copied hand-off files, and `runs/before/` and `runs/after/`.

- [ ] **Step 1: Check the comparison's worktrees**

```bash
W=$(cygpath -u "$TEMP")/yak-cmp-6
for d in "$W"/analyzer/*/; do (cd "$d" && echo "$(basename "$d") $(git rev-parse --short=8 HEAD) $(git status --porcelain | wc -l)"); done
```

Expected: four worktrees, each at the pinned commit the comparison's `pinned.txt` names, with 0 changed
files. Where one moved or changed, it is made again at its pinned commit as the comparison's
`setup6.sh` makes it, before any run.

- [ ] **Step 2: Build the two binaries**

```bash
W=$(cygpath -u "$TEMP")/yak-cmp-6
git worktree add --detach "$W/before" eea7a92
(cd "$W/before" && CARGO_TARGET_DIR="$W/before-target" cargo build --release --locked)
cp "$W/before-target/release/yak-analyzer.exe" "$W/bin/yak-analyzer-main-eea7a92.exe"
git worktree remove "$W/before"
cargo build --release --locked
cp target/release/yak-analyzer.exe "$W/bin/yak-analyzer-$(git rev-parse --short HEAD).exe"
ls "$W/bin"
```

Expected: both builds finish, and `bin/` holds `yak-analyzer-main-eea7a92.exe` and the binary named by
this branch's head.

- [ ] **Step 3: Copy the hand-off files, and run both binaries**

```bash
G=$(git rev-parse --path-format=absolute --git-common-dir)
S=$G/yak-reports/2026-11-25-duplication-templates-and-expressions/sample
C=$G/yak-reports/2026-11-23-duplication-findings/cmp
W=$(cygpath -m "$TEMP")/yak-cmp-6
sample() { node scripts/duplication-sample.mjs --report "$S" --comparison "$C" "$@"; }
sample handoffs start names probe
sample run "$W/bin/yak-analyzer-main-eea7a92.exe" start before
sample run "$W/bin/yak-analyzer-$(git rev-parse --short HEAD).exe" start after
```

Expected: `handoffs` prints six lines per set and stops on none: no hand-off file states
`duplicationAccepted`. Each run prints six lines, every one ending in 0, and each root's `.err` is empty
or holds only notices; a run that fails is written in the judged list with its output, and fixed before
Task 3.

### Task 3: The owner's sample and the groups added

**Implements:** SAMPLE-2, SAMPLE-2a, SAMPLE-3

**Check:** the owner reads, in the judged list, per repository the groups of statements before and after
and the groups of pieces added, each with its judgment; that no group of statements was removed or
changed; SAMPLE-2's outcome for S4, S10, S61, S1 and S2, and for every sample group judged no candidate
that a group of pieces matches; why S9 and S41 are missed; the count of groups of pieces reported beside
a group of statements; the owner's sample of the groups added; and each fault with its fix or the owner's
reason.

**Files:**
- None in this repository, but for a fix decision 6 makes: `tests/pieces.rs` first, then the source
  file the fix changes, each as an amendment with a ruling.

**Interfaces:**
- Consumes: Task 2's runs and Task 1's script; the comparison's catalog, judgments and owner's sample.
- Produces: `diff.json`, `added.json`, `owner.json`, `judgments.json` and `sample-pieces.md` in the
  report folder, with the owner's answers.

- [ ] **Step 1: Compare the runs**

```bash
G=$(git rev-parse --path-format=absolute --git-common-dir)
S=$G/yak-reports/2026-11-25-duplication-templates-and-expressions/sample
C=$G/yak-reports/2026-11-23-duplication-findings/cmp
node scripts/duplication-sample.mjs --report "$S" --comparison "$C" diff
```

Expected: one line per root; on every root `removed or changed` and `added statements` are 0, and
`statements` equals `before`. Five groups of one root are read by eye against both runs (Review focus).
Any difference is a fault (decision 6), settled before Step 3.

- [ ] **Step 2: Match the owner's sample**

```bash
G=$(git rev-parse --path-format=absolute --git-common-dir)
S=$G/yak-reports/2026-11-25-duplication-templates-and-expressions/sample
C=$G/yak-reports/2026-11-23-duplication-findings/cmp
node scripts/duplication-sample.mjs --report "$S" --comparison "$C" owner
```

Expected: one line per sample group, S1 to S71. S4 is matched by at least one group of pieces; S10 and
S61 are matched only where their identical parts reach the minimums, and what was found of each and what
was not is written in the judged list from the groups' copies; S1's and S2's outcome is written, to be
judged in Step 4. A line marked `FAULT?` is kept for Step 4, where the owner judges the group that
matched it. A group of statements the analyzer reported for a no-candidate sample group, such as S14,
is still there, unchanged (Step 1).

- [ ] **Step 3: Say why S9 and S41 are missed**

```bash
G=$(git rev-parse --path-format=absolute --git-common-dir)
S=$G/yak-reports/2026-11-25-duplication-templates-and-expressions/sample
C=$G/yak-reports/2026-11-23-duplication-findings/cmp
B=$(cygpath -m "$TEMP")/yak-cmp-6/bin/yak-analyzer-$(git rev-parse --short HEAD).exe
sample() { node scripts/duplication-sample.mjs --report "$S" --comparison "$C" "$@"; }
sample run "$B" names names
sample run "$B" probe probe
sample found names S9 S41
sample found probe S9 S41
```

Expected: each run's lines end in 0. For each of S9 and S41, the judged list says whether `names`
loosened finds it, whether the probe set's lower minimums find it, and so the cause: a minimum, `names`
not loosened by the chosen defaults, or another cause read from its code (SAMPLE-2a). Nothing is changed
for either.

- [ ] **Step 4: Judge every group added, and take the owner's sample**

Write the evidence, in chunks of at most 25 groups, and give each chunk to a fresh reader with the
owner's rule from the spec's Intent: a finding points at the piece that would be written once if
extracted, and where only the shape is shared and the content differs, it is no copy. Each reader writes
one line per group to `judge/answers-<n>.jsonl`. Then take the answers and pick the owner's sample.

```bash
G=$(git rev-parse --path-format=absolute --git-common-dir)
S=$G/yak-reports/2026-11-25-duplication-templates-and-expressions/sample
C=$G/yak-reports/2026-11-23-duplication-findings/cmp
sample() { node scripts/duplication-sample.mjs --report "$S" --comparison "$C" "$@"; }
N=$(node -e "console.log(Math.max(1, Math.ceil(require(process.argv[1]).length / 25)))" "$S/added.json")
sample evidence "$N"
sample take "$S"/judge/answers-*.jsonl
sample pick
```

Expected: `take` prints every group added as judged; `pick` writes `sample-pieces.md` with at least ten
groups per repository, or all where fewer. The owner answers each, and judges each group that matched a
`FAULT?` line of Step 2; the answers go into `judgments.json` as `owner`, with the owner's words. Where
the owner disagrees, the session's other judgments of that shape are read again (decision 5).

- [ ] **Step 5: Fix or leave each fault**

For each fault (decision 6), write a fixture of its shape in `tests/pieces.rs` that fails, then the
fix, each as an amendment with a ruling; or write it in the judged list as left, with the owner's reason.
Where any fix was made, build the after binary again, and run Task 2's Step 3 after run and this task's
Steps 1 and 2 again.

```bash
cargo test --release --locked
```

Expected: each fix's fixture failed before its code and passes after, and every test passes; or no
fault was found, and nothing was changed.

### Task 4: What the change costs

**Implements:** SAMPLE-4

**Check:** the owner reads, in the judged list, `audit --base`'s median time and peak working set on the
root with the most files with each binary, each run's figures, and the number of groups of statements, of
properties and of JSX children found there before any is chosen.

**Files:**
- None in this repository: the measuring build of decision 7 is a scratch worktree, deleted after.

**Interfaces:**
- Consumes: Task 2's binaries and the starting set's hand-off files.
- Produces: `times.txt` and `found.txt` in the report folder.

- [ ] **Step 1: Count the groups found before choosing**

```bash
W=$(cygpath -u "$TEMP")/yak-cmp-6
G=$(git rev-parse --path-format=absolute --git-common-dir)
S=$G/yak-reports/2026-11-25-duplication-templates-and-expressions/sample
git worktree add --detach "$W/count" HEAD
node - "$W/count/src/duplication.rs" <<'JS'
const { readFileSync, writeFileSync } = require('node:fs');
const path = process.argv[2];
const text = readFileSync(path, 'utf8');
const old = `        text.repeats()
            .into_iter()
            .filter_map(|(length, at)| text.group(length, at, settings, minimum))
            .collect()
    };`;
const counted = `        let groups: Vec<Group> = text
            .repeats()
            .into_iter()
            .filter_map(|(length, at)| text.group(length, at, settings, minimum))
            .collect();
        eprintln!("found {kind:?} {}", groups.len());
        groups
    };`;
if (text.split(old).length !== 2) throw new Error('the grouping is not where it was');
writeFileSync(path, text.replace(old, counted));
JS
(cd "$W/count" && CARGO_TARGET_DIR="$W/count-target" cargo build --release --locked)
(cd "$W/analyzer/yakshaver" && "$W/count-target/release/yak-analyzer.exe" duplication --hand-off "$S/hand-off/start/yakshaver.json" --all 2>&1 >/dev/null | grep '^found' | tee "$S/found.txt")
git worktree remove --force "$W/count"
```

Expected: three lines, `found Statements <n>`, `found Properties <n>` and `found Children <n>`, in
`found.txt`; the scratch worktree is removed, and nothing in this checkout changed.

- [ ] **Step 2: Measure `audit --base`**

```powershell
$G = git rev-parse --path-format=absolute --git-common-dir
$S = "$G/yak-reports/2026-11-25-duplication-templates-and-expressions/sample"
$W = Join-Path $env:TEMP 'yak-cmp-6'
$head = git rev-parse --short HEAD
$hand = "$S/hand-off/start/yakshaver.json"
Push-Location (Join-Path $W 'analyzer/yakshaver')
$base = git rev-parse 'HEAD^1'
Set-Content "$S/times.txt" "audit --base $base on the root with the most files; five warm runs after one warm-up"
foreach ($bin in 'yak-analyzer-main-eea7a92.exe', "yak-analyzer-$head.exe") {
  $exe = Join-Path $W "bin/$bin"
  & $exe audit --hand-off $hand --base $base > "$S/runs/time-$bin.sarif" 2> "$S/runs/time-$bin.err"
  $ms = @(); $mb = @()
  foreach ($i in 1..5) {
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $run = Start-Process -FilePath $exe -ArgumentList 'audit', '--hand-off', $hand, '--base', $base -NoNewWindow -PassThru `
      -RedirectStandardOutput "$S/runs/time.out" -RedirectStandardError "$S/runs/time.err"
    $peak = 0
    while (-not $run.HasExited) { $run.Refresh(); $peak = [Math]::Max($peak, $run.PeakWorkingSet64); Start-Sleep -Milliseconds 20 }
    $watch.Stop()
    $ms += [int]$watch.ElapsedMilliseconds; $mb += [int]($peak / 1MB)
  }
  $msMedian = ($ms | Sort-Object)[2]; $mbMedian = ($mb | Sort-Object)[2]
  Add-Content "$S/times.txt" "$bin times $($ms -join ' ') median $msMedian ms; peak $($mb -join ' ') median $mbMedian MB"
}
Pop-Location
Get-Content "$S/times.txt"
```

Expected: both warm-ups exit 0 with each `.err` empty or holding only notices, and `times.txt` holds a
line per binary with five times, five peaks and the median of each. No bar is set.

### Task 5: The judged list

**Implements:** SAMPLE-5

**Check:** the owner reads the report folder's `judged.md` before the item closes: the commits and
binaries, the pinned roots and the settings, per root the counts before and after, each judgment (in
`judged-groups.md` beside it), the owner's sample with the owner's answers, SAMPLE-2's outcome for each
sample group it names, why S9 and S41 are missed, the count of groups beside a group of statements, the
measurements, each fix with its fixture, each fault left with the owner's reason, and DEBT-1's filing.

**Files:**
- None in this repository.

**Interfaces:**
- Consumes: everything Tasks 2 to 4 and 6 wrote in the report folder.
- Produces: `judged.md` and `judged-groups.md`, and the outcome on the record (decision 9).

- [ ] **Step 1: Write the judged list**

Write `judged.md` with a short section saying where it stands first, then one section per requirement,
SAMPLE-1 to SAMPLE-4 and DEBT-1, each from the files that hold its evidence, and `judged-groups.md` with
every group added, its copies, its judgment and its reason, the owner's where there is one.

Expected: every part SAMPLE-5 names is in `judged.md`, and every group in `added.json` is in
`judged-groups.md`.

- [ ] **Step 2: Record the outcome**

```bash
yak work ruling --task 1 --decision "<the counts per repository, S4's outcome, the faults and how each was settled, and the measurements>" --why "The sample run's outcome, which a live-check task cannot record as done" --cost "The owner reads the judged list at validation, so a wrong count is caught there"
```

Expected: the ruling is on the record, holding the figures from `judged.md`, and the owner reads the
judged list at validation.

### Task 6: What is owed to yakshaver

**Implements:** DEBT-1

**Check:** the owner reads, in the yakshaver work item `2026-11-18-analyzer-design-spec-stage-2-amendments`
(or its successor where it has closed), DEBT-1's two entries filed on its record; or, in the judged list,
each entry written as still owed there.

**Files:**
- None in this repository: each entry is filed on the yakshaver item's record.

**Interfaces:**
- Consumes: the spec's PIECE-1, EXACT-1, TELL-2 and TELL-6.
- Produces: DEBT-1's two entries on the yakshaver item's record.

- [ ] **Step 1: Read the item's state**

```bash
yak work show --item default:work/dabay6/yakshaver/2026-11-18-analyzer-design-spec-stage-2-amendments
```

Expected: the item's state. On 2026-12-01 it is `idea`, holding the duplication spec's OWED-1 entries as
brainstorm findings; where it has closed, its successor is found on its record, or the entries go to the
judged list as still owed.

- [ ] **Step 2: File each entry**

```bash
I=default:work/dabay6/yakshaver/2026-11-18-analyzer-design-spec-stage-2-amendments
yak work brainstorm-note --item "$I" --entry finding --text "From yak-analyzer's 2026-11-25-duplication-templates-and-expressions (DEBT-1; its spec docs/specs/2026-11-29-duplication-inside-statements-design.md): **FIND-9, a copy can be a run of pieces.** Beyond the duplication spec's OWED-1 entry 1, amend design FIND-9: a copy can also be a run of pieces of an item list, one or more properties of one object literal or children of one JSX element or fragment, next to each other (PIECE-1). Runs of pieces are compared exactly, with nothing loosened whatever duplicationIgnore says; duplicationIgnore loosens runs of statements only (EXACT-1). The minimums, the copies and the accepted list apply to pieces as to statements."
yak work brainstorm-note --item "$I" --entry finding --text "From yak-analyzer's 2026-11-25-duplication-templates-and-expressions (DEBT-1; its spec docs/specs/2026-11-29-duplication-inside-statements-design.md): **The engine, groups of pieces.** A duplication result can now be a group of pieces. properties.duplication gains kind, one of statements, properties or children, on every group, and length, the number of statements or pieces in each copy of the run (TELL-2). kind is an open set of words, which a later item may add to: a reader that meets a word it doesn't know treats the group as any other duplication group. The interface version stays 1 (TELL-6)."
```

Expected: each command adds a finding to the item's record; where the item has closed, each entry is
written in the judged list as still owed, with where it should go.

- [ ] **Step 3: Record what was filed**

```bash
yak work ruling --task 1 --decision "DEBT-1's two entries, FIND-9's amendment for runs of pieces and the engine's kind and length, filed as findings on <the item filed on>" --why "DEBT-1 makes the item's close wait for them" --cost "An entry not filed is caught when the owner reads the yakshaver item's record at validation"
```

Expected: the ruling is on the record, naming each entry and where it was filed.
