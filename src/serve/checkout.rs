//! Which checkout a tool call is about, and what it reads there: the hand-off file and the root (MCP
//! server spec CHK-1 to CHK-4).

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::notice::Notice;
use crate::reading::{self, Start};
use crate::stop::Stop;
use crate::work_tree::{Checkout, THROUGH_GIT};

/// The kind of the notice for a checkout read with the server's own declarations (spec CHK-3).
const NO_HAND_OFF_FOR_CHECKOUT: &str = "no-hand-off-for-checkout";

/// What a tool call reads, and where it is.
pub struct Asked {
    /// What every reading of the call starts from: the hand-off file, the root and the notices so far.
    pub start: Start,
    /// The checkout's top folder, as `git worktree list` prints it (spec CHK-4).
    pub checkout: String,
    /// The root's place in the checkout, `.` at its top (spec CHK-4).
    pub place: String,
    /// The base the checkout's own hand-off file states; none when it states none, or when the checkout
    /// is read with the server's declarations (spec TOOL-1).
    pub base: Option<String>,
}

/// Works out what a call about the checkout given reads, or the server's own checkout when none is
/// given, with the server's hand-off file or with none: each time it is asked, so a worktree made a
/// moment ago, or a hand-off file yak has just written, is seen (spec SRV-7, CHK-2).
pub fn asked(hand_off: Option<&Path>, checkout: Option<&str>) -> Result<Asked, Stop> {
    let mut own = reading::start(hand_off)?;
    let Checkout {
        prefix: place,
        top,
        worktrees,
    } = Checkout::of(&own.root, &mut own.notices)?;
    let own_top = canonical(&top)?;
    let tops: Vec<(String, PathBuf)> = worktrees
        .into_iter()
        .filter_map(|top| {
            let made = fs::canonicalize(&top).ok()?;

            Some((top, made))
        })
        .collect();
    let wanted = match checkout {
        None => own_top.clone(),
        Some(path) => fs::canonicalize(path).map_err(|_| refused(path, &tops))?,
    };
    let Some((shown, _)) = tops.iter().find(|(_, top)| *top == wanted) else {
        return Err(refused(checkout.unwrap_or_default(), &tops));
    };

    if wanted == own_top {
        return Ok(Asked {
            base: own.handed.as_ref().and_then(|handed| handed.base.clone()),
            start: own,
            checkout: shown.clone(),
            place: shown_place(&place),
        });
    }

    let Some(mut handed) = own.handed else {
        // A server started without a hand-off file reads every checkout with no declarations (spec SRV-1).
        let root = at_place(shown, &place)?;

        return Ok(Asked {
            start: Start {
                handed: None,
                root,
                notices: own.notices,
            },
            checkout: shown.clone(),
            place: shown_place(&place),
            base: None,
        });
    };

    if let Some(file) = sibling(handed.siblings.as_deref(), &wanted, &tops)? {
        let mut start = reading::start(Some(&file))?;

        // The server's own check that fell back to git is the call's too, and its notice comes first, so a
        // later fallback adds no second one (spec WHERE-1).
        if !start.notices.iter().any(|notice| notice.kind() == THROUGH_GIT) {
            start
                .notices
                .extend(own.notices.into_iter().filter(|notice| notice.kind() == THROUGH_GIT));
        }

        let found = Checkout::of(&start.root, &mut start.notices)?.prefix;

        return Ok(Asked {
            base: start.handed.as_ref().and_then(|handed| handed.base.clone()),
            start,
            checkout: shown.clone(),
            place: shown_place(&found),
        });
    }

    // No file of its own: the server's declarations, at the same place in that checkout (spec CHK-3).
    let root = at_place(shown, &place)?;
    let mut notices = own.notices;

    handed.root.clone_from(&root);
    notices.push(Notice::new(
        NO_HAND_OFF_FOR_CHECKOUT,
        None,
        format!(
            "yak has written no hand-off file for the checkout {shown}, so it is read with the declarations of \
             the server's own checkout."
        ),
    ));

    Ok(Asked {
        start: Start {
            handed: Some(handed),
            root,
            notices,
        },
        checkout: shown.clone(),
        place: shown_place(&place),
        base: None,
    })
}

/// The hand-off file in the siblings folder whose root lies in the checkout wanted, and not in another
/// checkout inside it; none when the folder holds none. Only each file's `root` is read to find it, and a
/// file whose `root` cannot be read is passed over, since it cannot be about the checkout asked for
/// (spec CHK-3).
fn sibling(folder: Option<&Path>, wanted: &Path, tops: &[(String, PathBuf)]) -> Result<Option<PathBuf>, Stop> {
    let Some(entries) = folder.and_then(|folder| fs::read_dir(folder).ok()) else {
        return Ok(None);
    };
    let mut found: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|file| {
            root_of(file).is_some_and(|root| {
                tops.iter()
                    .map(|(_, top)| top)
                    .filter(|top| root.starts_with(top))
                    .max_by_key(|top| top.components().count())
                    .is_some_and(|holder| holder == wanted)
            })
        })
        .collect();

    match found.len() {
        0 => Ok(None),
        1 => Ok(found.pop()),
        _ => {
            found.sort();

            let files: Vec<String> = found.iter().map(|file| file.display().to_string()).collect();

            Err(Stop::new(format!(
                "more than one hand-off file names a root in the checkout {}: {}; yak writes one for each \
                 checkout, so remove the stale one",
                wanted.display(),
                files.join(", ")
            )))
        }
    }
}

/// The root a hand-off file names, made canonical, where the file is JSON with a `root` that is a path.
fn root_of(file: &Path) -> Option<PathBuf> {
    let bytes = fs::read(file).ok()?;
    let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    let document: Value = serde_json::from_slice(text).ok()?;

    fs::canonicalize(document.get("root")?.as_str()?).ok()
}

/// The root at the place given in the checkout given, which must be a folder there (spec CHK-3).
fn at_place(checkout: &str, place: &str) -> Result<PathBuf, Stop> {
    let root = Path::new(checkout).join(place.trim_end_matches('/'));

    if root.is_dir() {
        Ok(root)
    } else {
        Err(Stop::new(format!(
            "{} is not a folder in the checkout {checkout}, which has no hand-off file of its own; yak writes one \
             when it runs an audit or launches the server there",
            root.display()
        )))
    }
}

/// A path made canonical by the file system, so letter case, separators, short names and links do not
/// decide whether two paths are one (spec CHK-2).
fn canonical(path: &Path) -> Result<PathBuf, Stop> {
    fs::canonicalize(path).map_err(|error| {
        Stop::new(format!(
            "{} cannot be read ({error}); start the server in a checkout",
            path.display()
        ))
    })
}

/// The root's place as an answer shows it: `.` at the checkout's top, and its folder without the `/` git
/// ends it with.
fn shown_place(place: &str) -> String {
    match place.trim_end_matches('/') {
        "" => ".".to_owned(),
        folder => folder.to_owned(),
    }
}

/// The refusal of a checkout that `git worktree list` does not name, listing those it does (spec CHK-2).
fn refused(path: &str, tops: &[(String, PathBuf)]) -> Stop {
    let listed: Vec<&str> = tops.iter().map(|(top, _)| top.as_str()).collect();

    Stop::new(format!(
        "`{path}` is not one of this repository's checkouts; name one of those `git worktree list` gives: {}",
        listed.join(", ")
    ))
}
