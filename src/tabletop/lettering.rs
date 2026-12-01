//! Text broken into lines where the drawn line is full (#356): measured in the face
//! and size it is drawn in, with each inline faction emblem at its drawn width.
//!
//! The measuring and the greedy break are the shared `unfolded-lettering`'s
//! ([`Setting::shaped_width`], [`broken`]). Three things stay this game's own: an
//! emblem is as wide as it is high, 0.9 × the type size ([`emblems::HEIGHT`], from
//! the square 88 × 88 exports); a briefing names a faction on its first mention and
//! draws its emblem alone after that (#60), settled word by word before the break;
//! and a rule citation such as "(R 2.3.4, 3.3.5)" is never split across lines.
//!
//! A text broken here is drawn as broken, in a node that does not wrap again
//! (`TextLayout::no_wrap`): `swash` and Bevy shape a full line within a unit or two of
//! each other, so a node of the column's width could otherwise break a measured
//! line once more and leave a word alone on a line.
//!
//! A text whose width is not known before layout, such as a popover's line in its
//! flex card, is left to Bevy to break by drawn width, with no-break spaces drawn
//! where the same two rules hold ([`bound`]).
use super::emblems::{self, Naming, Segment};
use std::ops::Range;
use unfolded_lettering::{Setting, broken};

/// The Atlas's Lato Regular, which every text broken here is drawn in. The binary
/// carries the admitted file so that a panel can count its lines wherever it is
/// laid out; [`tests::the_compiled_face_is_the_admitted_one`] holds it to the
/// launch manifest's hash, and launch admits no other file under that name.
const REGULAR: &[u8] = include_bytes!("../../art/atlas/Lato-Regular.ttf");
/// The Atlas's Lato Italic, the rule notes' face (spec #353), held to the manifest as
/// [`REGULAR`] is.
const ITALIC: &[u8] = include_bytes!("../../art/atlas/Lato-Italic.ttf");

/// A column of text in Lato Regular: its type size, its width, and how its faction
/// names are drawn. The size and width are in the same units, such as a FigCraft
/// frame's, since widths scale with the size.
#[derive(Clone, Copy, Debug)]
pub(super) struct Column {
    pub size: f32,
    pub width: f32,
    pub naming: Naming,
}

impl Column {
    /// Breaks `text` into the lines it draws in this column. A newline in the text
    /// always starts a line. Each line holds as many words as fit, a word wider than
    /// the column stands alone on its own line, and a rule citation stays whole. A
    /// paragraph broken over lines keeps two words on its last line where they fit
    /// together, since a single word there reads as a fragment (the precedent of
    /// The Twelve's popover). `seen` holds the factions already mentioned in the
    /// texts drawn before this one, for [`Naming::FirstMention`].
    pub(super) fn lines(self, text: &str, seen: &[bool; 4]) -> Vec<String> {
        self.lines_in(REGULAR, text, seen)
    }

    fn lines_in(self, face: &[u8], text: &str, seen: &[bool; 4]) -> Vec<String> {
        let mut seen = *seen;
        text.split('\n')
            .flat_map(|paragraph| self.paragraph(face, paragraph, &mut seen))
            .collect()
    }

    fn paragraph(self, face: &[u8], text: &str, seen: &mut [bool; 4]) -> Vec<String> {
        let words = words(text);
        // The factions mentioned before each word, so that any run of words is
        // measured as it draws wherever a line starts.
        let before: Vec<[bool; 4]> = (words.iter())
            .map(|word| {
                let at = *seen;
                emblems::segments_after(word, self.naming, false, seen);
                at
            })
            .collect();
        let drawn = |span: Range<usize>| {
            width_in(
                face,
                &words[span.clone()].join(" "),
                self.size,
                self.naming,
                &before[span.start],
            )
        };
        // The shared break, over the words' places: each line it tries is measured
        // as the words it holds.
        let places = (0..words.len()).map(|i| i.to_string()).collect::<Vec<_>>();
        let mut spans: Vec<Range<usize>> =
            broken(&places.join(" "), |_| self.width, |line| drawn(span(line)))
                .iter()
                .map(|line| span(line))
                .collect();
        if let [.., previous, last] = spans.as_mut_slice()
            && last.len() == 1
            && !words[last.start].contains(' ')
            && previous.len() > 1
            && drawn(previous.end - 1..last.end) <= self.width
        {
            previous.end -= 1;
            last.start -= 1;
        }
        spans
            .into_iter()
            .map(|span| words[span].join(" "))
            .collect()
    }
}

/// A column of text drawn in Lato Italic, broken as [`Column::lines`] breaks it and
/// measured in the italic face.
#[derive(Clone, Copy, Debug)]
pub(super) struct Italic(pub Column);

impl Italic {
    pub(super) fn lines(self, text: &str, seen: &[bool; 4]) -> Vec<String> {
        self.0.lines_in(ITALIC, text, seen)
    }
}

/// The places of the words a line holds, from the line of places [`broken`] gives.
fn span(line: &str) -> Range<usize> {
    let mut places = line.split(' ').map(|place| place.parse::<usize>().unwrap());
    let first = places.next().unwrap();
    first..places.next_back().unwrap_or(first) + 1
}

