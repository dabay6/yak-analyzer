//! A reader that is a program of its own, spoken to through the reader protocol on its standard input and
//! output (yak-graph spec READ-2, READ-6, PROTO-1 to PROTO-5, SKIP-2, SKIP-3).
//!
//! It is started with the command the hand-off file gives, with no shell, in the folder that holds the
//! hand-off file, with the environment the analyzer was started with, when the first project with files of
//! its extensions is read, and at most once in a run. Its standard error is kept as it comes, its last 20
//! lines only, and shown when it fails. Each failure is put in the analyzer's own words, with the fix: a
//! program that is not found, or that exits before its `hello`, is fixed first by installing the runtime
//! the entry names, then by the command that updates the reader; any other failure by that command. Once
//! the reader exits, times out, breaks the protocol or says a `hello` that does not match its entry, it is
//! not started again, and each project still to read is skipped in part with the same line; a `failed`
//! answer skips only the project it was reading.

// cspell:ignore Condvar

#[cfg(test)]
mod tests;

use std::collections::{BTreeSet, VecDeque};
use std::io::{self, BufRead as _, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use super::protocol::{self, Hello, Message};
use super::{Outcome, Reader, Request};
use crate::facts::Facts;
use crate::hand_off::store::{self, Start};

/// How many of a reader's last lines on standard error are kept (yak-graph spec PROTO-2).
const KEPT_LINES: usize = 20;

/// The longest line a reader may write on standard output, in bytes. One file's facts take far less, so a
/// longer line is a reader gone wrong, ended before it fills the analyzer's memory.
const LONGEST_LINE: u64 = 16 * 1024 * 1024;

/// How much of each line of a reader's standard error is kept, in bytes; the rest of the line is dropped.
const LONGEST_KEPT: u64 = 1024;

/// How long the last of a reader's standard error is waited for once it has ended.
const TAIL_WAIT: Duration = Duration::from_secs(1);

/// How often a reader that is ending is looked at.
const POLL: Duration = Duration::from_millis(10);

/// How long a reader is waited on (yak-graph spec SKIP-3).
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// For its `hello`.
    pub hello: Duration,
    /// For its whole answer to one `read`.
    pub read: Duration,
    /// For it to exit after `shutdown`, before it is ended, which is not a failure.
    pub shutdown: Duration,
}

impl Limits {
    /// The spec's limits: 30 seconds for the `hello`, 300 for the answer to one `read`, 10 to exit after
    /// `shutdown`.
    pub const STANDARD: Self = Self {
        hello: Duration::from_secs(30),
        read: Duration::from_secs(300),
        shutdown: Duration::from_secs(10),
    };
}

/// A reader program, as one entry of the hand-off file names it.
pub struct External<'e> {
    /// The hand-off file's entry.
    entry: &'e store::Reader,
    /// The folder it is started in: the one that holds the hand-off file.
    home: PathBuf,
    /// How long it is waited on.
    limits: Limits,
    /// Where its session stands.
    state: State,
    /// The time spent starting it and reading its `hello` (yak-graph spec SPEED-1).
    starting: Duration,
}

/// Where a reader's session stands.
enum State {
    /// Not started.
    Waiting,
    /// Started, its `hello` not yet read: only a test starts a session this way, over pipes of its own.
    #[cfg(test)]
    Started(Session),
    /// Started, with a `hello` that matches its entry.
    Open(Session),
    /// It could not be started, or it ended: the line each project still to read is skipped with.
    Ended(String),
}

impl<'e> External<'e> {
    /// The reader of the hand-off file's entry given, started in the folder given when it is first asked to
    /// read.
    pub fn new(entry: &'e store::Reader, home: &Path, limits: Limits) -> Self {
        Self {
            entry,
            home: home.to_path_buf(),
            limits,
            state: State::Waiting,
            starting: Duration::ZERO,
        }
    }

    /// The entry's name.
    pub fn name(&self) -> &str {
        &self.entry.name
    }

    /// The time spent starting the reader and reading its `hello`, over every project it was asked to read
    /// (yak-graph spec SPEED-1).
    pub const fn starting(&self) -> Duration {
        self.starting
    }

    /// The session, started and greeted, or the line every project is skipped with when it cannot be.
    fn session(&mut self) -> Result<Session, String> {
        match std::mem::replace(&mut self.state, State::Waiting) {
            State::Waiting => {
                let session = self.start()?;

                self.greet(session)
            }
            #[cfg(test)]
            State::Started(session) => self.greet(session),
            State::Open(session) => Ok(session),
            State::Ended(line) => Err(line),
        }
    }

