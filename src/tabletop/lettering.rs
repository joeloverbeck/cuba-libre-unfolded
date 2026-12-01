//! Text broken into lines where the drawn line is full (#356): measured in the face
//! and size it is drawn in, with each inline faction emblem at its drawn width.
//!
//! The measuring is the shared `unfolded-lettering`'s ([`Setting::shaped_width`]).
//! The break is this game's own, since it breaks inside a word as well as at its
//! spaces. A line breaks where its next unit does not fit, at a space or after a
//! compound's hyphen, the break UAX #14 allows there ("Syndicate-" | "controlled").
//! An emblem is as wide as it is high, 0.9 × the type size ([`emblems::HEIGHT`], from
//! the square 88 × 88 exports), and stays with its name and the hyphen after it; a
//! briefing names a faction on its first mention and draws its emblem alone after
//! that (#60), settled unit by unit before the break; a rule citation such as
//! "(R 2.3.4, 3.3.5)" is one unit, never split; and the last line of a broken
//! paragraph holds two words, a citation counting as one, where they fit.
//!
//! A text broken here is drawn as broken, in a node that does not wrap again
//! (`TextLayout::no_wrap`), so a node of the column's width cannot break a measured
//! line once more, whatever Bevy's shaping makes of its last fraction of a unit.
//!
//! A text whose width is not known before layout, such as a popover's line in its
//! flex card, is left to Bevy to break by drawn width, with no-break spaces drawn
//! where the citation and last-line rules hold ([`with_no_break_spaces`]).
use super::emblems::{self, Naming, Segment};
use std::ops::Range;
use unfolded_lettering::Setting;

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
pub(super) enum Face {
    Regular,
    // No production text is measured in Lato Bold since The Twelve's result became a
    // list (#362); the admission test still holds the compiled face to its hash.
    #[allow(dead_code)]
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
        let mut seen = *seen;
        text.split('\n')
            .flat_map(|paragraph| self.paragraph(face, paragraph, &mut seen))
            .collect()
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
        let units = units(text);
        // The factions mentioned before each unit, so that any run of units is
        // measured as it draws wherever a line starts.
        let before: Vec<[bool; 4]> = (units.iter())
            .map(|unit| {
                let at = *seen;
                emblems::segments_after(&unit.text, self.naming, false, seen);
                at
            })
            .collect();
        let drawn = |span: Range<usize>| {
            self.width_in(face, &joined(&units[span.clone()]), &before[span.start])
        };
        // Greedy: a line takes units until the next one would not fit.
        let mut spans: Vec<Range<usize>> = vec![];
        let mut start = 0;
        for end in 1..=units.len() {
            if end - start > 1 && drawn(start..end) > self.width {
                spans.push(start..end - 1);
                start = end - 1;
            }
        }
        if start < units.len() {
            spans.push(start..units.len());
        }
        // A last line of one word takes units from the line before until it holds
        // two words, while they fit and the line before keeps one.
        let one_word = |span: &Range<usize>| (span.start + 1..span.end).all(|i| units[i].gap == 0);
        if let [.., previous, last] = spans.as_mut_slice() {
            while one_word(last)
                && previous.len() > 1
                && drawn(last.start - 1..last.end) <= self.width
            {
                previous.end -= 1;
                last.start -= 1;
            }
        }
        spans.into_iter().map(|span| joined(&units[span])).collect()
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

fn measured(face: Face, words: &str, size: f32, naming: Naming, seen: &[bool; 4]) -> f32 {
    let setting = face.setting(size);
    emblems::segments_after(words, naming, false, &mut seen.clone())
        .iter()
        .map(|segment| match segment {
            Segment::Words(words) => setting.shaped_width(words, 0.),
            Segment::Emblem(_) => emblems::HEIGHT * size,
        })
        .sum()
}

/// The smallest piece of a paragraph a line holds: a word, a part of a compound up
/// to and with its hyphen, or a whole rule citation, with the spaces before it (0
/// after a compound's hyphen).
#[derive(Debug, PartialEq)]
struct Unit {
    text: String,
    gap: usize,
}

/// `units` as one line: each unit after the first behind its own spaces.
fn joined(units: &[Unit]) -> String {
    let mut line = String::new();
    for (i, unit) in units.iter().enumerate() {
        if i > 0 {
            line.push_str(&" ".repeat(unit.gap));
        }
        line.push_str(&unit.text);
    }
    line
}

/// The units of `text`: its words at its spaces, each compound broken after its
/// hyphens ([`compound`]), and each rule citation held as one: "R" and the section
/// numbers that follow it, such as "(R 2.3.4, 3.3.5)." or "R 5.1.3)".
fn units(text: &str) -> Vec<Unit> {
    let mut units: Vec<Unit> = vec![];
    // The last unit is a citation whose list may go on after a comma.
    let mut citing = false;
    let mut gap = 0;
    for (i, word) in text.split(' ').enumerate() {
        if i > 0 {
            gap += 1;
        }
        if word.is_empty() {
            continue;
        }
        match units.last_mut() {
            Some(last) if cites(&last.text, word, citing) => {
                last.text.push_str(&" ".repeat(gap));
                last.text.push_str(word);
                citing = true;
            }
            _ => {
                units.extend(
                    compound(word)
                        .into_iter()
                        .enumerate()
                        .map(|(j, part)| Unit {
                            text: part.to_owned(),
                            gap: if j == 0 { gap } else { 0 },
                        }),
                );
                citing = false;
            }
        }
        gap = 0;
    }
    units
}

/// `word` in the parts a line may break between: after each hyphen-minus that joins
/// a letter or digit to a letter, as UAX #14 allows ("Syndicate-" | "controlled").
/// No break follows a hyphen that starts a word or comes before a digit, such as the
/// sign of "-24" or the range "16-20". A faction's name, its emblem and the hyphen
/// after it are one part, so none of them starts a line without the others.
fn compound(word: &str) -> Vec<&str> {
    let mut parts = vec![];
    let mut start = 0;
    let mut previous: Option<char> = None;
    let mut chars = word.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let next = chars.peek().map(|&(_, next)| next);
        if c == '-'
            && previous.is_some_and(char::is_alphanumeric)
            && next.is_some_and(char::is_alphabetic)
        {
            parts.push(&word[start..=i]);
            start = i + 1;
        }
        previous = Some(c);
    }
    parts.push(&word[start..]);
    parts
}

