//! The `duplication` command, and the groups of copies a reading holds, which `audit` reports too:
//! the settings the declarations give, the runs of statements and the runs of pieces that repeat, the
//! groups they make with their kinds, sizes and fingerprints, the groups a person accepted, the message
//! of a group's finding, and the document the command prints (duplication spec SAME-3, SAME-4, SIZE-1,
//! SIZE-2, TUNE-1 to TUNE-7, DUP-2, DUP-4, QUIET-1 to QUIET-4, SHOW-1 to SHOW-5); each group's copies
//! in unreported files removed (ignoring spec DUPE-1); and how groups of pieces are chosen beside the
//! groups of statements, which they never change (inside statements spec EXACT-2, EXACT-3, BIG-1,
//! BIG-2, NEST-1 to NEST-3, TELL-1 to TELL-4).
//!
//! A copy is a run of statements, a run of pieces of one item list, a run of rules of one CSS rule list,
//! which `styles` reads, or a run of markup of one markup list of a Vue template, which `markup` reads;
//! the groups of rules and of markup are chosen with the groups of pieces. `duplicationIgnore` loosens
//! runs of statements only (inside statements spec EXACT-1; duplication in Vue templates and CSS spec
//! BIG-4, TELL-6).

// cspell:ignore Abouelhoda Kurtz Ohlebusch

#[cfg(test)]
mod tests;

use std::collections::{BTreeSet, HashMap};
use std::hash::{BuildHasherDefault, Hasher};
use std::path::Path;
use std::thread;

use serde_json::{Map, Value, json};

use crate::INTERFACE_VERSION;
use crate::complexity;
use crate::declarations::WORDS;
use crate::files::{self, Kind};
use crate::findings::{self, Rule};
use crate::forms::{DIGEST, Item, List, ListKind};
use crate::hand_off::{HandOff, Stack};
use crate::narrow::Narrow;
use crate::notice::{self, Notice};
use crate::reading::{self, Reading, Start};
use crate::scripts;
use crate::stop::Stop;
use crate::tree::Tree;
use crate::work_tree::WorkTree;

/// The kind of the notice for a run with no `duplicationMinimum` (spec TUNE-1).
const NOT_CHECKED: &str = "duplication-not-checked";

/// The kind of the notice for an accepted group no group matches (spec QUIET-2).
const NOT_FOUND: &str = "accepted-group-not-found";

/// The fewest copies a group needs where no declaration says (spec TUNE-3).
const COPIES: u64 = 2;

/// The list kinds, in the order their groups are chosen: statements, then the four kinds of pieces
/// (inside statements spec NEST-1).
const KINDS: [ListKind; 5] = [
    ListKind::Statements,
    ListKind::Properties,
    ListKind::Children,
    ListKind::Rules,
    ListKind::Markup,
];

/// What the parse needs of the declarations to read a script's statements (spec SAME-2, COPY-3).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lens {
    /// Whether any name matches any other.
    pub names: bool,
    /// Whether any string matches any other.
    pub strings: bool,
    /// Whether any number matches any other.
    pub numbers: bool,
    /// The callee chains of the test callees.
    pub test_callees: BTreeSet<String>,
}

/// An entry of `duplicationAccepted`, with who states it (spec TUNE-6, QUIET-2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Accepted {
    /// The entry: a group's fingerprint, `/`, and its number of copies.
    pub entry: String,
    /// Who states it: `pack` or `project`.
    pub source: &'static str,
}

/// The settings of duplication, one of each for the whole run (spec TUNE-1 to TUNE-7).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// The fewest tokens a group's run holds, from `duplicationMinimum`; none, and nothing is looked
    /// for, where it is not declared.
    pub minimum_tokens: Option<u64>,
    /// The fewest lines, from `duplicationMinimumLines`; none where it is not declared.
    pub minimum_lines: Option<u64>,
    /// The fewest copies, from `duplicationCopies`, 2 where it is not declared.
    pub copies: u64,
    /// What the parse loosens and which calls are test callees.
    pub lens: Lens,
    /// The entries of `duplicationAccepted`, the pack's before the project's.
    pub accepted: Vec<Accepted>,
}

