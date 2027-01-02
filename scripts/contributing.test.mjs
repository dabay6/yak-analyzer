import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { PLATFORMS_LIMIT } from './lib/published.mjs';
import { ROOT } from './lib/run.mjs';
import { ENTRY as NOT_TAKEN } from './lib/taken.mjs';
import { ENTRY } from './lib/untagged.mjs';

/** The contributing guide's text. */
const guide = readFileSync(join(ROOT, 'CONTRIBUTING.md'), 'utf8');

test('the guide says how a release is made, and what to do when one fails (spec PUB-12, PUB-14)', () => {
  for (const said of [
    '## Releasing',
    '### When a release fails',
    'docs.npmjs.com/trusted-publishers',
    'the environment `npm`',
    'the workflow file\n   `ci.yml`',
    '`NPM_TOKEN`',
    '"Bypass 2FA"',
    'refuse tokens',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
  }
});

test("the guide says the files come from the pull request's run, and what to do when they cannot be taken or an approval is forgotten (pull request's build spec DOC-1)", () => {
  const text = guide.replace(/\s+/gu, ' ');
  const fails = text.indexOf('### When a release fails');

  assert.ok(text.includes("takes the files the pull request's run built and tested"));
  assert.ok(text.includes('nothing is built again'));
  assert.ok(text.indexOf(`- **${NOT_TAKEN}.**`) > fails);
  assert.ok(text.indexOf('- **An approval was forgotten.**') > fails);
  assert.ok(!text.includes("A target's job fails after the merge"));

  for (const said of [
    'When it says GitHub did not answer, run the job again',
    "run every job of the pull request's run again, not only the failed ones",
    '30 days after the run first started',
    'edit the GitHub release to say the version was not published to npm',
    "only by that reader's own next version",
    'A reminder shows when a Claude Code session is started or resumed here',
  ]) {
    assert.ok(text.includes(said), said);
  }
});

test('the guide names the token setting a first release needs, and says the check waits for npmjs.com (spec LAG-6, LAG-7)', () => {
  const text = guide.replaceAll('\r\n', '\n');

  assert.equal(text.split('"Read and write (publish and stage)"').length - 1, 2);
  assert.ok(!text.includes('write to `@dabay6`'));

  for (const said of [
    'not "Read and write (stage only)"',
    'refused by npm as already published',
    '- **A `Published` job runs long.**',
    'The check waits up to 15 minutes for npmjs.com',
    'its time limit of 40 minutes',
  ]) {
    assert.ok(text.includes(said), said);
  }
});

test('the guide names the commands, and says how a fixture is written and run (spec DOC-1, OUT-2)', () => {
  for (const said of [
    '## The commands',
    '`yak-analyzer interface`',
    '`yak-analyzer graph --hand-off <file>`',
    'entry points with what made each one',
    '`yak-analyzer audit` reads the project as `graph` does',
    'seven\n  kinds, the five dead-code kinds, complexity and duplication',
    '--hand-off <file> --base <commit>`',
    '`yak-analyzer complexity` reads the project as `audit` does',
    '`yak-analyzer complexity --hand-off <file> --all`',
    '`yak-analyzer duplication` reads the project as `audit` does',
    'each group of copies with its kind, its size, its copies',
    '`yak-analyzer duplication --hand-off <file> --all`',
    '`yak-analyzer entry-points` reads only what the entry points need, parsing no script',
    '`yak-analyzer serve` starts an MCP server over standard input and output',
    '`--start-line <line>`, `--end-line <line>`',
    '`--rule <rule>` the findings of that rule',
    'not part of the interface\nversion',
    '## Fixtures',
    '`tests/common/project.rs`',
    'cargo test --release --locked --test resolve',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
  }
});

test('the guide says where npm states the interface version, and that the field stays there (swap needs spec META-3)', () => {
  for (const said of [
    '`yakAnalyzer.interfaceVersion` in its\n`package.json`',
    '`npm view @dabay6/yak-analyzer@<version> yakAnalyzer.interfaceVersion`',
    'The field keeps its name and place in every later interface\nversion',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
  }
});

test('the guide says what interface version 1 covers, and that a change that breaks it raises the number (comparison spec FREEZE-1; complexity spec VER-1; duplication spec VERS-1; Vue templates and CSS spec TELL-6)', () => {
  for (const said of [
    'Interface version 1 covers',
    '`entries`, `data`, `generated`, `internal`',
    '`configEntries`, `scriptCommands` and `commandFiles`',
    '`unused-file`, `unused-export`, `unused-type`, `unresolved-import`,\n`circular-dependency` and `complexity`',
    '`yakAnalyzer/v1`',
    'A change that breaks any of them\nraises the interface version',
    'A change that only adds, such as a new rule name, does not raise it.',
    'a draft until the swap',
    'its property bag, `complexity`',
    '`cyclomaticLimit`, `cognitiveLimit` and `over`',
    'Duplication adds to interface version 1 and breaks nothing in it',
    'the rule name `duplication`',
    '`duplicationMinimumLines`, `duplicationCopies`, `duplicationIgnore`, `duplicationTestCallees` and',
    'a `duplication` finding\'s property bag, `duplication`',
    'each copy\'s `path`, `startLine` and `endLine`',
    '`kind`, `length` and `copies`',
    'A copy is a run of statements, a run of pieces',
    'a run of markup in a Vue component\'s template, or a run of CSS rules,',
    'in a stylesheet or a Vue component\'s plain-CSS style block, and `kind` says which: `statements`,',
    '`properties`, `children`, `markup` or `rules`, a set a later release may add words to',
    'counts the statements, pieces, markup items or rules in each copy.',
    '`duplicationIgnore` loosens runs of statements only.',
    'the form of a run that a group\'s fingerprint is made from, which is part',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
  }
});

test('the guide says what the MCP server and its explain tools add to interface version 1, and that their documents are outside it (MCP server spec VER-1 to VER-3)', () => {
  const text = guide.replace(/\s+/gu, ' ');

  for (const said of [
    'The MCP server adds to interface version 1 and breaks nothing in it',
    '`audit`, `complexity`, `duplicates`, `entry_points`, `explain_export`, `explain_file` and `import_path`',
    '`complexity`, `duplication`, `entry-points`, `explain-export`, `explain-file` and `import-path`',
    '`yak-analyzer explain-export --path <path> --name <name>` reads the project as `audit` does',
    '`yak-analyzer explain-file --path <path>` prints a file\'s place in the import graph',
    '`yak-analyzer import-path --from <path> --to <path>` prints the shortest chain of imports',
    'are not part of the interface version',
    'A field may be added at any time',
  ]) {
    assert.ok(text.includes(said), said);
  }

  assert.ok(!text.includes("draft until the analyzer's stage 5"));
});

test('the guide says what the server\'s `explain` tool takes and answers, and that it is a draft (several questions spec DOC-1, DOC-2)', () => {
  const text = guide.replace(/\s+/gu, ' ');

  for (const said of [
    '`explain_file`, `import_path` and `explain`. Each tool but `explain` answers its command\'s document',
    '`explain` has no command: it takes 1 to 20 `questions` about one checkout',
    'answers them all from one reading, in the order asked',
    'or an `error` of its own',
    'The server\'s eighth tool, `explain`, is a draft, outside interface version 1',
    'the fields of a question and the values of `ask` may change in any release, whose notes say so',
    'once the calls agents make after the swap have been counted',
  ]) {
    assert.ok(text.includes(said), said);
  }
});

test('the guide says each package has a release pull request of its own, released and approved on its own (untagged spec DOCS-1)', () => {
  const text = guide.replace(/\s+/gu, ' ');

  for (const said of [
    'one release pull request open for each package',
    'each release waits for its own approval',
    'its own notes, its own release pull request, and its own tag',
  ]) {
    assert.ok(text.includes(said), said);
  }
});

test('the guide says how to fix a merged release pull request left untagged, under the title the check names (untagged spec DOCS-2, CATCH-7)', () => {
  const text = guide.replace(/\s+/gu, ' ');
  const entry = text.indexOf(`- **${ENTRY}.**`);

  assert.ok(entry > text.indexOf('### When a release fails'));

  for (const said of [
    '"No merged release pull request left untagged"',
    'run it again',
    'gh release create <tag> --target <merge commit> --title <title> --notes-file <file>',
    '`yak-reader-csharp: v0.2.0`',
    'gh pr edit <number> --remove-label "autorelease: pending" --add-label "autorelease: tagged"',
    "Run every job of the merge commit's CI run again",
  ]) {
    assert.ok(text.slice(entry).includes(said), said);
  }
});

test("the guide says how a reader is released on its own, and how its first release is made (yak-graph spec VERS-2)", () => {
  const text = guide.replaceAll('\r\n', '\n');

  for (const said of [
    '### The readers\' releases',
    '`@dabay6/yak-reader-csharp` and `@dabay6/yak-reader-sql`',
    '`dotnet <package>/reader/<assembly>.dll`',
    '`yak-reader-csharp-v0.1.0`',
    'The analyzer\'s release leaves out\n`readers/` and `npm/readers/`',
    'touches the reader\'s folder too',
    'before npm stops publishing with tokens in January 2027',
  ]) {
    assert.ok(text.includes(said), said);
  }

  assert.ok(text.indexOf('### The readers\' releases') < text.indexOf('### When a release fails'));
});

test('the guide says how lints, formatting and blame work (lints spec DOC-1, DOC-2, LINT-5)', () => {
  for (const said of [
    "turns on clippy's pedantic group",
    '`#[expect(clippy::<lint>, reason = "<why>")]`',
    'never with an `allow` for the whole crate',
    'fixes them in that same pull request',
    'git config blame.ignoreRevsFile .git-blame-ignore-revs',
    '`git rebase -X theirs F --exec "cargo fmt && git commit -a --amend --no-edit --allow-empty"`',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
  }
});

test('the guide names the lints set on their own, and what to write instead of unwrap (lint settings spec DOC-1)', () => {
  for (const said of [
    "the compiler's `unsafe_code`, at `deny`",
    "clippy's `unwrap_used` and\n`undocumented_unsafe_blocks`, at `warn`",
    '`clippy.toml` lets test code call `unwrap()`',
    '`expect()` with a message that says why the value is always there',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
  }
});

test('the guide says a new Rust test file needs no entry in Cargo.toml (lint settings spec DOC-2)', () => {
  const text = guide.replaceAll('\r\n', '\n');

  assert.ok(text.includes('Cargo finds each `tests/<name>.rs` by itself'));
  assert.ok(text.includes('has no second dot'));
  assert.ok(!text.includes('`[[test]]`'));
});

test('the guide says how commits are checked, and how a refused one is fixed (commits spec DOC-1, DOC-2; commit-config spec GUIDE-2, GUIDE-3)', () => {
  for (const said of [
    'They need no\n  package beyond Node itself.',
    'for the commit check\n  and the spelling check only',
    '`npm ci` once in each checkout and each new worktree',
    'a fresh clone checks no\n  commit, and a new worktree refuses every one',
    'before the move to version 2, which otherwise checks no commit',
    "`yak project carry-add '!/node_modules/'`",
    '## Commits and pull requests',
    'in the imperative',
    'https://github.com/dabay6/commit-config#a-commit-message',
    'The `pre-commit` hook checks the spelling of the files in each commit.',
    '`npx --no-install dabay6-commit-config check --from origin/main --to HEAD`',
    'https://github.com/dabay6/commit-config#fixing-a-refused-message',
    'is under [Spelling](#spelling)',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
  }
});

test('the guide names the spelling gate, the last and the only one that needs npm ci, and says how a refused word is settled (commit-config spec GUIDE-1, GUIDE-3, GUIDE-4)', () => {
  const text = guide.replace(/\s+/gu, ' ');

  for (const said of [
    '"scripts/**/*.test.mjs" npx --no-install dabay6-commit-config check ```',
    'The last needs the npm packages, so run `npm ci` first; the others need none.',
    'CI runs the first six on all five targets',
    '`npx --no-install dabay6-commit-config check` once, on Linux, in the `Commit messages` job',
    'checks the spelling of every file git tracks',
    'A new file is checked only once `git add` has added it.',
    'has no `britishWords` of its own outside the exceptions',
    'goes in `words`, on a line of its own, in alphabetical order',
    'in the exception for `docs/plans` and `docs/specs`',
    'a `cspell:ignore` comment near the top of that file',
    'yak refuses an edit to any file that is not Markdown',
    'also needs `npx --no-install dabay6-commit-config setup`',
    'Check a new spec or plan before asking for its approval.',
    'in an ordinary commit that changes nothing else in it: to correct the spelling alone',
    'to take out the name of a private repository, which a description replaces',
    "needs the owner's correction instead, which `yak work correct` asks for",
    "The update's own pull request settles it.",
  ]) {
    assert.ok(text.includes(said), said);
  }
});

test("the gates it names run the scripts' tests as well as the launcher's (spec GATE-2)", () => {
  assert.ok(guide.includes('node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"'));
});

test('the gates build and test the readers before the Rust tests, and the toolchain names the .NET SDK (yak-graph spec AMD-2)', () => {
  const text = guide.replaceAll('\r\n', '\n');
  const readers = text.indexOf('dotnet test --solution readers/dotnet/Readers.slnx\n');

  assert.ok(text.includes('- The .NET 10 SDK or later, for the C# and SQL readers in `readers/dotnet/`.'));
  assert.ok(readers > 0);
  assert.ok(readers < text.indexOf('cargo test --release --locked\n'));
});

test('the gates and the toolchain name the Python reader and its tests, which run before the Rust tests (yak-graph Python spec DOC-1)', () => {
  const text = guide.replaceAll('\r\n', '\n');
  const python = text.indexOf('python -m unittest discover -s readers/python/tests -t readers/python\n');

  assert.ok(text.includes('- Python 3.11 or later, for the Python reader in `readers/python/`'));
  assert.ok(text.includes('`readers/python/` holds the Python reader'));
  assert.ok(text.includes('Seven commands. All seven pass'));
  assert.ok(python > 0);
  assert.ok(python < text.indexOf('cargo test --release --locked\n'));
  assert.ok(text.includes('fails with one\nline naming it and `YAK_TEST_PYTHON`.'));
});

test('the guide says how the Python reader is released and started (yak-graph Python spec REL-1)', () => {
  const text = guide.replaceAll('\r\n', '\n');

  for (const said of [
    '`@dabay6/yak-reader-python`',
    '`yak-reader-python-v0.1.0`',
    '`python -I -S -B -X utf8 <package>/reader/main.py`',
    'or\nwith Python for the Python reader',
  ]) {
    assert.ok(text.includes(said), said);
  }
});

test('the guide names the store commands and what a store adds to interface version 1 (yak-graph spec CMD-1, CMD-2, VERS-1)', () => {
  const text = guide.replaceAll('\r\n', '\n');

  for (const said of [
    '`yak-analyzer impact --hand-off <file> --project <id> --path <path> [--symbol <name>] [--json] [--direct]`',
    '`yak-analyzer links --hand-off <file>` reads the store as `impact` does',
    'the reader protocol versions it speaks, and the\n  kinds of link rule it knows',
    'A store adds to interface version 1 and breaks nothing in it',
    '`httpRoute`, `httpCall`, `dispatch` and `procedure`',
    "`impact`'s JSON document is part of the interface from the release that yak first reads it in",
  ]) {
    assert.ok(text.includes(said), said);
  }
});

test('the rule that the analyzer only reads names the readers it starts, and holds them to it (yak-graph spec AMD-1, AMD-2)', () => {
  const text = guide.replaceAll('\r\n', '\n');

  assert.ok(text.includes('The programs it may start are `git` and the reader\n  programs a store\'s hand-off file names.'));
  assert.ok(text.includes('A reader is held to the same rule'));
  assert.ok(text.includes('fails with one line naming that command; it never skips.'));
});

test('the guide says how long the publishing job waits for the platform packages (spec PUB-16)', () => {
  const text = guide.replace(/\s+/gu, ' ');

  assert.ok(text.includes(`waits up to ${PLATFORMS_LIMIT / 60} minutes for npmjs.com to show all five`));
});
