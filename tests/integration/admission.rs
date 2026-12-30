//! Hash admission: a missing or changed file of any manifest in `MANIFESTS` refuses
//! launch before any save. New art is covered once its manifest is listed there.
use crate::explore::parallel;
use cuba_libre_unfolded::assets;
use std::path::Path;

/// The files a manifest admits, by their paths under `art/atlas/`.
pub fn admitted(manifest: &str) -> Vec<&str> {
    manifest
        .lines()
        .map(|line| line.split_once("  art/atlas/").unwrap().1)
        .collect()
}

fn all() -> Vec<&'static str> {
    let mut names: Vec<_> = assets::MANIFESTS.iter().flat_map(|m| admitted(m)).collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// A copy of the admitted art.
fn copy(to: &Path) {
    for name in all() {
        let path = to.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::copy(Path::new("art/atlas").join(name), path).unwrap();
    }
}

/// No private cards here: intact art passes and reaches the card check.
fn refusal(art: &Path, cards: &Path) -> String {
    format!("{:#}", assets::inspect(art, cards).err().unwrap())
}

/// Every manifest beside the art is in `MANIFESTS`, so the test below reaches its files.
/// `palette-sources.sha256` is a test record, not an admission manifest.
#[test]
fn every_manifest_is_admitted() {
    let mut written: Vec<String> = std::fs::read_dir("art/atlas")
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "sha256"))
        .filter(|path| !path.ends_with("palette-sources.sha256"))
        .map(|path| std::fs::read_to_string(path).unwrap())
        .collect();
    let mut listed = assets::MANIFESTS.map(str::to_owned).to_vec();
    written.sort_unstable();
    listed.sort_unstable();
    assert_eq!(listed, written);
}

#[test]
fn launch_refuses_any_missing_or_changed_admitted_file() {
    let names = all();
    let cards = tempfile::tempdir().unwrap();
    // Each share breaks files in its own copy of the art.
    let shares: Vec<_> = names.chunks(16).collect();
    parallel(&shares, |_, share| {
        let art = tempfile::tempdir().unwrap();
        copy(art.path());
        let refused = || refusal(art.path(), cards.path());
        assert!(refused().contains("Required private card"), "{}", refused());
        for name in share.iter() {
            let path = art.path().join(name);
            let original = std::fs::read(&path).unwrap();
            std::fs::remove_file(&path).unwrap();
            let missing = refused();
            assert!(
                missing.contains("Required art missing") && missing.contains(name),
                "{missing}"
            );
            let mut changed = original.clone();
            changed[original.len() / 2] ^= 1;
            std::fs::write(&path, changed).unwrap();
            let changed = refused();
            assert!(
                changed.contains("Required art changed") && changed.contains(name),
                "{changed}"
            );
            std::fs::write(&path, original).unwrap();
        }
        assert!(refused().contains("Required private card"));
    });
}

/// Every Event picture is required at launch, and one refusal names each that is missing or is
/// another file, with its Event's title.
#[test]
fn launch_names_every_event_picture_that_is_missing_or_wrong() {
    let cards = tempfile::tempdir().unwrap();
    std::fs::write(cards.path().join("card-09.png"), b"not the face").unwrap();
    std::fs::create_dir(cards.path().join("card-10.png")).unwrap();
    let refused = refusal(Path::new("art/atlas"), cards.path());
    assert!(refused.contains("Required private card"), "{refused}");
    for card in 1..=48 {
        let named = format!("card-{card:02}.png ({}", cuba_libre_unfolded::title(card));
        let state = match card {
            9 => "is another file; expected SHA-256",
            10 => "cannot be read: Assets must be regular files",
            _ => "is missing",
        };
        let line = refused.lines().find(|line| line.contains(&named));
        assert!(line.unwrap().contains(state), "{refused}");
    }
    assert!(refused.contains("cuba-libre-card-back.png"), "{refused}");
    // No Propaganda card is played yet, so none of their pictures is asked for.
    assert!(!refused.contains("card-49.png"), "{refused}");
}

#[test]
fn file_backed_glb_recheck_verifies_every_glb_without_requiring_pngs() {
    assert_eq!(
        assets::FILE_BACKED_GLBS,
        [
            "atlas-terror-token.glb",
            "atlas-sabotage-barn.glb",
            "atlas-sabotage-factory.glb",
            "atlas-sabotage-mill.glb",
            "atlas-cash-wad.glb",
            "atlas-kidnap-die.glb",
            "atlas-kidnap-tray.glb",
        ]
    );
    let art = tempfile::tempdir().unwrap();
    for name in assets::FILE_BACKED_GLBS {
        std::fs::copy(Path::new("art/atlas").join(name), art.path().join(name)).unwrap();
    }
    // Intact file-backed GLBs pass even when no PNGs or other Atlas files exist.
    assets::verify_file_backed_glbs(art.path()).unwrap();

    for name in assets::FILE_BACKED_GLBS {
        let path = art.path().join(name);
        let original = std::fs::read(&path).unwrap();

        // Missing file is refused with the asset name.
        std::fs::remove_file(&path).unwrap();
        let missing = format!(
            "{:#}",
            assets::verify_file_backed_glbs(art.path()).unwrap_err()
        );
        assert!(
            missing.contains("Required art missing") && missing.contains(name),
            "{missing}"
        );

        // Valid symlink is refused as non-regular, naming the asset.
        let target = art.path().join("linked-target.glb");
        std::fs::write(&target, &original).unwrap();
        std::os::unix::fs::symlink(&target, &path).unwrap();
        let linked = format!(
            "{:#}",
            assets::verify_file_backed_glbs(art.path()).unwrap_err()
        );
        assert!(linked.contains(name), "{linked}");
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_file(&target).unwrap();

        // Broken symlink is refused, naming the asset.
        std::os::unix::fs::symlink(art.path().join("absent-target.glb"), &path).unwrap();
        let broken = format!(
            "{:#}",
            assets::verify_file_backed_glbs(art.path()).unwrap_err()
        );
        assert!(broken.contains(name), "{broken}");
        std::fs::remove_file(&path).unwrap();

        // Modified bytes are refused with the asset name.
        let mut changed = original.clone();
        changed[original.len() / 2] ^= 1;
        std::fs::write(&path, changed).unwrap();
        let tampered = format!(
            "{:#}",
            assets::verify_file_backed_glbs(art.path()).unwrap_err()
        );
        assert!(
            tampered.contains("Required art changed") && tampered.contains(name),
            "{tampered}"
        );

        // Unreadable file is refused before hashing, naming the asset.
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::write(&path, &original).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
            let unreadable = assets::verify_file_backed_glbs(art.path());
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
            let message = format!("{:#}", unreadable.unwrap_err());
            assert!(
                message.contains("Required art unreadable")
                    && message.contains(name)
                    && !message.contains("Required art changed"),
                "{message}"
            );
        }

        // Oversized (> 4 MiB) file is refused before hashing, naming the asset.
        std::fs::write(&path, vec![0u8; 4 * 1024 * 1024 + 1]).unwrap();
        let oversized = format!(
            "{:#}",
            assets::verify_file_backed_glbs(art.path()).unwrap_err()
        );
        assert!(
            oversized.contains("Required art unreadable")
                && oversized.contains(name)
                && !oversized.contains("Required art changed"),
            "{oversized}"
        );

        // Restore original and confirm clean pass.
        std::fs::write(&path, original).unwrap();
    }
    assets::verify_file_backed_glbs(art.path()).unwrap();
}
