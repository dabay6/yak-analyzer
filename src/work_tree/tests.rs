//! The options the in-process reader opens a repository with, the settings it pins, and the repositories it
//! leaves to git (entry points at fallow's time spec WT-4, WT-8, DEP-1, SAME-6).

use std::fs;
use std::path::PathBuf;

use super::{THROUGH_GIT, as_git, opened, place, repository, through_git};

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
fn the_pinned_settings_win_over_the_repositorys_own() {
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
