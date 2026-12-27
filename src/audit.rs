//! The `audit` command: reads the project, and with a base the base commit too, and prints what the
//! reading shows as one SARIF 2.1.0 document with one run (spec CMD-1, REPORT-1, COMMIT-1, INH-4).
//!
//! The run names the tool and lists its rules, the findings and the notices.

// cspell:ignore SRCROOT

use std::fmt::Write as _;
use std::path::Path;
use std::thread;

use serde_json::{Value, json};

use crate::complexity::Detail;
use crate::files;
use crate::findings::{self, Finding, Location, Rule};
use crate::git;
use crate::inherit::{self, Base};
use crate::narrow::Narrow;
use crate::notice::{self, Notice};
use crate::reading::{self, Reading, Start};
use crate::stop::Stop;
use crate::timings::Stages;
use crate::tree::Tree;
use crate::work_tree::WorkTree;
use crate::{INTERFACE_VERSION, STACK};

/// The key of `partialFingerprints` that holds a finding's fingerprint, with the scheme's version in
/// it, so that a later scheme can sit beside it (spec REPORT-3).
const FINGERPRINT_KEY: &str = "yakAnalyzer/v1";

/// Where the schema of SARIF 2.1.0 is published.
const SCHEMA: &str = "https://docs.oasis-open.org/sarif/sarif/v2.1.0/errata01/os/schemas/sarif-schema-2.1.0.json";

/// The version of SARIF the report is written in.
const SARIF_VERSION: &str = "2.1.0";

/// The name SARIF gives the folder every path of the report is relative to: the root.
const ROOT: &str = "%SRCROOT%";

/// The characters of a path that a URI holds as they are, besides letters and digits: the unreserved
/// ones, the sub-delimiters, `@`, and the `/` between segments (RFC 3986).
const PLAIN: &str = "-._~!$&'()*+,;=@/";

/// Reads the project, with the hand-off file given or with none, and with the base given the base
/// commit too, and returns the report, narrowed as asked (spec CMD-1, CMD-3; MCP server spec CLI-2).
pub fn run(hand_off: Option<&Path>, base: Option<&str>, narrow: Narrow) -> Result<String, Stop> {
    let start = reading::start(hand_off)?;
    let narrow = narrow.checked(&start.root)?;

    report(start, base, &narrow).map(|document| format!("{document:#}"))
}

/// Reads the project from the start given, and with the base given the base commit too, and returns
/// the report with the findings the narrowing keeps (MCP server spec TOOL-1). The stops come in RUN-4's
/// order: the base is asked about after the working tree's file list, as its steps 7b and 7c.
pub fn report(start: Start, base: Option<&str>, narrow: &Narrow) -> Result<Value, Stop> {
    let Start {
        handed,
        root,
        mut notices,
    } = start;
    let work = WorkTree::open(root.clone(), &mut notices);
    let listing = files::list(&work, &mut notices)?;
    let Some(base) = base else {
        // `audit` is not timed: its readings take the stages switched off (spec TIME-6a).
        return reading::read(
            handed.as_ref(),
            &Tree::working(work),
            listing,
            notices,
            &mut Stages::new(false),
        )
        .map(|reading| printed(reading, None, narrow));
    };
    let commit = git::commit(&root, base)?;

    if git::partial(&root)?
        && let Some(version) = git::older_than(git::NO_LAZY_FETCH)
    {
        let (major, minor) = git::NO_LAZY_FETCH;

        return Err(Stop::new(format!(
            "the root is in a partial clone, and git {version} cannot read the base without fetching over the \
             network; a partial clone needs git {major}.{minor} or newer, so update git"
        )));
    }

    let mut base_notices = Vec::new();
    let (base_tree, base_listing) = Tree::base(work.clone(), &commit, &mut base_notices)?;
    let working_tree = Tree::working(work);

    // The two sides are read at once, each on a thread with the stack every reading has (dead-code spec
    // INH-4, LIFE-3).
    let (working, base) = thread::scope(|scope| {
        let base = thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(scope, || {
                let reading = reading::read(
                    handed.as_ref(),
                    &base_tree,
                    base_listing,
                    base_notices,
                    &mut Stages::new(false),
                )?;
                let renamed = git::renamed(base_tree.root(), &commit)?;

                Ok::<_, Stop>(Base {
                    commit: commit.clone(),
                    reading,
                    renames: inherit::renames(&renamed.output),
                    renames_cut_short: renamed.warning.is_some_and(|warning| warning.contains("rename")),
                })
            })
            .map_err(|error| Stop::new(format!("the base cannot be read on a thread of its own ({error})")))?;
        let working = reading::read(
            handed.as_ref(),
            &working_tree,
            listing,
            notices,
            &mut Stages::new(false),
        );
        let base = base.join().unwrap_or_else(|fault| std::panic::resume_unwind(fault));

        Ok::<_, Stop>((working?, base?))
    })?;

    Ok(printed(working, Some(base), narrow))
}