    /// Starts the program, or says why it cannot be started, with the fix (yak-graph spec SKIP-2, SKIP-3).
    fn start(&self) -> Result<Session, String> {
        let name = &self.entry.name;
        let command = match &self.entry.start {
            Start::Command { command, .. } => command,
            Start::Unavailable { reason, fix } => {
                return Err(fix
                    .as_ref()
                    .map_or_else(|| reason.clone(), |fix| format!("{reason}; {fix}")));
            }
        };
        let program = command.first().map_or("", String::as_str);

        Session::spawn(command, &self.home).map_err(|error| {
            if error.kind() == io::ErrorKind::NotFound {
                format!(
                    "the reader `{name}` cannot be started: its program `{program}` was not found, and it comes with \
                     the {}; {}",
                    self.entry.runtime,
                    self.runtime_fix()
                )
            } else {
                format!(
                    "the reader `{name}` cannot be started: its program `{program}` gave the error `{error}`; {}",
                    self.update_fix()
                )
            }
        })
    }

    /// Sends the analyzer's `hello` and reads the reader's, which must speak the analyzer's protocol
    /// version, be the reader its entry names, and read every extension its entry gives it (yak-graph spec
    /// PROTO-3).
    fn greet(&self, mut session: Session) -> Result<Session, String> {
        let deadline = Instant::now() + self.limits.hello;

        if session.send(&protocol::hello()).is_err() {
            return Err(self.ended(&mut session, &Ending::Exited, During::Hello));
        }

        let ending = match session.next(deadline) {
            Ok(Message::Hello(hello)) => match self.matches(&hello) {
                Ok(()) => return Ok(session),
                Err(problem) => Ending::Refused(problem),
            },
            Ok(_) => Ending::Broke("its first message is not `hello`".to_owned()),
            Err(ending) => ending,
        };

        Err(self.ended(&mut session, &ending, During::Hello))
    }

    /// Whether a reader's `hello` matches its entry, or how it does not.
    fn matches(&self, hello: &Hello) -> Result<(), String> {
        let entry = self.entry;

        if !hello.protocols.contains(&protocol::VERSION) {
            let spoken: Vec<String> = hello.protocols.iter().map(u64::to_string).collect();

            return Err(format!(
                "it speaks protocol versions {}, and the analyzer speaks version {}",
                spoken.join(", "),
                protocol::VERSION
            ));
        }

        if hello.name != entry.name || hello.version != entry.version {
            return Err(format!(
                "it says it is `{}` {}, and the hand-off file names `{}` {}",
                hello.name, hello.version, entry.name, entry.version
            ));
        }

        let read: Vec<String> = hello
            .extensions
            .iter()
            .chain(&hello.file_names)
            .map(|given| given.to_lowercase())
            .collect();

        match entry
            .extensions
            .iter()
            .chain(&entry.file_names)
            .find(|given| !read.contains(given))
        {
            Some(missing) => Err(format!(
                "it does not read `{missing}`, which the hand-off file gives it"
            )),
            None => Ok(()),
        }
    }

    /// Asks the reader to read one project, and gathers its facts until `done` (yak-graph spec PROTO-4).
    fn ask(&self, session: &mut Session, request: &Request<'_>) -> Answer {
        let id = request.project.id.as_str();
        let given: BTreeSet<&str> = request.listing.files.iter().map(|file| file.path.as_str()).collect();
        let files: Vec<&str> = given.iter().copied().collect();
        let deadline = Instant::now() + self.limits.read;
        let mut facts = Facts::default();

        if session.send(&protocol::read(&request.project.root, &files)).is_err() {
            return Answer::Ended(self.ended(session, &Ending::Exited, During::Read(id)));
        }

        let ending = loop {
            let path = match session.next(deadline) {
                Ok(Message::File(file)) => {
                    let path = file.path.clone();

                    facts.files.push(file);
                    path
                }
                Ok(Message::Unparsed(unparsed)) => {
                    let path = unparsed.path.clone();

                    facts.unparsed.push(unparsed);
                    path
                }
                Ok(Message::Note(note)) => {
                    let path = note.path.clone();

                    facts.notes.push(note);
                    path
                }
                Ok(Message::Published(published)) => {
                    facts.published.push(published);

                    continue;
                }
                Ok(Message::Dependency(dependency)) => {
                    facts.dependencies.push(dependency);

                    continue;
                }
                Ok(Message::Done) => return Answer::Read(facts),
                Ok(Message::Failed(line)) => {
                    return Answer::Failed(format!(
                        "the reader `{}` could not read the project `{id}`: {line}; {}",
                        self.entry.name,
                        self.update_fix()
                    ));
                }
                Ok(Message::Hello(_)) => break Ending::Broke("it said `hello` a second time".to_owned()),
                Err(ending) => break ending,
            };

            // A reader reads only the files it is given (yak-graph spec READ-4).
            if !given.contains(path.as_str()) {
                break Ending::Broke(format!("it gave facts of `{path}`, a file it was not given"));
            }
        };

        Answer::Ended(self.ended(session, &ending, During::Read(id)))
    }

