//! Reading a store's projects: which files each reader is given, in which order the projects are read,
//! when each reader is shut down, and how a project is skipped (yak-graph spec READ-4, PROTO-5, SKIP-1 to
//! SKIP-3, FACT-5).

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use super::{BUILT_IN, Read, Reading, Skip, read, read_with};
use crate::facts::{Facts, File};
use crate::hand_off::store::{self, Project, Start, Store, Supply};
use crate::readers::{Outcome, Reader, Request};

/// A git repository of the test's own under the system's temporary folder, removed when the test ends.
struct Repository(PathBuf);

impl Repository {
    /// A new repository named for the test and this process, holding the files given, none committed.
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let path = std::env::temp_dir().join(format!("yak-analyzer-run-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);

        fs::create_dir_all(&path).expect("the folder can be made");

        for (file, content) in files {
            let full = path.join(file);

            fs::create_dir_all(full.parent().expect("a file has a folder")).expect("the folders can be made");
            fs::write(full, content).expect("the file can be written");
        }

        let made = Command::new("git")
            .args(["init", "--quiet"])
            .current_dir(&path)
            .status()
            .expect("git can be started");

        assert!(made.success(), "git can make a repository");

        Self(path)
    }
}

impl Drop for Repository {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A reader that records each project and files it is asked to read, and answers as its function says.
struct Fake {
    /// Each project asked for, with the paths of the files it was given.
    asked: Vec<(String, Vec<String>)>,
    /// How many projects it had been asked for when it was shut down, once it was.
    finished_after: Option<usize>,
    /// Its answer for the project of an id.
    answer: fn(&str) -> Outcome,
}

impl Fake {
    /// A reader that answers as the function given says.
    fn new(answer: fn(&str) -> Outcome) -> Self {
        Self {
            asked: Vec::new(),
            finished_after: None,
            answer,
        }
    }

    /// The ids of the projects it was asked for.
    fn ids(&self) -> Vec<&str> {
        self.asked.iter().map(|(id, _)| id.as_str()).collect()
    }
}

impl Reader for Fake {
    fn read(&mut self, request: &Request<'_>) -> Outcome {
        self.asked.push((
            request.project.id.clone(),
            request.listing.files.iter().map(|file| file.path.clone()).collect(),
        ));

        (self.answer)(&request.project.id)
    }