impl Settings {
    /// The settings the hand-off file declares: a number is the project's, else the later stack's; the
    /// project's word list replaces the pack's, and of one source the later stack's wins; the test
    /// callees of one source join across its stacks, and the project's replace the pack's; accepted
    /// groups join (spec TUNE-1 to TUNE-7).
    pub fn of(handed: Option<&HandOff>) -> Self {
        let stacks = handed.map_or(&[][..], |handed| handed.stacks.as_slice());
        let ignore = replaced(stacks, "duplicationIgnore").unwrap_or_default();
        let loosened = |word: &str| ignore.iter().any(|listed| listed == word);
        let test_callees = joined(stacks, "duplicationTestCallees", true)
            .or_else(|| joined(stacks, "duplicationTestCallees", false))
            .unwrap_or_default();

        Self {
            minimum_tokens: complexity::declared(stacks, "duplicationMinimum"),
            minimum_lines: complexity::declared(stacks, "duplicationMinimumLines"),
            copies: complexity::declared(stacks, "duplicationCopies").unwrap_or(COPIES),
            lens: Lens {
                names: loosened("names"),
                strings: loosened("strings"),
                numbers: loosened("numbers"),
                test_callees: test_callees.into_iter().collect(),
            },
            accepted: [(false, "pack"), (true, "project")]
                .into_iter()
                .flat_map(|(project, source)| {
                    joined(stacks, "duplicationAccepted", project)
                        .unwrap_or_default()
                        .into_iter()
                        .map(move |entry| Accepted { entry, source })
                })
                .collect(),
        }
    }

    /// What the parse reads statements through, where duplication is looked for at all (spec TUNE-1).
    pub fn lens(&self) -> Option<&Lens> {
        self.minimum_tokens.map(|_| &self.lens)
    }

    /// The notice for a run with no `duplicationMinimum`, where it has none (spec TUNE-1).
    pub fn notice(&self) -> Option<Notice> {
        self.minimum_tokens.is_none().then(|| {
            Notice::new(
                NOT_CHECKED,
                None,
                "No `duplicationMinimum` is declared, so no duplication is looked for and no duplication \
                 finding is reported."
                    .to_owned(),
            )
        })
    }

    /// The settings as the command prints them (spec SHOW-2).
    fn printed(&self) -> Value {
        json!({
            "accepted": self
                .accepted
                .iter()
                .map(|accepted| accepted.entry.as_str())
                .collect::<Vec<&str>>(),
            "ignore": self.ignored(),
            "minimumCopies": self.copies,
            "minimumLines": self.minimum_lines,
            "minimumTokens": self.minimum_tokens,
            "testCallees": self.lens.test_callees,
        })
    }

    /// The words loosened, in the order `WORDS` gives them.
    fn ignored(&self) -> Vec<&'static str> {
        WORDS
            .into_iter()
            .zip([self.lens.names, self.lens.strings, self.lens.numbers])
            .filter_map(|(word, loosened)| loosened.then_some(word))
            .collect()
    }
}

/// The list the project states for a key in its last stack that states it, else the pack's in its last
/// stack that states it (spec TUNE-4).
fn replaced(stacks: &[Stack], key: &str) -> Option<Vec<String>> {
    let last = |project: bool| {
        stacks
            .iter()
            .rev()
            .find_map(|stack| declarations(stack, project).get(key).and_then(texts))
    };

    last(true).or_else(|| last(false))
}

/// The lists one source states for a key, joined across its stacks in their order; none where none of
/// its stacks states the key (spec TUNE-5, TUNE-6).
fn joined(stacks: &[Stack], key: &str, project: bool) -> Option<Vec<String>> {
    let lists: Vec<Vec<String>> = stacks
        .iter()
        .filter_map(|stack| declarations(stack, project).get(key).and_then(texts))
        .collect();

    (!lists.is_empty()).then(|| lists.concat())
}

/// The pack's or the project's declarations of a stack.
const fn declarations(stack: &Stack, project: bool) -> &Map<String, Value> {
    if project { &stack.project } else { &stack.pack }
}

/// The entries of a list of text, or nothing when the value is not one.
fn texts(value: &Value) -> Option<Vec<String>> {
    value
        .as_array()?
        .iter()
        .map(|entry| entry.as_str().map(str::to_owned))
        .collect()
}

/// One copy of a group: a run of statements or of pieces of one list of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The file, by its path from the root.
    pub path: String,
    /// The line its first statement starts on, counted from one.
    pub start_line: usize,
    /// The line its last statement ends on.
    pub end_line: usize,
    /// Its first byte in the file.
    pub start: u32,
    /// The byte after its last.
    pub end: u32,
    /// Its exact form: the fingerprint its run would have with nothing loosened (spec FRESH-1).
    pub exact: String,
    /// Its tokens (spec SIZE-1).
    pub tokens: u64,
    /// Its lines (spec SIZE-1).
    pub lines: u64,
    /// Where its run is one piece whose value is a function with a body of statements, the first byte
    /// of that body's first statement and the byte after its last (inside statements spec NEST-3).
    pub body: Option<(u32, u32)>,
}