    /// Ends a session that failed, and says why, with the fix (yak-graph spec SKIP-3).
    fn ended(&self, session: &mut Session, ending: &Ending, during: During<'_>) -> String {
        let name = &self.entry.name;
        let status = match ending {
            Ending::Exited => session.end(self.limits.shutdown),
            Ending::TimedOut | Ending::Broke(_) | Ending::Refused(_) => {
                session.end(Duration::ZERO);

                None
            }
        };
        let status = status.map_or_else(String::new, |status| format!(" ({status})"));
        let lines = said(&session.errors.lines(TAIL_WAIT));

        match (ending, during) {
            (Ending::Exited, During::Hello) => {
                format!(
                    "the reader `{name}` exited before it said hello{status}{lines}; {}",
                    self.runtime_fix()
                )
            }
            (Ending::Exited, During::Read(id)) => format!(
                "the reader `{name}` exited while it read the project `{id}`{status}{lines}; {}",
                self.update_fix()
            ),
            (Ending::TimedOut, During::Hello) => format!(
                "the reader `{name}` said no hello within {}{lines}; {}",
                span(self.limits.hello),
                self.update_fix()
            ),
            (Ending::TimedOut, During::Read(id)) => format!(
                "the reader `{name}` did not finish reading the project `{id}` within {}{lines}; {}",
                span(self.limits.read),
                self.update_fix()
            ),
            (Ending::Broke(problem), _) => format!(
                "the reader `{name}` broke the reader protocol: {problem}{lines}; {}",
                self.update_fix()
            ),
            (Ending::Refused(problem), _) => {
                format!("the reader `{name}` cannot be used: {problem}; {}", self.update_fix())
            }
        }
    }

    /// The fix for a reader that is not found or exits before its `hello`: install its runtime, then
    /// update it (yak-graph spec SKIP-3).
    fn runtime_fix(&self) -> String {
        format!("install the {}, then run `{}`", self.entry.runtime, self.update())
    }

    /// The fix for every other failure: update the reader, and report it if it fails again (yak-graph spec
    /// SKIP-3).
    fn update_fix(&self) -> String {
        format!(
            "run `{}`, and if it fails again, report the failure with the lines shown",
            self.update()
        )
    }

    /// The command that updates the reader.
    fn update(&self) -> &str {
        match &self.entry.start {
            Start::Command { update, .. } => update,
            Start::Unavailable { .. } => "",
        }
    }
}

impl Reader for External<'_> {
    /// Reads the project's files the reader takes, starting it first when it is not started.
    fn read(&mut self, request: &Request<'_>) -> Outcome {
        let began = Instant::now();
        let session = self.session();

        self.starting += began.elapsed();

        let mut session = match session {
            Ok(session) => session,
            Err(line) => {
                self.state = State::Ended(line.clone());

                return Outcome::Skipped(line);
            }
        };

        match self.ask(&mut session, request) {
            Answer::Read(facts) => {
                self.state = State::Open(session);

                Outcome::Read(facts)
            }
            Answer::Failed(line) => {
                self.state = State::Open(session);

                Outcome::Skipped(line)
            }
            Answer::Ended(line) => {
                self.state = State::Ended(line.clone());

                Outcome::Skipped(line)
            }
        }
    }

    /// Sends `shutdown`, and ends the reader when it has not exited after the limit, which is not a failure
    /// (yak-graph spec PROTO-5, SKIP-3).
    fn finish(&mut self) {
        let finished = format!("the reader `{}` was shut down", self.entry.name);

        if let State::Open(mut session) = std::mem::replace(&mut self.state, State::Ended(finished)) {
            let _ = session.send(&protocol::shutdown());

            session.end(self.limits.shutdown);
        }
    }
}