    fn finish(&mut self) {
        self.finished_after = Some(self.asked.len());
    }
}

/// An answer of no facts.
fn nothing(_: &str) -> Outcome {
    Outcome::Read(Facts::default())
}

/// A project of the id given, read from the folder given.
fn project(id: &str, root: PathBuf) -> Project {
    Project {
        id: id.to_owned(),
        root,
        folders: vec![".".to_owned()],
        truncated: false,
        stacks: Vec::new(),
        rules: Vec::new(),
    }
}

/// A reader entry of the name, extensions and supplies given.
fn entry(name: &str, extensions: &[&str], supplies: &[Supply]) -> store::Reader {
    store::Reader {
        name: name.to_owned(),
        version: "1.0.0".to_owned(),
        extensions: extensions.iter().map(|extension| (*extension).to_owned()).collect(),
        file_names: Vec::new(),
        runtime: ".NET 10 runtime".to_owned(),
        supplies: supplies.to_vec(),
        start: Start::Command {
            command: vec![format!("{name}-reader")],
            update: format!("yak tools update {name}"),
        },
    }
}

/// A store of the projects and readers given.
fn store(projects: Vec<Project>, readers: Vec<store::Reader>) -> Store {
    Store {
        name: "acme".to_owned(),
        projects,
        readers,
    }
}

/// A project and files asked for: the id and the paths.
fn asked(id: &str, paths: &[&str]) -> (String, Vec<String>) {
    (id.to_owned(), paths.iter().map(|path| (*path).to_owned()).collect())
}

#[test]
fn gives_each_reader_the_files_its_extensions_take_in_the_order_of_the_projects() {
    let api = Repository::new(
        "takes-api",
        &[
            ("src/Items.CS", "class Items {}"),
            ("db/get_item.sql", "create procedure get_item as select 1"),
            ("db/items.seed.sql", "insert into items values (1)"),
            ("deploy/app.yaml", "name: api"),
            ("pnpm-workspace.yaml", "packages: []"),
            ("notes.txt", "notes"),
        ],
    );
    let web = Repository::new(
        "takes-web",
        &[
            ("src/app.ts", "export const a = 1;\n"),
            ("src/Page.cs", "class Page {}"),
        ],
    );
    let store = store(
        vec![project("acme/web", web.0.clone()), project("acme/api", api.0.clone())],
        vec![
            entry("csharp", &[".cs"], &[Supply::Route, Supply::Package]),
            entry("sql", &[".sql"], &[Supply::Procedure]),
            entry("seed", &[".seed.sql"], &[]),
            entry("yaml", &[".yaml"], &[]),
            entry("python", &[".py"], &[]),
        ],
    );
    let mut built_in = Fake::new(nothing);
    let mut readers: Vec<Fake> = (0..5).map(|_| Fake::new(nothing)).collect();
    let reads = {
        let mut asked: Vec<&mut dyn Reader> = readers.iter_mut().map(|reader| reader as &mut dyn Reader).collect();

        read_with(&store, &mut built_in, &mut asked)
    };

    assert_eq!(
        reads.iter().map(|read| read.id.as_str()).collect::<Vec<_>>(),
        ["acme/api", "acme/web"]
    );
    assert!(reads.iter().all(|read| read.skips.is_empty() && read.unread.is_empty()));
    assert_eq!(built_in.ids(), ["acme/api", "acme/web"]);
    assert_eq!(
        readers.iter().map(|reader| reader.asked.clone()).collect::<Vec<_>>(),
        [
            vec![
                asked("acme/api", &["src/Items.CS"]),
                asked("acme/web", &["src/Page.cs"])
            ],
            vec![asked("acme/api", &["db/get_item.sql"])],
            vec![asked("acme/api", &["db/items.seed.sql"])],
            vec![asked("acme/api", &["deploy/app.yaml"])],
            Vec::new(),
        ]
    );
    // Each reader is shut down once it has read the last project it takes; one no project needs never is.
    assert_eq!(
        readers.iter().map(|reader| reader.finished_after).collect::<Vec<_>>(),
        [Some(2), Some(1), Some(1), Some(1), None]
    );
}

#[test]
fn skips_a_project_in_part_for_a_reader_that_cannot_read_it_and_keeps_the_rest() {
    let api = Repository::new("part-api", &[("src/Items.cs", "class Items {}")]);
    let web = Repository::new("part-web", &[("src/Page.cs", "class Page {}")]);
    let store = store(
        vec![project("acme/api", api.0.clone()), project("acme/web", web.0.clone())],
        vec![entry("csharp", &[".cs"], &[Supply::Route, Supply::Package])],
    );
    let mut built_in = Fake::new(nothing);
    let mut csharp = Fake::new(|id| {
        if id == "acme/api" {
            Outcome::Skipped("the reader `csharp` could not read the project `acme/api`: no project file".to_owned())
        } else {
            Outcome::Read(Facts {
                files: vec![File {
                    path: "src/Page.cs".to_owned(),
                    ..File::default()
                }],
                ..Facts::default()
            })
        }
    });
    let reads = read_with(&store, &mut built_in, &mut [&mut csharp as &mut dyn Reader]);

    assert_eq!(
        reads,
        [
            Read {
                id: "acme/api".to_owned(),
                facts: Facts::default(),
                skips: vec![Skip::Part {
                    reader: "csharp".to_owned(),
                    line: "the reader `csharp` could not read the project `acme/api`: no project file".to_owned(),
                }],
                unread: vec![Supply::Route, Supply::Package],
            },
            Read {
                id: "acme/web".to_owned(),
                facts: Facts {
                    files: vec![File {
                        path: "src/Page.cs".to_owned(),
                        ..File::default()
                    }],
                    ..Facts::default()
                },
                skips: Vec::new(),
                unread: Vec::new(),
            },
        ]
    );
}

#[test]
fn skips_a_project_whole_when_git_cannot_list_its_files() {
    let missing = std::env::temp_dir().join(format!("yak-analyzer-run-missing-{}", std::process::id()));
    let store = store(
        vec![project("acme/api", missing.clone())],
        vec![entry("sql", &[".sql"], &[Supply::Procedure])],
    );
    let mut built_in = Fake::new(nothing);
    let mut sql = Fake::new(nothing);
    let reads = read_with(&store, &mut built_in, &mut [&mut sql as &mut dyn Reader]);

    assert_eq!(
        reads,
        [Read {
            id: "acme/api".to_owned(),
            facts: Facts::default(),
            skips: vec![Skip::Whole(format!(
                "the root {} is not a folder; run the analyzer in a checkout, or hand it a hand-off file that names \
                 one",
                missing.display()
            ))],
            unread: vec![Supply::Route, Supply::Call, Supply::Package, Supply::Procedure],
        }]
    );
    assert!(built_in.asked.is_empty() && sql.asked.is_empty());
}

#[test]
fn gives_a_file_a_readers_file_names_name_to_that_reader_before_any_that_takes_its_extension() {
    let api = Repository::new(
        "takes-names",
        &[
            ("pyproject.toml", "[project]\nname = \"api\"\n"),
            ("requirements.txt", "flask\n"),
            ("deploy/Requirements-Dev.TXT", "pytest\n"),
            ("Cargo.toml", "[package]\n"),
            ("notes.txt", "notes"),
            ("app.py", "print('api')\n"),
        ],
    );
    let python = store::Reader {
        file_names: vec!["pyproject.toml".to_owned(), "requirements*.txt".to_owned()],
        ..entry("python", &[".py"], &[])
    };
    let store = store(
        vec![project("acme/api", api.0.clone())],
        vec![entry("text", &[".txt", ".toml"], &[]), python],
    );
    let mut built_in = Fake::new(nothing);
    let mut readers: Vec<Fake> = (0..2).map(|_| Fake::new(nothing)).collect();

    {
        let mut asked: Vec<&mut dyn Reader> = readers.iter_mut().map(|reader| reader as &mut dyn Reader).collect();

        read_with(&store, &mut built_in, &mut asked);
    }

    // A name is compared letter case aside, and wins over an extension another entry takes (yak-graph
    // Python spec HOX-1).
    assert_eq!(
        readers.iter().map(|reader| reader.asked.clone()).collect::<Vec<_>>(),
        [
            vec![asked("acme/api", &["Cargo.toml", "notes.txt"])],
            vec![asked(
                "acme/api",
                &[
                    "app.py",
                    "deploy/Requirements-Dev.TXT",
                    "pyproject.toml",
                    "requirements.txt"
                ]
            )],
        ]
    );
}

#[test]
fn reads_with_the_built_in_reader_and_passes_on_why_a_reader_cannot_be_started() {
    let web = Repository::new(
        "built-in",
        &[
            ("src/app.ts", "export const a = 1;\n"),
            ("tools/build.py", "print('built')\n"),
        ],
    );
    let python = store::Reader {
        start: Start::Unavailable {
            reason: "no reader reads Python yet".to_owned(),
            fix: None,
        },
        ..entry("python", &[".py"], &[])
    };
    let store = store(vec![project("acme/web", web.0.clone())], vec![python]);
    let Reading { reads, spent } = read(&store, &std::env::temp_dir()).expect("git can be started");

    assert_eq!(reads.len(), 1);
    // The time each reader took, the built-in reader's first (yak-graph spec SPEED-1).
    assert_eq!(
        spent.iter().map(|spent| spent.reader.as_str()).collect::<Vec<_>>(),
        [BUILT_IN, "python"]
    );
    assert_eq!(
        reads[0]
            .facts
            .files
            .iter()
            .map(|file| file.path.as_str())
            .collect::<Vec<_>>(),
        ["src/app.ts"]
    );
    assert_eq!(
        reads[0].skips,
        [Skip::Part {
            reader: "python".to_owned(),
            line: "no reader reads Python yet".to_owned(),
        }]
    );
    assert_eq!(reads[0].unread, Vec::<Supply>::new());
}
