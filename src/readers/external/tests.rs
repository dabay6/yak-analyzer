//! A reader program's session, with readers played by a thread over pipes and with real programs that are
//! not found or exit (yak-graph spec PROTO-1 to PROTO-5, SKIP-2, SKIP-3).

use std::env;
use std::io::{self, BufRead as _, BufReader, PipeReader, PipeWriter, Write as _};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use super::{External, LONGEST_LINE, Limits, Session, State};
use crate::facts::Ecosystem;
use crate::facts::{Declaration, Facts, File, Note, Published, SymbolKind, Unparsed};
use crate::files::{File as Listed, Kind, Listing};
use crate::hand_off::store::{self, Project, Start, Supply};
use crate::readers::protocol::{hello, read, shutdown};
use crate::readers::{Outcome, Reader, Request};
use crate::work_tree::WorkTree;

/// The `hello` of the reader the tests' entry names, its extension written in upper case.
const HELLO: &str = r#"{"type":"hello","protocols":[1],"name":"csharp","version":"1.0.0","extensions":[".CS"]}"#;

/// The fix for a failure after the `hello`.
const UPDATE: &str = "run `yak tools update csharp`, and if it fails again, report the failure with the lines shown";

/// The fix for a reader that is not found or exits before its `hello`.
const RUNTIME: &str = "install the .NET 10 runtime, then run `yak tools update csharp`";

/// A reader played by a thread: what it hears from the analyzer, and what it says back.
struct Played {
    /// The analyzer's messages.
    input: BufReader<PipeReader>,
    /// The reader's standard output.
    output: PipeWriter,
    /// The reader's standard error.
    errors: PipeWriter,
    /// Where each message heard is sent, for the test to read.
    heard: Sender<String>,
}

impl Played {
    /// The analyzer's next message, or nothing once it closed the reader's input.
    fn hear(&mut self) -> Option<String> {
        let mut line = String::new();

        match self.input.read_line(&mut line) {
            Ok(0) | Err(_) => None,
            Ok(_) => {
                let line = line.trim_end().to_owned();
                let _ = self.heard.send(line.clone());

                Some(line)
            }
        }
    }

    /// Hears every message until the analyzer closes the reader's input.
    fn hear_to_the_end(&mut self) {
        while self.hear().is_some() {}
    }

    /// Writes a line on standard output.
    fn say(&mut self, line: &str) {
        let _ = writeln!(self.output, "{line}");
    }

    /// Writes a line on standard error.
    fn complain(&mut self, line: &str) {
        let _ = writeln!(self.errors, "{line}");
    }
}

/// A session with a reader the script given plays, and the messages it hears.
fn played(script: impl FnOnce(&mut Played) + Send + 'static) -> (Session, Receiver<String>) {
    let (input, analyzer_input) = io::pipe().expect("a pipe can be made");
    let (analyzer_output, output) = io::pipe().expect("a pipe can be made");
    let (analyzer_errors, errors) = io::pipe().expect("a pipe can be made");
    let (heard, messages) = mpsc::channel();

    thread::spawn(move || {
        script(&mut Played {
            input: BufReader::new(input),
            output,
            errors,
            heard,
        });
    });

    (
        Session::over(analyzer_input, analyzer_output, analyzer_errors, None),
        messages,
    )
}

/// The hand-off file's entry for the reader `csharp` 1.0.0, started with the command given.
fn entry(command: &[&str]) -> store::Reader {
    store::Reader {
        name: "csharp".to_owned(),
        version: "1.0.0".to_owned(),
        extensions: vec![".cs".to_owned()],
        file_names: Vec::new(),
        runtime: ".NET 10 runtime".to_owned(),
        supplies: vec![Supply::Route, Supply::Package],
        start: Start::Command {
            command: command.iter().map(|word| (*word).to_owned()).collect(),
            update: "yak tools update csharp".to_owned(),
        },
    }
}

/// The reader of an entry, started with the session given.
fn external(entry: &store::Reader, session: Session, limits: Limits) -> External<'_> {
    External {
        entry,
        home: PathBuf::new(),
        limits,
        state: State::Started(session),
        starting: Duration::ZERO,
    }
}

/// A project of the id and root given.
fn project(id: &str, root: &str) -> Project {
    Project {
        id: id.to_owned(),
        root: PathBuf::from(root),
        folders: vec![".".to_owned()],
        truncated: false,
        stacks: Vec::new(),
        rules: Vec::new(),
    }
}

/// A file list of the paths given.
fn listing(paths: &[&str]) -> Listing {
    Listing {
        files: paths
            .iter()
            .map(|path| Listed {
                path: (*path).to_owned(),
                kind: Kind::Other,
                tracked: true,
            })
            .collect(),
        ..Listing::default()
    }
}