/// One group of copies (spec SAME-1 to SAME-4, SIZE-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// The fingerprint `audit` gives, or would give, its finding (spec DUP-4).
    pub fingerprint: String,
    /// The list its runs come from (inside statements spec TELL-2).
    pub kind: ListKind,
    /// The statements or pieces in each of its runs.
    pub length: usize,
    /// Its tokens: the fewest of any of its copies.
    pub tokens: u64,
    /// Its lines: the fewest of any of its copies.
    pub lines: u64,
    /// Its copies, by path and first line.
    pub copies: Vec<Place>,
    /// Whether a person accepted it (spec QUIET-1).
    pub accepted: bool,
}

/// The groups of copies a reading holds, with what the run says of them (spec QUIET-1, QUIET-2;
/// ignoring spec DUPE-1, COUNT-2).
#[derive(Debug, Default)]
pub struct Grouped {
    /// Every group, each marked accepted or not, sorted by its first copy.
    pub groups: Vec<Group>,
    /// A notice for each entry of `duplicationAccepted` that matches no group.
    pub notices: Vec<Notice>,
    /// Each group the unreported files left with too few copies that nobody accepted, by the files of
    /// the copies it lost there.
    pub left: Vec<Vec<String>>,
}

/// Every group of copies in the reading's own scripts and Vue components, each run as large as it goes,
/// with its copies in unreported files removed and dropped where too few are left, sorted by its first
/// copy and marked accepted where an entry names its fingerprint and its copies before the removal or
/// after, with a notice for each entry no group matches; none where no `duplicationMinimum` is
/// declared. A file declared data or generated, and a type declaration file, holds no copy (spec
/// COPY-4, SAME-3, SAME-4, SIZE-2, QUIET-1, QUIET-2; ignoring spec DUPE-1).
///
/// The groups of statements are chosen as though no piece existed. The groups of pieces are then
/// chosen in turn: made as large as they go and hidden behind one another, their copies in unreported
/// files removed, hidden behind the chosen groups of statements, hidden behind one another again, and
/// marked accepted as a group of statements is (inside statements spec NEST-1 to NEST-3).
pub fn groups(reading: &Reading) -> Grouped {
    let settings = &reading.duplication;
    let Some(minimum) = settings.minimum_tokens else {
        return Grouped::default();
    };
    let files: Vec<(&str, &[List])> = reading
        .files
        .iter()
        .filter(|file| {
            matches!(file.kind, Kind::Script | Kind::Vue | Kind::Style) && !reading.marks.generated.contains(&file.path)
        })
        .filter_map(|file| {
            let lists = if matches!(file.kind, Kind::Style) {
                reading.sheets.lists.get(&file.path)
            } else {
                reading.scripts.read.get(&file.path).map(|read| &read.lists)
            };

            lists.map(|lists| (file.path.as_str(), lists.as_slice()))
        })
        .collect();
    let count = scripts::threads(thread::available_parallelism(), KINDS.len());
    // Statements first, as `KINDS` orders them, then the pieces.
    let mut kinds = each_kind(count, |kind| found(&files, kind, settings, minimum)).into_iter();
    let accepted: BTreeSet<&str> = settings
        .accepted
        .iter()
        .map(|accepted| accepted.entry.as_str())
        .collect();
    let mut unreported = Unreported {
        reading,
        accepted: &accepted,
        entries: BTreeSet::new(),
        left: Vec::new(),
    };

    // A group kept only by its copy in an unreported file can now lie inside a wider one, so the rule
    // runs again (spec SAME-4). Acceptance comes after, so an accepted group still hides the groups
    // inside it (spec QUIET-1).
    let statements: Vec<(Group, String)> = kept(unreported.removed(widest(kinds.next().unwrap_or_default())));
    // The groups of pieces, made as large as they go and hidden behind one another (inside statements
    // spec NEST-1, step 1), lose their copies in unreported files (step 2), are hidden behind the chosen
    // groups of statements (step 3), and behind one another again (step 4).
    let pieces: Vec<(Group, String)> = unreported
        .removed(widest(kinds.flatten().collect()))
        .into_iter()
        .filter(|(group, _)| {
            !statements
                .iter()
                .any(|(chosen, _)| inside(group, chosen) || bodied(group, chosen))
        })
        .collect();
    let pieces = kept(pieces);
    let Unreported { mut entries, left, .. } = unreported;
    let mut groups: Vec<Group> = Vec::new();

    for (mut group, before) in statements.into_iter().chain(pieces) {
        let after = accepting(&group);

        group.accepted = accepted.contains(before.as_str()) || accepted.contains(after.as_str());
        entries.insert(after);
        groups.push(group);
    }

    let mut named = BTreeSet::new();
    let mut notices: Vec<Notice> = settings
        .accepted
        .iter()
        .filter(|accepted| !entries.contains(&accepted.entry))
        .filter(|accepted| named.insert((accepted.entry.as_str(), accepted.source)))
        .map(|accepted| {
            Notice::new(
                NOT_FOUND,
                None,
                format!(
                    "The accepted group `{}` that the {} states matches no group found, so the entry can be \
                     removed.",
                    accepted.entry, accepted.source
                ),
            )
        })
        .collect();

    // A template, style block or stylesheet passed over is named only where duplication is looked for
    // (duplication in Vue templates and CSS spec READ-3, READ-4).
    notices.extend(reading.scripts.blocks.iter().cloned());
    notices.extend(reading.sheets.unread.iter().cloned());

    for group in &mut groups {
        group
            .copies
            .sort_by(|a, b| (&a.path, a.start_line).cmp(&(&b.path, b.start_line)));
    }

    groups.sort_by(|a, b| order(a).cmp(&order(b)));

    Grouped { groups, notices, left }
}

