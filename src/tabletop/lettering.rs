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
//! A text whose width is not known before layout, such as a popover's line in its
//! flex card, is left to Bevy to break by drawn width, with no-break spaces and word
//! joiners drawn where the citation and last-line rules hold, which Bevy honours but
//! for its break after an inline emblem ([`with_held_breaks`]).
use super::emblems::{self, Naming, Segment};
use std::ops::Range;
use unfolded_lettering::{Piece, Setting, filled, line};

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

/// A paragraph's units, the smallest runs of its pieces a line holds: each piece the
/// shared [`unfolded_lettering::pieces`] gives (a word, or a compound's part up to
/// and with its hyphen), but for a rule citation, "R" and the section numbers that
/// follow it, such as "(R 2.3.4, 3.3.5)." or "R 5.1.3)", held as one. A faction's
/// name, its emblem and the hyphen after it are one piece, so none of them starts a
/// line without the others. Units are numbered from 0, as [`filled`] numbers them.
struct Units<'a> {
    pieces: Vec<Piece<'a>>,
    /// Each unit's range of `pieces`.
    runs: Vec<Range<usize>>,
}

impl<'a> Units<'a> {
    fn of(paragraph: &'a str) -> Self {
        let pieces = unfolded_lettering::pieces(paragraph);
        let mut runs: Vec<Range<usize>> = vec![];
        // The last unit is a citation whose list may go on after a comma.
        let mut citing = false;
        // The word this piece belongs to joins the citation before it.
        let mut joins = false;
        for (i, piece) in pieces.iter().enumerate() {
            if i == 0 || piece.spaces > 0 {
                joins = (runs.last())
                    .is_some_and(|last| cites(&line(&pieces[last.clone()]), piece.text, citing));
                citing = joins;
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

/// Whether the space between `previous` and `next` lies inside a rule citation: after
/// its "R", or after a comma in its list of sections while `citing`.
fn cites(previous: &str, next: &str, citing: bool) -> bool {
    next.starts_with(|c: char| c.is_ascii_digit())
        && (previous.trim_start_matches('(') == "R" || citing && previous.ends_with(','))
}

/// `text` for Bevy to break by drawn width, with the breaks it must not take held: a
/// no-break space (U+00A0) inside each rule citation and before each paragraph's
/// last word or citation, and a word joiner (U+2060) after each hyphen at which
/// [`unfolded_lettering::pieces`] would break that last word. Bevy then splits no
/// citation and leaves no word, part of a compound or citation alone on a last line
/// (`tests::bevy_keeps_a_last_compound_whole_with_the_word_before`), with one
/// exception it does not honour: Bevy (Parley 0.11) always allows a break right after
/// an inline image. Where a faction's emblem draws inside the last word, as in
/// "Syndicate-controlled", that word can still break after the emblem, leaving
/// "-controlled" alone on the last line
/// (`tests::bevy_breaks_after_an_inline_emblem_whatever_follows`). With first-mention
/// naming the name can likewise end a line before its emblem. Only the drawn spans
/// take the held breaks; the words a seat reads keep their spaces ([`plain`]).
pub(super) fn with_held_breaks(text: &str) -> String {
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
        // The paragraph's last word, and that word or the start of the citation that
        // ends the paragraph.
        let end = parts.iter().rposition(|part| !part.is_empty());
        let last = end.map(|mut i| {
            while inside[i] {
                i -= 1;
            }
            i
        });
        let mut out = String::new();
        for (i, part) in parts.iter().enumerate() {
            if i > 0 {
                let between = !parts[i - 1].is_empty() && !part.is_empty();
                out.push(if inside[i] || between && Some(i) == last {
                    '\u{a0}'
                } else {
                    ' '
                });
            }
            if Some(i) == end {
                let pieces = unfolded_lettering::pieces(part);
                let pieces: Vec<&str> = pieces.iter().map(|piece| piece.text).collect();
                out.push_str(&pieces.join(WORD_JOINER));
            } else {
                out.push_str(part);
            }
        }
        out
    });
    paragraphs.collect::<Vec<_>>().join("\n")
}

/// U+2060, which keeps the letters on either side of it on one line and draws
/// nothing.
const WORD_JOINER: &str = "\u{2060}";

/// A text that [`with_held_breaks`] prepared, with its plain spaces back and its
/// word joiners gone: the words a seat reads.
pub(super) fn plain(drawn: &str) -> String {
    drawn.replace('\u{a0}', " ").replace(WORD_JOINER, "")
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

    /// Text Bevy breaks keeps its citations whole and two words on its last line,
    /// a closing citation counting as one; runs of spaces and newlines stay.
    #[test]
    fn bevy_text_glues_citations_and_the_last_two_words() {
        assert_eq!(
            with_held_breaks("Control stays (R 1.4.4, 1.7). Then 4, 5 here"),
            "Control stays (R\u{a0}1.4.4,\u{a0}1.7). Then 4, 5\u{a0}here"
        );
        assert_eq!(
            with_held_breaks("Control stays here (R 1.4.4, 1.7)."),
            "Control stays here\u{a0}(R\u{a0}1.4.4,\u{a0}1.7)."
        );
        // A run of spaces is a deliberate gap: it stays a place to break.
        assert_eq!(
            with_held_breaks("4 here  ·  Tied\nOne"),
            "4 here  ·  Tied\nOne"
        );
        assert_eq!(with_held_breaks("(R 1.7)."), "(R\u{a0}1.7).");
        assert_eq!(with_held_breaks(""), "");
        // The last word's compound is joined after its hyphen; the game's margins,
        // ranges and other words keep theirs as written.
        let text = "Pay in Government- or Syndicate-controlled";
        let drawn = with_held_breaks(text);
        assert_eq!(
            drawn,
            "Pay in Government- or\u{a0}Syndicate-\u{2060}controlled"
        );
        assert_eq!(plain(&drawn), text);
        assert_eq!(
            with_held_breaks("Well-known margin -24 16-20"),
            "Well-known margin -24\u{a0}16-20"
        );
    }

    /// Lines as Bevy breaks `text` in a node `width` wide, set in Lato Regular at
    /// [`SIZE`]: Parley's breaking, as a popover's card breaks a line, with the
    /// spaces at each break dropped. With no `width`, the text's one line and its
    /// width.
    fn bevy(text: &str, width: Option<f32>) -> (Vec<String>, f32) {
        bevy_drawn(text, Naming::Names, width)
    }

    /// [`bevy`] for a popover's line as `popover::words` draws it: `drawn` cut into
    /// [`emblems::segments`] by `naming`, each emblem an in-flow inline box 0.9 ×
    /// [`SIZE`] square, as its `InlineImage` is. Each line reads "●" where an emblem
    /// lies on it.
    fn bevy_drawn(drawn: &str, naming: Naming, width: Option<f32>) -> (Vec<String>, f32) {
        use bevy::prelude::*;
        use bevy::text::{
            ComputedTextBlock, FontCx, InlineBox, InlineBoxKind, Justify, LayoutCx, LetterSpacing,
            LineBreak, LineHeight, RemSize, TextBounds, TextElement, TextPipeline,
        };
        let segments = emblems::segments(drawn, naming, false);
        let emblem = InlineBox {
            kind: InlineBoxKind::InFlow,
            size: Vec2::splat(emblems::HEIGHT * SIZE),
        };
        // The text Parley holds, and where in it each emblem stands.
        let mut text = String::new();
        let mut at = vec![];
        for segment in &segments {
            match segment {
                Segment::Words(words) => text.push_str(words),
                Segment::Emblem(_) => at.push(text.len()),
            }
        }
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::image::ImagePlugin::default(),
            bevy::text::TextPlugin,
        ));
        let face = (app.world_mut().resource_mut::<Assets<Font>>())
            .add(Font::from_bytes(REGULAR.to_vec()));
        app.update();
        let world = app.world_mut();
        world.resource_scope(|world, fonts: Mut<Assets<Font>>| {
            world.resource_scope(|world, mut font_cx: Mut<FontCx>| {
                let mut layout_cx = world.resource_mut::<LayoutCx>();
                let font = TextFont {
                    font: face.clone().into(),
                    font_size: FontSize::Px(SIZE),
                    ..default()
                };
                let elements = segments.iter().enumerate().map(|(i, segment)| {
                    let element = match segment {
                        Segment::Words(words) => TextElement::Text {
                            text: words.as_str(),
                            font: &font,
                            color: Color::BLACK,
                            line_height: LineHeight::Px(SIZE),
                            letter_spacing: LetterSpacing::default(),
                        },
                        Segment::Emblem(_) => TextElement::Box(&emblem),
                    };
                    (Entity::PLACEHOLDER, i, element)
                });
                let (linebreak, bounds) = match width {
                    Some(width) => (LineBreak::WordBoundary, TextBounds::new_horizontal(width)),
                    None => (LineBreak::NoWrap, TextBounds::UNBOUNDED),
                };
                let mut block = ComputedTextBlock::default();
                TextPipeline::default()
                    .update_buffer(
                        &fonts,
                        elements,
                        linebreak,
                        Justify::Left,
                        bounds,
                        1.,
                        &mut block,
                        &mut font_cx,
                        &mut layout_cx,
                        Vec2::ONE,
                        RemSize::default(),
                    )
                    .expect("Lato Regular sets the text");
                let layout = block.buffer();
                // The emblems on a line are its items that are no run of letters;
                // they stand at the places in `at` its letters reach, in order.
                let mut emblems = at.iter().copied();
                let lines = (layout.lines())
                    .map(|line| {
                        // A line of emblems alone has no letters, and no text range.
                        let range = line.text_range();
                        let end = range.end.min(text.len());
                        let range = range.start.min(end)..end;
                        let mut words = String::new();
                        let mut from = range.start;
                        for place in emblems
                            .by_ref()
                            .take(line.items().count() - line.runs().count())
                        {
                            let place = place.clamp(from, range.end);
                            words.push_str(&text[from..place]);
                            words.push('●');
                            from = place;
                        }
                        words.push_str(&text[from..range.end]);
                        plain(words.trim_end())
                    })
                    .collect();
                (lines, layout.width())
            })
        })
    }

