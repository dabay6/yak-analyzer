// cspell:ignore chekc qwxzt zorbleflux frobnak colour
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';

/** The folder of the commit config. */
const HERE = import.meta.dirname;

/** commitlint's command line, as the repository installs it. */
const CLI = join(HERE, '..', 'node_modules', '@commitlint', 'cli', 'cli.js');

/** The commit config under test. */
const CONFIG = join(HERE, 'index.mjs');

/** A scratch git repository whose cspell settings are the shared ones alone, with no project's words. */
const FOLDER = mkdtempSync(join(tmpdir(), 'commit-config-'));

writeFileSync(join(FOLDER, 'cspell.json'), JSON.stringify({ version: '0.2', import: [join(HERE, 'cspell-settings.json')] }));
spawnSync('git', ['init', '--quiet'], { cwd: FOLDER });

after(() => rmSync(FOLDER, { recursive: true, force: true }));

/**
 * Runs commitlint on a message as the hook does, from the message file git writes.
 *
 * @param {string} message - The message, as written.
 * @returns {{ passed: boolean, output: string }} Whether it passed, and what commitlint printed.
 */
const lint = (message) => {
  const file = join(FOLDER, 'COMMIT_EDITMSG');

  writeFileSync(file, message);

  const ran = spawnSync(process.execPath, [CLI, '--config', CONFIG, '--edit', file], { cwd: FOLDER, encoding: 'utf8' });

  return { passed: ran.status === 0, output: `${ran.stdout}${ran.stderr}` };
};

/**
 * Asserts a message passes.
 *
 * @param {string} message - The message.
 */
const passes = (message) => {
  const { passed, output } = lint(message);

  assert.ok(passed, output);
};

/**
 * Asserts a message is refused by one rule, named in brackets as commitlint prints it.
 *
 * @param {string} message - The message.
 * @param {string} rule - The rule's name.
 * @returns {string} What commitlint printed.
 */
const refused = (message, rule) => {
  const { passed, output } = lint(message);

  assert.ok(!passed, `${message} passed`);
  assert.ok(output.includes(`[${rule}]`), output);

  return output;
};

/** A subject of exactly 72 characters, of real words. */
const SUBJECT_72 = `${'checks '.repeat(10)}it`;

/** A body line of exactly 80 characters, of real words. */
const LINE_80 = `${'words '.repeat(12)}and some`;

test('a plain conventional message passes (commits spec RULE-1)', () => {
  passes('fix: add the missing check\n');
  passes('feat(reader): read the new files\n\nRead them as the others are read.\n');
});

test('the type is one of the thirteen, wip and deps among them (RULE-2)', () => {
  refused('feature: add the missing check\n', 'type-enum');
  passes('wip: park the work for now\n');
  passes('deps: move the parser pins\n');
  passes('revert: undo the last change\n');
});

test('the scope is in kebab-case (RULE-3)', () => {
  passes('fix(some-scope): add the missing check\n');
  refused('fix(SomeScope): add the missing check\n', 'scope-case');
});

test('the subject is from 4 to 72 characters after the type and scope, however long the scope (RULE-4)', () => {
  assert.equal(SUBJECT_72.length, 72);
  passes(`fix: ${SUBJECT_72}\n`);
  passes(`fix(a-scope-long-enough-to-push-the-header-past-a-hundred): ${SUBJECT_72}\n`);
  refused(`fix: ${SUBJECT_72}s\n`, 'subject-max-length');
  refused('fix: add\n', 'subject-min-length');
});

test('the subject may be in sentence case, but not PascalCase or upper case, and ends in no period or space (RULE-5)', () => {
  passes('fix: Add the missing check\n');
  refused('fix: ADD THE MISSING CHECK\n', 'subject-case');
  refused('fix: AddTheMissingCheck\n', 'subject-case');
  refused('fix: add the missing check.\n', 'subject-full-stop');
  refused('fix: add the missing check \n', 'header-trim');
});

test("every body line is empty or from 4 to 80 characters, git's comment lines and the scissors left out (RULE-6)", () => {
  assert.equal(LINE_80.length, 80);
  passes(`fix: add the missing check\n\n${LINE_80}\n`);
  refused(`fix: add the missing check\n\n${LINE_80}.\n`, 'body-line-length');
  refused('fix: add the missing check\n\nok\n', 'body-line-length');
  passes(`fix: add the missing check\n\nThe body.\n# ${LINE_80} and more\n#\n`);
  passes(
    `fix: add the missing check\n\nThe body.\n# ------------------------ >8 ------------------------\n${LINE_80} and more\nok\n`,
  );
});

test('cspell checks every part, but not code, links, paths or hashes (RULE-7, CONF-3)', () => {
  refused('fix: add the chekc\n', 'cspell/subject');
  refused('fix(chekc): add the missing check\n', 'cspell/scope');
  refused('fix: add the missing check\n\nThe chekc is added.\n', 'cspell/body');
  refused('fix: fix the colour of the line\n', 'cspell/subject');
  passes('fix: read `qwxzt` before the rest\n');
  passes('fix: read the qwxzt/frobnak file first\n');
  passes('fix: add the missing check\n\nSee https://example.com/qwxzt/frobnak for why.\n');
  passes('fix: restore what 0a1b2c3d changed\n');
});

test("cspell reads no comment line and nothing below the scissors (RULE-7)", () => {
  passes('fix: add the missing check\n\n# zorbleflux frobnak\n');
  passes('fix: add the missing check\n\n# ------------------------ >8 ------------------------\nzorbleflux frobnak\n');
});

test("merge commits and Dependabot's commits are not checked (RULE-8)", () => {
  passes('Merge pull request #12 from someone/some-branch\n\nAdd the check\n');
  passes("Merge remote-tracking branch 'origin/main' into some-branch\n");

  const dependabot = [
    'chore(deps): bump frobnak from 1.2.3 to 1.2.4',
    '',
    'Bumps [frobnak](https://example.com/someone/frobnak) from 1.2.3 to 1.2.4, a line well over eighty characters.',
    '---',
    'updated-dependencies:',
    '- dependency-name: frobnak',
    '...',
    '',
    'Signed-off-by: dependabot[bot] <support@github.com>',
    '',
  ].join('\n');

  passes(dependabot);
  assert.equal(lint(dependabot.replace('Signed-off-by: dependabot[bot] <support@github.com>\n', '')).passed, false);
});

test("a refusal names the rule broken and its limit, and the plugin's rule the line and the length found (RULE-9)", () => {
  const long = refused(`fix: ${SUBJECT_72}s\n`, 'subject-max-length');

  assert.ok(long.includes('72'), long);

  const body = refused(`fix: add the missing check\n\nThe body.\n${LINE_80}.\n`, 'body-line-length');

  assert.ok(body.includes('line 4'), body);
  assert.ok(body.includes('from 4 to 80'), body);
  assert.ok(body.includes('81'), body);
});