/// The groups each list kind's runs make, as large as they go, in `KINDS`' order, the kinds found on the
/// number of threads given through the helper every pass on threads runs through, each taken in its
/// turn, so a panic finding one is passed on when its turn comes (duplicates at fallow's time spec
/// GRP-2, THR-2).
fn each_kind(threads: usize, found: impl Fn(ListKind) -> Vec<Group> + Sync) -> Vec<Vec<Group>> {
    scripts::ahead(&KINDS, threads, |_| true, |kind| found(*kind))
        .into_iter()
        .zip(KINDS)
        .map(|(slot, kind)| scripts::taken(slot).unwrap_or_else(|| found(kind)))
        .collect()
}

/// The groups the runs of one list kind of the files make, each as large as it goes, with enough copies
/// and large enough (spec SAME-3, SAME-4, SIZE-2).
fn found(files: &[(&str, &[List])], kind: ListKind, settings: &Settings, minimum: u64) -> Vec<Group> {
    let text = Text::of(files, kind);

    text.repeats()
        .into_iter()
        .filter_map(|(length, at)| text.group(length, at, settings, minimum))
        .collect()
}

/// The message of a group's finding: how many copies it has, of a run of what kind and how many pieces
/// for a group of pieces, its size, and where each copy is, with no code (spec DUP-2; inside statements
/// spec TELL-1).
pub fn message(group: &Group) -> String {
    let run = match (group.kind, group.length) {
        (ListKind::Statements, _) => {
            return format!(
                "{} copies of a {}-line run ({} tokens): {}.",
                group.copies.len(),
                group.lines,
                group.tokens,
                spans(&group.copies)
            );
        }
        (kind, 1) => format!("one {}", kind.one()),
        (kind, length) => format!("a run of {length} {}", kind.many()),
    };

    format!(
        "{} copies of {run}, {} {} ({} tokens): {}.",
        group.copies.len(),
        group.lines,
        if group.lines == 1 { "line" } else { "lines" },
        group.tokens,
        spans(&group.copies)
    )
}

/// Where each copy is, as its file and its span from its first line to its last, joined by commas.
pub fn spans<'p>(copies: impl IntoIterator<Item = &'p Place>) -> String {
    copies
        .into_iter()
        .map(|copy| format!("`{}` lines {}–{}", copy.path, copy.start_line, copy.end_line))
        .collect::<Vec<String>>()
        .join(", ")
}

/// The entry of `duplicationAccepted` that accepts a group: its fingerprint, `/`, and its number of
/// copies (spec TUNE-6).
fn accepting(group: &Group) -> String {
    format!("{}/{}", group.fingerprint, group.copies.len())
}

