//! Layout C · Separate actions, from atlas-casino-actions.figcraft (see CASINOS.md).

use super::super::lettering::{Column, Italic};
use super::*;

pub(super) const WIDTH: f32 = 354.;
pub(super) const ANCHOR_FROM_TOP: f32 = 26.;
const INSET: f32 = 14.;
const INNER: f32 = 326.;
const LINE: f32 = 17.;
const STEPPER_SPACE: f32 = 34.;
const CLOSE: &str = "popover:casino-close";
const RETURN: &str = "popover:casino-return";

pub(super) fn content(view: &Observation, target: &PieceTarget, quantity: u8) -> Option<Card> {
    let place = view.spaces.iter().find(|space| space.id == target.space)?;
    let open = target.state == State::Open;
    let quantity = quantity.clamp(1, target.count);
    let mut actions: Vec<&Choice> = target
        .choices
        .iter()
        .filter_map(|id| {
            let choice = view.choices.iter().find(|choice| choice.id == *id)?;
            let (_, _, count) = choice.removal().or_else(|| choice.casino_closure())?;
            (count == quantity).then_some(choice)
        })
        .collect();
    actions.sort_by_key(|choice| choice.casino_closure().is_none());

    let pivot = actions.iter().find_map(|choice| choice.preview.as_ref());
    // What stays as it is is a rule note: Control, and the open Casinos.
    let steady: Vec<Line> = pivot.map_or(vec![], |preview| {
        let mut notes = vec![];
        if preview.control.is_empty() {
            notes.push(note(
                place
                    .control()
                    .map_or("This space stays uncontrolled.".into(), |faction| {
                        format!("{} retains Control here.", faction.name())
                    }),
            ));
        }
        if !preview
            .standings
            .iter()
            .any(|change| change.faction == Faction::Syndicate)
        {
            let open = view.standings[Faction::Syndicate.index()].score;
            notes.push(note(format!("Open Casinos stay at {open}.")));
        }
        notes
    });
    let same_options = match actions.as_slice() {
        [close, returned] => {
            let close = close.preview.as_ref().and_then(|p| p.management.as_ref());
            let returned = returned
                .preview
                .as_ref()
                .and_then(|p| p.management.as_ref());
            close
                .zip(returned)
                .filter(|(close, returned)| close.construct_options == returned.construct_options)
                .map(|(close, _)| close.construct_options.as_slice())
        }
        _ => None,
    };
    let same_refusal = match actions.as_slice() {
        [close, returned]
            if !close.supported
                && !returned.supported
                && close.explanation == returned.explanation =>
        {
            Some(close.explanation.as_str())
        }
        _ => None,
    };

    let mut shared: Vec<Line> = steady;
    if let Some(reason) = same_refusal {
        shared = vec![note(reason)];
    }
    if let Some(options) = same_options {
        shared.extend(options.iter().cloned().map(note));
    }
    // The card's shared notes name no choice. The Casino card draws no marks; the seat
    // reads this row as selectable.
    let mut rows = vec![Row {
        lines: shared,
        ..Row::without_choice(Faction::Syndicate, Mark::Selectable)
    }];
    for action in actions.iter().copied() {
        let close = action.casino_closure().is_some();
        // The action's items, then its notes. What the commit does is the authority's ON COMMIT list (foundation 2, spec
        // #353), whole: one commit's list is never split or merged with the other's
        // (the final review's S2), so a change both make is listed under both.
        let mut lines: Vec<Line> = on_commit(action).collect();
        if let Some(change) = action.preview.as_ref().and_then(|p| p.management.as_ref()) {
            let [_, after] = change.casinos_available;
            let closed = if quantity == 1 {
                "Closed piece stays"
            } else {
                "Closed pieces stay"
            };
            // A Casino closed in place leaves the map and Available as they are.
            if close {
                lines.push(note(format!("{closed} here. Available stays at {after}.")));
            }
            if same_options.is_none() {
                lines.extend(change.construct_options.iter().cloned().map(note));
            }
        } else if same_refusal.is_none() {
            lines = vec![note(action.explanation.clone())];
        }
        rows.push(Row {
            chosen: action.supported,
            head: action.label.clone(),
            kind: if close { CLOSE } else { RETURN }.into(),
            lines,
            button: action.supported.then(|| action.label.clone()),
            ..Row::of(action)
        });
    }
    Some(Card {
        rally: None,
        twelve: None,
        kind: if open {
            CardKind::OpenCasino
        } else {
            CardKind::ClosedCasino
        },
        space: target.space.clone(),
        here: place.name.clone(),
        piece: Some(format!("{}:{}", target.space, target.group)),
        revision: view.revision,
        title: format!("Casino in {}", place.name),
        subtitle: format!(
            "Syndicate  ·  {} {} Casino{}",
            target.count,
            if open { "open" } else { "closed" },
            if target.count == 1 { "" } else { "s" }
        ),
        rows,
        stepper: (target.count > 1).then_some(Stepper {
            value: quantity,
            max: target.count,
            count: target.count,
        }),
        cancel: true,
        cancel_submit: None,
        footer: if pivot.is_some() {
            "0 Resources · no Profit".into()
        } else {
            String::new()
        },
    })
}