/// What came of a `read` request.
enum Answer {
    /// The reader's facts.
    Read(Facts),
    /// The reader answered `failed`, and goes on to the next project: the line the project is skipped with.
    Failed(String),
    /// The reader ended: the line this project and every one after it is skipped with.
    Ended(String),
}

/// How a reader's session ended.
enum Ending {
    /// It closed its output: it exited.
    Exited,
    /// It did not answer in time.
    TimedOut,
    /// It wrote what the protocol does not allow.
    Broke(String),
    /// Its `hello` does not match its entry.
    Refused(String),
}

/// When a reader's session ended.
#[derive(Clone, Copy)]
enum During<'a> {
    /// Before or at its `hello`.
    Hello,
    /// While it read the project of this id.
    Read(&'a str),
}

/// A reader's session: its input, the lines of its output, its last lines on standard error and, for a
/// program, its process.
struct Session {
    /// Each message for its standard input, written on a thread of its own so that a reader that stops
    /// reading never holds the analyzer past a limit (yak-graph spec SKIP-3); none once its input is closed.
    input: Option<Sender<String>>,
    /// Each line of its standard output, as it comes; closed when its output is.
    lines: Receiver<Result<String, String>>,
    /// Its last lines on standard error.
    errors: Tail,
    /// The process, for a program.
    process: Option<Child>,
}

impl Session {
    /// Starts the program a command names, with no shell, in the folder given, with every stream piped.
    fn spawn(command: &[String], home: &Path) -> io::Result<Self> {
        let (program, arguments) = command
            .split_first()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "the command is empty"))?;
        let mut process = Command::new(program)
            .args(arguments)
            .current_dir(home)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let piped = || io::Error::other("a stream of the reader was not piped");
        let input = process.stdin.take().ok_or_else(piped)?;
        let output = process.stdout.take().ok_or_else(piped)?;
        let errors = process.stderr.take().ok_or_else(piped)?;

        Ok(Self::over(input, output, errors, Some(process)))
    }

    /// A session over the streams given, each followed on a thread of its own.
    fn over(
        input: impl Write + Send + 'static,
        output: impl Read + Send + 'static,
        errors: impl Read + Send + 'static,
        process: Option<Child>,
    ) -> Self {
        Self {
            input: Some(feed(input)),
            lines: follow(output),
            errors: Tail::follow(errors),
            process,
        }
    }

    /// Hands one message to be written on a line of its own, or fails once a write failed or the input is
    /// closed.
    fn send(&mut self, message: &str) -> io::Result<()> {
        self.input
            .as_ref()
            .and_then(|input| input.send(format!("{message}\n")).ok())
            .ok_or_else(|| io::Error::from(io::ErrorKind::BrokenPipe))
    }

    /// The reader's next message, by the deadline given.
    fn next(&self, deadline: Instant) -> Result<Message, Ending> {
        match self
            .lines
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        {
            Ok(Ok(line)) => protocol::message(line.trim_end_matches(['\n', '\r'])).map_err(Ending::Broke),
            Ok(Err(problem)) => Err(Ending::Broke(problem)),
            Err(RecvTimeoutError::Timeout) => Err(Ending::TimedOut),
            Err(RecvTimeoutError::Disconnected) => Err(Ending::Exited),
        }
    }

    /// Closes the reader's input, waits for its process to exit for as long as given, and ends it after;
    /// for a process, says how it exited.
    fn end(&mut self, wait: Duration) -> Option<String> {
        self.input = None;

        let mut process = self.process.take()?;
        let deadline = Instant::now() + wait;

        loop {
            match process.try_wait() {
                Ok(Some(status)) => {
                    return Some(status.code().map_or_else(
                        || "it was ended by a signal".to_owned(),
                        |code| format!("exit code {code}"),
                    ));
                }
                Ok(None) if Instant::now() < deadline => thread::sleep(POLL),
                _ => {
                    let _ = process.kill();
                    let _ = process.wait();

                    return None;
                }
            }
        }
    }
}

impl Drop for Session {
    /// Ends a reader that is still running when its session is dropped.
    fn drop(&mut self) {
        if let Some(mut process) = self.process.take() {
            let _ = process.kill();
            let _ = process.wait();
        }
    }
}

/// Writes each message sent to a stream on a thread of its own, until the messages end or a write fails, and
/// closes the stream then.
fn feed(mut stream: impl Write + Send + 'static) -> Sender<String> {
    let (sender, messages) = mpsc::channel::<String>();

    thread::spawn(move || {
        for message in messages {
            if stream
                .write_all(message.as_bytes())
                .and_then(|()| stream.flush())
                .is_err()
            {
                break;
            }
        }
    });

    sender
}

