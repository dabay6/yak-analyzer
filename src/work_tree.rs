//! The working tree read in-process, as git would read it, without starting git: the file list's records,
//! whether git ignores a path, what git says of a path above the root, the root's spelling, and the checkout's
//! place, top and worktrees (entry points at fallow's time spec WT-1 to WT-9, WHERE-1).
//!
//! Where the reader cannot be sure it reads a working tree as git would, that working tree is read through git,
//! as before, and a notice says why (spec WT-8). The reader starts no program (spec DEP-1).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::env;
use std::ffi::OsString;
use std::fs::{self, FileType};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use gix::bstr::{BStr, BString, ByteSlice as _};
use gix::dir::walk::{Action, Delegate, ForDeletionMode};
use gix::dir::{EntryRef, entry};
use gix::index::entry::{Flags, Mode};
use gix::open::permissions::{Attributes, Config, Environment};

use crate::files::{Entry, Record, lowered, one_folder};
use crate::git::{self, Above};
use crate::notice::Notice;
use crate::stop::Stop;

/// The variable that makes every run read the working tree through git (spec WT-8).
pub const READ_THROUGH_GIT: &str = "YAK_ANALYZER_READ_THROUGH_GIT";

/// The kind of the notice for a working tree read through git (spec WT-8).
pub const THROUGH_GIT: &str = "read-through-git";

/// The kind of the notice for the folders and files the reader could not open (spec WT-3b).
const NOT_READ: &str = "paths-not-read";

/// The settings every start of git is given, given the reader the same way (spec WT-4; reading spec RUN-6a).
const PINNED: [&str; 3] = [
    "core.ignorecase=false",
    "core.fsmonitor=false",
    "core.untrackedCache=false",
];

/// The repository extensions git reads and the reader reads as git does (spec WT-8); a repository that sets
/// any other is read through git.
const EXTENSIONS: [&str; 5] = [
    "objectformat",
    "worktreeconfig",
    "partialclone",
    "preciousobjects",
    "noop",
];

/// The working tree under a root, read in-process where the reader can be sure it reads it as git would, and
/// through git where it cannot (spec WT-8). Every question about it goes the same way, so the list and the
/// answers never mix the two.
#[derive(Clone)]
pub struct WorkTree {
    /// The root.
    root: PathBuf,
    /// The reader, or none where the working tree is read through git.
    reader: Option<Arc<Mutex<Reader>>>,
}

impl WorkTree {
    /// The working tree under the root. Whether it is read in-process is decided here, before anything in it is
    /// listed; a fallback to git adds its notice to the notices given, once (spec WT-8).
    pub fn open(root: PathBuf, notices: &mut Vec<Notice>) -> Self {
        let reader = match Reader::open(&root) {
            Ok(reader) => Some(Arc::new(Mutex::new(reader))),
            Err(reason) => {
                through_git(&reason, notices);

                None
            }
        };

        Self { root, reader }
    }

