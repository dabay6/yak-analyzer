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
 *   diff [<before> <after>]   compare each root's groups: groups of statements removed, changed or added, groups
 *                             of pieces removed or changed, and the groups of every other kind added, counted by
 *                             kind (`diff.json`, and `added.json` for the repository roots); it refuses when a
 *                             judged key would name another group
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

import {
  asCopies,
  compare,
  groupsOf,
  isScript,
  judgment,
  matches,
  moved,
  pick,
  sampled,
  seeded,
} from './lib/sample.mjs';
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
     * How many groups of pieces of a kind were added.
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
      markup: count('markup'),
      'pieces removed or changed': compared.gone,
      properties: count('properties'),
      'removed or changed': compared.removed,
      rules: count('rules'),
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
      'pieces removed or changed': compared.gone.length,
      'removed or changed': compared.removed.length,
    };

    console.log(name, JSON.stringify(counts));
  }

  const shifted = moved(load(join(REPORT, 'added.json'), []), added, load(join(REPORT, 'judgments.json'), {}));

  if (shifted.length > 0) {
    fail(`judgments.json judges groups that are other groups in this run: ${shifted.join(' ')}`);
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
    const chunks = Number(rest[0]);

    if (!Number.isInteger(chunks) || chunks < 1) {
      fail(`evidence needs a count of chunks that is a whole number above 0, not ${rest[0]}`);
    }

    evidence(chunks);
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
