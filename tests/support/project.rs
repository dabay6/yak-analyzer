//! A made-up project as a git repository of its own in a temporary folder, for the tests that run the
//! binary on one (spec FIX-1).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

/// Shuts the machine's and the user's own git settings out of a command, global excludes included, and
/// the analyzer's timing switch, so that a test's result does not depend on the machine (spec TEST-1a).
fn alone(command: &mut Command) -> &mut Command {
    let none = Path::new(env!("CARGO_TARGET_TMPDIR")).join("no-git-settings");

    if !none.exists() {
        fs::write(&none, "").expect("an empty settings file can be written");
    }

    command
        .env("GIT_CONFIG_GLOBAL", &none)
        .env("GIT_CONFIG_SYSTEM", &none)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("YAK_ANALYZER_TIMINGS")
}

/// One made-up project.
pub struct Project {
    /// The folder that holds the checkout and, beside it, the project's hand-off files and whatever
    /// else a test makes outside the checkout.
    pub home: PathBuf,
    /// The checkout's root.
    pub root: PathBuf,
}

impl Project {
    /// A new project of the name given, with an empty git repository as its checkout.
    pub fn new(name: &str) -> Self {
        let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);

        // The folder is left over from an earlier run, or is not there: either way it is made new.
        let _ = fs::remove_dir_all(&home);

        let project = Self {
            root: home.join("checkout"),
            home,
        };

        fs::create_dir_all(&project.root).expect("the project's folder can be made");
        project.git(&["init", "--quiet", "--initial-branch=main"]);

        project
    }

    /// Writes a file of the project, with the folders above it.
    pub fn write(&self, path: &str, content: &str) -> &Self {
        let file = self.root.join(path);

        fs::create_dir_all(file.parent().expect("a file has a folder")).expect("the folder can be made");
        fs::write(file, content).expect("the file can be written");

        self
    }

    /// Runs git in the checkout and returns what it printed. The command must succeed.
    pub fn git(&self, args: &[&str]) -> String {
        let mut git = Command::new("git");

        git.args(["-c", "user.name=test", "-c", "user.email=test@example.invalid"])
            .args(["-c", "protocol.file.allow=always"])
            // A commit may start git's maintenance in the background, which takes and drops a lock file
            // under `.git` while a test reads the folder.
            .args(["-c", "maintenance.auto=false", "-c", "gc.auto=0"])
            .args(args)
            .current_dir(&self.root);

        let ran = alone(&mut git).output().expect("git starts");

        assert!(
            ran.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&ran.stderr)
        );

        String::from_utf8_lossy(&ran.stdout).into_owned()
    }

    /// Tracks everything that is not ignored, in one commit.
    pub fn commit(&self) -> &Self {
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "--message", "the project"]);

        self
    }

    /// A command of the binary, to run in the checkout with the machine's and the user's git settings
    /// shut out.
    pub fn binary(&self, command: &str) -> Command {
        let mut binary = Command::new(env!("CARGO_BIN_EXE_yak-analyzer"));

        binary.arg(command).current_dir(&self.root);
        alone(&mut binary);

        binary
    }

    /// Runs a command of the binary in the checkout, after the change the test asks for, and returns
    /// how it ended. `graph` runs twice, in-process and through git, and the two must end the same, apart
    /// from the notices a reading through git alone gives (entry points at fallow's time spec SAME-1).
    pub fn start(&self, command: &str, change: impl Fn(&mut Command)) -> Output {
        let mut binary = self.binary(command);

        change(&mut binary);

        let output = binary.output().expect("the binary starts");
        let asked = binary.get_envs().any(|(name, _)| name == READ_THROUGH_GIT);

        if command == "graph" && !asked {
            let mut through_git = self.binary(command);

            change(&mut through_git);
            through_git.env(READ_THROUGH_GIT, "1");
            same(&output, &through_git.output().expect("the binary starts"));
        }

        output
    }

    /// Runs `graph` in the checkout, after the change the test asks for, and returns how it ended.
    pub fn run(&self, change: impl Fn(&mut Command)) -> Output {
        self.start("graph", change)
    }

    /// The document `graph` prints for the checkout. The run must succeed and write no line.
    pub fn graph(&self) -> Value {
        printed(&self.run(|_| {}))
    }

    /// Writes a hand-off file that names the folder given as the root, with the folders yak's detection
    /// looked in and the stacks given, and returns the file's path.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "taken by value so that each test passes its `json!` stacks as they are"
    )]
    pub fn hand_off(&self, root: &Path, folders: &[&str], stacks: Value) -> String {
        let folder = self.home.join("hand-off");
        let file = folder.join("hand-off.json");
        let text = |path: &Path| path.to_str().expect("the test's folder is valid UTF-8").to_owned();
        let document = json!({
            "formatVersion": 1,
            "root": text(root),
            "detection": { "folders": folders, "truncated": false },
            "stacks": stacks,
            "siblings": text(&folder),
        });

        fs::create_dir_all(&folder).expect("the folder can be made");
        fs::write(&file, document.to_string()).expect("the hand-off file can be written");

        text(&file)
    }
}