    /// Bevy breaks a compound after its hyphen too, so without the word joiner the
    /// last line of a popover's paragraph could hold the part after a hyphen alone;
    /// with it, the last line holds the word before the compound and the whole
    /// compound. The word joiner draws nothing.
    #[test]
    fn bevy_keeps_a_last_compound_whole_with_the_word_before() {
        let text = "Pay in Government- or Syndicate-controlled";
        let room = bevy("Pay in Government- or Syndicate-", None).1 + 1.;
        let spaces_only = text.replace(" Syndicate", "\u{a0}Syndicate");
        assert_eq!(
            bevy(&spaces_only, Some(room)).0,
            ["Pay in Government- or Syndicate-", "controlled"]
        );
        assert_eq!(
            bevy(&with_held_breaks(text), Some(room)).0,
            ["Pay in Government-", "or Syndicate-controlled"]
        );
        let joined = bevy("Syndicate-\u{2060}controlled", None).1;
        assert_eq!(joined, bevy("Syndicate-controlled", None).1);
    }

    /// The limit of [`with_held_breaks`] where a faction's emblem starts the last
    /// word: Bevy's layout (Parley 0.11) always allows a break right after an inline
    /// image, whatever follows it (`docs/agents/native-tests.md`), so neither the
    /// no-break space nor the word joiner keeps "●-controlled" whole, and a last line
    /// can read "-controlled". Should Bevy stop breaking there, this test fails and
    /// the limit in [`with_held_breaks`]'s documentation can go.
    #[test]
    fn bevy_breaks_after_an_inline_emblem_whatever_follows() {
        let drawn = with_held_breaks("Pay in Government- or Syndicate-controlled");
        for (naming, first) in [
            (Naming::Emblems, "Pay in ●- or ●"),
            (Naming::FirstMention, "Pay in Government ●- or Syndicate ●"),
        ] {
            let room = bevy_drawn(
                &with_held_breaks("Pay in Government- or Syndicate"),
                naming,
                None,
            )
            .1 + 1.;
            assert_eq!(
                bevy_drawn(&drawn, naming, Some(room)).0,
                [first, "-controlled"],
                "{naming:?}"
            );
        }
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
