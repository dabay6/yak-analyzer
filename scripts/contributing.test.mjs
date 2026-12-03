import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { ROOT } from './lib/run.mjs';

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
    '`yak-analyzer duplication --hand-off <file> --all`',
    'not part of the interface\nversion',
    '## Fixtures',
    '`tests/support/project.rs`',
    'cargo test --release --locked --test resolve',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
  }
});

test('the guide says what interface version 1 covers, and that a change that breaks it raises the number (comparison spec FREEZE-1; complexity spec VER-1; duplication spec VERS-1)', () => {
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
    'the form of a run that a group\'s fingerprint is made from, which is part',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
  }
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

test("the gates it names run the scripts' tests as well as the launcher's (spec GATE-2)", () => {
  assert.ok(guide.includes('node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"'));
});

test('the gates build and test the readers before the Rust tests, and the toolchain names the .NET SDK (yak-graph spec AMD-2)', () => {
  const text = guide.replaceAll('\r\n', '\n');
  const readers = text.indexOf('dotnet test --solution readers/Readers.slnx\n');

  assert.ok(text.includes('- The .NET 10 SDK or later, for the C# and SQL readers in `readers/`.'));
  assert.ok(readers > 0);
  assert.ok(readers < text.indexOf('cargo test --release --locked\n'));
});