    /// The root.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The in-process reader, or none where the working tree is read through git.
    pub fn reader(&self) -> Option<MutexGuard<'_, Reader>> {
        self.reader
            .as_ref()
            .map(|reader| reader.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Which of the paths given, relative to the root, git ignores (spec WT-5; reading spec LIST-5).
    pub fn ignored(&self, paths: &[&str]) -> Result<Vec<String>, Stop> {
        match self.reader() {
            Some(mut reader) => reader.ignored(&self.root, paths),
            None => git::ignored(&self.root, paths),
        }
    }

    /// What git says of a path above the root (spec WT-6; reading spec LIST-4, CFG-3).
    pub fn above(&self, path: &str) -> Result<Above, Stop> {
        match self.reader() {
            Some(mut reader) => reader.above(&self.root, path),
            None => git::above(&self.root, path),
        }
    }
}

/// The checkout a root is in, as git gives it: the root's place, the checkout's top, and the top of each of the
/// repository's checkouts, the main one first (spec WHERE-1; MCP server spec CHK-1, CHK-2, CHK-4).
pub struct Checkout {
    /// The root's folder from the checkout's top, ending in `/`, or empty at the top.
    pub prefix: String,
    /// The checkout's top folder, as `git rev-parse --show-toplevel` prints it.
    pub top: PathBuf,
    /// The top folder of each checkout, as `git worktree list` prints them.
    pub worktrees: Vec<String>,
}

impl Checkout {
    /// The checkout the root is in, worked out each time it is asked (MCP server spec SRV-7). Where the reader
    /// cannot be sure it reads the repository as git would, git answers, and the notice is added (spec WHERE-1).
    pub fn of(root: &Path, notices: &mut Vec<Notice>) -> Result<Self, Stop> {
        match repository(root) {
            Ok(repo) => Ok(Self {
                prefix: place(&repo, root),
                top: shown(repo.workdir().unwrap_or_else(|| repo.git_dir())).into(),
                worktrees: worktrees(&repo),
            }),
            Err(reason) => {
                through_git(&reason, notices);

                Ok(Self {
                    prefix: git::prefix(root)?,
                    top: git::top(root)?,
                    worktrees: git::worktrees(root)?,
                })
            }
        }
    }
}

/// A working tree's repository and index, read in-process.
pub struct Reader {
    /// The repository.
    repo: gix::Repository,
    /// Its index, with no entry marked assume-unchanged and only skip-worktree entries marked up to date, so the
    /// walk takes every other path's kind from the disk, as git does (spec PRES-6).
    index: gix::index::State,
    /// The root's folder from the top of the work tree, ending in `/`, or empty at the top.
    prefix: String,
}

impl Reader {
    /// The reader of the working tree under the root, or why it cannot be sure it reads it as git would
    /// (spec WT-8).
    fn open(root: &Path) -> Result<Self, String> {
        let repo = repository(root)?;
        let index = index(&repo)?;

        Ok(Self {
            prefix: place(&repo, root),
            repo,
            index,
        })
    }

    /// The root's folder from the top of the work tree, ending in `/`, or empty at the top.
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// The spelling the index holds files under when the root is a sub-folder whose path it spells otherwise, for
    /// the file list to stop the run with, as its check through git does; none when it spells it alike (spec
    /// WT-7; reading spec LIST-11).
    pub fn spelling(&self, root: &Path) -> Option<String> {
        if fs::symlink_metadata(root.join(".git")).is_ok() || self.prefix.is_empty() {
            return None;
        }

        let depth = self.prefix.trim_end_matches('/').split('/').count();
        let lowered_prefix = lowered(&self.prefix);

        self.index
            .entries()
            .iter()
            .filter_map(|entry| std::str::from_utf8(entry.path(&self.index)).ok())
            .filter(|path| !path.starts_with(&self.prefix) && lowered(path).starts_with(&lowered_prefix))
            .map(|path| path.split('/').take(depth).collect::<Vec<_>>().join("/"))
            .collect::<BTreeSet<String>>()
            .into_iter()
            .find(|spelling| {
                self.repo
                    .workdir()
                    .is_some_and(|top| one_folder(root, &top.join(spelling)))
            })
    }

    /// The file list's records: every entry of the index under the root, with whether it is missing from the
    /// working tree, then every untracked file and nested repository the walk finds that git does not ignore
    /// (spec WT-1 to WT-3b). The folders and files it could not open are added to the notices.
    pub fn records(&self, root: &Path, notices: &mut Vec<Notice>) -> Result<Vec<Record>, Stop> {
        self.listed(root, notices).map(|(records, _)| records)
    }

