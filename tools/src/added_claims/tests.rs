use super::*;

fn found(prose: Prose, text: &str) -> Vec<(usize, String)> {
    read("a file", prose, text)
        .into_iter()
        .map(|s| (s.line, s.text))
        .collect()
}

fn lines(expected: &[(usize, &str)]) -> Vec<(usize, String)> {
    expected
        .iter()
        .map(|(n, s)| (*n, (*s).to_owned()))
        .collect()
}

#[test]
fn a_markdown_sentence_keeps_its_line_and_loses_its_marks() {
    let text = "\
# A heading

One runs
over lines. Two (in brackets.) **Three.** `code` opens four! (**`code`** five.) See R 4.5.2, e.g. This one.
- An item
  that wraps. Its second
2. > A quoted item
| A row | of a table |
- ```bash
  # Every line fenced under an item.
  ```

```text
Every fenced line.
```
After the fence";
    assert_eq!(
        found(Prose::Markdown, text),
        lines(&[
            (1, "A heading"),
            (3, "One runs over lines."),
            (4, "Two (in brackets.)"),
            (4, "**Three.**"),
            (4, "`code` opens four!"),
            (4, "(**`code`** five.)"),
            (4, "See R 4.5.2, e.g. This one."),
            (5, "An item that wraps."),
            (6, "Its second"),
            (7, "A quoted item"),
            (8, "A row | of a table |"),
            (16, "After the fence"),
        ])
    );
}

#[test]
fn rust_gives_its_comments_and_function_names() {
    let text = "\
//! The module.
//!
//! - an item
/// ```
/// every_fenced();
fn after_an_open_fence() {
    let url = \"https://every.example\"; // a trailing comment
    // One comment
    // over two lines.
}
pub(crate) const fn holds_everywhere<T>() {}";
    assert_eq!(
        found(Prose::Slashes, text),
        lines(&[
            (1, "The module."),
            (3, "an item"),
            (6, "`after_an_open_fence`"),
            (7, "a trailing comment"),
            (8, "One comment over two lines."),
            (11, "`holds_everywhere`"),
        ])
    );
}

#[test]
fn a_script_gives_its_whole_line_comments() {
    let text = "#!/usr/bin/env bash\n# One\n# comment.\nrun # not read\n  # Indented.\n";
    assert_eq!(
        found(Prose::Hash, text),
        lines(&[(2, "One comment."), (5, "Indented.")])
    );
}

#[test]
fn the_path_or_first_line_says_what_a_file_holds() {
    let kind = |path, text| {
        prose_of(path, text).map(|prose| match prose {
            Prose::Markdown => "md",
            Prose::Slashes => "//",
            Prose::Hash => "#",
        })
    };
    for (path, text, expected) in [
        ("docs/a.md", "", Some("md")),
        ("src/a.rs", "", Some("//")),
        ("assets/a.wgsl", "", Some("//")),
        ("scripts/a.sh", "", Some("#")),
        ("Cargo.toml", "", Some("#")),
        (".github/a.yml", "", Some("#")),
        ("scripts/check", "#!/usr/bin/env bash\n", Some("#")),
        ("scripts/steps", "# shellcheck shell=bash\n", Some("#")),
        ("LICENSE", "All rights", None),
        ("a.png", "#!", None),
    ] {
        assert_eq!(kind(path, text), expected, "{path}");
    }
}

#[test]
fn a_claim_holds_one_of_the_words_whole() {
    for text in [
        "Every row",
        "it reads NOTHING.",
        "`fits_for_each_giver`",
        "no-op",
        "Everything else",
        "Neither does.",
    ] {
        assert!(is_claim(text), "{text}");
    }
    for text in ["Anyway", "a note", "It reads the rows.", ""] {
        assert!(!is_claim(text), "{text}");
    }
}

struct Checkout(tempfile::TempDir);

impl Checkout {
    fn git(&self, args: &[&str]) {
        let identity = ["-c", "user.name=A", "-c", "user.email=a@example.invalid"];
        git(self.0.path(), &[&identity[..], args].concat()).expect("git");
    }
    fn write(&self, path: &str, text: &str) {
        let path = self.0.path().join(path);
        fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
        fs::write(path, text).expect("a file");
    }
    fn commit(&self) {
        self.git(&["add", "-A"]);
        self.git(&[
            "commit",
            "-q",
            "--no-verify",
            "--no-gpg-sign",
            "-m",
            "A commit",
        ]);
    }
    /// The exit status and what it printed.
    fn run(&self, args: &[&str]) -> (u8, String) {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let mut out = Vec::new();
        let status = execute(self.0.path(), &args, &mut out).expect("a list");
        (status, String::from_utf8(out).expect("UTF-8"))
    }
    fn list(&self) -> String {
        let text = fs::read_to_string(self.0.path().join("local/claims.md")).expect("the list");
        text.split_once("\n\n- ")
            .map_or(String::new(), |(_, entries)| format!("- {entries}"))
    }
}

/// `main` holds a guide and a source file; `ticket` starts there and `main` then moves on.
fn checkout() -> Checkout {
    let checkout = Checkout(tempfile::tempdir().expect("a scratch folder"));
    checkout.git(&["init", "-q", "-b", "main"]);
    checkout.write(".gitignore", "/local/\n");
    checkout.write("local/kept", "");
    checkout.write("guide.md", "Every old sentence. All that moves.\n");
    checkout.write("gone.md", "Nothing here stays but this moves too.\n");
    checkout.write("src/a.rs", "/// Never wraps\n/// here.\nfn old() {}\n");
    checkout.commit();
    checkout.git(&["switch", "-q", "-c", "ticket"]);
    checkout.git(&["switch", "-q", "main"]);
    checkout.write("later.md", "Every later sentence of main.\n");
    checkout.write("guide.md", "Every sentence that main reworded.\n");
    checkout.commit();
    checkout.git(&["switch", "-q", "ticket"]);
    checkout
}

