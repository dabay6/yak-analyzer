//! The command line: what the binary was asked to do (spec RUN-1, RUN-2; dead-code spec CMD-1, CMD-2;
//! yak-graph spec CMD-1, CMD-2; MCP server spec SRV-1, CLI-1 to CLI-3).

use std::ffi::OsString;
use std::path::PathBuf;

use crate::explain::Question;
use crate::narrow::Narrow;

/// The option that prints the version. yak runs it after an install to read the installed version.
const VERSION_OPTION: &str = "--version";

/// The command that prints the interface version, the hand-off formats the analyzer reads and the
/// declaration keys it knows.
const INTERFACE_COMMAND: &str = "interface";

/// The command that reads a project and prints what it read.
const GRAPH_COMMAND: &str = "graph";

/// The command that reads a project and prints a report of what it found (spec CMD-1).
const AUDIT_COMMAND: &str = "audit";

/// The option of every command that reads that names the hand-off file.
const HAND_OFF_OPTION: &str = "--hand-off";

/// The option of `audit` that names the commit to compare with (dead-code spec CMD-1).
const BASE_OPTION: &str = "--base";

/// The command that reads a project and prints each function's complexity (complexity spec SOLO-1).
const COMPLEXITY_COMMAND: &str = "complexity";

/// The command that reads a project and prints its groups of copies (duplication spec SHOW-1).
const DUPLICATION_COMMAND: &str = "duplication";

/// The option of `complexity` that lists every function, not only those over a limit, and of
/// `duplication` that lists every group, the accepted ones too (complexity spec SOLO-3; duplication
/// spec SHOW-3).
const ALL_OPTION: &str = "--all";

/// The command that reads a store and prints what changing a place affects (yak-graph spec CMD-1).
const IMPACT_COMMAND: &str = "impact";

/// The option of `impact` that names the project, by its id.
const PROJECT_OPTION: &str = "--project";

/// The option of `impact` that names the file, by its path from the project's root, and of `audit` and
/// the commands that list, which narrows what they print to a file or folder (MCP server spec CLI-2).
const PATH_OPTION: &str = "--path";

/// The option of `impact` that names a symbol the file declares.
const SYMBOL_OPTION: &str = "--symbol";

/// The option of `impact` that prints the answer as one JSON document.
const JSON_OPTION: &str = "--json";

/// The option of `impact` that asks for every direct use of the change, and nothing further away, uncut
/// (impact closeness spec DIRECT-1).
const DIRECT_OPTION: &str = "--direct";

/// The command that reads a store and prints its link ends and links (yak-graph spec CMD-2).
const LINKS_COMMAND: &str = "links";

/// The command that reads a project and prints its entry points (MCP server spec CLI-1).
const ENTRY_POINTS_COMMAND: &str = "entry-points";

/// The command that starts the MCP server (MCP server spec SRV-1).
const SERVE_COMMAND: &str = "serve";

/// The option of `audit` that names the rule whose findings it prints (MCP server spec CLI-2).
const RULE_OPTION: &str = "--rule";

/// The option of `duplication` that names the first line of a range in the file `--path` names (MCP
/// server spec CLI-2).
const START_LINE_OPTION: &str = "--start-line";

/// The option of `duplication` that names the last line of that range.
const END_LINE_OPTION: &str = "--end-line";

/// The command that reads a project and prints why an export is used or unused (MCP server spec CLI-1).
const EXPLAIN_EXPORT_COMMAND: &str = "explain-export";

/// The command that reads a project and prints a file's place in the import graph (MCP server spec
/// CLI-1).
const EXPLAIN_FILE_COMMAND: &str = "explain-file";

/// The command that reads a project and prints the shortest chain of imports from one file to another
/// (MCP server spec CLI-1).
const IMPORT_PATH_COMMAND: &str = "import-path";

/// The option of `explain-export` that names the export.
const NAME_OPTION: &str = "--name";

/// The option of `import-path` that names the file the chain starts from.
const FROM_OPTION: &str = "--from";

/// The option of `import-path` that names the file the chain ends at.
const TO_OPTION: &str = "--to";