/// How wide `words` draw on one line in Lato Regular at `size`: their letters as
/// `swash` shapes them, and each faction emblem 0.9 × `size` wide. `naming` and
/// `seen` decide which names draw as emblems, as [`emblems::segments_after`] does.
#[cfg(test)]
pub(super) fn width(words: &str, size: f32, naming: Naming, seen: &[bool; 4]) -> f32 {
    width_in(REGULAR, words, size, naming, seen)
}

fn width_in(face: &[u8], words: &str, size: f32, naming: Naming, seen: &[bool; 4]) -> f32 {
    let setting = Setting {
        file: face,
        weight: 400,
        size,
    };
    emblems::segments_after(words, naming, false, &mut seen.clone())
        .iter()
        .map(|segment| match segment {
            Segment::Words(words) => setting.shaped_width(words, 0.),
            Segment::Emblem(_) => emblems::HEIGHT * size,
        })
        .sum()
}

/// The words of `text` at its spaces, with each rule citation held as one: "R" and
/// the section numbers that follow it, such as "(R 2.3.4, 3.3.5)." or "R 5.1.3)".
fn words(text: &str) -> Vec<String> {
    let mut words: Vec<String> = vec![];
    // The last word is a citation whose list may go on after a comma.
    let mut citing = false;
    for word in text.split(' ').filter(|word| !word.is_empty()) {
        match words.last_mut() {
            Some(last) if cites(last, word, citing) => {
                last.push(' ');
                last.push_str(word);
                citing = true;
            }
            _ => {
                words.push(word.to_owned());
                citing = false;
            }
        }
    }
    words
}

/// Whether the space between `previous` and `next` lies inside a rule citation: after
/// its "R", or after a comma in its list of sections while `citing`.
fn cites(previous: &str, next: &str, citing: bool) -> bool {
    next.starts_with(|c: char| c.is_ascii_digit())
        && (previous.trim_start_matches('(') == "R" || citing && previous.ends_with(','))
}

/// `text` for Bevy to break by drawn width, with a no-break space (U+00A0) inside
/// each rule citation and between each paragraph's last two words, so that Bevy
/// splits no citation and leaves no word alone on a last line. Only the drawn
/// spans take it; the words a seat reads keep their spaces.
pub(super) fn bound(text: &str) -> String {
    let paragraphs = text.split('\n').map(|paragraph| {
        let parts: Vec<&str> = paragraph.split(' ').collect();
        let last = parts.iter().rposition(|part| !part.is_empty());
        let mut out = String::from(parts[0]);
        let mut citing = false;
        for (i, part) in parts.iter().enumerate().skip(1) {
            let previous = parts[i - 1];
            let between = !previous.is_empty() && !part.is_empty();
            citing = between && cites(previous, part, citing);
            out.push(if citing || between && Some(i) == last {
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

    #[test]
    fn the_compiled_face_is_the_admitted_one() {
        use sha2::{Digest, Sha256};
        for (face, file) in [(REGULAR, "Lato-Regular.ttf"), (ITALIC, "Lato-Italic.ttf")] {
            let hash = format!("{:x}", Sha256::digest(face));
            assert!(
                crate::assets::MANIFEST
                    .lines()
                    .any(|line| line == format!("{hash}  art/atlas/{file}")),
                "{file} {hash}"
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
        let long = "Government-or-Syndicate-controlled";
        let text = format!("Pay in {long} spaces now");
        let lines = column(drawn(long) - 10.).lines(&text, &[false; 4]);
        assert_eq!(lines, ["Pay in", long, "spaces now"]);
    }

    #[test]
    fn a_newline_always_starts_a_line() {
        assert_eq!(column(1000.).lines("One\nTwo", &[false; 4]), ["One", "Two"]);
        assert_eq!(
            column(1000.).lines("One\n\nTwo", &[false; 4]),
            ["One", "Two"]
        );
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

    /// Text Bevy breaks keeps its citations whole and two words on its last line;
    /// runs of spaces and newlines stay as they are.
    #[test]
    fn bound_text_glues_citations_and_the_last_two_words() {
        assert_eq!(
            bound("Control stays (R 1.4.4, 1.7). Then 4, 5 here"),
            "Control stays (R\u{a0}1.4.4,\u{a0}1.7). Then 4, 5\u{a0}here"
        );
        // A run of spaces is a deliberate gap: it stays a place to break.
        assert_eq!(bound("4 here  ·  Tied\nOne"), "4 here  ·  Tied\nOne");
        assert_eq!(bound(""), "");
    }

    /// A citation's "R" and its section numbers stay on one line.
    #[test]
    fn a_citation_is_never_split() {
        assert_eq!(
            words("No Special Activity (R 2.3.4, 3.3.5). Then R 5.1.3) and 4, 5"),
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
        let text = "No Special Activity (R 2.3.4, 3.3.5).";
        let room = drawn("No Special Activity (R 2.3.4,");
        assert_eq!(
            column(room).lines(text, &[false; 4]),
            ["No Special Activity", "(R 2.3.4, 3.3.5)."]
        );
    }
}
