//! Reading a project: its hand-off file, its files, its packages, its scripts' imports and where they
//! lead, its entry points, and which export of which file is used. `graph` prints a reading, and
//! `audit` reports what one shows (spec OUT-1, CMD-1, CMD-4).
//!
//! The working tree and a base commit are read the same way, each from its own tree and file list
//! (dead-code spec COMMIT-1).

use std::collections::BTreeMap;
use std::env;
use std::path::{Path, PathBuf};
use std::thread;

#[cfg(test)]
mod tests;

#[cfg(test)]
thread_local! {
    /// How many readings `read_as` has made on this thread, for the tests that count them (several
    /// questions spec CHECK-1).
    pub static MADE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

use crate::complexity::Limits;
use crate::declarations;
use crate::duplication::Settings;
use crate::entries::{self, Entries};
use crate::files::{self, File, Listing};
use crate::hand_off::{self, HandOff};
use crate::marks::{self, Marks};
use crate::notice::Notice;
use crate::packages::{self, Packages};
use crate::resolve::{Resolution, Resolver};
use crate::scripts::{self, Mode, Scripts};
use crate::stop::Stop;
use crate::styles::{self, Sheets};
use crate::timings::Stages;
use crate::tree::Tree;
use crate::tsconfig;
use crate::uses::{self, Uses};
use crate::work_tree::WorkTree;

/// What reading a project found.
pub struct Reading {
    /// Whether a hand-off file was given.
    pub handed: bool,
    /// The files of the list, in its order.
    pub files: Vec<File>,
    /// Which files the declarations mark as data, as generated or as unreported.
    pub marks: Marks,
    /// The packages, and which package each file belongs to.
    pub packages: Packages,
    /// What each file that was read holds; in the entry points' reading, only the HTML pages.
    pub scripts: Scripts,
    /// The rule lists of each stylesheet, where duplication is looked for (duplication in Vue templates
    /// and CSS spec READ-1, READ-5).
    pub sheets: Sheets,
    /// Where each import of each file leads, by the file's path, in the order of its imports.
    pub resolved: BTreeMap<String, Vec<Resolution>>,
    /// The entry points, each with every source that made it one.
    pub entries: Entries,
    /// Every use of an export, and the files the entry points reach; nothing in the entry points'
    /// reading.
    pub uses: Uses,
    /// What a person should know about the run, in the order it was found.
    pub notices: Vec<Notice>,
    /// The limit of each measure of complexity the declarations give, one for the whole run
    /// (complexity spec LIMIT-1).
    pub limits: Limits,
    /// The settings of duplication the declarations give, one of each for the whole run (duplication
    /// spec TUNE-7).
    pub duplication: Settings,
    /// In a store's reading, the source files each entry point of each package the project publishes
    /// leads to, by the package's folder; nothing in a checkout's (yak-graph spec LINK-4).
    pub served: BTreeMap<String, Vec<(String, Vec<String>)>>,
}

/// What every reading of a run starts from: the hand-off file, the root, and the notices so far.
pub struct Start {
    /// The hand-off file, where one was given.
    pub handed: Option<HandOff>,
    /// The root.
    pub root: PathBuf,
    /// What a person should know about the run so far.
    pub notices: Vec<Notice>,
}

/// Reads the hand-off file at the path given, or notes that there is none, and finds the root (spec
/// RUN-4, steps 1 to 5; LIST-1).
pub fn start(hand_off_path: Option<&Path>) -> Result<Start, Stop> {
    let mut notices = Vec::new();
    let handed = if let Some(path) = hand_off_path {
        let handed = hand_off::read(path)?;

        declarations::check(&handed.stacks)?;

        if handed.truncated {
            notices.push(Notice::new(
                "detection-cut-short",
                None,
                "yak's detection stopped at its limit of folders, so the folders the hand-off file lists \
                 are not the whole workspace."
                    .to_owned(),
            ));
        }

        Some(handed)
    } else {
        notices.push(Notice::new(
            "no-hand-off-file",
            None,
            "No hand-off file was given, so the project is read from its own standard files, with no \
             declarations."
                .to_owned(),
        ));

        None
    };

    // The root is the folder the hand-off file names, whatever folder the analyzer was started in, and
    // without a hand-off file the folder it was started in (spec LIST-1).
    let root = match &handed {
        Some(handed) => handed.root.clone(),
        None => env::current_dir().map_err(|error| {
            Stop::new(format!(
                "the folder the analyzer was started in cannot be read ({error}); start it in a checkout"
            ))
        })?,
    };

    Ok(Start { handed, root, notices })
}

/// Reads the working tree, with the hand-off file at the path given or with none. The time of each
/// stage goes into the stages given (spec TIME-2, TIME-2b).
pub fn working(hand_off_path: Option<&Path>, stages: &mut Stages) -> Result<Reading, Stop> {
    let Start {
        handed,
        root,
        mut notices,
    } = stages.time("handOff", || start(hand_off_path))?;
    let (work, listing) = stages.time("files", || {
        let work = WorkTree::open(root, &mut notices);
        let listing = files::list(&work, &mut notices)?;

        Ok::<_, Stop>((work, listing))
    })?;

    read(handed.as_ref(), &Tree::working(work), listing, notices, stages)
}

/// Reads a project from a tree and its file list, with the hand-off file's declarations where there is
/// one (dead-code spec COMMIT-5). The time of each stage goes into the stages given (spec TIME-2b).
pub fn read(
    handed: Option<&HandOff>,
    tree: &Tree,
    listing: Listing,
    notices: Vec<Notice>,
    stages: &mut Stages,
) -> Result<Reading, Stop> {
    let counted = counted(handed, &listing.files);

    read_as(counted.as_ref(), tree, listing, notices, stages, Mode::Checkout)
}

/// A checkout's hand-off file with only the folders that count: the root, and each folder whose own
/// `package.json` is among the reading's files. yak lists every folder where it found a stack, and a pack's
/// globs and paths are for a package's folder. A base's reading decides from the base's files, and a store's
/// reading keeps every folder, since a project in another language has no `package.json` (swap needs spec
/// FOLD-1 to FOLD-4, FOLD-6).
fn counted(handed: Option<&HandOff>, files: &[File]) -> Option<HandOff> {
    handed.map(|handed| {
        let mut counted = handed.clone();

        counted.folders.retain(|folder| {
            let manifest = packages::manifest_path(folder);

            folder == "." || files.iter().any(|file| file.path == manifest)
        });

        counted
    })
}

/// Reads one project of a store's hand-off file from its working tree and its file list, for the graph:
/// a file that cannot be read or does not parse is kept apart, the places each script's code names
/// things and the strings it uses are read, and no statement list is (yak-graph spec FACT-1, FACT-5).
/// The faults that stop an audit's reading stop this one too, and a store's reading skips with them.
pub fn store(handed: &HandOff, work: WorkTree, listing: Listing) -> Result<Reading, Stop> {
    read_as(
        Some(handed),
        &Tree::working(work),
        listing,
        Vec::new(),
        &mut Stages::new(false),
        Mode::Store,
    )
}

/// Reads the working tree for its entry points alone: the files, the marks, the packages, the tsconfig
/// files, the HTML pages and where their scripts lead, and the entries stage, with no script, Vue
/// component or MDX document read and no use found. A tracked script that does not parse does not stop
/// it (entry points at fallow's time spec CUT-1, CUT-3, CUT-4).
pub fn entries(handed: Option<&HandOff>, tree: &Tree, listing: Listing, notices: Vec<Notice>) -> Result<Reading, Stop> {
    let counted = counted(handed, &listing.files);

    read_as(
        counted.as_ref(),
        tree,
        listing,
        notices,
        &mut Stages::new(false),
        Mode::Entries,
    )
}

/// Reads the working tree for its statement lists alone, where duplication is looked for: the files,
/// the marks, the duplication settings, the scripts and Vue components that are neither data nor
/// generated, and the stylesheets. No `package.json`, tsconfig file, type declaration file, MDX document
/// or HTML page is read, no import is resolved and no entry point or use is found, so the notices and
/// stops of those stages are not given; the rest of the reading holds empty values (duplicates at
/// fallow's time spec ONLY-1, ONLY-3).
pub fn lists(
    handed: Option<&HandOff>,
    tree: &Tree,
    listing: Listing,
    mut notices: Vec<Notice>,
) -> Result<Reading, Stop> {
    let files = listing.files.as_slice();
    let counted = counted(handed, files);
    let handed = counted.as_ref();
    let marks = marks::apply(files, handed, &mut notices)?;
    let duplication = Settings::of(handed);
    let lens = duplication.lens();
    let scripts = scripts::read(
        tree,
        files,
        &marks.data,
        &marks.generated,
        lens,
        Mode::Lists,
        &mut notices,
        &mut Stages::new(false),
    )?;
    let sheets = styles::read(tree, files, &marks.data, &marks.generated, lens);

    Ok(Reading {
        handed: handed.is_some(),
        files: listing.files,
        marks,
        packages: Packages {
            list: Vec::new(),
            of_file: BTreeMap::new(),
        },
        scripts,
        sheets,
        resolved: BTreeMap::new(),
        entries: Entries::default(),
        uses: Uses::default(),
        notices,
        limits: Limits::of(handed),
        duplication,
        served: BTreeMap::new(),
    })
}

/// Reads a project for what the mode given says.
fn read_as(
    handed: Option<&HandOff>,
    tree: &Tree,
    listing: Listing,
    mut notices: Vec<Notice>,
    stages: &mut Stages,
    mode: Mode,
) -> Result<Reading, Stop> {
    #[cfg(test)]
    MADE.set(MADE.get() + 1);

    let files = listing.files.as_slice();
    let marks = stages.time("marks", || marks::apply(files, handed, &mut notices))?;
    // The `package.json` files are read before the tsconfig files, and the fields of both are checked
    // after, so that two faults always give the same line (spec RUN-4).
    let packages = stages.time("packages", || {
        Ok::<_, Stop>(packages::load(tree, files, &marks.data, &mut notices)?.checked(
            files,
            handed.map(|handed| handed.folders.as_slice()),
            &mut notices,
        ))
    })?;
    let configs = stages.time("tsconfig", || {
        Ok::<_, Stop>(
            tsconfig::load(tree, files, &marks.data, packages.as_ref().ok(), &mut notices)?.checked(&mut notices),
        )
    })?;
    let (packages, configs) = match (packages, configs) {
        (Ok(packages), Ok(configs)) => (packages, configs),
        (Err(fault), Ok(_)) | (Ok(_), Err(fault)) => return Err(fault.stop()),
        (Err(first), Err(second)) => return Err(first.earlier(second).stop()),
    };
    // The base is read with the same settings as the working tree (duplication spec TUNE-7).
    let duplication = Settings::of(handed);
    // A store's reading looks for no duplication (yak-graph spec HO-2).
    let lens = duplication.lens().filter(|_| mode == Mode::Checkout);
    let scripts = scripts::read(
        tree,
        files,
        &marks.data,
        &marks.generated,
        lens,
        mode,
        &mut notices,
        stages,
    )?;
    let sheets = styles::read(tree, files, &marks.data, &marks.generated, lens);
    let resolver = stages.time("resolve", || Resolver::new(&listing, &packages, &configs));
    // As many threads as the machine runs at once, and never more than the scripts (resolving on threads
    // spec LEAD-1).
    let count = scripts::threads(thread::available_parallelism(), scripts.read.len());
    let resolutions = stages.time("resolve", || resolver.resolve(tree, &scripts, count))?;
    let mut entries = stages.time("entries", || {
        entries::find(
            &entries::Project {
                tree,
                files,
                packages: &packages,
                configs: &configs,
                resolver: &resolver,
                resolved: &resolutions,
                handed,
            },
            &mut notices,
        )
    })?;

    // An unreported file is an entry point, made one once the faults are found (ignoring spec READ-2).
    entries.unreported(&marks);

    // The entry points' reading finds no use (entry points at fallow's time spec CUT-1).
    let uses = if mode == Mode::Entries {
        Uses::default()
    } else {
        stages.time("uses", || uses::find(&scripts, &resolutions, &entries))
    };

    // git failing while the base was read stops the run (dead-code spec COMMIT-4).
    tree.failure()?;

    // Where an import of each package the project publishes lands, for another project's package link.
    let served = if mode == Mode::Store {
        packages
            .list
            .iter()
            .filter(|package| package.name.is_some() && !package.private)
            .map(|package| (package.folder.clone(), resolver.served(package)))
            .collect()
    } else {
        BTreeMap::new()
    };

    Ok(Reading {
        handed: handed.is_some(),
        files: listing.files,
        marks,
        packages,
        scripts,
        sheets,
        resolved: resolutions,
        entries,
        uses,
        notices,
        limits: Limits::of(handed),
        duplication,
        served,
    })
}
