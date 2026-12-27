//! Text broken into lines where the drawn line is full (#356): measured in the face
//! and size it is drawn in, with each inline faction emblem at its drawn width.
//!
//! The measuring and the breaking are the shared `unfolded-lettering`'s: a line's
//! width is [`Setting::shaped_width`], and a line breaks where its next unit does not
//! fit ([`filled`]), at a space or after a compound's hyphen, the break UAX #14
//! allows there ("Syndicate-" | "controlled"; [`unfolded_lettering::pieces`]).
//!
//! This game's own rules, over the shared break: an emblem is as wide as it is high,
//! 0.9 × the type size ([`emblems::HEIGHT`], from the square 88 × 88 exports), and
//! stays with its name and the hyphen after it; a briefing names a faction on its
//! first mention and draws its emblem alone after that (#60), settled unit by unit
//! before the break, which is why a line is measured by the units it would hold; a
//! rule citation such as "(R 2.3.4, 3.3.5)" is one unit, never split; and the last
//! line of a broken paragraph holds two words, a citation counting as one, where
//! they fit.
//!
//! A text broken here is drawn as broken, in a node that does not wrap again
//! (`TextLayout::no_wrap`), so a node of the column's width cannot break a measured
//! line once more, whatever Bevy's shaping makes of its last fraction of a unit.
//!
//! A popover's line is broken here too, in the card's text column, whose width the
//! layout record fixes (#362): Bevy, which always allows a break after an inline
//! emblem, breaks none of them.
use super::emblems::{self, Naming, Segment};
use std::ops::Range;
#[cfg(test)]
use std::{cell::RefCell, collections::HashMap, hash::Hash, thread::LocalKey};
use unfolded_lettering::{Piece, Setting, filled, line};

/// Bounded thread-local memoization for pure text shaping in library tests (`discovery`
/// measures the same UI labels across ~220k explored positions). Compiled only under
/// `#[cfg(test)]` so production layout holds no cache.
#[cfg(test)]
fn cached<K: Eq + Hash, V: Clone>(
    cell: &'static LocalKey<RefCell<HashMap<K, V>>>,
    key: K,
    build: impl FnOnce() -> V,
) -> V {
    const CAP: usize = 4096;
    if let Some(hit) = cell.with(|cache| cache.borrow().get(&key).cloned()) {
        return hit;
    }
    let value = build();
    cell.with(|cache| {
        let mut map = cache.borrow_mut();
        if map.len() >= CAP {
            map.clear();
        }
        map.insert(key, value.clone());
    });
    value
}

/// The Atlas's Lato Regular, Bold and Italic (the rule notes' face, spec #353), which
/// every text broken here is drawn in. The binary carries the admitted files so that
/// a panel can count its lines wherever it is laid out;
/// [`tests::the_compiled_faces_are_the_admitted_ones`] holds them to the launch
/// manifest's hashes, and launch admits no other file under those names.
const REGULAR: &[u8] = include_bytes!("../../art/atlas/Lato-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../../art/atlas/Lato-Bold.ttf");
const ITALIC: &[u8] = include_bytes!("../../art/atlas/Lato-Italic.ttf");

/// The Lato face a text is set in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(Hash))]
pub(super) enum Face {
    Regular,
    Bold,
    Italic,
}

impl Face {
    fn setting(self, size: f32) -> Setting<'static> {
        match self {
            Face::Regular => Setting {
                file: REGULAR,
                weight: 400,
                size,
            },
            Face::Bold => Setting {
                file: BOLD,
                weight: 700,
                size,
            },
            Face::Italic => Setting {
                file: ITALIC,
                weight: 400,
                size,
            },
        }
    }
}

/// A column of text in Lato: its type size, its width, and how its faction names are
/// drawn. The size and width are in the same units, such as a FigCraft frame's,
/// since widths scale with the size. [`Column::lines`] measures in Lato Regular,
/// [`Column::lines_in`] in the face it is given.
#[derive(Clone, Copy, Debug)]
pub(super) struct Column {
    pub size: f32,
    pub width: f32,
    pub naming: Naming,
}