/// What the binary accepts, for the line that refuses anything else.
const ACCEPTED: &str = "--version, interface, graph [--hand-off <file>], audit [--hand-off <file>] \
                        [--base <commit>] [--path <path>] [--rule <rule>], complexity [--hand-off <file>] \
                        [--all] [--path <path>], duplication [--hand-off <file>] [--all] [--path <path>] \
                        [--start-line <line>] [--end-line <line>], entry-points [--hand-off <file>] \
                        [--path <path>], explain-export [--hand-off <file>] --path <path> --name <name>, \
                        explain-file [--hand-off <file>] --path <path>, import-path [--hand-off <file>] \
                        --from <path> --to <path>, serve [--hand-off <file>], impact --hand-off <file> \
                        --project <id> --path <path> [--symbol <name>] [--json] [--direct], and links \
                        --hand-off <file>";

/// One thing the binary can be asked to do.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// Print the version.
    Version,
    /// Print the interface version, the hand-off formats and the declaration keys.
    Interface,
    /// Read the project and print what was read, with a hand-off file or without one.
    Graph { hand_off: Option<PathBuf> },
    /// Read the project and print a report of what was found, with a hand-off file or without one,
    /// compared with a base commit or with none, and narrowed to a file or folder and a rule (MCP server
    /// spec CLI-2).
    Audit {
        hand_off: Option<PathBuf>,
        base: Option<String>,
        narrow: Narrow,
    },
    /// Read the project and print each function's complexity, with a hand-off file or without one: the
    /// functions over a limit, or with `all` every function, in a file or folder (complexity spec
    /// SOLO-1; MCP server spec CLI-2).
    Complexity {
        hand_off: Option<PathBuf>,
        all: bool,
        narrow: Narrow,
    },
    /// Read the project and print its groups of copies, with a hand-off file or without one: those a
    /// person has not accepted, or with `all` every group, with a copy in a file or folder, or in a range
    /// of a file's lines (duplication spec SHOW-1; MCP server spec CLI-2).
    Duplication {
        hand_off: Option<PathBuf>,
        all: bool,
        narrow: Narrow,
    },
    /// Read the project and print its entry points, with a hand-off file or without one, in a file or
    /// folder (MCP server spec CLI-1).
    EntryPoints { hand_off: Option<PathBuf>, narrow: Narrow },
    /// Read the project and print the answer to an explain question, with a hand-off file or without one
    /// (MCP server spec CLI-1).
    Explain {
        hand_off: Option<PathBuf>,
        question: Question,
    },
    /// Start the MCP server, with a hand-off file or without one (MCP server spec SRV-1).
    Serve { hand_off: Option<PathBuf> },
    /// Read the store a hand-off file describes and print what changing a project's file, or a symbol
    /// in it, affects: as text, or with `json` as one JSON document; with `direct`, only every direct use
    /// (yak-graph spec CMD-1; impact closeness spec DIRECT-1).
    Impact {
        hand_off: PathBuf,
        project: String,
        path: String,
        symbol: Option<String>,
        json: bool,
        direct: bool,
    },
    /// Read the store a hand-off file describes and print its link ends and links (yak-graph spec
    /// CMD-2).
    Links { hand_off: PathBuf },
}