    /// The file list's records, as [`Reader::records`] gives them, with how many paths were looked at on disk
    /// to find whether a tracked entry is there (spec PRES-1, PRES-4).
    fn listed(&self, root: &Path, notices: &mut Vec<Notice>) -> Result<(Vec<Record>, usize), Stop> {
        let mut records = Vec::new();
        let mut unopened: Vec<String> = Vec::new();
        let walked = self.walk(self.prefix.trim_end_matches('/'), true)?;
        // Whether each folder the walk reported a tracked entry in can be gone into, from a look at the first.
        let mut folders: HashMap<&str, bool> = HashMap::new();
        let mut looks = 0;

        for entry in self.index.entries() {
            let Some(name) = entry.path(&self.index).strip_prefix(self.prefix.as_bytes()) else {
                continue;
            };
            let Ok(name) = std::str::from_utf8(name) else {
                records.push(Record::Unreadable);

                continue;
            };
            // A skip-worktree entry is missing whatever the disk holds, as git's `S` letter makes it, and whatever
            // the walk reports. An entry the walk reported is there when its folder can be gone into, which a
            // look at the folder's first such entry says; any other is looked at, and is missing when it cannot
            // be, as git's `R` makes it, which says so when nothing is there.
            let missing = entry.flags.contains(Flags::SKIP_WORKTREE) || {
                let reported = walked.tracked.contains(entry.path(&self.index));
                let folder = name.rsplit_once('/').map_or("", |(folder, _)| folder);

                if reported && folders.get(folder) == Some(&true) {
                    false
                } else {
                    looks += 1;

                    let looked = fs::symlink_metadata(root.join(name));

                    if reported {
                        folders.entry(folder).or_insert(looked.is_ok());
                    }

                    match looked {
                        Ok(_) => false,
                        Err(error) => {
                            if !matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) {
                                unopened.push(name.to_owned());
                            }

                            true
                        }
                    }
                }
            };

            records.push(Record::Tracked {
                name: name.to_owned(),
                entry: if entry.mode == Mode::SYMLINK {
                    Entry::Link
                } else if entry.mode == Mode::COMMIT {
                    Entry::Submodule
                } else {
                    Entry::File
                },
                missing,
            });
        }

        for (path, kind) in &walked.untracked {
            let Some(name) = path.strip_prefix(self.prefix.as_bytes()) else {
                continue;
            };
            let Ok(name) = std::str::from_utf8(name) else {
                records.push(Record::Unreadable);

                continue;
            };

            records.push(match *kind {
                entry::Kind::Repository => Record::Nested(name.to_owned()),
                _ => Record::Untracked(name.to_owned()),
            });
        }

        unopened.extend(walked.unopened.iter().filter_map(|folder| {
            let name = folder.strip_prefix(self.prefix.as_bytes())?;

            Some(format!("{}/", String::from_utf8_lossy(name)))
        }));
        unopened.sort();

        if let Some(first) = unopened.first() {
            notices.push(Notice::new(
                NOT_READ,
                None,
                format!(
                    "{} path(s) could not be opened, so the file list leaves out what is in them, as git does; the \
                     first is `{first}`.",
                    unopened.len()
                ),
            ));
        }

        Ok((records, looks))
    }

    /// Which of the paths given, relative to the root, git ignores, with the answer `git check-ignore` gives: a
    /// path the index holds is never ignored, and any other is matched against the ignore rules, a folder above
    /// it that they ignore ignoring it too (spec WT-5).
    fn ignored(&mut self, root: &Path, paths: &[&str]) -> Result<Vec<String>, Stop> {
        let mut found = Vec::new();

        for path in paths {
            // git stops on a path that leaves the work tree: it is asked, so its stop is the one printed.
            let Some(from_top) = from_top(&self.prefix, path) else {
                return git::ignored(root, paths);
            };

            if self.excluded(root, &from_top)? {
                found.push((*path).to_owned());
            }
        }

        Ok(found)
    }

    /// What git says of a path above the root (spec WT-6; reading spec LIST-4).
    fn above(&mut self, root: &Path, path: &str) -> Result<Above, Stop> {
        let Some(from_top) = from_top(&self.prefix, path).filter(|_| !git::leaves_work_tree(&self.prefix, path)) else {
            return Ok(Above::OutsideWorkTree);
        };

        if self.holds(&from_top) || !self.walk(&from_top, false)?.untracked.is_empty() {
            Ok(Above::File)
        } else if self.excluded(root, &from_top)? {
            Ok(Above::Ignored)
        } else {
            Ok(Above::Missing)
        }
    }

