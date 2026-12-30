//! Required selected art and the privately supplied card faces and card back,
//! admitted at launch before any save opens. No save's identity names any of it.
use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use unfolded_assets::{Cause, read_bounded, read_verified, regular_file};

mod faces;
mod play;
pub(crate) use faces::CARD_FACES;
pub use play::prepare_play_cards;

pub const MANIFEST: &str = include_str!("../art/atlas/runtime.sha256");
pub const STATUS_MANIFEST: &str = include_str!("../art/atlas/status.sha256");
pub const VICTORY_MANIFEST: &str = include_str!("../art/atlas/victory.sha256");
/// The main view's layout record and the area frames it places (#142): stateless
/// presentation. The record says where each area sits over the full-window map.
pub const MAIN_VIEW_MANIFEST: &str = include_str!("../art/atlas/main-view.sha256");
pub const TERRAIN_MANIFEST: &str = include_str!("../art/atlas/terrain.sha256");
pub const TERROR_MANIFEST: &str = include_str!("../art/atlas/terror.sha256");
/// The three Sabotage ruins (#863): presentation, like the Terror bell.
pub const SABOTAGE_MANIFEST: &str = include_str!("../art/atlas/sabotage.sha256");
pub const TOP_MANIFEST: &str = include_str!("../art/atlas/top.sha256");
/// The selected map highlight family (HF-A, #72): stateless presentation.
pub const HIGHLIGHT_MANIFEST: &str = include_str!("../art/atlas/highlights.sha256");
pub const CHOICE_MANIFEST: &str = include_str!("../art/atlas/choice.sha256");
/// The selected EL-A eligibility indicator (#70): stateless presentation.
pub const ELIGIBILITY_MANIFEST: &str = include_str!("../art/atlas/eligibility.sha256");
/// The selected refined C card action record (#502): stateless presentation.
pub const CARD_ACTION_RECORD_MANIFEST: &str =
    include_str!("../art/atlas/card-action-record.sha256");
/// The selected transfer modal (TM-B, #71): stateless presentation.
pub const TRANSFER_MANIFEST: &str = include_str!("../art/atlas/transfer.sha256");
/// The Kidnap die, its tray and its record (#74): presentation, like the Terror bell.
pub const KIDNAP_MANIFEST: &str = include_str!("../art/atlas/kidnap.sha256");
/// The selected HF-A popover's production plates (#58 review): stateless presentation.
pub const POPOVER_MANIFEST: &str = include_str!("../art/atlas/popover.sha256");
/// The card tag's mark plates (#139): stateless presentation.
pub const CARD_TAG_MANIFEST: &str = include_str!("../art/atlas/card-tag.sha256");
/// The Available Forces ledger's plate and its nine pieces (#159): stateless presentation.
pub const AVAILABLE_FORCES_MANIFEST: &str = include_str!("../art/atlas/available-forces.sha256");
/// The marker supply's marker, at rest and dimmed (#172): stateless presentation.
pub const MARKER_SUPPLY_MANIFEST: &str = include_str!("../art/atlas/marker-supply.sha256");
/// Save · quit's plate, at rest and hovered (#174): stateless presentation.
pub const SAVE_QUIT_MANIFEST: &str = include_str!("../art/atlas/save-quit.sha256");
/// The focus mark and its light form (#179): stateless presentation.
pub const FOCUS_MARK_MANIFEST: &str = include_str!("../art/atlas/focus-mark.sha256");
/// The seat controls (#206): the selected A1 · Tarjetas cards and A2's strip.
pub const SEATS_MANIFEST: &str = include_str!("../art/atlas/seats.sha256");
/// The newspaper (#208): the selected B1 · El Correo de la Isla, with its headline face.
pub const NEWSPAPER_MANIFEST: &str = include_str!("../art/atlas/newspaper.sha256");
/// The selected Broadsheet and its controls (#228).
pub const PROCLAMATION_MANIFEST: &str = include_str!("../art/atlas/proclamation.sha256");
/// The Cash wad (#345, D · Floating brick): presentation, like the Terror bell.
pub const CASH_MANIFEST: &str = include_str!("../art/atlas/cash.sha256");
/// Every manifest admitted at launch, in the order `inspect` reads them.
pub const MANIFESTS: [&str; 24] = [
    MANIFEST,
    STATUS_MANIFEST,
    VICTORY_MANIFEST,
    MAIN_VIEW_MANIFEST,
    TERRAIN_MANIFEST,
    TERROR_MANIFEST,
    SABOTAGE_MANIFEST,
    TOP_MANIFEST,
    HIGHLIGHT_MANIFEST,
    CHOICE_MANIFEST,
    ELIGIBILITY_MANIFEST,
    CARD_ACTION_RECORD_MANIFEST,
    TRANSFER_MANIFEST,
    KIDNAP_MANIFEST,
    POPOVER_MANIFEST,
    CARD_TAG_MANIFEST,
    AVAILABLE_FORCES_MANIFEST,
    MARKER_SUPPLY_MANIFEST,
    SAVE_QUIT_MANIFEST,
    FOCUS_MARK_MANIFEST,
    SEATS_MANIFEST,
    NEWSPAPER_MANIFEST,
    PROCLAMATION_MANIFEST,
    CASH_MANIFEST,
];
pub const SOURCE: &str = "deacd635db5f71f4d3f092bd9cc99a9d96bb7aab;R:8152cb0056e3690fdc01c7b4ff893369ad7eff288941abc540ceee2c9d606792;P:dcaa5afd6f01c0c9ed4746c18199c1b09058823d67b627384fd3184ed4015fe8";
pub(crate) struct CardFace {
    pub(crate) name: &'static str,
    pub(crate) number: u8,
    pub(crate) size: (u32, u32),
    length: u64,
    hash: &'static str,
}

