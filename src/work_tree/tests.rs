//! The options the in-process reader opens a repository with, the settings it pins, and the repositories it
//! leaves to git (entry points at fallow's time spec WT-4, WT-8, DEP-1, SAME-6).

// The escapes below run into the words after them, as in `\trepositoryformatversion`, and one setting is made up.
// cspell:ignore trepositoryformatversion tignorecase tfsmonitor newthing

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{LeftOut, Reader, THROUGH_GIT, as_git, opened, place, repository, through_git};
use crate::files::Record;

/// A folder of the test's own under the system's temporary folder, removed when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// A new folder named for the test and this process, holding a repository git would read: a `.git` folder
    /// with the settings given, no commit and no index.
    fn repository(name: &str, config: &str) -> Self {
        let path = std::env::temp_dir().join(format!("yak-analyzer-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);

        for folder in [".git/objects", ".git/refs/heads", "app"] {
            fs::create_dir_all(path.join(folder)).expect("the folder can be made");
        }

        fs::write(path.join(".git/HEAD"), "ref: refs/heads/main\n").expect("the file can be written");
        fs::write(path.join(".git/config"), config).expect("the file can be written");

        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_options_turn_off_every_way_gix_has_of_starting_git() {
    let options = opened(gix::open::Options::isolated());
    let permissions = options.permissions;

    // Asking git where it is installed is how gix finds the installation's settings and attributes.
    assert!(!permissions.config.git_binary);
    assert!(!permissions.attributes.git_binary);
    // No attributes are read: the listing needs none, and the system's would be found through git.
    assert!(!permissions.attributes.system);
    assert!(!permissions.attributes.git);
    // The settings git reads, with their includes, and no `GIT_CONFIG_COUNT` pairs, which git is started without.
    assert!(permissions.config.git);
    assert!(permissions.config.user);
    assert!(permissions.config.includes);
    assert!(!permissions.config.env);
    assert_eq!(permissions.env.objects, gix::sec::Permission::Deny);
}

#[test]
fn the_pinned_settings_win_over_those_of_the_repository() {
    let folder = Folder::repository(
        "pinned",
        "[core]\n\trepositoryformatversion = 0\n\tignorecase = true\n\tfsmonitor = true\n\tuntrackedCache = true\n",
    );
    let repo = repository(&folder.0.join("app")).expect("the reader opens the repository");
    let config = repo.config_snapshot();

    assert_eq!(config.boolean("core.ignorecase"), Some(false));
    assert_eq!(config.boolean("core.fsmonitor"), Some(false));
    assert_eq!(config.boolean("core.untrackedCache"), Some(false));
    assert_eq!(place(&repo, &folder.0.join("app")), "app/");
}

#[test]
fn an_extension_the_reader_does_not_read_and_reftable_are_left_to_git() {
    let unknown = Folder::repository(
        "unknown-extension",
        "[core]\n\trepositoryformatversion = 1\n[extensions]\n\tnewThing = true\n",
    );
    let reftable = Folder::repository(
        "reftable",
        "[core]\n\trepositoryformatversion = 1\n[extensions]\n\trefStorage = reftable\n",
    );
    let known = Folder::repository(
        "known-extensions",
        "[core]\n\trepositoryformatversion = 1\n[extensions]\n\tworktreeConfig = true\n\trefStorage = files\n",
    );

    assert_eq!(
        repository(&unknown.0).err(),
        Some("the repository sets extensions.newthing, which the reader does not read".to_owned())
    );
    assert_eq!(
        repository(&reftable.0).err(),
        Some("the repository keeps its references in reftable".to_owned())
    );
    assert!(repository(&known.0).is_ok());
}

#[test]
fn a_real_path_is_printed_as_git_prints_it() {
    // A local path loses the `\\?\` the system adds, and its backslashes.
    assert_eq!(as_git(r"\\?\C:\work\repo", r"C:\work\repo", true), "C:/work/repo");
    // A network share is printed as git prints one, not as a relative `UNC/...`.
    assert_eq!(
        as_git(r"\\?\UNC\server\share\repo", r"\\server\share\repo", true),
        "//server/share/repo"
    );
    assert_eq!(
        as_git(r"\\?\UNC\server\share\repo", r"\\?\UNC\server\share\repo", true),
        "//server/share/repo"
    );
    // A drive letter mapped to a share keeps its letter, as git does.
    assert_eq!(as_git(r"\\?\UNC\server\share\repo", r"Z:\repo", true), "Z:/repo");
    assert_eq!(as_git(r"\\?\UNC\server\share\repo", r"\\?\Z:\repo", true), "Z:/repo");
    // Its `.` and `..` are worked out, as for a linked worktree's relative gitdir.
    assert_eq!(
        as_git(
            r"\\?\UNC\server\share\repo\wt",
            r"Z:\repo\.git\worktrees\x\.\..\..\..\wt",
            true
        ),
        "Z:/repo/wt"
    );
    // Elsewhere the path is left as it is.
    assert_eq!(as_git("/work/repo", "/work/repo", false), "/work/repo");
}

#[test]
fn a_run_holds_one_notice_of_a_reading_through_git_whatever_the_reasons() {
    let mut notices = Vec::new();

    through_git("the server's checkout is not trusted", &mut notices);
    through_git("the sibling's index has a link extension", &mut notices);
    through_git("the server's checkout is not trusted", &mut notices);

    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].kind(), THROUGH_GIT);
    assert_eq!(
        notices[0].sentence(),
        "The working tree is read through git, since the server's checkout is not trusted."
    );
}

/// Runs git in the folder, with no settings of the user's or the system's, and checks that it succeeded.
fn git(folder: &Path, args: &[&str]) {
    let ran = Command::new("git")
        .args(["-c", "user.name=test", "-c", "user.email=test@example.invalid"])
        .args(args)
        .current_dir(folder)
        .env("GIT_CONFIG_GLOBAL", folder.join(".git/none"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git starts");

    assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stderr));
}

#[test]
fn a_tracked_file_the_walk_reports_is_present_after_one_look_per_folder() {
    let path = std::env::temp_dir().join(format!("yak-analyzer-looks-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    let folder = Folder(path);

    for file in [
        "a.ts",
        "src/b.ts",
        "src/c.ts",
        "src/d.ts",
        "vendor/kept.ts",
        "vendor/also.ts",
        "gone.ts",
        "held.md",
    ] {
        let file = folder.0.join(file);

        fs::create_dir_all(file.parent().expect("a file has a folder")).expect("the folder can be made");
        fs::write(file, "").expect("the file can be written");
    }

    git(&folder.0, &["init", "--quiet", "--initial-branch", "main"]);
    git(&folder.0, &["add", "."]);
    git(&folder.0, &["commit", "--quiet", "--message", "the files"]);
    git(&folder.0, &["update-index", "--skip-worktree", "src/d.ts"]);
    fs::write(folder.0.join(".gitignore"), "vendor/\n").expect("the file can be written");
    fs::remove_file(folder.0.join("gone.ts")).expect("the file can be removed");
    fs::remove_file(folder.0.join("held.md")).expect("the file can be removed");
    fs::create_dir(folder.0.join("held.md")).expect("the folder can be made");

    let reader = Reader::open(&folder.0).expect("the reader opens the repository");
    let mut notices = Vec::new();
    let (records, looks) = reader.listed(&folder.0, &mut notices).expect("the files are listed");
    let missing: Vec<&str> = records
        .iter()
        .filter_map(|record| match record {
            Record::Tracked {
                name, missing: true, ..
            } => Some(name.as_str()),
            _ => None,
        })
        .collect();

    // One look for each of the three folders holding tracked files the walk reported (the top, `src` and the
    // ignored `vendor`), one each for the deleted file and the file the disk holds as a folder, which it could
    // not report, and none for the skip-worktree file. `vendor` holds two tracked files, so a walk that stopped
    // reporting them in the ignored folder would cost two looks there and make the count 6.
    assert_eq!(looks, 5);
    assert_eq!(missing, ["gone.ts", "src/d.ts"]);
    assert_eq!(notices, [] as [crate::notice::Notice; 0]);
}

#[test]
fn the_look_for_left_out_paths_on_disk_takes_each_folder_once_and_none_under_one_that_is_not_there() {
    let path = std::env::temp_dir().join(format!("yak-analyzer-left-out-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    let folder = Folder(path);
    let left = [
        "docs/deep/deeper/one.md",
        "docs/deep/two.md",
        "docs/three.md",
        "src/four.ts",
        "src/five.ts",
    ];

    for file in left.iter().chain(&["src/kept.ts"]) {
        let file = folder.0.join(file);

        fs::create_dir_all(file.parent().expect("a file has a folder")).expect("the folder can be made");
        fs::write(file, "").expect("the file can be written");
    }

    git(&folder.0, &["init", "--quiet", "--initial-branch", "main"]);
    git(&folder.0, &["add", "."]);
    git(&folder.0, &["commit", "--quiet", "--message", "the files"]);

    let looks = || {
        let reader = Reader::open(&folder.0).expect("the reader opens the repository");
        let mut left_out = LeftOut::new(&folder.0, true);

        assert_eq!(left_out.check(&reader.index), Ok(()));

        left_out.looks
    };

    assert_eq!(looks(), 0);

    fs::remove_dir_all(folder.0.join("docs")).expect("the folder can be removed");
    fs::remove_file(folder.0.join("src/four.ts")).expect("the file can be removed");
    fs::remove_file(folder.0.join("src/five.ts")).expect("the file can be removed");
    git(
        &folder.0,
        &[&["update-index", "--skip-worktree"], left.as_slice()].concat(),
    );

    // One look for `docs`, which is not there and settles the three files under it, one for `src`, and one for
    // each of the two files left out of it.
    assert_eq!(looks(), 4);
}