    /// Whether the index holds the path, as a file or as a folder of files.
    fn holds(&self, from_top: &str) -> bool {
        self.index.entry_range(from_top.into()).is_some()
            || self
                .index
                .prefixed_entries_range(format!("{from_top}/").as_str().into())
                .is_some()
    }

    /// Whether git ignores a path from the top of the work tree that the index may hold.
    fn excluded(&mut self, root: &Path, from_top: &str) -> Result<bool, Stop> {
        if self.holds(from_top) {
            return Ok(false);
        }

        let top = self
            .repo
            .workdir()
            .map_or_else(|| root.to_path_buf(), Path::to_path_buf);
        let mut stack = self
            .repo
            .excludes(
                &self.index,
                None,
                gix::worktree::stack::state::ignore::Source::WorktreeThenIdMappingIfNotSkipped,
            )
            .map_err(|error| reader_fault(&error))?;
        let segments: Vec<&str> = from_top.split('/').collect();

        for end in 1..=segments.len() {
            let path = segments[..end].join("/");
            let folder =
                end < segments.len() || fs::symlink_metadata(top.join(&path)).is_ok_and(|facts| facts.is_dir());
            let platform = stack
                .at_entry(path.as_str(), Some(if folder { Mode::DIR } else { Mode::FILE }))
                .map_err(|error| reader_fault(&error))?;

            if platform.is_excluded() {
                return Ok(true);
            }
        }

        Ok(false)
    }

    /// The untracked files and nested repositories at or under a path from the top of the work tree that git
    /// does not ignore, the folders under it the walk could not open, and, when asked, the tracked entries it
    /// found on disk (spec PRES-1).
    fn walk(&self, from_top: &str, tracked: bool) -> Result<Walked, Stop> {
        let options = self
            .repo
            .dirwalk_options()
            .map_err(|error| reader_fault(&error))?
            .emit_tracked(tracked)
            .emit_ignored(None)
            .emit_pruned(false)
            .emit_empty_directories(false)
            .emit_untracked(gix::dir::walk::EmissionMode::Matching)
            .recurse_repositories(false)
            .classify_untracked_bare_repositories(false)
            .symlinks_to_directories_are_ignored_like_directories(false);
        let patterns: Vec<BString> = if from_top.is_empty() {
            Vec::new()
        } else {
            vec![format!(":(top,literal){from_top}").into()]
        };
        let mut walked = Walked::default();
        let outcome = self
            .repo
            .dirwalk(&self.index, patterns, &AtomicBool::new(false), options, &mut walked)
            .map_err(|error| reader_fault(&error))?;

        if outcome.dirwalk.read_dir_errors > 0 {
            let top = self.repo.workdir().map_or_else(PathBuf::new, Path::to_path_buf);

            walked
                .entered
                .retain(|folder| fs::read_dir(top.join(folder.to_str_lossy().as_ref())).is_err());
            walked.unopened = std::mem::take(&mut walked.entered);
        } else {
            walked.entered.clear();
        }

        Ok(walked)
    }
}

/// What a walk found.
#[derive(Default)]
struct Walked {
    /// The untracked files, links and nested repositories git does not ignore, each with its kind, by its path
    /// from the top of the work tree.
    untracked: Vec<(BString, entry::Kind)>,
    /// The tracked entries the walk found on disk, by their path from the top of the work tree, when it was asked
    /// for them.
    tracked: HashSet<BString>,
    /// Every folder the walk went into.
    entered: Vec<BString>,
    /// The folders the walk could not open.
    unopened: Vec<BString>,
}