/// What the removal of copies in unreported files keeps across the groups of statements and of pieces
/// (ignoring spec DUPE-1, COUNT-2; inside statements spec NEST-1).
struct Unreported<'r> {
    /// The reading, whose marks name the unreported files.
    reading: &'r Reading,
    /// The entries of `duplicationAccepted`.
    accepted: &'r BTreeSet<&'r str>,
    /// Every entry a group can be accepted by: its own as it was found, and as it is once its copies in
    /// unreported files are removed.
    entries: BTreeSet<String>,
    /// Each group the unreported files left with too few copies that nobody accepted, by the files of
    /// the copies it lost there.
    left: Vec<Vec<String>>,
}

impl Unreported<'_> {
    /// The groups given, each with its copies in unreported files removed, with the entry that accepted
    /// it as it was found; a group left with too few copies is left out, and counted where nobody
    /// accepted it.
    fn removed(&mut self, found: Vec<Group>) -> Vec<(Group, String)> {
        let mut reduced = Vec::new();

        for group in found {
            let before = accepting(&group);
            let (kept, lost): (Vec<Place>, Vec<Place>) = group
                .copies
                .iter()
                .cloned()
                .partition(|copy| !self.reading.marks.unreported.contains(&copy.path));

            if u64::try_from(kept.len()).unwrap_or(u64::MAX) < self.reading.duplication.copies {
                if !self.accepted.contains(before.as_str()) {
                    self.left.push(lost.into_iter().map(|copy| copy.path).collect());
                }
            } else {
                reduced.push((
                    Group {
                        tokens: kept.iter().map(|copy| copy.tokens).min().unwrap_or(group.tokens),
                        lines: kept.iter().map(|copy| copy.lines).min().unwrap_or(group.lines),
                        copies: kept,
                        ..group
                    },
                    before.clone(),
                ));
            }

            self.entries.insert(before);
        }

        reduced
    }
}

/// The groups given, each with what accepted it as it was found, but for each that lies inside another
/// (spec SAME-4).
fn kept(groups: Vec<(Group, String)>) -> Vec<(Group, String)> {
    let found: Vec<&Group> = groups.iter().map(|(group, _)| group).collect();
    let outer = outermost(&found);

    groups
        .into_iter()
        .zip(outer)
        .filter_map(|(group, kept)| kept.then_some(group))
        .collect()
}

/// What groups are sorted by: their first copy's path and lines, then their number of copies.
fn order(group: &Group) -> (Option<(&str, usize, usize)>, usize) {
    (
        group
            .copies
            .first()
            .map(|copy| (copy.path.as_str(), copy.start_line, copy.end_line)),
        group.copies.len(),
    )
}

/// Every list of one kind of the files, end to end, as one sequence of symbols, in which the runs that
/// repeat are found. One kind's runs are never the same as another's (inside statements spec EXACT-2).
struct Text<'f, 'r> {
    /// The files, by their paths, with their lists.
    files: &'f [(&'r str, &'r [List])],
    /// The kind of the lists it holds.
    kind: ListKind,
    /// Each place's symbol: one number for each form a statement that joins runs has, a number of its
    /// own for each statement that joins none, and one after each list, so no run crosses a list.
    symbols: Vec<u64>,
    /// Where each place is: its file, its list and its statement; none after a list.
    places: Vec<Option<(usize, usize, usize)>>,
}

impl<'f, 'r> Text<'f, 'r> {
    /// The sequence of the files' lists of the kind given.
    fn of(files: &'f [(&'r str, &'r [List])], kind: ListKind) -> Self {
        let mut forms: HashMap<[u8; DIGEST], u64, BuildHasherDefault<Digested>> = HashMap::default();
        // The numbers of what joins no run start above any form's.
        let mut alone = u64::from(u32::MAX);
        let mut symbols = Vec::new();
        let mut places = Vec::new();

        for (file, (_, lists)) in files.iter().enumerate() {
            for (list, statements) in lists.iter().enumerate().filter(|(_, list)| list.kind == kind) {
                for (index, item) in statements.items.iter().enumerate() {
                    let symbol = if item.joins {
                        let next = u64::try_from(forms.len()).unwrap_or(u64::MAX);

                        *forms.entry(item.digest).or_insert(next)
                    } else {
                        alone += 1;
                        alone
                    };

                    symbols.push(symbol);
                    places.push(Some((file, list, index)));
                }

                alone += 1;
                symbols.push(alone);
                places.push(None);
            }
        }

        Self {
            files,
            kind,
            symbols,
            places,
        }
    }

