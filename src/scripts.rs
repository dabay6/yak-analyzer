//! Reading every file of the list that holds imports: its content from its tree, parsed, and its
//! imports found. Scripts and type declaration files are parsed whole; Vue components, MDX documents
//! and HTML pages by their own readers (spec PARSE-1 to PARSE-6, LIST-3).
//!
//! The working copy's files are read ahead on several threads, so the first opening of each, which
//! Windows Defender scans, overlaps with the others; then every file is parsed on several threads, and
//! the results are taken in the list's order (parallel reading spec PAR-1 to PAR-7; duplicates at
//! fallow's time spec THR-1 to THR-6).

use std::any::Any;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, ErrorKind};
use std::num::NonZeroUsize;
use std::panic::{self, AssertUnwindSafe};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use crate::STACK;

use crate::duplication::Lens;
use crate::files::{File, Kind};
use crate::forms::{self, DIGEST};
use crate::imports::{self, Broken, Depth, Read};
use crate::notice::Notice;
use crate::pages::{self, Skipped};
use crate::stop::Stop;
use crate::styles;
use crate::timings::Stages;
use crate::tree::Tree;

/// What reading the scripts found.
#[derive(Debug, Default)]
pub struct Scripts {
    /// What each file that was read holds, by its path.
    pub read: BTreeMap<String, Read>,
    /// The listed files that were gone by the time they were read, which leave the list (spec LIST-3).
    pub gone: BTreeSet<String>,
    /// Under a store's reading, each file that could not be read or does not parse, by its path, with
    /// why (yak-graph spec FACT-5).
    pub unparsed: BTreeMap<String, String>,
    /// The notices for the Vue template and style blocks passed over, which only duplication gives
    /// (duplication in Vue templates and CSS spec READ-3, READ-4).
    pub blocks: Vec<Notice>,
    /// The digest of the text of each Vue component read where duplication is looked for, by its path
    /// (duplication in Vue templates and CSS spec TELL-4).
    pub texts: BTreeMap<String, [u8; DIGEST]>,
}

/// What a reading is for, which decides what a file that does not parse does and whether the facts the
/// graph needs are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// One checkout's reading, for `graph`, `audit`, `complexity` and `duplication`: a tracked file
    /// that cannot be read or does not parse stops the run (spec PARSE-2).
    Checkout,
    /// A store's reading, for the graph: such a file is kept apart with why, the rest of the project
    /// is read, and each script's references and strings are read too (yak-graph spec FACT-1, FACT-5).
    Store,
    /// The entry points' reading, for `entry-points` and the `entry_points` tool: only the HTML pages
    /// are read, for where their scripts lead, and no script, Vue component or MDX document is, so
    /// none stops the run (entry points at fallow's time spec CUT-1, CUT-3).
    Entries,
    /// The lists-only reading, for `duplication` and the `duplicates` tool: only the scripts and Vue
    /// components that are not generated are read, for their statement lists alone, and none where no
    /// lens is given; no Vue component's text is kept (duplicates at fallow's time spec ONLY-1, ONLY-2).
    Lists,
}

thread_local! {
    /// Whether this thread is working on an item of a pass on threads, so that a panic's line is kept with
    /// the item rather than written at once (duplicates at fallow's time spec THR-2).
    static KEEPING: Cell<bool> = const { Cell::new(false) };
    /// The line of the panic this thread kept, until the pass takes it.
    static KEPT: Cell<Option<String>> = const { Cell::new(None) };
}

/// A panic while working on an item of a pass on threads, kept in the item's place: the line the panic
/// hook would have written, and the panic itself (duplicates at fallow's time spec THR-2).
pub struct Kept {
    /// The line the panic hook kept, where one was set.
    line: Option<String>,
    /// The panic.
    payload: Box<dyn Any + Send>,
}

/// What working on one item of a pass on threads gave: its result, or the panic it raised; none where
/// no thread worked on it.
pub type Slot<T> = Option<Result<T, Kept>>;

/// Why a file was not read.
#[derive(Debug)]
enum Unread {
    /// It is gone from disk since git listed it.
    Gone,
    /// It cannot be read, does not hold UTF-8, or does not parse; the text says which.
    Broken(String),
}