impl Column {
    /// Breaks `text` into the lines it draws in this column in Lato Regular. A newline
    /// in the text always starts a line. Each line holds as many units as fit: a
    /// line breaks at a space, or after the hyphen inside a compound such as
    /// "Syndicate-controlled", where its next unit would be wider than the column; a
    /// unit wider than the column stands alone on its own line; a rule citation is
    /// one unit. A paragraph broken over lines keeps two words on its last line,
    /// where they fit together, since a single word or citation there reads as a
    /// fragment (the precedent of The Twelve's popover). Runs of spaces inside a line
    /// are kept. `seen` holds the factions already mentioned in the texts drawn
    /// before this one, for [`Naming::FirstMention`].
    pub(super) fn lines(self, text: &str, seen: &[bool; 4]) -> Vec<String> {
        self.lines_in(Face::Regular, text, seen)
    }

    /// [`Column::lines`] measured in `face`.
    pub(super) fn lines_in(self, face: Face, text: &str, seen: &[bool; 4]) -> Vec<String> {
        let compute = || {
            let mut seen = *seen;
            text.split('\n')
                .flat_map(|paragraph| self.paragraph(face, paragraph, &mut seen))
                .collect()
        };
        #[cfg(test)]
        {
            type Key = (Face, u32, u32, Naming, [bool; 4], String);
            thread_local! {
                static CACHE: RefCell<HashMap<Key, Vec<String>>> = RefCell::new(HashMap::new());
            }
            let key = (
                face,
                self.size.to_bits(),
                self.width.to_bits(),
                self.naming,
                *seen,
                text.to_owned(),
            );
            cached(&CACHE, key, compute)
        }
        #[cfg(not(test))]
        {
            compute()
        }
    }

    /// [`Column::width_in`] Lato Regular, with which tests hold broken lines to the
    /// column.
    #[cfg(test)]
    pub(super) fn width(self, line: &str, seen: &[bool; 4]) -> f32 {
        self.width_in(Face::Regular, line, seen)
    }

    /// How wide `line` draws in this column in `face`, after the factions in `seen`
    /// were mentioned.
    pub(super) fn width_in(self, face: Face, line: &str, seen: &[bool; 4]) -> f32 {
        measured(face, line, self.size, self.naming, seen)
    }

    fn paragraph(self, face: Face, text: &str, seen: &mut [bool; 4]) -> Vec<String> {
        let units = Units::of(text);
        // The factions mentioned before each unit, so that any run of units is
        // measured as it draws wherever a line starts.
        let before: Vec<[bool; 4]> = (0..units.len())
            .map(|i| {
                let at = *seen;
                emblems::segments_after(&units.line(i..i + 1), self.naming, false, seen);
                at
            })
            .collect();
        let drawn =
            |run: Range<usize>| self.width_in(face, &units.line(run.clone()), &before[run.start]);
        let mut spans = filled(units.len(), |_| self.width, drawn);
        // A last line of one word takes units from the line before until it holds
        // two words, while they fit and the line before keeps one.
        let one_word =
            |run: &Range<usize>| (run.start + 1..run.end).all(|i| units.follows_without_space(i));
        if let [.., previous, last] = spans.as_mut_slice() {
            while one_word(last)
                && previous.len() > 1
                && drawn(last.start - 1..last.end) <= self.width
            {
                previous.end -= 1;
                last.start -= 1;
            }
        }
        spans.into_iter().map(|run| units.line(run)).collect()
    }
}

/// A column of text drawn in Lato Italic, broken as [`Column::lines`] breaks it and
/// measured in the italic face.
#[derive(Clone, Copy, Debug)]
pub(super) struct Italic(pub Column);

impl Italic {
    pub(super) fn lines(self, text: &str, seen: &[bool; 4]) -> Vec<String> {
        self.0.lines_in(Face::Italic, text, seen)
    }
}