/// What the reader given makes of one project, `acme/api` at `/work/api`, with the files given.
fn ask(reader: &mut dyn Reader, paths: &[&str]) -> Outcome {
    reader.read(&Request {
        project: &project("acme/api", "/work/api"),
        listing: &listing(paths),
        work: &WorkTree::open("/work/api".into(), &mut Vec::new()),
    })
}

#[test]
fn reads_each_project_in_one_session_and_shuts_it_down_after_the_last() {
    let entry = entry(&["csharp-reader"]);
    let (session, heard) = played(|reader| {
        reader.hear();
        reader.say(HELLO);
        reader.hear();
        reader.say(
            r#"{"type":"file","path":"src/Items.cs","declarations":[{"kind":"type","name":"Items","namespace":"Api","line":3}]}"#,
        );
        reader.say(r#"{"type":"unparsed","path":"src/Broken.cs","reason":"line 2: } expected"}"#);
        reader.say(r#"{"type":"note","path":"src/Items.cs","text":"a condition is not followed"}"#);
        reader.say(r#"{"type":"published","ecosystem":"nuget","name":"Acme.Api","file":"Api.csproj","line":4}"#);
        reader.say(r#"{"type":"done"}"#);
        reader.hear();
        reader.say(r#"{"type":"done"}"#);
        reader.hear();
    });
    let mut reader = external(&entry, session, Limits::STANDARD);
    let first = ask(&mut reader, &["src/Items.cs", "src/Broken.cs"]);
    let second = reader.read(&Request {
        project: &project("acme/jobs", "/work/jobs"),
        listing: &listing(&["src/Run.cs"]),
        work: &WorkTree::open("/work/jobs".into(), &mut Vec::new()),
    });

    reader.finish();

    assert_eq!(
        first,
        Outcome::Read(Facts {
            files: vec![File {
                path: "src/Items.cs".to_owned(),
                declarations: vec![Declaration {
                    kind: SymbolKind::Type,
                    name: "Items".to_owned(),
                    namespace: Some("Api".to_owned()),
                    within: None,
                    arity: 0,
                    line: 3,
                }],
                ..File::default()
            }],
            published: vec![Published {
                ecosystem: Ecosystem::NuGet,
                name: "Acme.Api".to_owned(),
                version: None,
                file: "Api.csproj".to_owned(),
                line: 4,
                entries: Vec::new(),
                modules: Vec::new(),
            }],
            dependencies: Vec::new(),
            unparsed: vec![Unparsed {
                path: "src/Broken.cs".to_owned(),
                reason: "line 2: } expected".to_owned(),
            }],
            notes: vec![Note {
                path: "src/Items.cs".to_owned(),
                text: "a condition is not followed".to_owned(),
            }],
        })
    );
    assert_eq!(second, Outcome::Read(Facts::default()));
    assert_eq!(
        heard.iter().collect::<Vec<String>>(),
        [
            hello(),
            read(Path::new("/work/api"), &["src/Broken.cs", "src/Items.cs"]),
            read(Path::new("/work/jobs"), &["src/Run.cs"]),
            shutdown(),
        ]
    );
}

#[test]
fn skips_only_the_project_a_failed_answer_names() {
    let entry = entry(&["csharp-reader"]);
    let (session, _) = played(|reader| {
        reader.hear();
        reader.say(HELLO);
        reader.hear();
        reader.say(r#"{"type":"failed","reason":"the project file cannot be read"}"#);
        reader.hear();
        reader.say(r#"{"type":"done"}"#);
        reader.hear_to_the_end();
    });
    let mut reader = external(&entry, session, Limits::STANDARD);

    assert_eq!(
        [ask(&mut reader, &["src/Items.cs"]), ask(&mut reader, &["src/Items.cs"])],
        [
            Outcome::Skipped(format!(
                "the reader `csharp` could not read the project `acme/api`: the project file cannot be read; {UPDATE}"
            )),
            Outcome::Read(Facts::default()),
        ]
    );
}

#[test]
fn ends_a_reader_that_breaks_the_protocol_and_skips_each_project_after_with_the_same_line() {
    let entry = entry(&["csharp-reader"]);
    let (session, heard) = played(|reader| {
        reader.hear();
        reader.say(HELLO);
        reader.hear();
        reader.complain("reading src/Items.cs");
        reader.say("{not json");
        reader.hear_to_the_end();
    });
    let mut reader = external(&entry, session, Limits::STANDARD);
    let line = format!(
        "the reader `csharp` broke the reader protocol: a line is not JSON (key must be a string at line 1 column \
         2), and its last lines on standard error were: reading src/Items.cs; {UPDATE}"
    );

    assert_eq!(
        [ask(&mut reader, &["src/Items.cs"]), ask(&mut reader, &["src/Items.cs"])],
        [Outcome::Skipped(line.clone()), Outcome::Skipped(line)]
    );
    assert_eq!(
        heard.iter().collect::<Vec<String>>(),
        [hello(), read(Path::new("/work/api"), &["src/Items.cs"])]
    );
}

#[test]
fn breaks_off_a_reader_that_gives_facts_of_a_file_it_was_not_given() {
    let entry = entry(&["csharp-reader"]);
    let (session, _) = played(|reader| {
        reader.hear();
        reader.say(HELLO);
        reader.hear();
        reader.say(r#"{"type":"file","path":"src/Other.cs"}"#);
        reader.hear_to_the_end();
    });
    let mut reader = external(&entry, session, Limits::STANDARD);

    assert_eq!(
        ask(&mut reader, &["src/Items.cs"]),
        Outcome::Skipped(format!(
            "the reader `csharp` broke the reader protocol: it gave facts of `src/Other.cs`, a file it was not given; \
             {UPDATE}"
        ))
    );
}

#[test]
fn ends_a_reader_that_says_no_hello_in_time() {
    let entry = entry(&["csharp-reader"]);
    let (session, _) = played(Played::hear_to_the_end);
    let limits = Limits {
        hello: Duration::from_millis(100),
        ..Limits::STANDARD
    };
    let mut reader = external(&entry, session, limits);

    assert_eq!(
        ask(&mut reader, &["src/Items.cs"]),
        Outcome::Skipped(format!(
            "the reader `csharp` said no hello within 100 milliseconds; {UPDATE}"
        ))
    );
}

#[test]
fn ends_a_reader_that_stops_reading_its_input_when_the_read_limit_passes() {
    let entry = entry(&["csharp-reader"]);
    let (session, _) = played(|reader| {
        reader.hear();
        reader.say(HELLO);
        thread::sleep(Duration::from_secs(30));
    });
    let limits = Limits {
        read: Duration::from_millis(200),
        ..Limits::STANDARD
    };
    let mut reader = external(&entry, session, limits);
    let paths: Vec<String> = (0..100_000).map(|number| format!("src/File{number:06}.cs")).collect();
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();

    assert_eq!(
        ask(&mut reader, &paths),
        Outcome::Skipped(format!(
            "the reader `csharp` did not finish reading the project `acme/api` within 200 milliseconds; {UPDATE}"
        ))
    );
}

#[test]
fn ends_a_reader_whose_line_on_standard_output_is_too_long() {
    let entry = entry(&["csharp-reader"]);
    let longest = usize::try_from(LONGEST_LINE).expect("the longest line fits in memory");
    let (session, _) = played(move |reader| {
        reader.hear();
        reader.say(HELLO);
        reader.hear();
        let _ = reader.output.write_all("x".repeat(longest + 1).as_bytes());
        reader.hear_to_the_end();
    });
    let mut reader = external(&entry, session, Limits::STANDARD);

    assert_eq!(
        ask(&mut reader, &["src/Items.cs"]),
        Outcome::Skipped(format!(
            "the reader `csharp` broke the reader protocol: a line is longer than 16 MiB; {UPDATE}"
        ))
    );
}

#[test]
fn reads_a_line_of_the_longest_length_whichever_its_ending() {
    let entry = entry(&["csharp-reader"]);
    let longest = usize::try_from(LONGEST_LINE).expect("the longest line fits in memory");
    let (session, _) = played(move |reader| {
        reader.hear();
        reader.say(HELLO);
        reader.hear();
        let _ = reader
            .output
            .write_all(format!("{}\r\n", "x".repeat(longest)).as_bytes());
        reader.hear_to_the_end();
    });
    let mut reader = external(&entry, session, Limits::STANDARD);

    assert_eq!(
        ask(&mut reader, &["src/Items.cs"]),
        Outcome::Skipped(format!(
            "the reader `csharp` broke the reader protocol: a line is not JSON (expected value at line 1 column 1); \
             {UPDATE}"
        ))
    );
}

#[test]
fn keeps_only_the_start_of_a_long_line_on_standard_error() {
    let entry = entry(&["csharp-reader"]);
    let (session, _) = played(|reader| {
        reader.hear();
        reader.complain(&format!("{}{}", "y".repeat(1024), "z".repeat(5000)));
        reader.complain("the last line");
    });
    let mut reader = external(&entry, session, Limits::STANDARD);

    assert_eq!(
        ask(&mut reader, &["src/Items.cs"]),
        Outcome::Skipped(format!(
            "the reader `csharp` exited before it said hello, and its last lines on standard error were: {} | the \
             last line; {RUNTIME}",
            "y".repeat(1024)
        ))
    );
}

#[test]
fn keeps_the_last_twenty_lines_of_standard_error_of_a_reader_that_exits_before_its_hello() {
    let entry = entry(&["csharp-reader"]);
    let (session, _) = played(|reader| {
        reader.hear();

        for number in 1..=25 {
            reader.complain(&format!("line {number}"));
        }
    });
    let mut reader = external(&entry, session, Limits::STANDARD);
    let kept: Vec<String> = (6..=25).map(|number| format!("line {number}")).collect();

    assert_eq!(
        ask(&mut reader, &["src/Items.cs"]),
        Outcome::Skipped(format!(
            "the reader `csharp` exited before it said hello, and its last lines on standard error were: {}; \
             {RUNTIME}",
            kept.join(" | ")
        ))
    );
}

#[test]
fn refuses_a_reader_whose_hello_does_not_match_its_entry() {
    let entry = entry(&["csharp-reader"]);
    let (session, _) = played(|reader| {
        reader.hear();
        reader.say(r#"{"type":"hello","protocols":[1],"name":"csharp","version":"2.0.0","extensions":[".cs"]}"#);
        reader.hear_to_the_end();
    });
    let mut reader = external(&entry, session, Limits::STANDARD);

    assert_eq!(
        ask(&mut reader, &["src/Items.cs"]),
        Outcome::Skipped(format!(
            "the reader `csharp` cannot be used: it says it is `csharp` 2.0.0, and the hand-off file names `csharp` \
             1.0.0; {UPDATE}"
        ))
    );
}

#[test]
fn refuses_a_reader_that_does_not_read_a_file_name_its_entry_gives_it() {
    let entry = store::Reader {
        file_names: vec!["pyproject.toml".to_owned(), "requirements*.txt".to_owned()],
        ..entry(&["csharp-reader"])
    };
    let (session, _) = played(|reader| {
        reader.hear();
        reader.say(
            r#"{"type":"hello","protocols":[1],"name":"csharp","version":"1.0.0","extensions":[".cs"],"fileNames":["PyProject.toml"]}"#,
        );
        reader.hear_to_the_end();
    });
    let mut reader = external(&entry, session, Limits::STANDARD);

    assert_eq!(
        ask(&mut reader, &["src/Items.cs"]),
        Outcome::Skipped(format!(
            "the reader `csharp` cannot be used: it does not read `requirements*.txt`, which the hand-off file \
             gives it; {UPDATE}"
        ))
    );
}

#[test]
fn names_the_program_and_its_runtime_when_it_is_not_found() {
    let entry = entry(&["yak-analyzer-test-no-such-reader"]);
    let mut reader = External::new(&entry, &env::temp_dir(), Limits::STANDARD);

    assert_eq!(
        ask(&mut reader, &["src/Items.cs"]),
        Outcome::Skipped(format!(
            "the reader `csharp` cannot be started: its program `yak-analyzer-test-no-such-reader` was not found, \
             and it comes with the .NET 10 runtime; {RUNTIME}"
        ))
    );
}

#[test]
fn shows_what_a_program_that_exits_before_its_hello_wrote_on_standard_error() {
    let entry = entry(&["git", "--no-such-option"]);
    let mut reader = External::new(&entry, &env::temp_dir(), Limits::STANDARD);
    let Outcome::Skipped(line) = ask(&mut reader, &["src/Items.cs"]) else {
        panic!("git is no reader");
    };

    assert!(
        line.starts_with(
            "the reader `csharp` exited before it said hello (exit code 129), and its last lines on standard error \
             were: "
        ),
        "{line}"
    );
    assert!(line.contains("--no-such-option"), "{line}");
    assert!(line.ends_with(&format!("; {RUNTIME}")), "{line}");
}

#[test]
fn passes_on_why_a_reader_cannot_be_started_for_each_project() {
    let entry = store::Reader {
        start: Start::Unavailable {
            reason: "the reader `csharp` is not installed".to_owned(),
            fix: Some("run `yak tools install csharp`".to_owned()),
        },
        ..entry(&[])
    };
    let mut reader = External::new(&entry, &env::temp_dir(), Limits::STANDARD);
    let line = "the reader `csharp` is not installed; run `yak tools install csharp`".to_owned();

    assert_eq!(
        [ask(&mut reader, &["src/Items.cs"]), ask(&mut reader, &["src/Items.cs"])],
        [Outcome::Skipped(line.clone()), Outcome::Skipped(line)]
    );
}