/// Reads every script, type declaration file, Vue component, MDX document and HTML page in the list
/// that is not data, in the order of the list. A tracked file that cannot be read stops the run; an
/// untracked one is skipped with a notice (spec PARSE-2), and so is any at the base, where it has no
/// imports and no exports (dead-code spec COMMIT-4).
///
/// On the working copy, every file is read ahead on several threads; the base's files are read one at a
/// time, through its one git, in the list's order. Then every file is parsed on several threads, and the
/// loop takes each result in the list's order (parallel reading spec PAR-1, PAR-2; duplicates at
/// fallow's time spec THR-1, THR-4). The time spent reading goes into `scriptsRead`, and the time spent
/// parsing into `scriptsParse`, each the wall-clock time of its pass (spec TIME-2, TIME-2b; parallel
/// reading spec CLOCK-1; duplicates at fallow's time spec THR-6).
///
/// With a lens, each script's and Vue block's statement lists are read through it (duplication spec
/// COPY-4, COPY-5), and each Vue component's style blocks are read, its text's digest kept, and what
/// they pass over named in notices of their own; a generated component's are neither kept nor named,
/// since it holds no copy (duplication in Vue templates and CSS spec READ-2 to READ-5, TELL-4). Under a
/// store's reading, a file that cannot be read or does not parse is kept apart instead (yak-graph spec
/// FACT-5).
#[expect(
    clippy::too_many_arguments,
    reason = "a reading's inputs are independent of one another, and the mode joined them in the merge of the duplication and yak-graph work"
)]
pub fn read(
    tree: &Tree,
    files: &[File],
    data: &BTreeSet<String>,
    generated: &BTreeSet<String>,
    lens: Option<&Lens>,
    mode: Mode,
    notices: &mut Vec<Notice>,
    stages: &mut Stages,
) -> Result<Scripts, Stop> {
    let mut scripts = Scripts::default();
    // The entry points' reading reads the HTML pages alone (entry points at fallow's time spec CUT-1),
    // and the lists-only reading the scripts and Vue components it looks for copies in (duplicates at
    // fallow's time spec ONLY-1).
    let wanted: Vec<&File> = wanted(files, data)
        .into_iter()
        .filter(|file| match mode {
            Mode::Entries => matches!(file.kind, Kind::Page),
            Mode::Lists => {
                lens.is_some() && matches!(file.kind, Kind::Script | Kind::Vue) && !generated.contains(&file.path)
            }
            Mode::Checkout | Mode::Store => true,
        })
        .collect();
    let count = threads(thread::available_parallelism(), wanted.len());
    let read = stages.time("scriptsRead", || bytes(tree, &wanted, count));

    for (file, bytes) in wanted.iter().zip(&read) {
        if mode != Mode::Lists
            && lens.is_some()
            && !generated.contains(&file.path)
            && matches!(file.kind, Kind::Vue)
            && let Ok(bytes) = bytes
        {
            let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);

            scripts.texts.insert(file.path.clone(), forms::text_digest(text));
        }
    }

    let read: Vec<(&File, io::Result<Vec<u8>>)> = wanted.into_iter().zip(read).collect();
    let depth = match mode {
        Mode::Store => Depth::Facts,
        Mode::Lists => Depth::Lists,
        Mode::Checkout | Mode::Entries => Depth::Whole,
    };
    let parse = |(file, bytes): &(&File, io::Result<Vec<u8>>)| one(file, bytes, lens, depth);
    let parsed = stages.time("scriptsParse", || ahead(&read, count, |_| true, parse));

    for (pair, slot) in read.iter().zip(parsed) {
        let file = pair.0;
        let looking = lens.is_some() && !generated.contains(&file.path);

        // A file no thread parsed is parsed here (parallel reading spec PAR-3).
        match taken(slot).unwrap_or_else(|| parse(pair)) {
            Ok((read, skipped)) => {
                for each in skipped {
                    let looked = matches!(each, Skipped::Block { .. } | Skipped::Unreadable { .. });
                    let notice = passed_over(&file.path, each);

                    if looked {
                        if looking {
                            scripts.blocks.push(notice);
                        }
                    } else {
                        notices.push(notice);
                    }
                }

                scripts.read.insert(file.path.clone(), read);
            }
            Err(Unread::Gone) => {
                notices.push(Notice::new(
                    "file-gone",
                    Some(file.path.clone()),
                    "The file was gone by the time it was read, so it is left out of the file list.".to_owned(),
                ));
                scripts.gone.insert(file.path.clone());
            }
            Err(Unread::Broken(why)) if mode == Mode::Store => {
                scripts.unparsed.insert(file.path.clone(), format!("the file {why}"));
            }
            Err(Unread::Broken(why)) if file.tracked => {
                let stop = Stop::new(format!(
                    "the file {} {why}; fix it, or declare it as data if it is broken on purpose",
                    file.path
                ));

                if !tree.is_base() {
                    return Err(stop);
                }

                notices.push(Notice::skipped(&file.path, &stop));
            }
            Err(Unread::Broken(why)) => notices.push(Notice::new(
                "untracked-file-skipped",
                Some(file.path.clone()),
                format!("The untracked file {why}, so its imports are not read."),
            )),
        }
    }

    Ok(scripts)
}