impl Delegate for Walked {
    fn emit(&mut self, entry: EntryRef<'_>, _collapsed: Option<entry::Status>) -> Action {
        // A pipe, a socket or a device is never listed, as git lists none.
        if entry.status == entry::Status::Untracked
            && let Some(kind @ (entry::Kind::File | entry::Kind::Symlink | entry::Kind::Repository)) = entry.disk_kind
        {
            self.untracked.push((entry.rela_path.into_owned(), kind));
        } else if entry.status == entry::Status::Tracked {
            self.tracked.insert(entry.rela_path.into_owned());
        }

        Action::Continue(())
    }

    fn can_recurse(
        &mut self,
        entry: EntryRef<'_>,
        for_deletion: Option<ForDeletionMode>,
        worktree_root_is_repository: bool,
    ) -> bool {
        let recurse = entry.status.can_recurse(
            entry.disk_kind,
            entry.pathspec_match,
            for_deletion,
            worktree_root_is_repository,
        );

        if recurse {
            self.entered.push(entry.rela_path.clone().into_owned());
        }

        recurse
    }
}

/// The repository the root is in, opened with git's pinned settings, or why the reader cannot be sure it reads it
/// as git would (spec WT-4, WT-8).
fn repository(root: &Path) -> Result<gix::Repository, String> {
    if env::var_os(READ_THROUGH_GIT).is_some_and(|value| value == "1") {
        return Err(format!("{READ_THROUGH_GIT}=1 is set"));
    }

    if let Some(reason) = home_differs() {
        return Err(reason);
    }

    let mut discovery = gix::discover::upwards::Options::default().apply_environment();

    // git passes over a ceiling folder that does not hold the root.
    discovery.match_ceiling_dir_or_error = false;
    discovery.cross_fs = env::var_os("GIT_DISCOVERY_ACROSS_FILESYSTEM").is_some_and(|value| truthy(&value));

    let repo = gix::ThreadSafeRepository::discover_opts(root, discovery, |options, _| opened(options))
        .map_err(|error| format!("the reader cannot open the root's repository ({error})"))?
        .to_thread_local();

    if repo.git_dir_trust() != gix::sec::Trust::Full {
        return Err("the repository is owned by another user and safe.directory does not list it".to_owned());
    }

    if repo.workdir().is_none() {
        return Err("the root is not in a work tree".to_owned());
    }

    if let Some(sections) = repo.config_snapshot().plumbing().sections_by_name("extensions") {
        for section in sections {
            for name in section.value_names() {
                let name = name.to_ascii_lowercase();

                if name == "refstorage" {
                    if section.value(&name).is_some_and(|value| value.as_bstr() != "files") {
                        return Err("the repository keeps its references in reftable".to_owned());
                    }
                } else if !EXTENSIONS.contains(&name.as_str()) {
                    return Err(format!(
                        "the repository sets extensions.{name}, which the reader does not read"
                    ));
                }
            }
        }
    }

    Ok(repo)
}

/// The options the reader opens each repository with: the configuration git reads, with its includes, and none
/// that asks git where it is installed; git's pinned settings on top (spec WT-4, DEP-1).
fn opened(options: gix::open::Options) -> gix::open::Options {
    let system = env::var_os("GIT_CONFIG_SYSTEM")
        .map(PathBuf::from)
        .or_else(|| cfg!(unix).then(|| PathBuf::from("/etc/gitconfig")));
    let options = options
        .permissions(gix::open::Permissions {
            config: Config {
                git_binary: false,
                system: system.is_some(),
                git: true,
                user: true,
                env: false,
                includes: true,
            },
            attributes: Attributes {
                git_binary: false,
                system: false,
                git: false,
            },
            // The object database's variables are among those git is started without (`src/git.rs`).
            env: Environment {
                objects: gix::sec::Permission::Deny,
                ..Environment::all()
            },
        })
        .config_overrides(PINNED);

    let options = match system {
        Some(system) => options.system_config_path(system),
        None => options,
    };

    // The variables that point git at another work tree, index or history (`GIT_WORK_TREE`, `GIT_INDEX_FILE`
    // and the like) are not honored: git is started without them, so the root decides the repository.
    options.clone_without_trust()
}