/// Reads a stream's lines on a thread of its own, each sent as it comes, until the stream closes or a line
/// is not one the protocol takes: then what is wrong is sent, and no more is read.
fn follow(stream: impl Read + Send + 'static) -> Receiver<Result<String, String>> {
    let (sender, lines) = mpsc::channel();

    thread::spawn(move || {
        let mut stream = BufReader::new(stream);

        loop {
            let mut line = Vec::new();
            let mut read = stream.by_ref().take(LONGEST_LINE + 1).read_until(b'\n', &mut line);

            if let Ok(count) = read
                && count as u64 > LONGEST_LINE
                && line.ends_with(b"\r")
            {
                // A line of the longest length that ends in `\r\n` has its `\n` still to read.
                read = stream
                    .by_ref()
                    .take(1)
                    .read_until(b'\n', &mut line)
                    .map(|more| count + more);
            }

            let line = match read {
                Ok(0) => break,
                Ok(read) if read as u64 > LONGEST_LINE && !line.ends_with(b"\n") => {
                    Err(format!("a line is longer than {} MiB", LONGEST_LINE / 1024 / 1024))
                }
                Ok(_) => String::from_utf8(line).map_err(|_| "a line is not UTF-8".to_owned()),
                Err(error) => Err(format!("its standard output could not be read ({error})")),
            };
            let wrong = line.is_err();

            if sender.send(line).is_err() || wrong {
                break;
            }
        }
    });

    lines
}

/// A reader's last lines on standard error, kept as they come so that the reader never blocks on them
/// (yak-graph spec PROTO-2).
#[derive(Clone, Default)]
struct Tail(Arc<(Mutex<Kept>, Condvar)>);

/// The lines kept, and whether the stream closed.
#[derive(Default)]
struct Kept {
    /// The last lines, at most `KEPT_LINES`.
    lines: VecDeque<String>,
    /// Whether the stream closed.
    closed: bool,
}

impl Tail {
    /// Keeps the last lines of a stream, read on a thread of its own until it closes.
    fn follow(stream: impl Read + Send + 'static) -> Self {
        let tail = Self::default();
        let kept = tail.clone();

        thread::spawn(move || {
            let mut stream = BufReader::new(stream);
            let mut line = Vec::new();

            loop {
                line.clear();

                match stream.by_ref().take(LONGEST_KEPT).read_until(b'\n', &mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        kept.push(String::from_utf8_lossy(&line).trim_end().to_owned());

                        // The rest of a line too long to keep is read and dropped.
                        if !line.ends_with(b"\n") && stream.skip_until(b'\n').is_err() {
                            break;
                        }
                    }
                }
            }

            kept.close();
        });

        tail
    }

    /// Keeps a line, dropping the oldest past `KEPT_LINES`; a blank line is not kept.
    fn push(&self, line: String) {
        if line.is_empty() {
            return;
        }

        let mut kept = self.0.0.lock().unwrap_or_else(PoisonError::into_inner);

        kept.lines.push_back(line);

        if kept.lines.len() > KEPT_LINES {
            kept.lines.pop_front();
        }
    }

    /// Notes that the stream closed.
    fn close(&self) {
        let (kept, closed) = &*self.0;

        kept.lock().unwrap_or_else(PoisonError::into_inner).closed = true;
        closed.notify_all();
    }

    /// The lines kept, once the stream closed or the wait given passed.
    fn lines(&self, wait: Duration) -> Vec<String> {
        let (kept, closed) = &*self.0;
        let kept = kept.lock().unwrap_or_else(PoisonError::into_inner);
        let kept = closed
            .wait_timeout_while(kept, wait, |kept| !kept.closed)
            .map_or_else(|poisoned| poisoned.into_inner().0, |(kept, _)| kept);

        kept.lines.iter().cloned().collect()
    }
}

/// A reader's last lines on standard error, as they follow the reason, or nothing when it wrote none.
fn said(lines: &[String]) -> String {
    if lines.is_empty() {
        String::new()
    } else {
        format!(", and its last lines on standard error were: {}", lines.join(" | "))
    }
}

/// A limit as a person reads it.
fn span(limit: Duration) -> String {
    match limit.as_secs() {
        0 => format!("{} milliseconds", limit.as_millis()),
        1 => "1 second".to_owned(),
        seconds => format!("{seconds} seconds"),
    }
}
