/** The line `git commit -v` writes above the diff it adds; git strips it and all below it. */
const SCISSORS = '# ------------------------ >8 ------------------------';

/**
 * The lines after a message's header that a person wrote: git's `#` lines, and everything from the
 * scissors line on, left out.
 *
 * @param {string} raw - The whole message, as written.
 * @returns {{ number: number, text: string }[]} Each line, with its number in the message, from 1.
 */
const writtenLines = (raw) => {
  const lines = raw.replaceAll('\r\n', '\n').split('\n');
  const scissors = lines.indexOf(SCISSORS);

  return lines
    .slice(1, scissors === -1 ? undefined : scissors)
    .map((text, index) => ({ number: index + 2, text }))
    .filter(({ text }) => !text.startsWith('#'));
};

/**
 * Whether a written line is not empty and has fewer or more characters than the rule allows.
 *
 * @param {string} text - The line.
 * @param {[number, number]} value - The least and the most characters.
 * @returns {boolean} Whether the line breaks the rule.
 */
const outOfRange = (text, [least, most]) => {
  return text.length > 0 && (text.length < least || text.length > most);
};

/**
 * Every line after the header is empty, or from the least to the most characters long.
 *
 * @param {{ raw?: string }} parsed - The parsed message; its `raw` is the whole message.
 * @param {string} [when] - `always`, or `never` to turn the rule around.
 * @param {[number, number]} [value] - The least and the most characters.
 * @returns {[boolean, string?]} Whether the message passes, and why not.
 */
const bodyLineLength = ({ raw = '' }, when = 'always', value = [4, 80]) => {
  const [least, most] = value;
  const wrong = writtenLines(raw).find(({ text }) => outOfRange(text, value));

  if (when === 'never') {
    return wrong === undefined ? [false, `a body line must be under ${least} or over ${most} characters`] : [true];
  }

  return wrong === undefined
    ? [true]
    : [
        false,
        `body line ${wrong.number} must be from ${least} to ${most} characters, current length is ${wrong.text.length}`,
      ];
};

/** The commit config's own rules, as a commitlint plugin. */
const plugin = {
  rules: {
    'body-line-length': bodyLineLength,
  },
};

export default plugin;
