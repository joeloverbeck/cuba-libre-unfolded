//! `cuba-tools player-folders` (#205): each tool's folder for a faction's session, written
//! through the shared module, with the installed client. What the tools then do with them
//! is measured in real sessions and not here.
use cuba_libre_unfolded::{
    Faction, faction_seats,
    player_folders::{Places, checkout, checkout_from},
};
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::{fs as unix_fs, fs::PermissionsExt},
    path::{Path, PathBuf},
    process::{Command, Output},
};
use unfolded_agent_players::folder::CODEX_WAIT;

fn written(data: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cuba-tools"))
        .arg("player-folders")
        .env("HOME", data.join("home"))
        .env("XDG_DATA_HOME", data)
        .output()
        .unwrap()
}

/// Every file under `directory`, as a path within it.
fn files(directory: &Path) -> Vec<String> {
    let mut found = vec![];
    let mut left = vec![directory.to_owned()];
    while let Some(next) = left.pop() {
        for entry in fs::read_dir(next).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                left.push(path);
            } else {
                let within = path.strip_prefix(directory).unwrap();
                found.push(within.display().to_string());
            }
        }
    }
    found.sort();
    found
}

fn settings(root: &Path) -> Value {
    let settings = root.join("player/claude-code/.claude/settings.json");
    serde_json::from_slice(&fs::read(settings).unwrap()).unwrap()
}

#[test]
fn each_tool_has_a_folder_of_the_instructions_and_its_permission() {
    let data = tempfile::tempdir().unwrap();
    let output = written(data.path());
    assert!(output.status.success(), "{output:?}");
    let root = data.path().join("cuba-libre-unfolded");
    let said = String::from_utf8(output.stdout).unwrap();
    for (folder, tool) in [("claude-code", "claude"), ("codex", "codex")] {
        let directory = root.join("player").join(folder);
        let command = format!("cd -- '{}' && {tool}", directory.display());
        assert!(said.lines().any(|line| line.trim() == command), "{said}");
    }
    let client = root.join("client/cuba-player");
    let path = client.to_str().unwrap();
    assert_eq!(
        files(&root),
        [
            "client/cuba-player",
            "player/claude-code/.claude/settings.json",
            "player/claude-code/CLAUDE.md",
            "player/codex/.codex/config.toml",
            "player/codex/.codex/rules/player.rules",
            "player/codex/AGENTS.md",
        ]
    );

    // One document for both tools and every seat, the client named by its path alone.
    let read = |name: &str| fs::read_to_string(root.join("player").join(name)).unwrap();
    let instructions = read("claude-code/CLAUDE.md");
    assert_eq!(instructions, read("codex/AGENTS.md"));
    assert_eq!(
        instructions
            .replace(path, "cuba-player")
            .replace(CODEX_WAIT, "{CODEX_WAIT}"),
        include_str!("../../docs/player-instructions.md")
    );
    assert!(!instructions.replace(path, "").contains("cuba-player"));
    assert!(instructions.contains(CODEX_WAIT));

    // The client runs and is not writable; the permission names it and nothing else.
    let mode = fs::metadata(&client).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o555);
    assert!(
        Command::new(&client)
            .arg("--help")
            .output()
            .unwrap()
            .status
            .success()
    );
    assert_eq!(
        settings(&root)["permissions"]["allow"],
        json!([format!("Bash({path}:*)")])
    );
    assert!(read("codex/.codex/rules/player.rules").contains(&format!("[\"{path}\"]")));

    // What the human needs to open a session is printed.
    for place in ["player/claude-code", "player/codex", "client/cuba-player"] {
        assert!(said.contains(root.join(place).to_str().unwrap()), "{said}");
    }
}

/// Claude Code's file tools may read neither the saves nor the checkout, whose ignored
/// `local/` holds saves and captures too (correction 28). The library's denials stay.
#[test]
fn claude_code_is_denied_reading_the_saves_and_the_checkout() {
    let data = tempfile::tempdir().unwrap();
    assert!(written(data.path()).status.success());
    let root = data.path().join("cuba-libre-unfolded");
    let settings = settings(&root);
    let denied: Vec<&str> = settings["permissions"]["deny"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| rule.as_str().unwrap())
        .collect();
    let (reads, writes): (Vec<&str>, _) = denied.iter().partition(|r| r.starts_with("Read("));
    let saves = root.join("saves");
    assert_eq!(
        reads,
        [
            format!("Read(/{}/**)", saves.display()),
            format!("Read(/{}/**)", checkout().display()),
            format!(
                "Read(/{}/home/.local/share/cuba-libre-unfolded/saves/**)",
                data.path().display()
            ),
        ]
    );
    assert!(writes.contains(&"Edit(/.claude/**)"), "{writes:?}");

    // Setup can be retried if it stopped while replacing the generated settings.
    let path = root.join("player/claude-code/.claude/settings.json");
    fs::remove_file(&path).unwrap();
    assert!(written(data.path()).status.success());
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(path).unwrap()).unwrap(),
        settings
    );
}