pub(super) fn controls(card: &Card) -> impl Iterator<Item = (String, Action)> + '_ {
    card.rows.iter().filter_map(|row| {
        let choice = row.choice.as_ref()?;
        row.button.as_ref()?;
        Some((
            row.kind.clone(),
            Action::Submit(row.owner, card.revision, choice.clone()),
        ))
    })
}

/// The words of an item in a list, Lato 13 in ink after its mark: broken where the
/// drawn line is full (#356) and drawn as broken. A faction's first mention in a list
/// keeps its name, followed by its emblem; later ones are emblems (#60).
const ITEM: Column = Column {
    size: 13.,
    width: INNER - TEXT_X,
    naming: Naming::FirstMention,
};
/// A rule note, grey Lato Italic 13 across the card's inner width, measured in the
/// italic face and drawn as broken.
const NOTE: Italic = Italic(Column {
    size: 13.,
    width: INNER,
    naming: Naming::Names,
});
/// D · Ruled headings in layout C (#362, the frame "C · Separate actions, D lists
/// (#362)" of `atlas-casino-actions.figcraft`): the heading's line above the first
/// item, each item's mark (its left from the card's inset, its top below the item's,
/// its size), the item's words from the inset, and the rule's width at the inset.
const HEAD: f32 = 14.;
const MARK_X: f32 = 8.;
const MARK_TOP: f32 = 1.5;
const MARK: f32 = 13.;
const TEXT_X: f32 = 26.;
const RULE_W: f32 = 2.;

/// How an item is set: the space popover's, in this card's type and line.
fn setting() -> Setting {
    let larger = ITEM.size / frame::LINE_SIZE;
    Setting {
        column: ITEM,
        line: LINE,
        words: 0.,
        piece: frame::PIECE.map(|n| n * larger),
        unit: frame::UNIT * larger,
    }
}

/// A part of the card's lines, as layout C draws them: a list of results under its
/// heading (its items and the lines that draw them), then the rule notes' drawn lines.
struct Block {
    kind: Option<LineKind>,
    items: Vec<ResultItem>,
    drawn: Vec<Drawn>,
    notes: Vec<Vec<String>>,
}

impl Block {
    /// The block of `lines` on the card of the space named `here`.
    fn of(lines: &[Line], here: &str) -> Self {
        let kind = lines
            .iter()
            .map(|(kind, _)| *kind)
            .find(|kind| kind.heading().is_some());
        let of_kind = lines.iter().filter(|(k, _)| Some(*k) == kind);
        let items: Vec<ResultItem> = of_kind.map(|(_, item)| item.clone()).collect();
        let drawn = kind.map_or(vec![], |kind| {
            pieces::drawn(kind, &items, &setting(), Some(here), &mut [false; 4])
        });
        let notes = lines
            .iter()
            .filter(|(k, note)| k.heading().is_none() && !note.text.is_empty())
            .map(|(_, note)| NOTE.lines(&note.text, &[false; 4]))
            .collect();
        Self {
            kind,
            items,
            drawn,
            notes,
        }
    }

    fn item_lines(&self) -> usize {
        self.drawn.iter().map(Drawn::rows).sum()
    }

    /// From the heading's top to the last line's: the heading's line and every drawn
    /// line at the caption's pitch.
    fn height(&self) -> f32 {
        let head = if self.kind.is_some() { HEAD } else { 0. };
        let notes: usize = self.notes.iter().map(Vec::len).sum();
        head + (self.item_lines() + notes) as f32 * LINE
    }
}