/// Whether the analyzer reads the imports of a file of the kind given (spec PARSE-1, PARSE-3 to
/// PARSE-5).
pub const fn reads(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Script | Kind::Declaration | Kind::Vue | Kind::Mdx | Kind::Page
    )
}

/// The files of the list whose imports are read, in its order: the kinds the analyzer reads, less
/// those declared as data (spec PARSE-1; parallel reading spec PAR-6).
fn wanted<'a>(files: &'a [File], data: &BTreeSet<String>) -> Vec<&'a File> {
    files
        .iter()
        .filter(|file| reads(file.kind) && !data.contains(&file.path))
        .collect()
}

/// How many threads a pass runs on, the reading's own included: the machine's parallelism, or 1 when it
/// cannot be told, and never more than the items, so 0 when there are none (parallel reading spec
/// PAR-4; duplicates at fallow's time spec THR-2).
pub fn threads(parallelism: io::Result<NonZeroUsize>, files: usize) -> usize {
    parallelism.map_or(1, NonZeroUsize::get).min(files)
}

/// The bytes of each file given, in its place: on the working copy read ahead on the number of threads
/// given, a file the pre-read holds no result for read again; at the base one after another, through its
/// one git, in the list's order (parallel reading spec PAR-1 to PAR-3; duplicates at fallow's time spec
/// THR-4, THR-5).
pub fn bytes(tree: &Tree, files: &[&File], count: usize) -> Vec<io::Result<Vec<u8>>> {
    if tree.is_base() {
        return files.iter().map(|file| tree.read(&file.path)).collect();
    }

    ahead(files, count, |_| true, |file| tree.read(&file.path))
        .into_iter()
        .zip(files)
        .map(|(slot, file)| taken(slot).unwrap_or_else(|| tree.read(&file.path)))
        .collect()
}

/// Works on every item given, on the number of threads given, the calling thread included, each started
/// with `STACK`, and returns each item's result in its place. Each thread takes the next item nobody has
/// taken until none is left, so the items of a thread that could not start, or that `may_start` refuses,
/// are worked on by the others. A panic while working on an item is kept in its place, with the line the
/// panic hook kept for it, for `taken` to pass on (parallel reading spec PAR-1, PAR-3, PAR-5; duplicates
/// at fallow's time spec THR-1 to THR-3).
pub fn ahead<I: Sync, T: Send>(
    items: &[I],
    threads: usize,
    may_start: impl Fn(usize) -> bool,
    each: impl Fn(&I) -> T + Sync,
) -> Vec<Slot<T>> {
    let next = AtomicUsize::new(0);
    let slots: Vec<Mutex<Slot<T>>> = items.iter().map(|_| Mutex::new(None)).collect();
    let work = || {
        let mut index = next.fetch_add(1, Ordering::Relaxed);

        while let Some(item) = items.get(index) {
            let keeping = KEEPING.replace(true);
            let done = panic::catch_unwind(AssertUnwindSafe(|| each(item))).map_err(|payload| Kept {
                line: KEPT.take(),
                payload,
            });

            KEEPING.set(keeping);

            if let Ok(mut slot) = slots[index].lock() {
                *slot = Some(done);
            }

            index = next.fetch_add(1, Ordering::Relaxed);
        }
    };

    thread::scope(|scope| {
        let started: Vec<_> = (1..threads)
            .filter(|&number| may_start(number))
            .filter_map(|_| thread::Builder::new().stack_size(STACK).spawn_scoped(scope, work).ok())
            .collect();

        work();

        for reader in started {
            if let Err(fault) = reader.join() {
                panic::resume_unwind(fault);
            }
        }
    });

    slots.into_iter().map(|slot| slot.into_inner().ok().flatten()).collect()
}