/// The build's checkout is its nearest `.git` root, widened to the enclosing checkout
/// when the build runs from a worktree nested inside its owning checkout.
#[test]
fn the_checkout_is_the_one_that_holds_the_repository() {
    let built = Path::new(env!("CARGO_MANIFEST_DIR"));
    let checkout = checkout();
    let canon_built = built.canonicalize().unwrap();
    let canon_checkout = checkout.canonicalize().unwrap();
    assert!(canon_built.starts_with(&canon_checkout));

    let nearest = built
        .ancestors()
        .find(|at| at.join(".git").symlink_metadata().is_ok());
    match nearest {
        Some(at) if at.join(".git").is_dir() => assert_eq!(checkout, at),
        Some(at) => {
            // Use git's common directory as an independent oracle for nested vs external
            // (or bare-repo) linked worktrees when git is available.
            let common = Command::new("git")
                .args([
                    "-C",
                    built.to_str().unwrap(),
                    "rev-parse",
                    "--path-format=absolute",
                    "--git-common-dir",
                ])
                .output()
                .ok()
                .filter(|out| out.status.success())
                .and_then(|out| String::from_utf8(out.stdout).ok())
                .map(|path| PathBuf::from(path.trim_end()));
            match common {
                Some(common_dir) => {
                    let enclosing = common_dir
                        .is_dir()
                        .then_some(common_dir.as_path())
                        .filter(|p| p.file_name().and_then(|n| n.to_str()) == Some(".git"))
                        .and_then(Path::parent)
                        .and_then(|p| p.canonicalize().ok())
                        .filter(|owner| at.canonicalize().unwrap().starts_with(owner));
                    match enclosing {
                        Some(canon_owner) => assert_eq!(canon_checkout, canon_owner),
                        None => assert_eq!(checkout, at),
                    }
                }
                None => {
                    // Only reached if `git` cannot run in this environment.
                    assert!(checkout == at || checkout.join(".git").is_dir());
                }
            }
        }
        None => assert_eq!(checkout, built),
    }
}

#[test]
fn a_linked_worktree_outside_its_checkout_resolves_to_the_worktree_not_an_unrelated_ancestor() {
    let dir = tempfile::tempdir().unwrap();
    let unrelated = dir.path().join("unrelated");
    fs::create_dir_all(unrelated.join(".git")).unwrap();

    let owner_meta = dir.path().join("owner/.git/worktrees/linked");
    fs::create_dir_all(&owner_meta).unwrap();
    fs::write(owner_meta.join("commondir"), "../..\n").unwrap();

    let worktree = unrelated.join("worktrees/linked");
    let nested_dir = worktree.join("crates/sub");
    fs::create_dir_all(&nested_dir).unwrap();

    // Absolute gitdir pointing outside `unrelated`.
    fs::write(
        worktree.join(".git"),
        format!("gitdir: {}\n", owner_meta.display()),
    )
    .unwrap();
    assert_eq!(checkout_from(&worktree), worktree);
    assert_eq!(checkout_from(&nested_dir), worktree);

    // Relative gitdir pointing outside `unrelated`.
    fs::write(
        worktree.join(".git"),
        "gitdir: ../../../owner/.git/worktrees/linked\n",
    )
    .unwrap();
    assert_eq!(checkout_from(&worktree), worktree);
    assert_eq!(checkout_from(&nested_dir), worktree);
}