/// How wide `words` draw on one line in Lato Regular at `size`: their letters as
/// `swash` shapes them, and each faction emblem 0.9 × `size` wide. `naming` and
/// `seen` decide which names draw as emblems, as [`emblems::segments_after`] does.
pub(super) fn width(words: &str, size: f32, naming: Naming, seen: &[bool; 4]) -> f32 {
    measured(Face::Regular, words, size, naming, seen)
}

/// How wide `words` draw on one line in `face` at `size`, with every faction by its name.
pub(super) fn line_width(face: Face, size: f32, words: &str) -> f32 {
    measured(face, words, size, Naming::Names, &[false; 4])
}

/// Breaks `words` at spaces alone (without gluing multi-word card titles or
/// running-prose units) into lines no wider than `width` in `face` at `size`.
pub(super) fn broken_plain(face: Face, size: f32, width: f32, words: &str) -> Vec<String> {
    let compute = || {
        let setting = face.setting(size);
        unfolded_lettering::broken(words, |_| width, |line| setting.shaped_width(line, 0.))
    };
    #[cfg(test)]
    {
        type Key = (Face, u32, u32, String);
        thread_local! {
            static CACHE: RefCell<HashMap<Key, Vec<String>>> = RefCell::new(HashMap::new());
        }
        let key = (face, size.to_bits(), width.to_bits(), words.to_owned());
        cached(&CACHE, key, compute)
    }
    #[cfg(not(test))]
    {
        compute()
    }
}

fn measured(face: Face, words: &str, size: f32, naming: Naming, seen: &[bool; 4]) -> f32 {
    let compute = || {
        let setting = face.setting(size);
        emblems::segments_after(words, naming, false, &mut seen.clone())
            .iter()
            .map(|segment| match segment {
                Segment::Words(words) => setting.shaped_width(words, 0.),
                Segment::Emblem(_) => emblems::HEIGHT * size,
            })
            .sum()
    };
    #[cfg(test)]
    {
        type Key = (Face, u32, Naming, [bool; 4], String);
        thread_local! {
            static CACHE: RefCell<HashMap<Key, f32>> = RefCell::new(HashMap::new());
        }
        let key = (face, size.to_bits(), naming, *seen, words.to_owned());
        cached(&CACHE, key, compute)
    }
    #[cfg(not(test))]
    {
        compute()
    }
}

/// A paragraph's units, the smallest runs of its pieces a line holds: each piece the
/// shared [`unfolded_lettering::pieces`] gives (a word, or a compound's part up to
/// and with its hyphen), but for a rule citation, "R" and the section numbers that
/// follow it, such as "(R 2.3.4, 3.3.5)." or "R 5.1.3)", held as one. A faction's
/// name, its emblem and the hyphen after it are one piece, so none of them starts a
/// line without the others. Some words also stay on the line of the word before
/// ([`glued`]). Units are numbered from 0, as [`filled`] numbers them.
struct Units<'a> {
    pieces: Vec<Piece<'a>>,
    /// Each unit's range of `pieces`.
    runs: Vec<Range<usize>>,
}

impl<'a> Units<'a> {
    fn of(paragraph: &'a str) -> Self {
        let pieces = unfolded_lettering::pieces(paragraph);
        let glued = glued(&pieces);
        let mut runs: Vec<Range<usize>> = vec![];
        // The last unit is a citation whose list may go on after a comma.
        let mut citing = false;
        // The word this piece belongs to joins the unit before it.
        let mut joins = false;
        for (i, piece) in pieces.iter().enumerate() {
            if i == 0 || piece.spaces > 0 {
                citing = (runs.last())
                    .is_some_and(|last| cites(&line(&pieces[last.clone()]), piece.text, citing));
                joins = citing || glued[i];
            }
            match runs.last_mut() {
                Some(last) if joins => last.end = i + 1,
                _ => runs.push(i..i + 1),
            }
        }
        Self { pieces, runs }
    }

    fn len(&self) -> usize {
        self.runs.len()
    }

    /// Units `run` on one line, with the spaces between them.
    fn line(&self, run: Range<usize>) -> String {
        line(&self.pieces[self.runs[run.start].start..self.runs[run.end - 1].end])
    }