/// Reads the arguments after the program's name. The error is the text of the refusal.
pub fn parse(args: &[OsString]) -> Result<Command, String> {
    let words: Vec<&str> = args.iter().map(|arg| arg.to_str().unwrap_or("")).collect();

    match words.as_slice() {
        [VERSION_OPTION] => Ok(Command::Version),
        [INTERFACE_COMMAND] => Ok(Command::Interface),
        [GRAPH_COMMAND] => Ok(Command::Graph { hand_off: None }),
        [GRAPH_COMMAND, HAND_OFF_OPTION, _] => Ok(Command::Graph {
            hand_off: Some(PathBuf::from(&args[2])),
        }),
        [AUDIT_COMMAND, ..] => audit(args),
        [COMPLEXITY_COMMAND, ..] => listing(args, &[ALL_OPTION, PATH_OPTION]).map(|listed| Command::Complexity {
            hand_off: listed.hand_off,
            all: listed.all,
            narrow: listed.narrow,
        }),
        [DUPLICATION_COMMAND, ..] => {
            listing(args, &[ALL_OPTION, PATH_OPTION, START_LINE_OPTION, END_LINE_OPTION]).map(|listed| {
                Command::Duplication {
                    hand_off: listed.hand_off,
                    all: listed.all,
                    narrow: listed.narrow,
                }
            })
        }
        [ENTRY_POINTS_COMMAND, ..] => listing(args, &[PATH_OPTION]).map(|listed| Command::EntryPoints {
            hand_off: listed.hand_off,
            narrow: listed.narrow,
        }),
        [EXPLAIN_EXPORT_COMMAND, ..] => {
            explain(args, [PATH_OPTION, NAME_OPTION]).map(|(hand_off, [path, name])| Command::Explain {
                hand_off,
                question: Question::Export { path, name },
            })
        }
        [EXPLAIN_FILE_COMMAND, ..] => explain(args, [PATH_OPTION]).map(|(hand_off, [path])| Command::Explain {
            hand_off,
            question: Question::File { path },
        }),
        [IMPORT_PATH_COMMAND, ..] => {
            explain(args, [FROM_OPTION, TO_OPTION]).map(|(hand_off, [from, to])| Command::Explain {
                hand_off,
                question: Question::Path { from, to },
            })
        }
        [SERVE_COMMAND] => Ok(Command::Serve { hand_off: None }),
        [SERVE_COMMAND, HAND_OFF_OPTION, _] => Ok(Command::Serve {
            hand_off: Some(PathBuf::from(&args[2])),
        }),
        [IMPACT_COMMAND, ..] => impact(args),
        [LINKS_COMMAND, HAND_OFF_OPTION, _] => Ok(Command::Links {
            hand_off: PathBuf::from(&args[2]),
        }),
        [] => Err(format!("nothing to do; it answers {ACCEPTED}")),
        _ => Err(refused(args)),
    }
}

/// `audit` and its options, each at most once, in any order. A base that begins with `-`, or holds a
/// control character, is refused before git sees it (dead-code spec CMD-2).
fn audit(args: &[OsString]) -> Result<Command, String> {
    let mut hand_off = None;
    let mut base = None;
    let mut narrow = Narrow::default();

    for pair in args[1..].chunks(2) {
        let [option, value] = pair else {
            return Err(refused(args));
        };

        match option.to_str() {
            Some(HAND_OFF_OPTION) if hand_off.is_none() => hand_off = Some(PathBuf::from(value)),
            Some(BASE_OPTION) if base.is_none() => {
                let named = value.to_string_lossy();

                refuse_base(&named)?;
                base = Some(named.into_owned());
            }
            Some(PATH_OPTION) if narrow.path.is_none() => narrow.path = Some(text(value, args)?),
            Some(RULE_OPTION) if narrow.rule.is_none() => narrow.rule = Some(text(value, args)?),
            _ => return Err(refused(args)),
        }
    }

    Ok(Command::Audit { hand_off, base, narrow })
}

/// Refuses a base that git would not read as a commit's name: an empty one, one that begins with `-`,
/// which git would read as an option, and one that holds a control character (dead-code spec CMD-2; MCP
/// server spec TOOL-1).
pub fn refuse_base(named: &str) -> Result<(), String> {
    if named.is_empty() || named.starts_with('-') || named.chars().any(char::is_control) {
        return Err(format!(
            "the base `{named}` cannot be a commit's name: it is empty, begins with `-` or holds a control \
             character, which git would not read as a name; name the commit another way"
        ));
    }

    Ok(())
}

/// What a command that lists takes: its hand-off file, whether to list everything, and what narrows
/// the list.
struct Listed {
    /// The hand-off file, where one was given.
    hand_off: Option<PathBuf>,
    /// Whether everything is listed.
    all: bool,
    /// What narrows the list.
    narrow: Narrow,
}