#[test]
fn a_linked_worktree_nested_in_its_checkout_resolves_to_the_enclosing_checkout() {
    let dir = tempfile::tempdir().unwrap();
    let enclosing = dir.path().join("checkout");
    let metadata = enclosing.join(".git/worktrees/linked");
    fs::create_dir_all(&metadata).unwrap();
    fs::write(metadata.join("commondir"), "../..\n").unwrap();

    let worktree = enclosing.join("local/worktrees/linked");
    let nested_dir = worktree.join("crates/sub");
    fs::create_dir_all(&nested_dir).unwrap();
    let expected = enclosing.canonicalize().unwrap();

    // Absolute gitdir with relative commondir.
    fs::write(
        worktree.join(".git"),
        format!("gitdir: {}\n", metadata.display()),
    )
    .unwrap();
    assert_eq!(checkout_from(&worktree), expected);
    assert_eq!(checkout_from(&nested_dir), expected);

    // Relative gitdir (git worktree.useRelativePaths) with relative commondir.
    fs::write(
        worktree.join(".git"),
        "gitdir: ../../../.git/worktrees/linked\n",
    )
    .unwrap();
    assert_eq!(checkout_from(&worktree), expected);
    assert_eq!(checkout_from(&nested_dir), expected);

    // Relative gitdir with absolute commondir.
    fs::write(
        metadata.join("commondir"),
        format!("{}\n", enclosing.join(".git").display()),
    )
    .unwrap();
    assert_eq!(checkout_from(&worktree), expected);
    assert_eq!(checkout_from(&nested_dir), expected);

    // Symlinked path reaching the nested worktree still resolves to the enclosing checkout.
    let alias = dir.path().join("checkout-alias");
    unix_fs::symlink(&enclosing, &alias).unwrap();
    assert_eq!(
        checkout_from(&alias.join("local/worktrees/linked/crates/sub")),
        expected
    );
}

#[test]
fn a_normal_checkout_and_a_directory_without_git_resolve_as_expected() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    let subdir = repo.join("src/deep");
    fs::create_dir_all(repo.join(".git")).unwrap();
    fs::create_dir_all(&subdir).unwrap();

    assert_eq!(checkout_from(&repo), repo);
    assert_eq!(checkout_from(&subdir), repo);

    let without_git = Path::new("/nonexistent/cuba-libre-unfolded-no-git/sub");
    assert!(!without_git.ancestors().any(|at| at.join(".git").exists()));
    assert_eq!(checkout_from(without_git), without_git);
}

#[test]
fn a_malformed_or_incomplete_git_file_falls_back_to_the_worktree() {
    let dir = tempfile::tempdir().unwrap();
    let unrelated = dir.path().join("unrelated");
    fs::create_dir_all(unrelated.join(".git")).unwrap();

    let worktree = unrelated.join("nested/linked");
    let subdir = worktree.join("sub");
    fs::create_dir_all(&subdir).unwrap();

    // Missing prefix, empty path, dangling target.
    for content in [
        "not a gitdir file\n",
        "gitdir: \n",
        "gitdir: /nonexistent/cuba-libre-missing/gitdir\n",
    ] {
        fs::write(worktree.join(".git"), content).unwrap();
        assert_eq!(checkout_from(&worktree), worktree, "{content:?}");
        assert_eq!(checkout_from(&subdir), worktree, "{content:?}");
    }

    // Valid gitdir missing commondir, empty commondir, then dangling commondir target.
    let no_common = dir.path().join("meta-no-common");
    fs::create_dir_all(&no_common).unwrap();
    fs::write(
        worktree.join(".git"),
        format!("gitdir: {}\n", no_common.display()),
    )
    .unwrap();
    assert_eq!(checkout_from(&worktree), worktree);

    fs::write(no_common.join("commondir"), "   \n").unwrap();
    assert_eq!(checkout_from(&worktree), worktree);

    fs::write(
        no_common.join("commondir"),
        "/nonexistent/cuba-libre-missing/.git\n",
    )
    .unwrap();
    assert_eq!(checkout_from(&worktree), worktree);

    // Broken `.git` symlink stops at the worktree instead of walking to `unrelated`.
    let broken = unrelated.join("broken-link-wt");
    fs::create_dir_all(broken.join("sub")).unwrap();
    unix_fs::symlink(
        "/nonexistent/cuba-libre-missing/gitfile",
        broken.join(".git"),
    )
    .unwrap();
    assert_eq!(checkout_from(&broken), broken);
    assert_eq!(checkout_from(&broken.join("sub")), broken);

    // Bare-repo commondir (not named `.git`) enclosing the worktree.
    let bare = dir.path().join("bare.git");
    let bare_meta = bare.join("worktrees/linked");
    let bare_worktree = bare.join("linked");
    fs::create_dir_all(&bare_meta).unwrap();
    fs::create_dir_all(&bare_worktree).unwrap();
    fs::write(bare_meta.join("commondir"), "../..\n").unwrap();
    fs::write(
        bare_worktree.join(".git"),
        format!("gitdir: {}\n", bare_meta.display()),
    )
    .unwrap();
    assert_eq!(checkout_from(&bare_worktree), bare_worktree);

    // `commondir` pointing to a `.git` file rather than a directory.
    let fake_owner = unrelated.join("fake-owner");
    let fake_meta = dir.path().join("fake-meta");
    let fake_worktree = fake_owner.join("linked");
    fs::create_dir_all(&fake_meta).unwrap();
    fs::create_dir_all(&fake_worktree).unwrap();
    fs::write(fake_owner.join(".git"), "not a dir\n").unwrap();
    fs::write(
        fake_meta.join("commondir"),
        format!("{}\n", fake_owner.join(".git").display()),
    )
    .unwrap();
    fs::write(
        fake_worktree.join(".git"),
        format!("gitdir: {}\n", fake_meta.display()),
    )
    .unwrap();
    assert_eq!(checkout_from(&fake_worktree), fake_worktree);
}

