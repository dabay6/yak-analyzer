import cspell from 'commitlint-plugin-cspell';

import local from './plugin.mjs';

/** The commit types: Conventional Commits' own, and `wip` and `deps`. */
const TYPES = [
  'feat',
  'fix',
  'docs',
  'style',
  'refactor',
  'perf',
  'test',
  'chore',
  'ci',
  'build',
  'revert',
  'wip',
  'deps',
];

/** The sign-off GitHub writes on every commit Dependabot makes, whose body no one can change. */
const DEPENDABOT = /^Signed-off-by: dependabot\[bot\] <support@github\.com>$/mu;

/**
 * The commit config: Conventional Commits with the owner's rules, spell-checked, for any repository
 * that installs commitlint, its conventional config, commitlint-plugin-cspell and cspell.
 */
const config = {
  extends: ['@commitlint/config-conventional'],
  // commitlint keeps one plugin object, so the spell check's rules and the config's own go in together.
  plugins: [{ rules: { ...cspell.rules, ...local.rules } }],
  ignores: [(message) => DEPENDABOT.test(message)],
  rules: {
    'body-line-length': [2, 'always', [4, 80]],
    'cspell/body': [2, 'always'],
    'cspell/footer': [2, 'always'],
    'cspell/header': [2, 'always'],
    'cspell/scope': [2, 'always'],
    'cspell/subject': [2, 'always'],
    'cspell/type': [2, 'always'],
    'header-max-length': [0, 'always', 100],
    'scope-case': [2, 'always', 'kebab-case'],
    'subject-case': [2, 'never', ['pascal-case', 'upper-case']],
    'subject-full-stop': [2, 'never', '.'],
    'subject-max-length': [2, 'always', 72],
    'subject-min-length': [2, 'always', 4],
    'type-enum': [2, 'always', TYPES],
  },
};

export default config;