/// The original shared card back (foundation 4's exception, #136): a private input
/// beside the faces, shown while a card lies or turns face down (#145).
pub(crate) struct CardBack {
    pub(crate) name: &'static str,
    size: (u32, u32),
    length: u64,
    hash: &'static str,
}

pub(crate) const CARD_BACK: CardBack = CardBack {
    name: "cuba-libre-card-back.png",
    size: (1475, 2110),
    length: 8214679,
    hash: "c905d7a7313480b254e49dc70c56c41fe77e3039b037b238485e148cc82dbaa9",
};

#[cfg(feature = "tabletop")]
pub(crate) fn card_face(number: u8) -> &'static CardFace {
    &CARD_FACES[usize::from(number - 1)]
}

/// File-backed scene `.glb` assets loaded from disk by Bevy's `AssetServer`
/// (`atlas-terrain-map.glb` is served from `MemoryAssetReader`, and `atlas-map.glb`
/// is admitted in `MANIFEST` but not loaded by `AssetServer`).
pub const FILE_BACKED_GLBS: [&str; 7] = [
    "atlas-terror-token.glb",
    "atlas-sabotage-barn.glb",
    "atlas-sabotage-factory.glb",
    "atlas-sabotage-mill.glb",
    "atlas-cash-wad.glb",
    "atlas-kidnap-die.glb",
    "atlas-kidnap-tray.glb",
];

pub fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
pub struct Verified {
    pub root: PathBuf,
    pub files: BTreeMap<String, Vec<u8>>,
}

/// Admitted asset bytes together with the once-decoded `DynamicImage` for every PNG,
/// used by the tabletop build so each admitted PNG is decoded once per launch.
pub struct VerifiedWithImages {
    pub verified: Verified,
    pub images: BTreeMap<String, image::DynamicImage>,
}

fn manifest_entries() -> impl Iterator<Item = Result<(&'static str, &'static str)>> {
    MANIFESTS
        .iter()
        .flat_map(|manifest| manifest.lines())
        .map(|line| {
            let (hash, path) = line
                .split_once("  ")
                .context("Invalid compiled art manifest")?;
            let local = path
                .strip_prefix("art/atlas/")
                .context("Invalid art path")?;
            Ok((local, hash))
        })
}

fn read_atlas_file(root: &Path, local: &str, hash: &str) -> Result<Vec<u8>> {
    let bytes = read_bounded(
        &regular_file(root, local)
            .with_context(|| format!("Required art missing: {}", root.join(local).display()))?,
        4 * 1024 * 1024,
    )
    .with_context(|| format!("Required art unreadable: {}", root.join(local).display()))?;
    if digest(&bytes) != hash {
        bail!(
            "Required art changed: {}. Restore the selected Atlas asset.",
            root.join(local).display()
        );
    }
    Ok(bytes)
}

/// Re-verifies only the file-backed `.glb` scene assets read from disk by `AssetServer`,
/// checking regular-file status, size bound, and SHA-256 hash against `MANIFESTS`.
pub fn verify_file_backed_glbs(root: &Path) -> Result<()> {
    let mut expected = BTreeMap::new();
    for entry in manifest_entries() {
        let (local, hash) = entry?;
        if FILE_BACKED_GLBS.contains(&local) {
            expected.insert(local, hash);
        }
    }
    for local in FILE_BACKED_GLBS {
        let hash = expected
            .get(local)
            .with_context(|| format!("File-backed GLB missing from compiled manifests: {local}"))?;
        read_atlas_file(root, local, hash)?;
    }
    Ok(())
}

