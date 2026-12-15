//! The Python reader as the tests start it: from its source folder, with a Python 3.11 or later
//! (yak-graph Python spec PYR-3, TST-4).

use std::env;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

/// The environment variable that names the Python the tests start the reader with.
const VARIABLE: &str = "YAK_TEST_PYTHON";

/// Whether a program answers `--version` as a Python 3.11 or later does: `Python 3.<minor>[.<patch>]`.
fn is_recent(program: &str) -> bool {
    let Ok(answered) = Command::new(program).arg("--version").output() else {
        return false;
    };
    let said = String::from_utf8_lossy(&answered.stdout);
    let version = said.trim().strip_prefix("Python 3.").unwrap_or_default();
    let minor = version.split('.').next().unwrap_or_default();

    answered.status.success() && minor.parse::<u32>().is_ok_and(|minor| minor >= 11)
}

/// The Python the tests start the reader with: the one `YAK_TEST_PYTHON` names, else the first of
/// `python3` and `python` on `PATH` whose version is 3.11 or later, never the `py` launcher. With none,
/// the test fails with one line that names both (yak-graph Python spec TST-4).
pub fn python_program() -> String {
    if let Some(named) = env::var_os(VARIABLE) {
        return named.into_string().expect("the variable is valid UTF-8");
    }

    ["python3", "python"]
        .into_iter()
        .find(|program| is_recent(program))
        .map_or_else(
            || panic!("no Python 3.11 or later is on PATH as python3 or python; install one, or name it in {VARIABLE}"),
            str::to_owned,
        )
}

/// The Python reader's main file, in this repository's `readers/python/`.
fn main_file() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("readers/python/main.py")
        .to_str()
        .expect("the repository's folder is valid UTF-8")
        .to_owned()
}

/// The Python reader's version, read from its `VERSION` line rather than written here: release-please bumps that
/// line, and the analyzer refuses a reader whose hello answers a version other than its entry's.
fn version() -> &'static str {
    include_str!("../../readers/python/yak_reader/__init__.py")
        .lines()
        .find_map(|line| line.strip_prefix("VERSION = \""))
        .and_then(|rest| rest.split('"').next())
        .expect("the reader's package sets VERSION")
}

/// The entry of the Python reader this repository holds, started as yakshaver starts it (yak-graph Python
/// spec PYR-3, PYR-6).
pub fn python() -> Value {
    json!({
        "name": "python",
        "version": version(),
        "extensions": [".py"],
        "fileNames": ["pyproject.toml", "requirements*.txt"],
        "runtime": "Python 3.11 or later",
        "supplies": ["route", "call", "package"],
        "command": [python_program(), "-I", "-S", "-B", "-X", "utf8", main_file()],
        "update": "install Python 3.11 or later"
    })
}
