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
 * @property {string} kind - `statements`, `properties`, `children`, `rules` or `markup`; `statements` from a binary
 *   that names none.
 * @property {number | null} length - The number of statements or pieces in each copy; none from such a binary.
 * @property {number} tokens - Its size in tokens.
 * @property {number} lines - Its size in lines.
 * @property {string} fingerprint - Its fingerprint.
 * @property {Copy[]} copies - Its copies.
 */

/**
 * What two runs' groups say: the groups of statements removed or changed and those added, each by its identity,
 * the groups of pieces added and those removed or changed, and how many groups of pieces match a group of
 * statements. Every group that is not of statements is one of pieces here, of markup and of rules too.
 *
 * @typedef {object} Comparison
 * @property {string[]} removed - The identity of each group of statements before that is not there after.
 * @property {string[]} added - The identity of each group of statements after that was not there before.
 * @property {number} statements - How many groups of statements there are after.
 * @property {Group[]} pieces - The groups of pieces after that were not there before.
 * @property {string[]} gone - The identity of each group of pieces before that is not there after.
 * @property {number} beside - How many groups of pieces after match a group of statements (spec NEST-3's risk).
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
  const was = new Set(
    before
      .filter((group) => {
        return group.kind === 'statements';
      })
      .map(identity)
  );
  const now = new Set(statements.map(identity));
  const piecesBefore = new Set(
    before
      .filter((group) => {
        return group.kind !== 'statements';
      })
      .map(identity)
  );
  const piecesNow = new Set(pieces.map(identity));

  return {
    added: [...now].filter((id) => {
      return !was.has(id);
    }),
    beside: pieces.filter((piece) => {
      return statements.some((group) => {
        return matches(piece, group);
      });
    }).length,
    gone: [...piecesBefore].filter((id) => {
      return !piecesNow.has(id);
    }),
    pieces: pieces.filter((piece) => {
      return !piecesBefore.has(identity(piece));
    }),
    removed: [...was].filter((id) => {
      return !now.has(id);
    }),
    statements: statements.length,
  };
};

/**
 * The judged keys that name another group in a new list of the groups added than in the list they were judged on,
 * or none, since a key is a group's place in its list and a run again can move it.
 *
 * @param {(Group & { key: string })[]} previous - The list the judgments were made on.
 * @param {(Group & { key: string })[]} next - The new list.
 * @param {Record<string, unknown>} judged - The judgments, by key.
 * @returns {string[]} The keys whose group is not the same in both lists.
 */
export const moved = (previous, next, judged) => {
  /**
   * Each group's identity, by its key.
   *
   * @param {(Group & { key: string })[]} list - The groups.
   * @returns {Map<string, string>} Their identities.
   */
  const byKey = (list) => {
    return new Map(
      list.map((group) => {
        return [group.key, identity(group)];
      })
    );
  };
  const was = byKey(previous);
  const now = byKey(next);

  return Object.keys(judged).filter((key) => {
    return was.get(key) === undefined || was.get(key) !== now.get(key);
  });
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