#[test]
fn a_read_denial_covering_tmpdir_is_refused_before_anything_is_written() {
    let data = tempfile::tempdir().unwrap();
    let temp = data.path().join("cuba-libre-unfolded/saves/tmp");
    fs::create_dir_all(&temp).unwrap();
    let refused = Command::new(env!("CARGO_BIN_EXE_cuba-tools"))
        .arg("player-folders")
        .env("HOME", data.path().join("home"))
        .env("XDG_DATA_HOME", data.path())
        .env("TMPDIR", &temp)
        .output()
        .unwrap();
    assert_eq!(refused.status.code(), Some(1));
    let error = String::from_utf8(refused.stderr).unwrap();
    assert!(error.contains("TMPDIR"), "{error}");
    assert!(error.contains(temp.to_str().unwrap()), "{error}");
    assert!(files(data.path()).is_empty());
    assert!(!data.path().join("cuba-libre-unfolded/player").exists());
    assert!(!data.path().join("cuba-libre-unfolded/client").exists());
}

#[test]
fn a_file_a_session_left_is_refused_and_named_and_notes_are_kept() {
    let data = tempfile::tempdir().unwrap();
    assert!(written(data.path()).status.success());
    let player = data.path().join("cuba-libre-unfolded/player");
    let note = player.join("codex/notes/directorio.md");
    fs::create_dir_all(note.parent().unwrap()).unwrap();
    fs::write(&note, "mine").unwrap();
    let planted = player.join("codex/AGENTS.override.md");
    fs::write(&planted, "other").unwrap();
    let instructions = player.join("claude-code/CLAUDE.md");
    fs::write(&instructions, "changed").unwrap();

    let refused = written(data.path());
    assert_eq!(refused.status.code(), Some(1));
    let error = String::from_utf8(refused.stderr).unwrap();
    assert!(error.contains(planted.to_str().unwrap()), "{error}");
    assert_eq!(fs::read(&instructions).unwrap(), b"changed");

    fs::remove_file(planted).unwrap();
    assert!(written(data.path()).status.success());
    assert_ne!(fs::read(&instructions).unwrap(), b"changed");
    assert_eq!(fs::read(note).unwrap(), b"mine");
}

#[test]
fn a_place_a_permission_cannot_spell_is_refused_before_anything_is_written() {
    let data = tempfile::tempdir().unwrap();
    let refused = written(&data.path().join("my data"));
    assert_eq!(refused.status.code(), Some(1));
    assert!(files(data.path()).is_empty());
    let wrong = Command::new(env!("CARGO_BIN_EXE_cuba-tools"))
        .args(["player-folders", "elsewhere"])
        .env("XDG_DATA_HOME", data.path())
        .output()
        .unwrap();
    assert!(!wrong.status.success());
    assert!(files(data.path()).is_empty());
}

/// The line names the faction, the socket and the instructions, for each tool.
#[test]
fn a_line_names_the_faction_the_socket_and_the_instructions() {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap());
    let within = home.join(".local/share/cuba-libre-unfolded");
    let socket = Path::new("/run/user/1000/cuba-libre-players.sock");
    for (data, folders) in [
        (&*within, "~/.local/share/cuba-libre-unfolded/player"),
        (Path::new("/srv/cuba"), "/srv/cuba/player"),
    ] {
        for faction in Faction::ALL {
            assert_eq!(
                faction_seats::line(faction, socket, Some(&Places::of(data))),
                format!(
                    "Play {} in Cuba Libre at the socket {}, by the instructions in {folders}: claude-code/CLAUDE.md or codex/AGENTS.md.",
                    faction.name(),
                    socket.display()
                )
            );
        }
    }
}