/// Why the reader would find another home folder than git does, on Windows, where git takes `HOMEDRIVE` with
/// `HOMEPATH` before `USERPROFILE` when `HOME` is unset (spec WT-3).
fn home_differs() -> Option<String> {
    if !cfg!(windows) || env::var_os("HOME").is_some() {
        return None;
    }

    let (Some(drive), Some(path)) = (env::var_os("HOMEDRIVE"), env::var_os("HOMEPATH")) else {
        return None;
    };
    let mut gits = drive;

    gits.push(path);

    let gits = PathBuf::from(gits);

    (gits.is_dir() && env::home_dir().is_none_or(|home| home != gits)).then(|| {
        "the home folder git takes, from HOMEDRIVE and HOMEPATH, is not the one the reader would take".to_owned()
    })
}

/// Whether a variable's value is true as git reads a boolean.
fn truthy(value: &OsString) -> bool {
    matches!(
        value.to_string_lossy().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "on"
    )
}

/// The index of the repository, or why the reader does not read it (spec WT-8). A missing index is an empty
/// one, as git takes it.
fn index(repo: &gix::Repository) -> Result<gix::index::State, String> {
    let path = repo.index_path();
    let data = match fs::read(&path) {
        Ok(data) => data,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(gix::index::State::new(repo.object_hash())),
        Err(error) => return Err(format!("the index cannot be read ({error})")),
    };
    let hash = repo.object_hash();
    let length = hash.len_in_bytes();

    // git checks the checksum at the end of the index unless it is all zeros, which `index.skipHash` writes.
    if data.len() > length {
        let (body, stored) = data.split_at(data.len() - length);

        if stored.iter().any(|byte| *byte != 0) {
            let mut hasher = gix::hash::hasher(hash);

            hasher.update(body);

            let computed = hasher
                .try_finalize()
                .map_err(|error| format!("the index's checksum cannot be computed ({error})"))?;

            if computed.as_slice() != stored {
                return Err("the index fails its checksum".to_owned());
            }
        }
    }

    let (mut state, _) = gix::index::State::from_bytes(
        &data,
        filetime::FileTime::now(),
        hash,
        gix::index::decode::Options::default(),
    )
    .map_err(|error| format!("the index does not parse ({error})"))?;

    if state.link().is_some() {
        return Err("the index is a split index".to_owned());
    }

    if state.is_sparse() {
        return Err("the index is a sparse index".to_owned());
    }

    if let Some(top) = repo.workdir() {
        let sparse = repo.config_snapshot().boolean("core.sparseCheckout") == Some(true);

        LeftOut::new(top, sparse).check(&state)?;
    }

    // gix's walk takes the kind of an entry marked up to date or assume-unchanged from the index, where git takes
    // it from the disk, so a file the disk holds as a folder would not be walked into: only a skip-worktree entry,
    // missing whatever the disk holds, is marked up to date, which keeps gix from taking a folder whose tracked
    // files are all skip-worktree for one outside the sparse checkout (spec PRES-6). The reader never writes the
    // index, and no answer it gives reads either mark.
    for entry in state.entries_mut() {
        entry.flags.remove(Flags::ASSUME_VALID);
        entry
            .flags
            .set(Flags::UPTODATE, entry.flags.contains(Flags::SKIP_WORKTREE));
    }

    Ok(state)
}

/// The looks on disk for the paths the index marks skip-worktree, which git and gix's walk take differently where
/// the disk holds something else there than a checkout that left them out (sparse checkout spec SWT-1, SWT-5).
struct LeftOut<'a> {
    /// The top of the work tree.
    top: &'a Path,
    /// Whether `core.sparseCheckout` is on, with which git takes a marked file it finds on disk as any tracked one.
    sparse: bool,
    /// Whether each folder looked at so far, from the top, is there.
    folders: HashMap<&'a BStr, bool>,
    /// How many paths were looked at.
    looks: usize,
}