    /// Each run that repeats, as its length in statements and the places it starts at, where its
    /// copies are not all preceded by the same statement, so it cannot be made longer at its start
    /// (spec SAME-4).
    fn repeats(&self) -> Vec<(usize, Vec<usize>)> {
        let order = suffixes(&self.symbols);
        let common = common(&self.symbols, &order);

        intervals(&common)
            .into_iter()
            .filter_map(|(length, first, last)| {
                let at = order[first..=last].to_vec();
                let before: BTreeSet<Option<u64>> = at
                    .iter()
                    .map(|place| place.checked_sub(1).map(|before| self.symbols[before]))
                    .collect();

                (before.len() > 1 || before.contains(&None)).then_some((length, at))
            })
            .collect()
    }

    /// The group a run makes from the places given, where it has enough copies that do not overlap and
    /// is large enough (spec SAME-3, SIZE-1, SIZE-2, DUP-4).
    fn group(&self, length: usize, mut at: Vec<usize>, settings: &Settings, minimum: u64) -> Option<Group> {
        at.sort_unstable_by_key(|place| self.places[*place]);

        // Two copies never overlap: in one list, the copies are taken from its start (spec SAME-3).
        let mut kept: Vec<(usize, usize, usize)> = Vec::new();

        for (file, list, index) in at.into_iter().filter_map(|place| self.places[place]) {
            let overlaps = kept.last().is_some_and(|&(last_file, last_list, last_index)| {
                last_file == file && last_list == list && index < last_index + length
            });

            if !overlaps {
                kept.push((file, list, index));
            }
        }

        if u64::try_from(kept.len()).unwrap_or(u64::MAX) < settings.copies {
            return None;
        }

        let runs: Vec<(&str, &[Item])> = kept
            .iter()
            .map(|&(file, list, index)| {
                let (path, lists) = self.files[file];

                (path, &lists[list].items[index..index + length])
            })
            .collect();
        let tokens = runs.iter().map(|(_, run)| tokens(run, self.kind)).min()?;
        let lines = runs.iter().map(|(_, run)| lines(run)).min()?;

        if tokens < minimum || settings.minimum_lines.is_some_and(|least| lines < least) {
            return None;
        }

        Some(Group {
            fingerprint: fingerprint(runs.first()?.1, self.kind, |item| &item.digest),
            kind: self.kind,
            length,
            tokens,
            lines,
            copies: runs.iter().map(|(path, run)| place(path, run, self.kind)).collect(),
            accepted: false,
        })
    }
}

/// Hashes a form's digest by its first eight bytes: they are a SHA-256 digest's, so already spread
/// evenly, and hashing all sixteen again is most of the time it takes to number the forms (duplicates at
/// fallow's time spec GRP-2).
#[derive(Default)]
struct Digested(u64);

impl Hasher for Digested {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        let mut first = [0; 8];

        for (to, from) in first.iter_mut().zip(bytes) {
            *to = *from;
        }

        self.0 = u64::from_le_bytes(first);
    }

    /// The length a digest's bytes are written after, always the same, so it changes nothing.
    fn write_usize(&mut self, _: usize) {}
}

/// The suffix array of a sequence: its places, sorted by what follows each, by prefix doubling, each
/// round put in order by two counting sorts, by the rank of what follows a place and then by its own
/// (duplicates at fallow's time spec GRP-2).
fn suffixes(symbols: &[u64]) -> Vec<usize> {
    let count = symbols.len();
    let mut order: Vec<usize> = (0..count).collect();

    if count < 2 {
        return order;
    }

    let mut sorted = symbols.to_vec();

    sorted.sort_unstable();
    sorted.dedup();

    let mut rank: Vec<usize> = symbols
        .iter()
        .map(|symbol| sorted.partition_point(|other| other < symbol))
        .collect();
    let places: Vec<usize> = (0..count).collect();
    let mut next = vec![0; count];
    let mut step = 1;

    loop {
        // What follows a place: one more than its rank, and 0 where nothing does, so below `count + 1`.
        let after = |place: usize| rank.get(place + step).map_or(0, |after| after + 1);
        let key = |place: usize| (rank[place], after(place));

        order = counted(&counted(&places, count + 1, after), count, |place| rank[place]);
        next[order[0]] = 0;

        for pair in order.windows(2) {
            next[pair[1]] = next[pair[0]] + usize::from(key(pair[0]) != key(pair[1]));
        }

        std::mem::swap(&mut rank, &mut next);

        if rank[order[count - 1]] == count - 1 {
            break;
        }

        step *= 2;
    }

    order
}