const RUN: [&str; 2] = ["local/claims.md", "main"];

#[test]
fn it_lists_what_the_change_says_anew() {
    let checkout = checkout();
    assert_eq!(
        checkout.run(&RUN),
        (0, "local/claims.md: 0 claims, 0 not settled\n".into())
    );

    checkout.write("guide.md", "Every old sentence. Plain. Only a new one.\n");
    checkout.write(
        "src/a.rs",
        "/// Never\n/// wraps here.\nfn old() {}\n/// All that moves.\nfn holds_for_every_case() {}\n",
    );
    checkout.commit();
    // Uncommitted and untracked work counts, and a deleted file, a link and a picture do not.
    fs::remove_file(checkout.0.path().join("gone.md")).expect("a file");
    checkout.write(
        "new.md",
        "Nothing here stays but this moves too. Both are new.\n\nBoth are new.\n",
    );
    checkout.write("a.png", "Every byte.");
    std::os::unix::fs::symlink("new.md", checkout.0.path().join("link.md")).expect("a link");
    checkout.write("local/body.md", "Each check passed. It is short.\n");

    let (status, out) = checkout.run(&[&RUN[..], &["local/body.md"]].concat());
    assert_eq!(status, 1);
    assert_eq!(out, "local/claims.md: 4 claims, 4 not settled\n");
    assert_eq!(
        checkout.list(),
        "\
- guide.md:1 — Only a new one.
  Settled by:

- src/a.rs:5 — `holds_for_every_case`
  Settled by:

- new.md:1 — Both are new.
  Settled by:

- local/body.md:1 — Each check passed.
  Settled by:
"
    );
}

#[test]
fn it_keeps_what_was_filled_in_until_the_sentence_changes() {
    let checkout = checkout();
    checkout.write(
        "new.md",
        "Every first. Every second. Every third. Every fourth.\n",
    );
    assert_eq!(checkout.run(&RUN).0, 1);
    let path = checkout.0.path().join("local/claims.md");
    let filled = fs::read_to_string(&path)
        .expect("the list")
        .replacen(
            "Settled by:\n",
            "Settled by: `a_test`, which counts\n  - two of them.\n",
            1,
        )
        .replacen("Settled by:\n", "Settled by:\n  a search\n", 1);
    fs::write(&path, filled).expect("the list");

    checkout.write(
        "new.md",
        "Plain.\n\nEvery first. Every second, reworded. Every third.\n",
    );
    let (status, out) = checkout.run(&RUN);
    assert_eq!(status, 1);
    assert_eq!(
        out,
        "\
gone: new.md — Every second.
  Settled by: a search
local/claims.md: 3 claims, 2 not settled
"
    );
    let list = "\
- new.md:3 — Every first.
  Settled by: `a_test`, which counts
  - two of them.

- new.md:3 — Every second, reworded.
  Settled by:

- new.md:3 — Every third.
  Settled by:
";
    assert_eq!(checkout.list(), list);
    // Run again with nothing changed, it writes the same list and has nothing gone to tell.
    assert_eq!(
        checkout.run(&RUN).1,
        "local/claims.md: 3 claims, 2 not settled\n"
    );
    assert_eq!(checkout.list(), list);

    let settled = fs::read_to_string(&path)
        .expect("the list")
        .replace("Settled by:\n", "Settled by: a run\n");
    fs::write(&path, settled).expect("the list");
    assert_eq!(
        checkout.run(&RUN),
        (0, "local/claims.md: 3 claims, 0 not settled\n".into())
    );
}

/// A line that is neither an entry nor an indented part of one could be an answer, so it is
/// neither dropped nor taken for the answer to the entry above it.
#[test]
fn a_list_with_a_line_that_has_no_place_is_refused_as_it_stands() {
    let checkout = checkout();
    checkout.write("new.md", "Every first. Every second.\n");
    assert_eq!(checkout.run(&RUN).0, 1);
    let path = checkout.0.path().join("local/claims.md");
    let blank = fs::read_to_string(&path).expect("the list");
    for (old, new) in [
        ("\n  Settled by:\n", "\n  **Settled by:** a search\n"),
        ("\n  Settled by:\n", "\nSettled by: a search\n"),
        ("\n  Settled by:\n", "\n"),
        ("\n  Settled by:\n", "\n  Settled by:\n## A second group\n"),
        ("\n\n- ", "\n\nAn answer up here.\n\n- "),
        ("\n\n- ", "\n\n  An indented one.\n\n- "),
    ] {
        let edited = blank.replacen(old, new, 1);
        assert_ne!(edited, blank, "{new}");
        fs::write(&path, &edited).expect("the list");
        let args = RUN.map(String::from);
        let refused = execute(checkout.0.path(), &args, &mut Vec::new());
        assert!(refused.is_err(), "{new}");
        assert_eq!(fs::read_to_string(&path).expect("the list"), edited);
    }
}

#[test]
fn a_mistake_leaves_the_file_it_names_alone() {
    let checkout = checkout();
    checkout.write("local/notes.md", "My notes.\n");
    for args in [
        &["local/notes.md", "main"][..],
        &["local/claims.md", "no-such-branch"],
        &["local/claims.md", "main", "no-such-file.md"],
        &["local/claims.md"],
        &[],
    ] {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        assert!(
            execute(checkout.0.path(), &args, &mut Vec::new()).is_err(),
            "{args:?}"
        );
    }
    let read = |path| fs::read_to_string(checkout.0.path().join(path));
    assert_eq!(read("local/notes.md").expect("the notes"), "My notes.\n");
    assert!(read("local/claims.md").is_err());
}