pub fn inspect(root: &Path, cards: &Path) -> Result<Verified> {
    inspect_inner(root, cards, false).map(|(verified, _)| verified)
}

/// Admits all required Atlas assets and private cards while retaining the once-decoded
/// `DynamicImage` of every PNG for tabletop upload.
pub fn inspect_with_images(root: &Path, cards: &Path) -> Result<VerifiedWithImages> {
    inspect_inner(root, cards, true)
        .map(|(verified, images)| VerifiedWithImages { verified, images })
}

/// A private picture that every launch needs, as `inspect` checks it and `scripts/play`
/// installs it.
struct PrivateCard {
    name: &'static str,
    /// What the picture shows, for a refusal.
    shows: &'static str,
    /// Where the owner's collection keeps it.
    collection_dir: &'static str,
    size: (u32, u32),
    length: u64,
    hash: &'static str,
}

/// The 48 Event faces and the shared back.
fn private_cards() -> impl Iterator<Item = PrivateCard> {
    let faces = CARD_FACES.iter().map(|face| PrivateCard {
        name: face.name,
        shows: crate::title(face.number),
        collection_dir: "images/cards",
        size: face.size,
        length: face.length,
        hash: face.hash,
    });
    faces.chain([PrivateCard {
        name: CARD_BACK.name,
        shows: "the shared card back",
        collection_dir: "images/card-backs",
        size: CARD_BACK.size,
        length: CARD_BACK.length,
        hash: CARD_BACK.hash,
    }])
}

/// The bytes of every private picture in `cards`, or a refusal that names each one that is
/// missing or is another file, so that one repair can mend them all.
fn read_cards(cards: &Path) -> Result<Vec<(PrivateCard, Vec<u8>)>> {
    let mut read = vec![];
    let mut refused = vec![];
    for card in private_cards() {
        match read_verified(cards, card.name, card.length, card.hash) {
            Ok(bytes) => read.push((card, bytes)),
            Err(error) => {
                let missing = cards.join(card.name).symlink_metadata().is_err();
                let state = match error.cause() {
                    _ if missing => "is missing".to_owned(),
                    Cause::Differs | Cause::SizeDiffers | Cause::TooLarge => {
                        format!("is another file; expected SHA-256 {}", card.hash)
                    }
                    cause => format!("cannot be read: {cause}"),
                };
                refused.push(format!("  {} ({}) {state}", card.name, card.shows));
            }
        }
    }
    if !refused.is_empty() {
        bail!(
            "Required private cards are not all in {}:\n{}\nRestore them with scripts/play --card-source DIRECTORY, or set --cards to a directory that holds the matching originals.",
            cards.display(),
            refused.join("\n")
        );
    }
    Ok(read)
}

fn inspect_inner(
    root: &Path,
    cards: &Path,
    retain_images: bool,
) -> Result<(Verified, BTreeMap<String, image::DynamicImage>)> {
    let mut files = BTreeMap::new();
    let mut images = BTreeMap::new();
    for entry in manifest_entries() {
        let (local, hash) = entry?;
        let bytes = read_atlas_file(root, local, hash)?;
        if local.ends_with(".png") {
            let decoded = decode_png(&bytes, local, None)?;
            if retain_images {
                images.insert(local.to_owned(), decoded);
            }
        }
        files.insert(local.to_owned(), bytes);
    }
    for (card, bytes) in read_cards(cards)? {
        let decoded = decode_png(&bytes, card.name, Some(card.size))?;
        if retain_images {
            images.insert(card.name.into(), decoded);
        }
        files.insert(card.name.into(), bytes);
    }
    Ok((
        Verified {
            root: root.canonicalize()?,
            files,
        },
        images,
    ))
}

pub(crate) fn decode_png(
    bytes: &[u8],
    name: &str,
    size: Option<(u32, u32)>,
) -> Result<image::DynamicImage> {
    let mut reader =
        image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let image = reader
        .decode()
        .with_context(|| format!("Cannot decode {name}"))?;
    if size.is_some_and(|expected| expected != (image.width(), image.height())) {
        bail!("Wrong dimensions for {name}");
    }
    Ok(image)
}