/// The places given, ordered by their keys, each below `keys`, places with the same key keeping their
/// order: a counting sort.
fn counted(places: &[usize], keys: usize, key: impl Fn(usize) -> usize) -> Vec<usize> {
    let mut starts = vec![0; keys];

    for &place in places {
        starts[key(place)] += 1;
    }

    let mut before = 0;

    for start in &mut starts {
        let here = *start;

        *start = before;
        before += here;
    }

    let mut sorted = vec![0; places.len()];

    for &place in places {
        let start = &mut starts[key(place)];

        sorted[*start] = place;
        *start += 1;
    }

    sorted
}

/// For each place of the suffix array, the length of the prefix it shares with the place before it; 0
/// for the first (Kasai's method).
fn common(symbols: &[u64], order: &[usize]) -> Vec<usize> {
    let count = symbols.len();
    let mut rank = vec![0; count];

    for (at, place) in order.iter().enumerate() {
        rank[*place] = at;
    }

    let mut common = vec![0; count];
    let mut shared = 0;

    for (place, &at) in rank.iter().enumerate() {
        if at == 0 {
            shared = 0;

            continue;
        }

        let other = order[at - 1];

        while place + shared < count && other + shared < count && symbols[place + shared] == symbols[other + shared] {
            shared += 1;
        }

        common[at] = shared;
        shared = shared.saturating_sub(1);
    }

    common
}

/// The intervals of the suffix array whose places share a prefix longer than nothing: its length, and
/// the interval's first and last places in the array (the bottom-up walk of Abouelhoda, Kurtz and
/// Ohlebusch).
fn intervals(common: &[usize]) -> Vec<(usize, usize, usize)> {
    let mut found = Vec::new();
    let mut open: Vec<(usize, usize)> = vec![(0, 0)];

    for at in 1..=common.len() {
        let shared = common.get(at).copied().unwrap_or(0);
        let mut left = at - 1;

        while open.last().is_some_and(|&(length, _)| shared < length) {
            if let Some((length, first)) = open.pop() {
                found.push((length, first, at - 1));
                left = first;
            }
        }

        if open.last().is_none_or(|&(length, _)| shared > length) {
            open.push((shared, left));
        }
    }

    found
}

/// A run's tokens: its statements' or pieces' together, and for a run of properties each comma between
/// two of them (spec SIZE-1; inside statements spec BIG-1).
fn tokens(run: &[Item], kind: ListKind) -> u64 {
    let commas = if kind == ListKind::Properties {
        run.len().saturating_sub(1)
    } else {
        0
    };

    run.iter().map(|item| item.tokens).sum::<u64>() + u64::try_from(commas).unwrap_or(u64::MAX)
}

/// A run's lines: its statements' together, a line two of them share counted once (spec SIZE-1).
fn lines(run: &[Item]) -> u64 {
    let mut count = 0;
    let mut last = None;

    for held in run.iter().filter_map(|item| item.lines) {
        count += held.count;

        if last == Some(held.first) {
            count -= 1;
        }

        last = Some(held.last);
    }

    count
}

/// The fingerprint of a run, made from one digest of each of its statements or pieces, after the word
/// of its kind for a run of pieces. Each part is written after its length, and a digest's is never a
/// word's, so a run of pieces never shares a fingerprint with a run of statements or of another kind
/// (spec DUP-4, FRESH-1; inside statements spec TELL-3).
fn fingerprint(run: &[Item], kind: ListKind, digest: impl Fn(&Item) -> &[u8; DIGEST]) -> String {
    let word = (kind != ListKind::Statements).then(|| kind.word().to_owned());
    let parts: Vec<String> = word
        .into_iter()
        .chain(run.iter().map(|item| findings::hex(digest(item))))
        .collect();
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();

    findings::fingerprint(Rule::Duplication, &parts)
}

/// Where a run is, with its exact form.
fn place(path: &str, run: &[Item], kind: ListKind) -> Place {
    let first = run.first();
    let last = run.last();

    Place {
        path: path.to_owned(),
        start_line: first.map_or(0, |item| item.line),
        end_line: last.map_or(0, |item| item.end_line),
        start: first.map_or(0, |item| item.start),
        end: last.map_or(0, |item| item.end),
        exact: fingerprint(run, kind, |item| &item.exact),
        tokens: tokens(run, kind),
        lines: lines(run),
        body: match run {
            [only] => only.body,
            _ => None,
        },
    }
}

/// The groups left once each that lies inside another is dropped (spec SAME-4).
fn widest(found: Vec<Group>) -> Vec<Group> {
    let kept = outermost(&found.iter().collect::<Vec<&Group>>());

    found
        .into_iter()
        .zip(kept)
        .filter_map(|(group, kept)| kept.then_some(group))
        .collect()
}