/// Where layout C puts each part, in the frame's units from the card's top: the shared
/// row's block, then each action's divider, block and button, then Cancel.
struct Plan<'a> {
    stepper: f32,
    shared: (f32, Block),
    close: Option<(&'a Row, f32, (f32, Block), f32)>,
    returned: (&'a Row, f32, (f32, Block), f32),
    cancel: f32,
}

impl<'a> Plan<'a> {
    fn new(card: &'a Card) -> Self {
        let mut actions = card.rows.iter().skip(1);
        let first = actions.next().expect("Casino card has a return action");
        let (close, returned) = actions.next().map_or((None, first), |r| (Some(first), r));
        let stepper = if card.stepper.is_some() {
            STEPPER_SPACE
        } else {
            0.
        };
        let top = 66. + stepper;
        let shared = Block::of(&card.rows[0].lines, &card.here);
        let mut divider = top + shared.height() + 14.;
        let close = close.map(|row| {
            let block = Block::of(&row.lines, &card.here);
            let at = divider + 10.;
            let button = at + block.height() + 7.;
            let placed = (row, divider, (at, block), button);
            divider = button + 32. + 11.;
            placed
        });
        let block = Block::of(&returned.lines, &card.here);
        let at = divider + 11.;
        let button = at + block.height() + 6.;
        Self {
            stepper,
            shared: (top, shared),
            close,
            returned: (returned, divider, (at, block), button),
            cancel: button + 32. + 12.,
        }
    }
}

pub(super) fn height(card: &Card) -> f32 {
    Plan::new(card).cancel + 31.
}

fn slot(commands: &mut Commands, parent: Entity, s: f32, rect: [f32; 4]) -> Entity {
    let [x, y, w, h] = rect.map(|n| n * s);
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(x),
                top: px(y),
                width: px(w),
                height: if h > 0. { px(h) } else { Val::Auto },
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id()
}

#[allow(clippy::too_many_arguments)]
fn caption(
    commands: &mut Commands,
    ink: &Ink,
    parent: Entity,
    s: f32,
    text: &str,
    at: [f32; 3],
    font: &Handle<Font>,
    size: f32,
    color: Color,
) -> Entity {
    let [x, y, w] = at;
    let node = slot(commands, parent, s, [x, y, w, 0.]);
    // Broken in the caption's width where the next unit would not fit (#362).
    words_in(
        commands,
        ink,
        node,
        text,
        Naming::Names,
        false,
        font,
        size * s,
        color,
        true,
        Some(w * s),
    )
}

fn divider(commands: &mut Commands, ink: &Ink, body: Entity, s: f32, y: f32) {
    let node = slot(commands, body, s, [INSET, y, INNER, 1.]);
    commands.entity(node).insert(
        ImageNode::new(ink.art.images[plate::DIVIDER].clone()).with_mode(NodeImageMode::Stretch),
    );
}

/// A block at `top`: its list's heading, the rule in Syndicate's colour beside the
/// items (the faction's authored dash for ON COMMIT, solid for DONE), each item after
/// its mark on its first line, then the rule notes in grey italic. Parts are named
/// `<prefix>-results-label:<kind>`, `<prefix>-results-rule:<kind>`,
/// `<prefix>-results-mark:<kind>:<n>`, `<prefix>-result:<kind>:<n>` (an item's first
/// line) and `<prefix>-note:<n>` (a note's first line); the heading carries the list
/// for the seat.
fn block(
    commands: &mut Commands,
    ink: &Ink,
    body: Entity,
    s: f32,
    (top, block): &(f32, Block),
    prefix: &str,
    bold: &Handle<Font>,
) {
    let mut y = *top;
    if let Some(kind) = block.kind
        && let (Some(heading), Some(slug), Some(mark)) = (kind.heading(), kind.slug(), kind.mark())
    {
        let name = format!("{prefix}-results-label:{slug}");
        let label = caption(
            commands,
            ink,
            body,
            s,
            heading,
            [INSET, y, INNER],
            bold,
            frame::CAPS_SIZE,
            QUIET,
        );
        commands.entity(label).insert((
            LetterSpacing::Px(frame::CAPS_SPACING * s),
            Part(name.clone()),
            results::Listed {
                part: name,
                kind,
                items: block.items.iter().map(|item| item.text.clone()).collect(),
            },
        ));
        y += HEAD;
        let rule = slot(
            commands,
            body,
            s,
            [INSET, y, RULE_W, block.item_lines() as f32 * LINE - 1.],
        );
        match kind.dash(Faction::Syndicate) {
            Some(dash) => commands.entity(rule).insert(
                ImageNode::new(ink.art.images[&dash].clone()).with_mode(NodeImageMode::Tiled {
                    tile_x: false,
                    tile_y: true,
                    stretch_value: frame::DASH_PERIOD * s / frame::DASH_IMAGE,
                }),
            ),
            None => commands
                .entity(rule)
                .insert(BackgroundColor(super::super::victory::color(
                    Faction::Syndicate,
                ))),
        };
        commands
            .entity(rule)
            .insert(Part(format!("{prefix}-results-rule:{slug}")));
        for drawn in &block.drawn {
            let n = drawn.item;
            let at = slot(
                commands,
                body,
                s,
                [INSET + MARK_X, y + MARK_TOP, MARK, MARK],
            );
            commands.entity(at).insert((
                ImageNode::new(ink.art.images[mark].clone()),
                Part(drawn.part(&format!("{prefix}-results-mark:{slug}:{n}"))),
            ));
            let part = drawn.part(&format!("{prefix}-result:{slug}:{n}"));
            let words = match &drawn.body {
                Body::Pieces(laid) => {
                    let height = LINE * laid.rows as f32;
                    let place = [INSET + TEXT_X, y, INNER - TEXT_X, height];
                    let node = slot(commands, body, s, place);
                    let named = (Some(&*part), kind);
                    laid.draw_in(commands, ink.art, node, ITEM.size, named, bold, s);
                    y += height;
                    continue;
                }
                Body::Words(words) => words,
            };
            let mut seen = drawn.before;
            for (k, line) in words.lines().enumerate() {
                let node = slot(commands, body, s, [INSET + TEXT_X, y, INNER - TEXT_X, 0.]);
                let words = words_after(
                    commands,
                    ink,
                    node,
                    line,
                    (Naming::FirstMention, &seen),
                    false,
                    &ink.art.font,
                    13. * s,
                    INK,
                    true,
                    None,
                );
                emblems::segments_after(line, Naming::FirstMention, false, &mut seen);
                commands.entity(words).insert((TextLayout::no_wrap(), kind));
                if k == 0 {
                    commands.entity(words).insert(Part(part.clone()));
                }
                y += LINE;
            }
        }
    }
    for (n, lines) in block.notes.iter().enumerate() {
        for (k, line) in lines.iter().enumerate() {
            let words = caption(
                commands,
                ink,
                body,
                s,
                line,
                [INSET, y, INNER],
                &ink.art.italic,
                13.,
                QUIET,
            );
            commands
                .entity(words)
                .insert((TextLayout::no_wrap(), LineKind::RuleNote));
            if k == 0 {
                commands
                    .entity(words)
                    .insert(Part(format!("{prefix}-note:{n}")));
            }
            y += LINE;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn action(
    commands: &mut Commands,
    ink: &Ink,
    body: Entity,
    card: &Card,
    (row, rule_y, copy, button_y): &(&Row, f32, (f32, Block), f32),
    prefix: &str,
    bold: &Handle<Font>,
    s: f32,
) {
    divider(commands, ink, body, s, *rule_y);
    block(commands, ink, body, s, copy, prefix, bold);
    let button = slot(commands, body, s, [INSET, *button_y, INNER, 32.]);
    let mut entity = commands.entity(button);
    entity.entry::<Node>().and_modify(|mut node| {
        node.justify_content = JustifyContent::Center;
        node.align_items = AlignItems::Center;
    });
    entity.insert(Part(row.kind.clone()));
    let primary = row.kind == CLOSE && row.button.is_some();
    if let (Some(choice), Some(_)) = (row.choice.as_ref(), row.button.as_ref()) {
        entity
            .remove::<Pickable>()
            .insert(Control {
                name: row.kind.clone(),
                choice: false,
                action: Action::Submit(row.owner, card.revision, choice.clone()),
            })
            .observe(click);
    }
    plate(
        commands,
        ink.art,
        button,
        if primary {
            plate::PRIMARY
        } else {
            plate::CANCEL
        },
        s,
    );
    let color = if primary {
        PAPER
    } else if row.button.is_some() {
        INK
    } else {
        QUIET
    };
    words(
        commands,
        ink,
        button,
        &row.head,
        Naming::Names,
        primary,
        bold,
        14. * s,
        color,
        false,
    );
}

pub(super) fn draw(
    commands: &mut Commands,
    ink: &Ink,
    body: Entity,
    card: &Card,
    bold: &Handle<Font>,
    s: f32,
) {
    let regular = &ink.art.font;
    let plan = Plan::new(card);
    let bar = slot(commands, body, s, [0., 0., WIDTH, 3.]);
    commands.entity(bar).insert((
        ImageNode::new(ink.art.images[plate::RULE_PRIMARY].clone())
            .with_mode(NodeImageMode::Stretch),
        Part("popover-rule".into()),
    ));
    let graphic = slot(commands, body, s, [14., 16., 36., 22.]);
    let file = if card.kind == CardKind::OpenCasino {
        "atlas-casino-open.png"
    } else {
        "atlas-casino-plain.png"
    };
    commands
        .entity(graphic)
        .insert(ImageNode::new(ink.art.images[file].clone()));
    caption(
        commands,
        ink,
        body,
        s,
        &card.title,
        [60., 10., 280.],
        bold,
        16.,
        INK,
    );
    caption(
        commands,
        ink,
        body,
        s,
        &card.subtitle,
        [60., 32., 280.],
        regular,
        12.,
        QUIET,
    );
    if let Some(stepper) = card.stepper {
        let node = slot(commands, body, s, [INSET, 52., INNER, 26.]);
        quantity_stepper(commands, ink, node, stepper, "Quantity", bold, s);
    }
    divider(commands, ink, body, s, 57. + plan.stepper);
    block(commands, ink, body, s, &plan.shared, "popover", bold);
    if let Some(close) = &plan.close {
        action(
            commands,
            ink,
            body,
            card,
            close,
            "popover-casino-close",
            bold,
            s,
        );
    }
    action(
        commands,
        ink,
        body,
        card,
        &plan.returned,
        "popover-casino-return",
        bold,
        s,
    );
    let y = plan.cancel;
    let cancel = slot(commands, body, s, [14., y, 43., 20.]);
    commands
        .entity(cancel)
        .remove::<Pickable>()
        .insert(Control {
            name: "popover:cancel".into(),
            choice: false,
            action: Action::Dismiss,
        })
        .observe(click);
    words(
        commands,
        ink,
        cancel,
        "Cancel",
        Naming::Names,
        false,
        bold,
        13. * s,
        QUIET,
        false,
    );
    caption(
        commands,
        ink,
        body,
        s,
        &card.footer,
        [170., y, 170.],
        regular,
        11.,
        QUIET,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Game;

    /// The played route of #219: seed 2's card 17
    /// with 4 Resources given to Government, the shaded Event, Government's Assault
    /// on Havana's Syndicate pieces, then Syndicate's Limited Construct opening
    /// Havana and removal mode on Pinar del Río.
    fn pinar() -> Game {
        let mut game = Game::opening_with_seed(2);
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "transfer",
            "give:0:4",
            "end-terror",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
            "government:assault",
            "assault:havana:syndicate",
            "end-assault",
            "syndicate:limited-operation",
            "construct:havana:open",
            "remove",
        ] {
            let view = game.observe();
            let id = format!("{}:{action}", view.revision);
            let owner = view
                .choices
                .iter()
                .find(|c| c.id == id)
                .map_or(view.owner, |c| c.owner);
            game.submit(owner, view.revision, &id)
                .unwrap_or_else(|e| panic!("{action}: {e}"));
        }
        game
    }

    /// #362's criterion 3 for the Casino popover, from that real position: each
    /// action's row lists its own commit's ON COMMIT items, whole and in order (the
    /// final review's S2), then its rule notes; the shared row holds rule notes only.
    /// Pinar del Río's only Syndicate piece is its open Casino, so closing it or
    /// returning it ends Syndicate's Control there: Casinos count only if open, and
    /// no other faction's pieces are there (R 1.7). Returning it sends it to
    /// Available (R 1.4.1); closing it in place leaves Available as it is.
    #[test]
    fn the_casino_popover_lists_each_action_s_items_then_its_notes() {
        let view = pinar().observe();
        let pinar = view
            .spaces
            .iter()
            .find(|s| s.id == "pinar-del-rio")
            .unwrap();
        let pieces: Vec<_> = pinar.pieces.iter().filter(|p| p.count > 0).collect();
        assert_eq!(pieces.len(), 1, "{pieces:?}");
        assert_eq!(
            (
                pieces[0].faction,
                pieces[0].kind,
                pieces[0].state,
                pieces[0].count
            ),
            (Faction::Syndicate, Kind::Casino, State::Open, 1)
        );
        let targets = crate::targets::removal_targets(&view).unwrap();
        let target = targets
            .pieces
            .iter()
            .find(|t| t.space == "pinar-del-rio" && t.kind == Kind::Casino)
            .unwrap();
        let card = content(&view, target, 1).unwrap();
        let [shared, close, returned] = card.rows.as_slice() else {
            panic!("{:?}", card.rows)
        };
        assert!(shared.choice.is_none());
        assert!(
            shared
                .lines
                .iter()
                .all(|(kind, _)| *kind == LineKind::RuleNote),
            "{:?}",
            shared.lines
        );
        let control = "Pinar del Río: Syndicate Control → none";
        for (row, action, own) in [
            (close, "close-casino:pinar-del-rio:open-casino:1", None),
            (
                returned,
                "remove:pinar-del-rio:open-casino:1",
                Some("Pinar del Río: 1 open Syndicate Casino returns to Available"),
            ),
        ] {
            let id = row.choice.as_deref().unwrap();
            assert!(id.ends_with(action), "{id}");
            let choice = view.choices.iter().find(|c| c.id == id).unwrap();
            let items: Vec<&str> = row
                .lines
                .iter()
                .take_while(|(kind, _)| kind.is_on_commit())
                .map(|(_, text)| text.as_str())
                .collect();
            let own_list: Vec<&str> = choice.on_commit().iter().map(|i| i.text.as_str()).collect();
            assert_eq!(items, own_list, "{action}");
            assert!(items.contains(&control), "{action}: {items:?}");
            if let Some(own) = own {
                assert!(items.contains(&own), "{action}: {items:?}");
            }
            let rest = &row.lines[items.len()..];
            assert!(
                rest.iter().all(|(kind, _)| *kind == LineKind::RuleNote),
                "{action}: {rest:?}"
            );
        }
        assert!(
            close
                .lines
                .iter()
                .any(|(_, text)| text.starts_with("Closed piece stays here. Available stays at ")),
            "{:?}",
            close.lines
        );
        assert_eq!(card.footer, "0 Resources · no Profit");
    }

    /// #567: a refused Casino action the authority names a remedy for is "not yet"
    /// with that remedy, as the `Mark` contract says. No close or return action this
    /// popover offers carries a remedy in this build, so the remedy is added to the
    /// view (a synthetic test of the row's mechanics only, `EVID-5`).
    #[test]
    fn a_refused_casino_action_with_a_remedy_is_not_yet_and_keeps_its_remedy() {
        let mut view = pinar().observe();
        let close = view
            .choices
            .iter_mut()
            .find(|c| c.action() == "close-casino:pinar-del-rio:open-casino:1")
            .unwrap();
        close.supported = false;
        close.explain("local policy", "Refused for this test (local policy).");
        close.remedies.push("Request a Resource transfer".into());
        let id = close.id.clone();
        let targets = crate::targets::removal_targets(&view).unwrap();
        let target = targets
            .pieces
            .iter()
            .find(|t| t.space == "pinar-del-rio" && t.kind == Kind::Casino)
            .unwrap();
        let card = content(&view, target, 1).unwrap();
        let row = card
            .rows
            .iter()
            .find(|r| r.choice.as_deref() == Some(id.as_str()))
            .unwrap();
        assert_eq!(
            (row.mark, row.remedies.as_slice()),
            (
                Mark::NotYet,
                ["Request a Resource transfer".to_owned()].as_slice()
            )
        );
        assert!(!row.chosen && row.button.is_none(), "{row:?}");
    }
}