    /// Whether unit `i` follows the one before with no space: the part of a
    /// compound after its hyphen.
    fn follows_without_space(&self, i: usize) -> bool {
        self.pieces[self.runs[i].start].spaces == 0
    }
}

/// The nouns of pieces and Resources, which stay with the faction named or drawn as
/// its emblem before them.
const NOUNS: [&str; 12] = [
    "Guerrilla",
    "Guerrillas",
    "Troop",
    "Troops",
    "Police",
    "Base",
    "Bases",
    "Casino",
    "Casinos",
    "Cash",
    "Resource",
    "Resources",
];

/// Whether each piece stays on the line of the piece before (the final review's G5),
/// for the words a line must not part:
/// - a numeral and the word after it: "returned 2 26July Guerrillas", never "2" at a
///   line's end (an arrow or a bracket after it may start a line);
/// - a faction's name, or its emblem drawn for it, and the noun of its pieces or
///   Resources after it: "No ● Guerrilla stays", never "●" alone at a line's end;
/// - a card's printed title, such as "Pact of Caracas" or "Sierra Maestra
///   Manifesto", which names a card or Capability whole;
/// - a card's number and the word "card" before it: "through card 18, Pact of
///   Caracas" never ends a line with "card" (OPS-4 resume, item 6).
fn glued(pieces: &[Piece]) -> Vec<bool> {
    let word = |piece: &Piece| -> String {
        piece
            .text
            .trim_start_matches(['(', '"'])
            .trim_end_matches([',', '.', ';', ':', ')', '"'])
            .to_owned()
    };
    let words: Vec<String> = pieces.iter().map(word).collect();
    let mut glued = vec![false; pieces.len()];
    for i in 1..pieces.len() {
        let (before, after) = (&pieces[i - 1], &words[i]);
        let numeral = !before.text.is_empty() && before.text.chars().all(|c| c.is_ascii_digit());
        let named = crate::Faction::ALL.into_iter().any(|faction| {
            let name = faction.name();
            words[i - 1] == name || words[i - 1] == format!("{name}'s")
        }) && before.text == words[i - 1];
        // A card's number stays with the word "card" before it: "card 18".
        let card = matches!(words[i - 1].as_str(), "card" | "Card")
            && after.chars().all(|c| c.is_ascii_digit())
            && !after.is_empty();
        glued[i] = (numeral && after.starts_with(char::is_alphanumeric))
            || (named && NOUNS.contains(&after.as_str()))
            || card;
    }
    for card in 1..=52 {
        let title: Vec<&str> = crate::game::title(card).split(' ').collect();
        if title.len() < 2 || title.len() > pieces.len() {
            continue;
        }
        for start in 0..=pieces.len() - title.len() {
            if title
                .iter()
                .enumerate()
                .all(|(k, w)| words[start + k] == *w)
            {
                glued[start + 1..start + title.len()].fill(true);
            }
        }
    }
    glued
}