/// The report `audit` prints for a reading, compared with the base's where there is one, with the
/// findings the narrowing keeps. The comparison is made before the narrowing, so a finding is new or
/// unchanged whatever is kept.
fn printed(mut reading: Reading, base: Option<Base>, narrow: &Narrow) -> Value {
    let (mut found, notices) = findings::find(&reading);

    reading.notices.extend(notices);

    if let Some(base) = base {
        let compared = inherit::mark(&reading, &mut found, &base);

        reading.notices.extend(compared);
        // The base's notices for a template, style block or stylesheet passed over are its duplication's
        // (duplication in Vue templates and CSS spec READ-3, READ-4).
        reading.notices.extend(
            base.reading
                .notices
                .into_iter()
                .chain(base.reading.scripts.blocks)
                .chain(base.reading.sheets.unread)
                .map(Notice::of_base),
        );
    }

    found.retain(|finding| narrow.holds(&finding.location.path) && narrow.takes_rule(finding.rule.name()));

    let mut document = json!({
        "$schema": SCHEMA,
        "version": SARIF_VERSION,
        "runs": [{
            "columnKind": "utf16CodeUnits",
            "invocations": [{
                "executionSuccessful": true,
                "toolExecutionNotifications": notice::sorted(reading.notices)
                    .iter()
                    .map(notification)
                    .collect::<Vec<Value>>(),
            }],
            "properties": { "interfaceVersion": INTERFACE_VERSION },
            "results": found.iter().map(result).collect::<Vec<Value>>(),
            "tool": {
                "driver": {
                    "informationUri": env!("CARGO_PKG_REPOSITORY"),
                    "name": env!("CARGO_PKG_NAME"),
                    "rules": Rule::ALL.iter().map(|rule| described(*rule)).collect::<Vec<Value>>(),
                    "version": env!("CARGO_PKG_VERSION"),
                },
            },
        }],
    });

    // An object's keys in order, whatever order they were added in.
    document.sort_all_objects();

    document
}

/// One rule as the run lists it.
fn described(rule: Rule) -> Value {
    json!({ "id": rule.name(), "shortDescription": { "text": rule.description() } })
}

/// One finding as a result of the run: its rule, its message, its location, the other places it
/// involves, and its fingerprint (spec REPORT-1).
fn result(finding: &Finding) -> Value {
    let mut result = json!({
        "level": "warning",
        "locations": [placed(&finding.location)],
        "message": { "text": finding.message },
        "partialFingerprints": { FINGERPRINT_KEY: finding.fingerprint },
        "ruleId": finding.rule.name(),
        "ruleIndex": finding.rule.index(),
    });

    if let Some(baseline) = finding.baseline {
        result["baselineState"] = json!(baseline.name());
    }

    if let Some(detail) = &finding.complexity {
        result["properties"] = json!({ "complexity": bag(detail) });
    }

    // A duplication finding's copies are its locations, in their order, with the kind of its runs and
    // their length (duplication spec DUP-3; inside statements spec TELL-2).
    if let Some(group) = &finding.group {
        result["properties"] = json!({ "duplication": {
            "copies": std::iter::once(&finding.location)
                .chain(&finding.related)
                .map(|copy| json!({ "endLine": copy.end_line, "path": copy.path, "startLine": copy.line }))
                .collect::<Vec<Value>>(),
            "kind": group.kind.word(),
            "length": group.length,
            "lines": group.lines,
            "tokens": group.tokens,
        } });
    }

    if !finding.related.is_empty() {
        result["relatedLocations"] = finding
            .related
            .iter()
            .enumerate()
            .map(|(id, location)| {
                let mut related = placed(location);

                related["id"] = json!(id);
                related
            })
            .collect();
    }

    result
}

/// The property bag of a complexity finding: the function, its scores, the limits, the measures it is
/// over, and with a base its scores there, or `null` where the base does not have it (complexity spec
/// CPX-3).
fn bag(detail: &Detail) -> Value {
    let mut bag = json!({
        "cognitive": detail.scores.cognitive,
        "cognitiveLimit": detail.limits.cognitive,
        "cyclomatic": detail.scores.cyclomatic,
        "cyclomaticLimit": detail.limits.cyclomatic,
        "function": detail.function,
        "over": detail.over,
    });

    if let Some(base) = detail.base {
        bag["base"] = base.map_or(
            Value::Null,
            |base| json!({ "cognitive": base.cognitive, "cyclomatic": base.cyclomatic }),
        );
    }

    bag
}

/// A location as SARIF writes one: the file, and the line, the column and the last line where there are
/// some.
fn placed(location: &Location) -> Value {
    let mut physical = json!({ "artifactLocation": artifact(&location.path) });

    if let Some(line) = location.line {
        physical["region"] = json!({ "startLine": line });

        if let Some(column) = location.column {
            physical["region"]["startColumn"] = json!(column);
        }

        if let Some(end) = location.end_line {
            physical["region"]["endLine"] = json!(end);
        }
    }

    json!({ "physicalLocation": physical })
}

/// One notice as a notification of the run's invocation: its kind, its sentence, and its file where
/// it has one (spec REPORT-4).
fn notification(notice: &Notice) -> Value {
    let mut notification = json!({
        "descriptor": { "id": notice.kind() },
        "level": "note",
        "message": { "text": notice.sentence() },
    });

    if let Some(file) = notice.file() {
        notification["locations"] = json!([{ "physicalLocation": { "artifactLocation": artifact(file) } }]);
    }

    // A notice of the base's reading says so in its property bag (dead-code spec REPORT-4).
    if notice.is_base() {
        notification["properties"] = json!({ "base": true });
    }

    notification
}

/// A file as SARIF names one: its path from the root, as a URI.
fn artifact(path: &str) -> Value {
    json!({ "uri": uri(path), "uriBaseId": ROOT })
}

/// A path as a relative URI: each byte a URI cannot hold as it is, is written as `%` and its two
/// hexadecimal digits (RFC 3986).
fn uri(path: &str) -> String {
    let mut uri = String::with_capacity(path.len());

    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || PLAIN.as_bytes().contains(&byte) {
            uri.push(char::from(byte));
        } else {
            // Writing into a String cannot fail.
            let _ = write!(uri, "%{byte:02X}");
        }
    }

    uri
}