impl<'a> LeftOut<'a> {
    /// No look made yet, for the work tree with the top given.
    fn new(top: &'a Path, sparse: bool) -> Self {
        Self {
            top,
            sparse,
            folders: HashMap::new(),
            looks: 0,
        }
    }

    /// Looks for every skip-worktree entry of the index, or says why the reader cannot be sure it lists the first
    /// one it would list otherwise than git (sparse checkout spec SWT-1 to SWT-6).
    fn check(&mut self, index: &'a gix::index::State) -> Result<(), String> {
        for entry in index.entries() {
            if entry.flags.contains(Flags::SKIP_WORKTREE) {
                self.entry(entry.path(index), entry.mode == Mode::COMMIT)?;
            }
        }

        Ok(())
    }

    /// Looks for one skip-worktree entry: at each folder above it from the top down, up to one that is not there,
    /// and then at its own path, unless it is a submodule, which git and the walk take alike whatever is there.
    fn entry(&mut self, path: &'a BStr, submodule: bool) -> Result<(), String> {
        for end in path.find_iter("/") {
            if !self.folder(path[..end].as_bstr())? {
                return Ok(());
            }
        }

        if submodule {
            return Ok(());
        }

        match self.look(path)? {
            Some(kind) if kind.is_dir() => Err(format!(
                "`{path}` is a folder on disk, where the index holds a file marked skip-worktree"
            )),
            Some(_) if self.sparse => Err(format!(
                "`{path}` is on disk, where the index marks it left out of the sparse checkout"
            )),
            _ => Ok(()),
        }
    }

    /// Whether a folder above a skip-worktree entry is there, from one look however often it is asked, or that the
    /// disk holds something else at its path.
    fn folder(&mut self, folder: &'a BStr) -> Result<bool, String> {
        if let Some(there) = self.folders.get(folder) {
            return Ok(*there);
        }

        let found = self.look(folder)?;

        if let Some(kind) = found.filter(|kind| !kind.is_dir()) {
            let held = if kind.is_file() {
                "a file"
            } else if kind.is_symlink() {
                "a symbolic link"
            } else {
                "not a folder"
            };

            return Err(format!(
                "`{folder}` is {held} on disk, where the index holds files marked skip-worktree under it"
            ));
        }

        self.folders.insert(folder, found.is_some());

        Ok(found.is_some())
    }

    /// What the disk holds at a path, a link not followed, or none where nothing is there or the system allows no
    /// such name; or why it cannot be looked at (sparse checkout spec SWT-4).
    fn look(&mut self, path: &BStr) -> Result<Option<FileType>, String> {
        let unseen = |error: &dyn std::fmt::Display| {
            format!(
                "`{path}` cannot be looked at ({error}), where the index marks it, or a file under it, skip-worktree"
            )
        };
        let on_disk = gix::path::from_bstr(path).map_err(|error| unseen(&error))?;

        self.looks += 1;

        match fs::symlink_metadata(self.top.join(on_disk)) {
            Ok(found) => Ok(Some(found.file_type())),
            Err(error)
                if matches!(
                    error.kind(),
                    ErrorKind::NotFound | ErrorKind::NotADirectory | ErrorKind::InvalidFilename
                ) =>
            {
                Ok(None)
            }
            Err(error) => Err(unseen(&error)),
        }
    }
}

/// The root's folder from the top of its work tree, ending in `/`, or empty at the top, as `git rev-parse
/// --show-prefix` prints it.
fn place(repo: &gix::Repository, root: &Path) -> String {
    let (Some(top), Ok(root)) = (
        repo.workdir().and_then(|top| fs::canonicalize(top).ok()),
        fs::canonicalize(root),
    ) else {
        return String::new();
    };

    root.strip_prefix(&top).ok().map_or_else(String::new, |inside| {
        inside.components().fold(String::new(), |mut place, segment| {
            place.push_str(&segment.as_os_str().to_string_lossy());
            place.push('/');
            place
        })
    })
}