/// What working on an item gave, from its slot. A panic kept there is told and passed on now, as the
/// panic hook would have told it at the time, so a run stops as it did when its items were worked on one
/// after another (duplicates at fallow's time spec THR-2).
pub fn taken<T>(slot: Slot<T>) -> Option<T> {
    slot.map(|done| {
        done.unwrap_or_else(|Kept { line, payload }| {
            if let Some(line) = line {
                eprintln!("{line}");
            }

            panic::resume_unwind(payload)
        })
    })
}

/// Keeps the line given for the item this thread is working on, when it is working on an item of a pass
/// on threads, and says whether it kept it; the panic hook writes the line only when it was not kept
/// (duplicates at fallow's time spec THR-2).
pub fn kept(line: &str) -> bool {
    let keeping = KEEPING.get();

    if keeping {
        KEPT.set(Some(line.to_owned()));
    }

    keeping
}

/// The notice for what a reader passed over (spec PARSE-3, PARSE-4; duplication in Vue templates and
/// CSS spec READ-3, READ-4).
fn passed_over(path: &str, skipped: Skipped) -> Notice {
    match skipped {
        Skipped::Language { line, language } => Notice::new(
            "vue-block-not-read",
            Some(path.to_owned()),
            format!(
                "The script block on line {line} is in the language `{language}`, which the analyzer does not read, \
                 so its imports are not read."
            ),
        ),
        Skipped::Statement { line } => Notice::new(
            "mdx-line-not-read",
            Some(path.to_owned()),
            format!(
                "Line {line} begins like an `import` or `export` statement and does not parse as one, so it is \
                 read as text."
            ),
        ),
        Skipped::Block { name, line, language } => Notice::new(
            "vue-block-not-read",
            Some(path.to_owned()),
            format!(
                "The {name} block on line {line} is in the language `{language}`, which the analyzer does not \
                 read, so it is not looked at for duplication."
            ),
        ),
        Skipped::Unreadable { name, line, at, why } => Notice::new(
            styles::UNREADABLE,
            Some(path.to_owned()),
            format!(
                "The {name} block on line {line} can't be read from line {at}, where {why}, so it is not looked \
                 at for duplication."
            ),
        ),
    }
}

/// Finds the imports of one file from what reading it from its tree gave, with what its reader passed
/// over, as deep as the depth given says. A script's and a Vue component's statement lists are read
/// through the lens, and no other file's (duplication spec COPY-4); at `Depth::Facts`, the places its
/// code names things and the strings it uses (yak-graph spec FACT-1).
fn one(
    file: &File,
    bytes: &io::Result<Vec<u8>>,
    lens: Option<&Lens>,
    depth: Depth,
) -> Result<(Read, Vec<Skipped>), Unread> {
    let path = file.path.as_str();
    let bytes = match bytes {
        Ok(bytes) => bytes.as_slice(),
        Err(error) if error.kind() == ErrorKind::NotFound => return Err(Unread::Gone),
        Err(error) => return Err(Unread::Broken(format!("cannot be read ({error})"))),
    };
    // A byte-order mark at the start of a file is passed over (spec PARSE-1).
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let text = std::str::from_utf8(bytes).map_err(|_| Unread::Broken("is not valid UTF-8".to_owned()))?;

    let broken = |Broken { line, message }| {
        Unread::Broken(match line {
            Some(line) => format!("does not parse (line {line}: {message})"),
            None => format!("does not parse ({message})"),
        })
    };

    // An MDX document and an HTML page hold nothing that fails to parse (spec PARSE-2).
    match file.kind {
        Kind::Vue => pages::vue(text, lens, depth).map_err(broken),
        Kind::Mdx => Ok(pages::mdx(text)),
        Kind::Page => Ok((pages::html(text), Vec::new())),
        _ => imports::read(path, text, lens.filter(|_| matches!(file.kind, Kind::Script)), depth)
            .map(|read| (read, Vec::new()))
            .map_err(broken),
    }
}

#[cfg(test)]
mod tests;