/// Whether the space between `previous` and `next` lies inside a rule citation: after
/// its "R", or after a comma in its list of sections while `citing`.
fn cites(previous: &str, next: &str, citing: bool) -> bool {
    next.starts_with(|c: char| c.is_ascii_digit())
        && (previous.trim_start_matches('(') == "R" || citing && previous.ends_with(','))
}

/// `text` for Bevy to break by drawn width, with a no-break space (U+00A0) inside
/// each rule citation and before each paragraph's last word or citation, so that
/// Bevy splits no citation and leaves no word or citation alone on a last line.
/// Only the drawn spans take it; the words a seat reads keep their spaces.
pub(super) fn with_no_break_spaces(text: &str) -> String {
    let paragraphs = text.split('\n').map(|paragraph| {
        let parts: Vec<&str> = paragraph.split(' ').collect();
        // Whether the space before each part lies inside a citation.
        let mut inside = vec![false; parts.len()];
        let mut citing = false;
        for i in 1..parts.len() {
            let between = !parts[i - 1].is_empty() && !parts[i].is_empty();
            citing = between && cites(parts[i - 1], parts[i], citing);
            inside[i] = citing;
        }
        // The paragraph's last word, or the start of the citation that ends it.
        let last = parts
            .iter()
            .rposition(|part| !part.is_empty())
            .map(|mut i| {
                while inside[i] {
                    i -= 1;
                }
                i
            });
        let mut out = String::from(parts[0]);
        for (i, part) in parts.iter().enumerate().skip(1) {
            let between = !parts[i - 1].is_empty() && !part.is_empty();
            out.push(if inside[i] || between && Some(i) == last {
                '\u{a0}'
            } else {
                ' '
            });
            out.push_str(part);
        }
        out
    });
    paragraphs.collect::<Vec<_>>().join("\n")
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

    fn texts(text: &str) -> Vec<String> {
        units(text).into_iter().map(|unit| unit.text).collect()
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
        // A hyphen that starts a word, comes before a digit or ends a word is no
        // place to break inside the word.
        assert_eq!(
            compound("Syndicate-controlled"),
            ["Syndicate-", "controlled"]
        );
        assert_eq!(compound("a-b-c"), ["a-", "b-", "c"]);
        for whole in ["-24", "16-20", "Government-", "-", "→"] {
            assert_eq!(compound(whole), [whole]);
        }
        assert_eq!(
            units("Government- or Syndicate-controlled"),
            [
                ("Government-", 0),
                ("or", 1),
                ("Syndicate-", 1),
                ("controlled", 0)
            ]
            .map(|(text, gap)| Unit {
                text: text.to_owned(),
                gap
            })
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

    /// Text Bevy breaks keeps its citations whole and two words on its last line,
    /// a closing citation counting as one; runs of spaces and newlines stay.
    #[test]
    fn bevy_text_glues_citations_and_the_last_two_words() {
        assert_eq!(
            with_no_break_spaces("Control stays (R 1.4.4, 1.7). Then 4, 5 here"),
            "Control stays (R\u{a0}1.4.4,\u{a0}1.7). Then 4, 5\u{a0}here"
        );
        assert_eq!(
            with_no_break_spaces("Control stays here (R 1.4.4, 1.7)."),
            "Control stays here\u{a0}(R\u{a0}1.4.4,\u{a0}1.7)."
        );
        // A run of spaces is a deliberate gap: it stays a place to break.
        assert_eq!(
            with_no_break_spaces("4 here  ·  Tied\nOne"),
            "4 here  ·  Tied\nOne"
        );
        assert_eq!(with_no_break_spaces("(R 1.7)."), "(R\u{a0}1.7).");
        assert_eq!(with_no_break_spaces(""), "");
    }

    /// A citation's "R" and its section numbers stay on one line, and a citation
    /// that would end a paragraph alone takes the word before it.
    #[test]
    fn a_citation_is_never_split_nor_alone_on_a_last_line() {
        assert_eq!(
            texts("No Special Activity (R 2.3.4, 3.3.5). Then R 5.1.3) and 4, 5"),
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