/// The variable that makes a run read the working tree through git (entry points at fallow's time spec WT-8).
pub const READ_THROUGH_GIT: &str = "YAK_ANALYZER_READ_THROUGH_GIT";

/// Checks that a run in-process and the same run through git ended the same: the same exit code and line,
/// and the same document once the notice of a reading through git is left out, and git's warning and the
/// in-process reader's paths not read are taken as one (spec SAME-1, WT-9).
fn same(in_process: &Output, through_git: &Output) {
    assert_eq!(in_process.status.code(), through_git.status.code());

    // A stopped run's line is compared; a run that went on may have written its timings, which vary.
    if !in_process.status.success() {
        assert_eq!(
            String::from_utf8_lossy(&in_process.stderr),
            String::from_utf8_lossy(&through_git.stderr)
        );

        return;
    }

    let compared = |output: &Output| {
        let mut document: Value = serde_json::from_slice(&output.stdout).expect("the binary prints JSON");

        if let Some(notices) = document["notices"].as_array_mut() {
            notices.retain(|notice| notice["kind"] != "read-through-git");

            for notice in notices.iter_mut() {
                if notice["kind"] == "git-warning" || notice["kind"] == "paths-not-read" {
                    *notice = json!({ "kind": "paths-not-read" });
                }
            }

            // The notices are printed in the order of their kinds, which the two kinds above do not share.
            notices.sort_by_key(ToString::to_string);
        }

        document
    };

    assert_eq!(compared(in_process), compared(through_git));
}

/// The document a successful run printed.
pub fn printed(output: &Output) -> Value {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(output.stderr, [] as [u8; 0]);

    serde_json::from_slice(&output.stdout).expect("the binary prints JSON")
}

/// The one line a stopped run wrote, after checking that it stopped as a stop does.
pub fn stopped(output: &Output) -> String {
    let error = String::from_utf8_lossy(&output.stderr).into_owned();

    assert_eq!(output.status.code(), Some(1), "{error}");
    assert!(output.stdout.is_empty(), "{error}");
    assert_eq!(error.lines().count(), 1, "{error}");

    error.trim_end().to_owned()
}

/// The paths of the files a document lists, in its order.
pub fn paths(document: &Value) -> Vec<&str> {
    document["files"]
        .as_array()
        .expect("a list of files")
        .iter()
        .map(|file| file["path"].as_str().expect("a path"))
        .collect()
}

/// The kinds of the notices a document holds, in its order.
pub fn notices(document: &Value) -> Vec<&str> {
    document["notices"]
        .as_array()
        .expect("a list of notices")
        .iter()
        .map(|notice| notice["kind"].as_str().expect("a kind"))
        .collect()
}