/// The top folder of each of the repository's checkouts, as `git worktree list` prints them: the main checkout
/// first, then each linked one in the order its folder under the common folder's `worktrees` is read, one whose
/// folder is gone included (spec WHERE-1).
fn worktrees(repo: &gix::Repository) -> Vec<String> {
    let common = repo.common_dir();
    let main = shown(common);
    let mut found = vec![main.strip_suffix("/.git").map_or_else(|| main.clone(), str::to_owned)];
    let Ok(linked) = fs::read_dir(common.join("worktrees")) else {
        return found;
    };

    for entry in linked.filter_map(Result::ok) {
        let Ok(written) = fs::read_to_string(entry.path().join("gitdir")) else {
            continue;
        };
        let written = written.trim_end();

        if written.is_empty() {
            continue;
        }

        let top = written.strip_suffix("/.git").unwrap_or(written);

        found.push(if Path::new(top).is_absolute() {
            top.to_owned()
        } else {
            shown(&entry.path().join(top))
        });
    }

    found
}

/// A path as git prints it: made real where it can be, with forward slashes, and on Windows without the `\\?\`
/// the system adds.
fn shown(path: &Path) -> String {
    let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());

    as_git(&real.to_string_lossy(), &path.to_string_lossy(), cfg!(windows))
}

/// A real path's text as git prints it, given the path it was made from. On Windows the `\\?\` the system adds
/// goes, a network share's `\\?\UNC\server\share` becomes `//server/share`, a drive letter mapped to a share keeps
/// its letter as git does, and backslashes become slashes.
fn as_git(real: &str, given: &str, windows: bool) -> String {
    if !windows {
        return real.strip_prefix(r"\\?\").unwrap_or(real).to_owned();
    }

    let given = given.strip_prefix(r"\\?\").unwrap_or(given);
    let text = match real.strip_prefix(r"\\?\UNC\") {
        Some(share) if [r"\\", "//", r"UNC\"].iter().any(|start| given.starts_with(start)) => format!("//{share}"),
        Some(_) => lexical(given),
        None => real.strip_prefix(r"\\?\").unwrap_or(real).to_owned(),
    };

    text.replace('\\', "/")
}

/// A Windows path's text with its `.` and `..` worked out from the text alone, as git prints a path it was given;
/// a `..` at the drive or after another `..` is kept.
fn lexical(path: &str) -> String {
    let mut segments: Vec<&str> = Vec::new();

    for segment in path.split(['\\', '/']) {
        match segment {
            "." => {}
            ".." if segments
                .last()
                .is_some_and(|last| !last.is_empty() && *last != ".." && !last.ends_with(':')) =>
            {
                segments.pop();
            }
            _ => segments.push(segment),
        }
    }

    segments.join("/")
}

/// A path from the root as a path from the top of the work tree, with `.` and `..` worked out, or none where it
/// leaves the work tree.
fn from_top(prefix: &str, path: &str) -> Option<String> {
    let mut segments: Vec<&str> = prefix.split('/').filter(|segment| !segment.is_empty()).collect();

    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop()?;
            }
            _ => segments.push(segment),
        }
    }

    Some(segments.join("/"))
}

/// Adds the notice of a working tree read through git, unless the run has one already, for whatever reason
/// (spec WT-8, WHERE-1).
fn through_git(reason: &str, notices: &mut Vec<Notice>) {
    let notice = Notice::new(
        THROUGH_GIT,
        None,
        format!("The working tree is read through git, since {reason}."),
    );

    if !notices.iter().any(|held| held.kind() == THROUGH_GIT) {
        notices.push(notice);
    }
}

/// The stop for a reader that failed after it opened the repository, which is a fault.
fn reader_fault(error: &dyn std::fmt::Display) -> Stop {
    Stop::new(format!(
        "the working tree cannot be read in-process ({error}); set {READ_THROUGH_GIT}=1 to read it through git, \
         and report it"
    ))
}

#[cfg(test)]
mod tests;