/// Whether every copy of one group lies inside a different copy of another with at least as many copies
/// (spec SAME-4; inside statements spec NEST-2).
fn inside(inner: &Group, outer: &Group) -> bool {
    let mut used = BTreeSet::new();

    outer.copies.len() >= inner.copies.len()
        && inner.copies.iter().all(|copy| {
            outer
                .copies
                .iter()
                .position(|around| around.path == copy.path && around.start <= copy.start && copy.end <= around.end)
                .is_some_and(|at| used.insert(at))
        })
}

/// Whether a group of one piece is a function whose whole body is, in every copy, a different copy of a
/// group of statements with at least as many copies (inside statements spec NEST-3).
fn bodied(piece: &Group, statements: &Group) -> bool {
    let mut used = BTreeSet::new();

    piece.length == 1
        && statements.kind == ListKind::Statements
        && statements.copies.len() >= piece.copies.len()
        && piece.copies.iter().all(|copy| {
            copy.body.is_some_and(|(start, end)| {
                statements
                    .copies
                    .iter()
                    .position(|body| body.path == copy.path && body.start == start && body.end == end)
                    .is_some_and(|at| used.insert(at))
            })
        })
}

/// For each group, whether it stays: not one whose every copy lies inside a different copy of another
/// group with at least as many copies. Of two that each lie inside the other, the first stays (spec
/// SAME-4).
fn outermost(found: &[&Group]) -> Vec<bool> {
    found
        .iter()
        .enumerate()
        .map(|(at, group)| {
            !found.iter().enumerate().any(|(other_at, other)| {
                other_at != at && inside(group, other) && !(other_at > at && inside(other, group))
            })
        })
        .collect()
}

/// Reads the working tree as `audit` does, with the hand-off file given or with none, and returns the
/// document `duplication` prints: the settings, the groups a person has not accepted, or with `all`
/// every group, with a copy where the narrowing keeps one, and the notices (spec SHOW-1 to SHOW-3; MCP
/// server spec CLI-2).
pub fn run(hand_off: Option<&Path>, all: bool, narrow: Narrow) -> Result<String, Stop> {
    let start = reading::start(hand_off)?;
    let narrow = narrow.checked(&start.root)?;

    document(start, all, &narrow).map(|document| format!("{document:#}"))
}

/// Reads the working tree from the start given, for its statement lists alone, and returns
/// `duplication`'s document, with the groups that have a copy the narrowing keeps (MCP server spec
/// TOOL-3; duplicates at fallow's time spec ONLY-1, ONLY-3).
pub fn document(start: Start, all: bool, narrow: &Narrow) -> Result<Value, Stop> {
    let Start {
        handed,
        root,
        mut notices,
    } = start;
    let work = WorkTree::open(root, &mut notices);
    let listing = files::list(&work, &mut notices)?;
    let mut reading = reading::lists(handed.as_ref(), &Tree::working(work), listing, notices)?;
    let grouped = groups(&reading);
    let listed: Vec<Value> = grouped
        .groups
        .iter()
        .filter(|group| {
            (all || !group.accepted)
                && group
                    .copies
                    .iter()
                    .any(|copy| narrow.overlaps(&copy.path, copy.start_line, copy.end_line))
        })
        .map(entry)
        .collect();

    reading.notices.extend(grouped.notices);
    reading.notices.extend(reading.duplication.notice());
    // The command says how many groups the `unreported` globs left out (ignoring spec COUNT-4).
    reading.notices.extend(reading.marks.counts(&grouped.left));

    let mut document = json!({
        "groups": listed,
        "interfaceVersion": INTERFACE_VERSION,
        "notices": notice::printed(reading.notices),
        "settings": reading.duplication.printed(),
    });

    // An object's keys in order, whatever order they were added in.
    document.sort_all_objects();

    Ok(document)
}

/// One group as the document lists it, with its kind (spec SHOW-2; inside statements spec TELL-4).
fn entry(group: &Group) -> Value {
    json!({
        "accepted": group.accepted,
        "kind": group.kind.word(),
        "length": group.length,
        "copies": group
            .copies
            .iter()
            .map(|copy| json!({ "endLine": copy.end_line, "path": copy.path, "startLine": copy.start_line }))
            .collect::<Vec<Value>>(),
        "fingerprint": group.fingerprint,
        "lines": group.lines,
        "tokens": group.tokens,
    })
}