/// Whether the space between `previous` and `next` lies inside a rule citation: after
/// its "R", or after a comma in its list of sections while `citing`. `previous` is the
/// unit before, which may hold words glued to the "R" ("card 18 (R"), so its last
/// word decides.
fn cites(previous: &str, next: &str, citing: bool) -> bool {
    let last = previous.rsplit(' ').next().unwrap_or(previous);
    next.starts_with(|c: char| c.is_ascii_digit())
        && (last.trim_start_matches('(') == "R" || citing && last.ends_with(','))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Faction;

    const SIZE: f32 = 40.;

    fn column(width: f32) -> Column {
        Column {
            size: SIZE,
            width,
            naming: Naming::Emblems,
        }
    }

    fn drawn(words: &str) -> f32 {
        width(words, SIZE, Naming::Emblems, &[false; 4])
    }

    /// The units of `text`, each as one line, with the spaces before it.
    fn texts(text: &str) -> Vec<(String, usize)> {
        let units = Units::of(text);
        (0..units.len())
            .map(|i| {
                (
                    units.line(i..i + 1),
                    units.pieces[units.runs[i].start].spaces,
                )
            })
            .collect()
    }

    /// The final review's G5, on the captured breaks it names: a numeral keeps the
    /// word after it ("returned 2 / 26July Guerrillas"), a card's title is whole
    /// ("Pact / of Caracas"), and an emblem keeps its noun ("No ● / Guerrilla
    /// stays"). An arrow after a numeral may still start a line.
    #[test]
    fn a_line_never_parts_a_numeral_a_title_or_an_emblem_from_its_noun() {
        let units =
            |text: &str| -> Vec<String> { texts(text).into_iter().map(|(unit, _)| unit).collect() };
        assert!(
            units("Santiago de Cuba · returned 2 26July Guerrillas")
                .contains(&"2 26July Guerrillas".to_owned())
        );
        assert!(
            units(
                "Card 17, Alberto Bayo, keeps 26July Ineligible through card 18, Pact of Caracas"
            )
            .contains(&"Pact of Caracas".to_owned())
        );
        assert!(
            units("keeps 26July Ineligible through card 18, Pact of Caracas")
                .contains(&"card 18,".to_owned())
        );
        // A citation stays whole after a glued numeral (the cleanup review): "card 18
        // (R 2.3.7)" and "placed 2 (R 3.3.1)" are one unit each.
        assert!(
            units("ends card 17 with Government Eligible for card 18 (R 2.3.7) and keeps")
                .contains(&"card 18 (R 2.3.7)".to_owned())
        );
        assert!(
            units("Rally placed 2 (R 3.3.1, 5.1.3).").contains(&"2 (R 3.3.1, 5.1.3).".to_owned())
        );
        for text in ["through card 18 (R 2.3.7)", "Rally placed 2 (R 3.3.1)"] {
            for width in [drawn(text) * 0.4, drawn(text) * 0.6, drawn(text) - 1.] {
                let lines = column(width).lines(text, &[false; 4]);
                assert!(
                    lines
                        .iter()
                        .all(|l| !l.ends_with("(R") && !l.ends_with("card")),
                    "{text} at {width}: {lines:?}"
                );
            }
        }
        assert!(
            units("No Syndicate Guerrilla stays in Havana.")
                .contains(&"Syndicate Guerrilla".to_owned())
        );
        assert!(units("Syndicate Resources 6 → 15").contains(&"→".to_owned()));
        // Drawn in a column one word too narrow for each, the line breaks before the
        // kept run, not inside it.
        for (text, kept) in [
            (
                "Santiago de Cuba · returned 2 26July Guerrillas",
                "2 26July Guerrillas",
            ),
            ("through card 18, Pact of Caracas", "Pact of Caracas"),
            ("No Syndicate Guerrilla stays", "Syndicate Guerrilla"),
            (
                "Card 17, Alberto Bayo, keeps 26July Ineligible through card 18, Pact of Caracas",
                "card 18,",
            ),
        ] {
            let lines = column(drawn(text) - 1.).lines(text, &[false; 4]);
            assert!(lines.len() > 1, "{lines:?}");
            assert!(
                lines.iter().any(|line| line.contains(kept)),
                "{text}: {lines:?}"
            );
        }
    }

    #[test]
    fn the_compiled_faces_are_the_admitted_ones() {
        use sha2::{Digest, Sha256};
        for (file, name) in [
            (REGULAR, "Lato-Regular.ttf"),
            (BOLD, "Lato-Bold.ttf"),
            (ITALIC, "Lato-Italic.ttf"),
        ] {
            let hash = format!("{:x}", Sha256::digest(file));
            assert!(
                crate::assets::MANIFEST
                    .lines()
                    .any(|line| line == format!("{hash}  art/atlas/{name}")),
                "{name}: {hash}"
            );
        }
    }

    /// A line exactly as wide as the column fits; a column a little narrower breaks
    /// it before its last word.
    #[test]
    fn a_line_that_fits_exactly_stays_whole() {
        let text = "Pay 5 Resources per distinct City";
        let full = drawn(text);
        assert_eq!(column(full).lines(text, &[false; 4]), [text]);
        // "City" alone would end the text, so the last line takes "distinct" too.
        assert_eq!(
            column(full - 0.5).lines(text, &[false; 4]),
            ["Pay 5 Resources per", "distinct City"]
        );
    }

    /// An emblem counts at its drawn width, 0.9 × the size, not at its name's.
    #[test]
    fn a_word_with_an_emblem_counts_the_emblem_s_width() {
        let name = width("Syndicate", SIZE, Naming::Names, &[false; 4]);
        let emblem = drawn("Syndicate");
        assert_eq!(emblem, emblems::HEIGHT * SIZE);
        assert!(emblem < name / 3.);
        let text = "open Casinos in every Syndicate-controlled space";
        let full = drawn(text);
        assert!(full < width(text, SIZE, Naming::Names, &[false; 4]) - 100.);
        // Measured with its emblem the line fits; measured by its name it would not.
        assert_eq!(column(full).lines(text, &[false; 4]), [text]);
        // A first mention draws the name and its emblem, a later one the emblem alone.
        let first = Column {
            naming: Naming::FirstMention,
            ..column(full)
        };
        assert_eq!(first.lines(text, &[false; 4]).len(), 2);
        let mut seen = [false; 4];
        seen[Faction::Syndicate.index()] = true;
        assert_eq!(first.lines(text, &seen), [text]);
    }

    /// A word wider than the column stands alone on its own line; the words around
    /// it keep their own lines.
    #[test]
    fn a_word_longer_than_the_line_stands_alone() {
        let long = "Government_or_Syndicate_controlled";
        let text = format!("Pay in {long} spaces now");
        let lines = column(drawn(long) - 10.).lines(&text, &[false; 4]);
        assert_eq!(lines, ["Pay in", long, "spaces now"]);
        // A last word that does not fit beside the word before it stays alone.
        let lines = column(drawn(long)).lines(&format!("Pay in {long}"), &[false; 4]);
        assert_eq!(lines, ["Pay in", long]);
    }

    #[test]
    fn a_newline_always_starts_a_line() {
        assert_eq!(column(1000.).lines("One\nTwo", &[false; 4]), ["One", "Two"]);
        assert_eq!(
            column(1000.).lines("One\n\nTwo", &[false; 4]),
            ["One", "Two"]
        );
    }

    /// A run of spaces inside a line is a deliberate gap and is drawn as written.
    #[test]
    fn runs_of_spaces_stay_inside_a_line() {
        let text = "4 Guerrillas here  ·  Tied with Havana";
        assert_eq!(column(10_000.).lines(text, &[false; 4]), [text]);
        let lines = column(drawn("4 Guerrillas here  ·  Tied")).lines(text, &[false; 4]);
        assert_eq!(lines, ["4 Guerrillas here  ·  Tied", "with Havana"]);
    }

    /// "Government- or" ended a line with room to spare (#353 finding 4): measured,
    /// the line takes "Syndicate-controlled" too where it fits.
    #[test]
    fn government_or_syndicate_controlled_fills_the_line_when_it_fits() {
        let text = "Government- or Syndicate-controlled City or Province";
        let both = drawn("Government- or Syndicate-controlled");
        assert_eq!(
            column(both).lines(text, &[false; 4]),
            ["Government- or Syndicate-controlled", "City or Province"]
        );
    }

    /// A compound breaks after its hyphen, as UAX #14 allows (corrections item 11):
    /// where "Syndicate-controlled" does not fit after "Government- or" but
    /// "Syndicate-" does, the line ends with "Syndicate-".
    #[test]
    fn a_compound_breaks_after_its_hyphen_where_the_rest_does_not_fit() {
        let named = |width| Column {
            naming: Naming::Names,
            ..column(width)
        };
        let text = "Government- or Syndicate-controlled City";
        let room = named(0.).width("Government- or Syndicate-", &[false; 4]);
        assert!(room < named(0.).width("Government- or Syndicate-controlled", &[false; 4]));
        assert_eq!(
            named(room).lines(text, &[false; 4]),
            ["Government- or Syndicate-", "controlled City"]
        );
        // The game's margins and ranges, "-24" and "16-20", and a hyphen that ends a
        // word stay whole.
        let units = [
            ("Government-", 0),
            ("or", 1),
            ("Syndicate-", 1),
            ("controlled", 0),
            ("-24", 1),
            ("16-20", 1),
            ("→", 1),
        ]
        .map(|(text, spaces)| (text.to_owned(), spaces));
        assert_eq!(
            texts("Government- or Syndicate-controlled -24 16-20 →"),
            units
        );
    }

    /// A faction's name, its emblem and its hyphen are one unit: drawn on first
    /// mention as "Syndicate ●-", they move to the next line together when the
    /// three do not fit, and a line never ends with the name and starts with "●-".
    #[test]
    fn an_emblem_stays_with_its_name_and_hyphen() {
        let first = |width| Column {
            size: SIZE,
            width,
            naming: Naming::FirstMention,
        };
        let text = "Government- or Syndicate-controlled City";
        let named = width(
            "Government- or Syndicate-",
            SIZE,
            Naming::FirstMention,
            &[false; 4],
        );
        // The name and emblem both count on the line that holds the hyphen.
        let with = width("or Syndicate", SIZE, Naming::FirstMention, &[false; 4]);
        let without = width("or", SIZE, Naming::FirstMention, &[false; 4]);
        assert!(with - without > width(" Syndicate ", SIZE, Naming::Names, &[false; 4]));
        assert_eq!(
            first(named).lines(text, &[false; 4]),
            ["Government- or Syndicate-", "controlled City"]
        );
        // A little narrower, all three move: no line ends "Syndicate" or starts "-".
        let lines = first(named - 1.).lines(text, &[false; 4]);
        assert_eq!(lines[0], "Government- or");
        assert!(lines[1].starts_with("Syndicate-"), "{lines:?}");
    }

    /// A last line of one word, or of the part after a compound's hyphen, takes the
    /// units before it until it holds two words, where they fit.
    #[test]
    fn a_last_line_after_a_hyphen_break_holds_two_words() {
        let text = "Pay per Government- or Syndicate-controlled";
        let room = drawn("Pay per Government- or Syndicate-");
        let lines = column(room).lines(text, &[false; 4]);
        assert_eq!(
            lines.concat().len() + lines.len() - 1,
            text.len(),
            "{lines:?}"
        );
        let last = lines.last().unwrap();
        assert!(
            last.ends_with("Syndicate-controlled") && last.contains(' '),
            "{lines:?}"
        );
    }

    /// A citation's "R" and its section numbers stay on one line, and a citation
    /// that would end a paragraph alone takes the word before it.
    #[test]
    fn a_citation_is_never_split_nor_alone_on_a_last_line() {
        let units: Vec<String> =
            (texts("No Special Activity (R 2.3.4, 3.3.5). Then R 5.1.3) and 4, 5").into_iter())
                .map(|(text, _)| text)
                .collect();
        assert_eq!(
            units,
            [
                "No",
                "Special",
                "Activity",
                "(R 2.3.4, 3.3.5).",
                "Then",
                "R 5.1.3)",
                "and",
                "4,",
                "5"
            ]
        );
        let text = "No Special Activity (R 2.3.4, 3.3.5). Then more";
        let room = drawn("No Special Activity (R 2.3.4,");
        assert_eq!(
            column(room).lines(text, &[false; 4]),
            ["No Special Activity", "(R 2.3.4, 3.3.5). Then more"]
        );
        let text = "Control stays here (R 1.4.4, 1.7).";
        let room = drawn("Control stays here").max(drawn("here (R 1.4.4, 1.7)."));
        assert!(drawn(text) > room);
        assert_eq!(
            column(room).lines(text, &[false; 4]),
            ["Control stays", "here (R 1.4.4, 1.7)."]
        );
    }
}
