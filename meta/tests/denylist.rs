//! No shipped text names anything on `tools/name-denylist.txt`
//! (`docs/WORLD_DESIGN.md` §13.3): the franchise's names must not reach a
//! dialogue line, a card, a place or a comment.

use std::fs;
use std::path::{Path, PathBuf};

/// What is scanned, from the repo root: the `.rs`, `.json`, `.js`, `.html` and
/// `.webmanifest` files in each (a directory is searched recursively).
const ROOTS: &[&str] = &[
    "engine/src",
    "meta/src",
    "web/src",
    "web/world",
    "web/audio",
    "web/index.html",
    "web/manifest.webmanifest",
];

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

/// The list: one name per line, `#` comments and blank lines skipped.
fn denylist() -> Vec<String> {
    let text = fs::read_to_string(repo().join("tools/name-denylist.txt"))
        .expect("tools/name-denylist.txt");
    text.lines()
        .map(|l| l.split('#').next().unwrap().trim())
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

/// Each name found in `text` as a whole word, case-sensitive: what touches it
/// on either side must not be `[A-Za-z0-9_]`.
fn hits(text: &str, names: &[&str]) -> Vec<String> {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    // A JSON escape (`\n`) before a name is a break, not part of the word.
    let text = text.replace("\\n", " ").replace("\\t", " ");
    names
        .iter()
        .filter(|name| {
            text.match_indices(**name).any(|(i, m)| {
                !text[..i].chars().next_back().is_some_and(word)
                    && !text[i + m.len()..].chars().next().is_some_and(word)
            })
        })
        .map(|name| name.to_string())
        .collect()
}

fn files(path: PathBuf, out: &mut Vec<PathBuf>) {
    if path.is_dir() {
        for entry in fs::read_dir(&path).unwrap() {
            files(entry.unwrap().path(), out);
        }
    } else if matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("rs" | "json" | "js" | "html" | "webmanifest")
    ) {
        out.push(path);
    }
}

#[test]
fn shipped_text_names_nothing_on_the_denylist() {
    let list = denylist();
    let names: Vec<&str> = list.iter().map(String::as_str).collect();
    let mut found = vec![];
    for root in ROOTS {
        let mut paths = vec![];
        files(repo().join(root), &mut paths);
        assert!(!paths.is_empty(), "nothing to scan in {root}");
        paths.sort();
        for path in paths {
            let shown = path.strip_prefix(repo()).unwrap().display().to_string();
            let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{shown}: {e}"));
            for (n, line) in text.lines().enumerate() {
                for name in hits(line, &names) {
                    found.push(format!("{shown}:{}: {name}", n + 1));
                }
            }
        }
    }
    assert!(found.is_empty(), "denied names:\n{}", found.join("\n"));
}

#[test]
fn the_denylist_catches_a_planted_name() {
    let list = denylist();
    let first = list.first().expect("the deny-list is empty").as_str();
    assert_eq!(hits(&format!("say hi to {first}."), &[first]), [first]);
    assert_eq!(hits(&format!("\"Hi.\\n{first}'s\""), &[first]), [first]);
    assert!(hits(&format!("{first}ish x{first} {first}_1"), &[first]).is_empty());
}
