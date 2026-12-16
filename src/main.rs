//! `yak-analyzer`: a static analyzer for TypeScript and JavaScript, built for yakshaver.
//!
//! It answers its version and its interface version, and reads a project: its hand-off file, its files,
//! its packages, its scripts' imports and where they lead, its entry points, and which export of which
//! file is used. `graph` prints what was read, `audit` prints a report of the findings it shows,
//! compared with a base commit where it is given one, `complexity` prints the scores of each function,
//! `duplication` prints the groups of copies, `entry-points` the entry points, and `explain-export`,
//! `explain-file` and `import-path` why an export is used, a file's place in the import graph and the
//! chain of imports between two files. `impact` and `links` read a store of projects: `impact` prints
//! what changing a file or a symbol affects across it, and `links` what links its projects. `serve`
//! answers the same questions as an MCP server's tools.

mod audit;
mod cli;
mod command_files;
mod complexity;
mod declarations;
mod duplication;
mod entries;
mod entry_points;
mod explain;
mod facts;
mod files;
mod findings;
mod forms;
mod functions;
mod git;
mod glob;
mod graph;
mod hand_off;
mod impact;
mod impact_command;
mod imports;
mod inherit;
mod launcher;
mod linking;
mod links_command;
mod marks;
mod markup;
mod narrow;
mod notice;
mod packages;
mod pages;
mod readers;
mod reading;
mod resolve;
mod scripts;
mod serve;
mod stop;
mod store_reading;
mod strings;
mod styles;
mod timings;
mod tools;
mod tree;
mod tsconfig;
mod uses;
mod work_tree;
mod yaml;

use std::env;
use std::ffi::OsString;
use std::panic;
use std::process::ExitCode;
use std::thread;
use std::time::Instant;

use cli::Command;
use stop::Stop;
use timings::Stages;

/// The interface version: what yak and the analyzer must agree on (spec RUN-7).
const INTERFACE_VERSION: u64 = 1;

/// The hand-off formats the analyzer reads, oldest first: a checkout's and a store's (spec RUN-1;
/// yak-graph spec HO-1, VERS-1).
const HAND_OFF_FORMATS: [u32; 2] = [1, 2];

/// What the analyzer reads that yak checks for before it hands a reader's entry over: a reader entry's
/// file names, and the Python reader's facts (yak-graph Python spec HOX-3).
const READER_FEATURES: [&str; 2] = ["fileNames", "python"];

/// The stack of each thread that reads a project: far more than the deepest nesting of a file or the
/// longest chain of files needs, so none runs out of it, on Windows' small main thread least of all
/// (dead-code spec LIFE-3). It is reserved, and the system gives it memory only as it is used.
pub const STACK: usize = 256 * 1024 * 1024;

fn main() -> ExitCode {
    // A fault in the analyzer itself gets one line and its own exit code, never a stack trace (spec RUN-3).
    // A fault while a pass on threads works on an item is told when the reading reaches that item
    // (duplicates at fallow's time spec THR-2).
    panic::set_hook(Box::new(|fault| {
        let line = stop::line(&format!("a fault in the analyzer itself, not in the project: {fault}"));

        if !scripts::kept(&line) {
            eprintln!("{line}");
        }
    }));

    // Started by the npm launcher, the binary ends soon after the launcher does (dead-code spec LIFE-1).
    launcher::watch();

    // The work runs on a thread with a stack of its own size; a fault there ends that thread, which the
    // join reports.
    thread::Builder::new()
        .stack_size(STACK)
        .spawn(run)
        .map_or(ExitCode::from(stop::FAULT), |work| {
            work.join().unwrap_or_else(|_| ExitCode::from(stop::FAULT))
        })
}

/// Does what the command line asks.
fn run() -> ExitCode {
    // When the timings are asked for, the whole run is timed from here, before the arguments are read
    // (spec TIME-2a, TIME-2c).
    let started = timings::asked().then(Instant::now);
    let args: Vec<OsString> = env::args_os().skip(1).collect();

    match cli::parse(&args) {
        Ok(Command::Version) => {
            println!("yak-analyzer {}", env!("CARGO_PKG_VERSION"));

            ExitCode::SUCCESS
        }
        Ok(Command::Interface) => {
            println!(
                "{}",
                serde_json::json!({
                    "declarationKeys": declarations::names(),
                    "handOffFormats": HAND_OFF_FORMATS,
                    "interfaceVersion": INTERFACE_VERSION,
                    "readerFeatures": READER_FEATURES,
                    "readerProtocols": [readers::protocol::VERSION],
                    "ruleKinds": hand_off::rules::KINDS,
                })
            );

            ExitCode::SUCCESS
        }
        Ok(Command::Graph { hand_off }) => {
            let mut stages = Stages::new(started.is_some());
            let document = reading::working(hand_off.as_deref(), &mut stages)
                .map(|reading| stages.time("build", || graph::printed(reading)));
            let succeeded = document.is_ok();
            let code = stages.time("print", || ended(document));

            // Only a run that succeeded writes the line (spec TIME-3).
            if succeeded && let Some(started) = started {
                timings::write(&timings::line(&stages, started.elapsed()));
            }

            code
        }
        Ok(Command::Audit { hand_off, base, narrow }) => {
            ended(audit::run(hand_off.as_deref(), base.as_deref(), narrow))
        }
        Ok(Command::Complexity { hand_off, all, narrow }) => ended(complexity::run(hand_off.as_deref(), all, narrow)),
        Ok(Command::Duplication { hand_off, all, narrow }) => ended(duplication::run(hand_off.as_deref(), all, narrow)),
        Ok(Command::EntryPoints { hand_off, narrow }) => ended(entry_points::run(hand_off.as_deref(), narrow)),
        Ok(Command::Explain { hand_off, question }) => ended(explain::run(hand_off.as_deref(), &question)),
        Ok(Command::Serve { hand_off }) => serve::run(hand_off),
        Ok(Command::Impact {
            hand_off,
            project,
            path,
            symbol,
            json,
            direct,
        }) => {
            let question = impact::Question {
                project: &project,
                path: &path,
                symbol: symbol.as_deref(),
                direct,
            };
            let mut stages = Stages::new(started.is_some());
            let answered = impact_command::run(&hand_off, &question, json, &mut stages);
            let (document, spent) = match answered {
                Ok((document, spent)) => (Ok(document), spent),
                Err(stopped) => (Err(stopped), Vec::new()),
            };
            let succeeded = document.is_ok();
            let code = stages.time("print", || ended(document));

            // Only a run that succeeded writes the line, as `graph`'s (spec TIME-3).
            if succeeded && let Some(started) = started {
                timings::write(&timings::store_line(&stages, &spent, started.elapsed()));
            }

            code
        }
        Ok(Command::Links { hand_off }) => ended(links_command::run(&hand_off)),
        Err(refusal) => {
            eprintln!("{}", stop::line(&refusal));

            ExitCode::from(stop::REFUSED)
        }
    }
}

/// Ends a run that reads a project: the document it made, on standard output, or the one line of a
/// run that could not go on, on standard error (spec RUN-3, CMD-3).
fn ended(document: Result<String, Stop>) -> ExitCode {
    match document {
        Ok(document) => {
            println!("{document}");

            ExitCode::SUCCESS
        }
        Err(stopped) => {
            eprintln!("{}", stopped.line());

            ExitCode::from(stop::STOPPED)
        }
    }
}