/// The options of a command that lists, each at most once, in any order: the hand-off file, and of the
/// others those the command takes (complexity spec SOLO-1; duplication spec SHOW-1; MCP server spec
/// CLI-1, CLI-2).
fn listing(args: &[OsString], takes: &[&str]) -> Result<Listed, String> {
    let mut listed = Listed {
        hand_off: None,
        all: false,
        narrow: Narrow::default(),
    };
    let mut words = args[1..].iter();

    while let Some(option) = words.next() {
        let option = option
            .to_str()
            .filter(|option| *option == HAND_OFF_OPTION || takes.contains(option));

        if option == Some(ALL_OPTION) && !listed.all {
            listed.all = true;
            continue;
        }

        let value = words.next().ok_or_else(|| refused(args))?;

        match option {
            Some(HAND_OFF_OPTION) if listed.hand_off.is_none() => listed.hand_off = Some(PathBuf::from(value)),
            Some(PATH_OPTION) if listed.narrow.path.is_none() => listed.narrow.path = Some(text(value, args)?),
            Some(START_LINE_OPTION) if listed.narrow.start_line.is_none() => {
                listed.narrow.start_line = Some(line(value, args)?);
            }
            Some(END_LINE_OPTION) if listed.narrow.end_line.is_none() => {
                listed.narrow.end_line = Some(line(value, args)?);
            }
            _ => return Err(refused(args)),
        }
    }

    Ok(listed)
}

/// The options of an explain command, each at most once, in any order: the hand-off file, which it may
/// have, and the options given, which it needs, with their values in the order given (MCP server spec
/// CLI-1).
fn explain<const N: usize>(args: &[OsString], needs: [&str; N]) -> Result<(Option<PathBuf>, [String; N]), String> {
    let mut hand_off = None;
    let mut values: [Option<String>; N] = std::array::from_fn(|_| None);

    for pair in args[1..].chunks(2) {
        let [option, value] = pair else {
            return Err(refused(args));
        };
        let option = option.to_str();

        if option == Some(HAND_OFF_OPTION) && hand_off.is_none() {
            hand_off = Some(PathBuf::from(value));
            continue;
        }

        match needs.iter().position(|needed| option == Some(*needed)) {
            Some(place) if values[place].is_none() => values[place] = Some(text(value, args)?),
            _ => return Err(refused(args)),
        }
    }

    if values.iter().any(Option::is_none) {
        return Err(refused(args));
    }

    Ok((hand_off, values.map(Option::unwrap_or_default)))
}

/// An option's value as a line number, counted from one, or the refusal of the command line.
fn line(value: &OsString, args: &[OsString]) -> Result<usize, String> {
    value
        .to_str()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|line| *line >= 1)
        .ok_or_else(|| refused(args))
}

/// `impact` and its options, each at most once, in any order: the hand-off file, the project and the
/// path, which it needs, and the symbol, `--json` and `--direct`, which it may have (yak-graph spec
/// CMD-1, IMP-2; impact closeness spec DIRECT-1).
fn impact(args: &[OsString]) -> Result<Command, String> {
    let mut hand_off = None;
    let mut project = None;
    let mut path = None;
    let mut symbol = None;
    let mut json = false;
    let mut direct = false;
    let mut words = args[1..].iter();

    while let Some(option) = words.next() {
        let option = option.to_str();

        if option == Some(JSON_OPTION) && !json {
            json = true;
            continue;
        }

        if option == Some(DIRECT_OPTION) && !direct {
            direct = true;
            continue;
        }

        let value = words.next().ok_or_else(|| refused(args))?;

        match option {
            Some(HAND_OFF_OPTION) if hand_off.is_none() => hand_off = Some(PathBuf::from(value)),
            Some(PROJECT_OPTION) if project.is_none() => project = Some(text(value, args)?),
            Some(PATH_OPTION) if path.is_none() => path = Some(text(value, args)?),
            Some(SYMBOL_OPTION) if symbol.is_none() => symbol = Some(text(value, args)?),
            _ => return Err(refused(args)),
        }
    }

    let (Some(hand_off), Some(project), Some(path)) = (hand_off, project, path) else {
        return Err(format!(
            "`impact` needs `{HAND_OFF_OPTION} <file>`, `{PROJECT_OPTION} <id>` and `{PATH_OPTION} <path>`; \
             it answers {ACCEPTED}"
        ));
    };

    Ok(Command::Impact {
        hand_off,
        project,
        path,
        symbol,
        json,
        direct,
    })
}

/// An option's value as text, or the refusal of the command line when it is not text.
fn text(value: &OsString, args: &[OsString]) -> Result<String, String> {
    value.to_str().map(str::to_owned).ok_or_else(|| refused(args))
}

/// The refusal of a command line the binary does not answer.
fn refused(args: &[OsString]) -> String {
    let given = args
        .iter()
        .map(|arg| arg.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ");

    format!("cannot do `{given}`; it answers {ACCEPTED}")
}
