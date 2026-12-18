//! The passes on threads: which files the pre-read reads, that the results of the pre-read and of the
//! parse don't depend on the number of threads or on threads that could not start, that a panic is kept
//! in its item's place, and how many threads they take (parallel reading spec PTEST-1, PTEST-1a,
//! PTEST-1b; duplicates at fallow's time spec THR-2, THR-7).

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, ErrorKind};
use std::num::NonZeroUsize;
use std::panic;
use std::path::PathBuf;

use super::{ahead, bytes, kept, one, taken, threads, wanted};
use crate::duplication::Lens;
use crate::files::{File, Kind};
use crate::imports::Depth;
use crate::tree::Tree;
use crate::work_tree::WorkTree;

/// What reading one file gave, in a form two readings can be compared by: its bytes, or its error's
/// kind, since `io::Error` can't be compared.
type Seen = Option<Result<Vec<u8>, ErrorKind>>;

/// Which threads are refused, in words, and the refusal: whether the thread of each number may start.
type Refusal = (&'static str, fn(usize) -> bool);

/// A folder of the test's own under the system's temporary folder, removed when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// A new, empty folder named for the test and this process.
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("yak-analyzer-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);

        fs::create_dir_all(&path).expect("the folder can be made");

        Self(path)
    }

    /// Writes a file at the path given, from the folder, making its folders.
    fn write(&self, path: &str, content: &str) {
        let full = self.0.join(path);

        fs::create_dir_all(full.parent().expect("a file has a folder")).expect("the folders can be made");
        fs::write(full, content).expect("the file can be written");
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A tracked file of the list.
fn listed(path: &str, kind: Kind) -> File {
    File {
        path: path.to_owned(),
        kind,
        tracked: true,
    }
}

/// A project of twelve scripts, a script declared as data, a `package.json`, a listed script that is
/// gone and a folder named like a script, with its file list in path order.
fn project(folder: &Folder) -> Vec<File> {
    let mut files: Vec<File> = (0..12)
        .map(|number| {
            let path = format!("src/f{number:02}.ts");

            folder.write(&path, &format!("export const n{number} = {number};\n"));

            listed(&path, Kind::Script)
        })
        .collect();

    folder.write("src/data.ts", "export const data = 1;\n");
    folder.write("package.json", "{}\n");
    fs::create_dir_all(folder.0.join("src/folder.ts")).expect("the folder can be made");
    files.push(listed("src/data.ts", Kind::Script));
    files.push(listed("package.json", Kind::Manifest));
    files.push(listed("src/gone.ts", Kind::Script));
    files.push(listed("src/folder.ts", Kind::Script));
    files.sort_by(|one, other| one.path.cmp(&other.path));

    files
}

/// The files declared as data in `project`.
fn data() -> BTreeSet<String> {
    BTreeSet::from(["src/data.ts".to_owned()])
}

/// What the pre-read gave, as it can be compared.
fn seen(results: Vec<super::Slot<io::Result<Vec<u8>>>>) -> Vec<Seen> {
    results
        .into_iter()
        .map(|result| taken(result).map(|bytes| bytes.map_err(|error| error.kind())))
        .collect()
}

/// Reads ahead on the number of threads given, starting those `may_start` lets start, as the pre-read
/// does.
fn read_ahead(
    tree: &Tree,
    files: &[&File],
    count: usize,
    may_start: fn(usize) -> bool,
) -> Vec<super::Slot<io::Result<Vec<u8>>>> {
    ahead(files, count, may_start, |file| tree.read(&file.path))
}

/// Reading each file one after another, as the loop did before the pre-read.
fn one_by_one(tree: &Tree, files: &[&File]) -> Vec<Seen> {
    files
        .iter()
        .map(|file| Some(tree.read(&file.path).map_err(|error| error.kind())))
        .collect()
}

#[test]
fn reads_ahead_only_the_files_the_loop_reads() {
    let folder = Folder::new("wanted");
    let files = project(&folder);
    let data = data();
    let paths: Vec<&str> = wanted(&files, &data).iter().map(|file| file.path.as_str()).collect();

    assert_eq!(paths.len(), 14, "{paths:?}");
    assert!(!paths.contains(&"src/data.ts"), "a data file is never read: {paths:?}");
    assert!(
        !paths.contains(&"package.json"),
        "a `package.json` is not a script: {paths:?}"
    );
    assert!(
        paths.contains(&"src/gone.ts") && paths.contains(&"src/folder.ts"),
        "{paths:?}"
    );
}

#[test]
fn gives_the_same_results_in_the_same_places_whatever_the_number_of_threads() {
    let folder = Folder::new("threads");
    let files = project(&folder);
    let data = data();
    let wanted = wanted(&files, &data);
    let tree = Tree::working(WorkTree::open(folder.0.clone(), &mut Vec::new()));
    let expected = one_by_one(&tree, &wanted);
    let place = |path: &str| {
        wanted
            .iter()
            .position(|file| file.path == path)
            .expect("the file is wanted")
    };

    assert_eq!(expected[place("src/gone.ts")], Some(Err(ErrorKind::NotFound)));
    assert!(
        matches!(expected[place("src/folder.ts")], Some(Err(_))),
        "a folder cannot be read as a file"
    );

    for count in [1, 2, 3, 8] {
        assert_eq!(
            seen(read_ahead(&tree, &wanted, count, |_| true)),
            expected,
            "{count} threads"
        );
    }
}

#[test]
fn reads_every_file_when_threads_cannot_start() {
    let folder = Folder::new("refused");
    let files = project(&folder);
    let data = data();
    let wanted = wanted(&files, &data);
    let tree = Tree::working(WorkTree::open(folder.0.clone(), &mut Vec::new()));
    let expected = one_by_one(&tree, &wanted);
    let refusals: [Refusal; 2] = [("every thread", |_| false), ("the second thread", |number| number != 2)];

    for (refused, may_start) in refusals {
        assert_eq!(
            seen(read_ahead(&tree, &wanted, 4, may_start)),
            expected,
            "{refused} refused"
        );
    }
}

#[test]
fn parses_to_the_same_results_in_the_same_places_whatever_the_number_of_threads() {
    let folder = Folder::new("parse");
    let mut files = project(&folder);

    folder.write("src/broken.ts", "const = ;\n");
    folder.write(
        "src/Panel.vue",
        "<template><p>one</p></template>\n<script lang=\"ts\">\nexport const a = 1;\n</script>\n",
    );
    files.push(listed("src/broken.ts", Kind::Script));
    files.push(listed("src/Panel.vue", Kind::Vue));
    files.sort_by(|one, other| one.path.cmp(&other.path));

    let data = data();
    let wanted = wanted(&files, &data);
    let tree = Tree::working(WorkTree::open(folder.0.clone(), &mut Vec::new()));
    let read = bytes(&tree, &wanted, 1);
    let pairs: Vec<(&File, io::Result<Vec<u8>>)> = wanted.iter().copied().zip(read).collect();
    let lens = Lens::default();
    let parse =
        |(file, bytes): &(&File, io::Result<Vec<u8>>)| format!("{:?}", one(file, bytes, Some(&lens), Depth::Whole));
    // Parsing each file one after another, as the loop did before the parse on threads.
    let expected: Vec<String> = pairs.iter().map(parse).collect();

    assert!(
        expected.iter().any(|shown| shown.starts_with("Err(Broken")),
        "{expected:?}"
    );
    assert!(
        expected.iter().any(|shown| shown.starts_with("Err(Gone")),
        "{expected:?}"
    );

    for count in [1, 2, 3, 8] {
        let parsed: Vec<Option<String>> = ahead(&pairs, count, |_| true, parse).into_iter().map(taken).collect();

        assert_eq!(
            parsed,
            expected.iter().cloned().map(Some).collect::<Vec<_>>(),
            "{count} threads"
        );
    }
}

#[test]
fn keeps_a_panic_in_its_items_place_and_passes_it_on_when_the_item_is_taken() {
    let items: Vec<usize> = (0..6).collect();
    let slots = ahead(
        &items,
        3,
        |_| true,
        |&item| {
            assert_ne!(item, 2, "the item that panics");

            item * 10
        },
    );
    let mut slots = slots.into_iter();

    // The items before and after the panic keep their results.
    assert_eq!(taken(slots.next().flatten()), Some(0));

    let rest: Vec<_> = slots.collect();
    let passed_on = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        rest.into_iter().map(taken).collect::<Vec<Option<usize>>>()
    }));

    assert!(passed_on.is_err(), "taking the item that panicked passes the panic on");
}

#[test]
fn keeps_a_panics_line_only_while_working_on_an_item_of_a_pass() {
    assert!(!kept("a line outside every pass"));

    let inside: Vec<Option<bool>> = ahead(&[1, 2, 3], 2, |_| true, |_| kept("a line inside a pass"))
        .into_iter()
        .map(taken)
        .collect();

    assert_eq!(inside, [Some(true), Some(true), Some(true)]);
    assert!(!kept("a line after the pass"));
}

#[test]
fn counts_the_threads_from_the_machine_and_the_files() {
    let sixteen = || Ok(NonZeroUsize::new(16).expect("16 is not 0"));
    let unknown = || Err(io::Error::other("the parallelism is unknown"));

    assert_eq!(threads(unknown(), 2_744), 1);
    assert_eq!(threads(sixteen(), 3), 3);
    assert_eq!(threads(sixteen(), 2_744), 16);
    assert_eq!(threads(sixteen(), 0), 0);
    assert_eq!(threads(unknown(), 0), 0);
}
