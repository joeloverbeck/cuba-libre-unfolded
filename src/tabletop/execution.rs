//! The operation panel: AC-B while a faction decides (`choice.rs`), and the ended panel once
//! its action is recorded, which states what was recorded and what the next Eligible faction
//! may do.
//!
//! Layout authority (foundation 4): `art/atlas/atlas-execution.figcraft` owns the ended
//! panels' structure, placement and sizes. The constants in [`fig`] are that file's 16:9
//! frame coordinates, and `atlas-execution.layout.json` records the same nodes. The runtime
//! places the text. The game owns every fact.
use super::briefing::{self, Entry, entry};
use super::choice::{self, Part, fig as acb, rect, rs, rx, ry, style};
use super::emblems::{self, Naming, Prose};
use super::lettering::{Column, Italic};
use super::palette::{INK, QUIET};
use super::results::OnCommit;
use super::*;
use crate::{Choice, NoteKind, Observation, Preview, ResultItem, SequenceBox, resources};

/// Node coordinates in the FigCraft 16:9 frame, `art/atlas/atlas-execution.figcraft`
/// (the same frame units and panel place as AC-B's, [`acb`]).
pub(super) mod fig {
    use super::acb;

    /// The header's heading: AC-B's left and top, and the width it may take on its one line,
    /// which ends 12 reference px inside the panel's right edge. AC-B's column ends 24 inside
    /// it, too soon for the longest headings of the ended panel. No frame draws this width:
    /// the owner let those headings run into the margin (#832).
    pub const HEADING: [f32; 3] = [acb::HEADING[0], acb::HEADING[1], 1171.8];
}

/// The instruction that sends the player to the map, where each space's popover holds the button
/// that pays and resolves the Operation there.
pub(super) const MAP_LINE: &str = "Choose a space on the map; its popover pays and resolves.";
/// The same line while an agent's faction decides (#206).
pub(super) const MAP_LINE_READING: &str =
    "The spaces are on the map; click one to see what it would do.";

fn space_name<'a>(view: &'a Observation, id: &'a str) -> &'a str {
    view.spaces
        .iter()
        .find(|s| s.id == id)
        .map_or(id, |s| s.name.as_str())
}

/// A text in frame units: content, left, top, width and size.
#[allow(clippy::too_many_arguments)]
fn words(
    commands: &mut Commands,
    art: &Art,
    content: impl Into<Prose>,
    at: [f32; 4],
    ink: Color,
    bold: bool,
    spacing: f32,
    s: f32,
    o: Vec2,
    z: i32,
) -> Entity {
    let [x, y, w, size] = at;
    let entity = text(
        commands,
        art,
        content,
        rx(x),
        ry(y),
        rs(w),
        rs(size),
        s,
        o,
        z,
    );
    commands.entity(entity).insert(TextColor(ink));
    style(
        commands,
        entity,
        art,
        bold,
        rs(size) * s,
        rs(spacing) * s,
        None,
    );
    entity
}

/// The panel's header: the acting faction's emblem, heading and two subtitle lines.
fn header(
    commands: &mut Commands,
    art: &Art,
    faction: Faction,
    heading: &str,
    subtitle: &str,
    s: f32,
    o: Vec2,
) {
    let [x, y, w, h] = acb::EMBLEM;
    let emblem = picture(
        commands,
        art,
        &emblems::image(faction),
        rect(x, y, w, h),
        s,
        o,
        3,
    );
    commands
        .entity(emblem)
        .insert(Part("execution-heading-emblem".into()));
    let [x, y, w] = fig::HEADING;
    let title = words(
        commands,
        art,
        Prose::named(heading),
        [x, y, w, acb::HEADING_SIZE],
        INK,
        false,
        0.,
        s,
        o,
        5,
    );
    commands
        .entity(title)
        .insert(Part("execution-heading".into()));
    let [x, y, w] = acb::SUBTITLE;
    let sub = words(
        commands,
        art,
        Prose::named(subtitle),
        [x, y, w, acb::SUBTITLE_SIZE],
        QUIET,
        false,
        0.,
        s,
        o,
        5,
    );
    style(
        commands,
        sub,
        art,
        false,
        0.,
        0.,
        Some(rs(acb::SUBTITLE_LINE) * s),
    );
    commands
        .entity(sub)
        .insert(Part("execution-subtitle".into()));
}

/// Whether the operation panel draws the decision panel (AC-B) rather than the ended one.
pub(super) fn decision_panel(view: &Observation) -> bool {
    !view.card_complete()
}

/// The operation panel: AC-B while a faction decides, and the ended panel once the card is
/// complete. `offset` is the right-anchored letterbox offset, so wide windows keep the panel at
/// the right edge.
pub(super) fn panel(
    commands: &mut Commands,
    art: &Art,
    view: &Observation,
    ui: &Interface,
    s: f32,
    o: Vec2,
) {
    let decision = decision_panel(view);
    // The plate grows with the decision panel's rows or the ended panel's lines.
    let [x, y, w, h] = PANEL;
    let growth = if decision {
        choice::panel_growth(view, ui)
    } else {
        ended_growth(view, ui)
    };
    let plate = [x, y, w, h + growth];
    picture(commands, art, "atlas-panel.png", plate, s, o, 2);
    if decision {
        choice::panel(commands, art, view, ui, s, o);
    } else {
        ended(commands, art, view, ui, growth, s, o);
    }
}

fn event_heading(faction: Faction) -> String {
    format!("EVENT FOR {}", faction.name().to_uppercase())
}

/// An ended panel in D · Ruled headings (spec #353, #365): the heading and subtitle,
/// which the interface words, the faction whose action ended (its emblem and the DONE
/// rule's colour), and the column at the steps' place: DONE with what the action
/// committed, then the rule notes.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Ended {
    pub heading: String,
    pub subtitle: String,
    pub faction: Faction,
    pub column: choice::PanelText,
}

impl Ended {
    /// A panel whose DONE list holds `done` and whose rule notes are `notes`, each
    /// `(part name, words)`. The list stands where the steps start.
    fn new(
        heading: impl Into<String>,
        subtitle: impl Into<String>,
        faction: Faction,
        done: impl IntoIterator<Item = (String, ResultItem)>,
        notes: Vec<(String, String)>,
    ) -> Self {
        let mut column = choice::PanelText::uninstructed();
        column.done(done);
        column.notes_in(ENDED_NOTE, notes);
        Self {
            heading: heading.into(),
            subtitle: subtitle.into(),
            faction,
            column,
        }
    }
}

/// An ended panel's rule note, in the decision panel's note type across the rows'
/// width and broken where its drawn line is full. It is running text: every faction
/// name draws as its emblem, as the ended panel's values did before D.
const ENDED_NOTE: Italic = Italic(Column {
    size: acb::NOTE[0],
    width: acb::ROW_W,
    naming: Naming::Emblems,
});

/// A rule note of an ended panel, as `(part name, words)`.
fn note(slug: &str, words: impl Into<String>) -> (String, String) {
    (format!("ended-note:{slug}"), words.into())
}

fn paid_rally_ended(
    view: &Observation,
    rally: &crate::PaidRallyView,
    card: Option<u8>,
    next_card: [crate::CardEndEligibility; 4],
    record: Option<SequenceBox>,
    subtitle: impl Into<String>,
    extra_notes: impl IntoIterator<Item = (String, String)>,
) -> Ended {
    let faction = rally.faction;
    let done = choice::rally_done(view, rally)
        .into_iter()
        .chain(record.map(|record| ("box-record".to_owned(), record.recorded())))
        .chain(super::eligibility::done(card, next_card));
    let mut notes = vec![];
    // A paid space whose Rally moved nothing (OPS-4 resume, item 7).
    for step in &rally.resolutions {
        if let Some(words) = step.paid_note(space_name(view, &step.space), faction) {
            notes.push(note(&format!("rally-none:{}", step.space), words));
        }
    }
    notes.push(note(
        "left",
        format!(
            "{} has {} left.",
            faction.name(),
            resources(view.resources[faction.index()])
        ),
    ));
    notes.extend(extra_notes);
    Ended::new(
        format!(
            "{} · {} finished",
            faction.name(),
            choice::operation_heading(view, faction, "Rally")
        ),
        subtitle,
        faction,
        done,
        notes,
    )
}

/// What `action`, the 1st Eligible's, was, as a record of an earlier action (#359's
/// Exception 1): "26July executed Terror with Kidnap (R 2.3.4)." or "26July executed the
/// shaded Event (R 2.3.4)."
fn earlier_action_words(action: crate::CardAction) -> String {
    let what = action.kind.operation_label().unwrap_or_else(|| {
        let text = match action.kind {
            crate::CardActionKind::Event(Some(crate::EventText::Shaded)) => "shaded ",
            crate::CardActionKind::Event(Some(crate::EventText::Unshaded)) => "unshaded ",
            _ => "",
        };
        format!("the {text}Event")
    });
    format!("{} executed {what} (R 2.3.4).", action.faction.name())
}

/// The subtitle of every panel that ends a card: the card in preview, or
/// that the game has ended with this one.
fn card_complete(view: &Observation) -> String {
    let card = view.current_card;
    match view.preview_card {
        Some(next) => format!(
            "Card {card} complete · Eligibility adjusted (R 2.3.7)\nCard {next} remains the preview"
        ),
        None => format!(
            "Card {card} complete · The game has ended\nNo card is left to play. This build names no winner."
        ),
    }
}

/// The Resources that recording `faction`'s own action moved, as DONE items. Another faction's
/// are a record of an earlier action (#359, Exception 1).
fn recorded_resources(
    view: &Observation,
    faction: Faction,
) -> impl Iterator<Item = (String, ResultItem)> + '_ {
    let own = move |recorded: &&crate::ResourceChange| recorded.faction == faction;
    view.recorded_resources.iter().filter(own).map(|recorded| {
        (
            format!("resources-record:{}", recorded.faction.slug()),
            recorded.item(),
        )
    })
}

/// Why `faction`'s Pass gained nothing, where it did not.
fn pass_at_the_cap(view: &Observation, faction: Faction) -> Option<(String, String)> {
    let mut recorded = view.recorded_resources.iter();
    recorded
        .any(|recorded| recorded.faction == faction && recorded.from == recorded.to)
        .then(|| {
            note(
                "resource-cap",
                format!(
                    "{} is at the 49-Resource cap, so Pass adds 0 Resources (R 1.8).",
                    faction.name()
                ),
            )
        })
}

/// The panel of a card that `last` settled, whichever faction, role and action that is:
/// what the action did, the box it was recorded in and the Eligibility it left, then the 1st
/// Eligible's action before it as a rule note.
fn settled_by(
    view: &Observation,
    last: crate::CardAction,
    results: [crate::CardEndEligibility; 4],
) -> Ended {
    let e = &view.eligibility;
    let card = view.preview_card;
    let faction = last.faction;
    let name = faction.name();
    let first = e.card_actions.iter().find(|action| !action.kind.is_pass());
    let mut notes = vec![];
    notes.extend(pass_at_the_cap(view, faction));
    match first {
        Some(first) if first.faction != faction => {
            notes.push(note("earlier-action", earlier_action_words(*first)));
        }
        Some(_) => {}
        None => {
            let passes = match e.card_actions.len() {
                1 => "one Pass",
                2 => "two Passes",
                3 => "three Passes",
                _ => "four Passes",
            };
            let eligible = view.cards.preview.as_ref().map_or(String::new(), |next| {
                format!("; all four factions are Eligible for {}", next.title)
            });
            notes.push(note(
                "no-event",
                format!(
                    "Card {} settled without an Event after {passes}{eligible}.",
                    view.current_card
                ),
            ));
        }
    }
    let record = e.recorded_box(faction);
    if let Some(rally) = view.paid_rally.as_ref()
        && last.kind.operation() == Some(crate::Operation::Rally)
    {
        let complete = card_complete(view);
        return paid_rally_ended(view, rally, card, results, record, complete, notes);
    }
    let left = || {
        note(
            "left",
            format!(
                "{name} has {} left.",
                resources(view.resources[faction.index()])
            ),
        )
    };
    let (heading, effects) = match (last.kind, last.kind.operation()) {
        (crate::CardActionKind::Event(_), _) => {
            let (effects, said) = event_effects(view);
            notes.splice(0..0, said);
            (format!("{name} · Event complete"), effects)
        }
        (_, Some(crate::Operation::Construct)) => {
            notes.insert(0, left());
            (
                format!("{name} · {}", e.construct_name()),
                choice::construct_done(view),
            )
        }
        (_, Some(_)) => (
            format!(
                "{name} · {} ended",
                last.kind.operation_label().unwrap_or_default()
            ),
            choice::committed_done_for(view, faction),
        ),
        (_, None) => (format!("{name} · passed"), vec![]),
    };
    let standings = view.recorded_standings.iter();
    // The standing that a Pass changed through its Resources, as its ON COMMIT list said.
    let standings = standings
        .filter(|s| last.kind.is_pass() && s.faction == faction)
        .map(|s| (format!("standing-record:{}", s.faction.slug()), s.item()));
    let restriction = e
        .event_restriction
        .filter(|_| matches!(last.kind, crate::CardActionKind::Event(_)))
        .map(|restriction| {
            (
                "restriction-record".to_owned(),
                restriction.item(view.current_card),
            )
        });
    Ended::new(
        heading,
        card_complete(view),
        faction,
        effects
            .into_iter()
            .chain(recorded_resources(view, faction))
            .chain(standings)
            .chain(record.map(|record| ("box-record".to_owned(), record.recorded())))
            .chain(super::eligibility::done(card, results))
            .chain(restriction),
        notes,
    )
}

/// The DONE items `lines`, each a part of its own.
fn named(part: &str, lines: Vec<ResultItem>) -> choice::Results {
    let parts = (1..).map(|n| format!("{part}:{n}"));
    parts.zip(lines).collect()
}

/// What the resolved Event did, as DONE items, and its rule notes.
fn event_effects(view: &Observation) -> (choice::Results, choice::Named) {
    let mut notes = vec![];
    if let Some(manifesto) = &view.manifesto {
        return choice::manifesto_outcomes(view, manifesto);
    }
    if let Some(removal) = view
        .the_twelve
        .as_ref()
        .and_then(|event| event.removal.as_ref())
    {
        if removal.space.is_none() {
            notes.push(note(
                "twelve-none",
                "No Guerrilla was on the map, so the Event removed none (R 5.1.3).",
            ));
        }
        return (named("twelve-record", removal.items(&view.spaces)), notes);
    }
    if let Some(shift) = view.fangio.as_ref().and_then(|event| event.shift.as_ref()) {
        if shift.from == shift.to {
            notes.push(note(
                "fangio-none",
                format!(
                    "{} was already at Active Opposition, so the Event shifted nothing (R 1.6.1, 5.1.3).",
                    space_name(view, &shift.space)
                ),
            ));
        }
        return (named("fangio-record", shift.items(&view.spaces)), notes);
    }
    if let Some(event) = &view.fangio_shaded {
        if event.record.is_empty() {
            notes.push(note(
                "fangio-none",
                "No Casino space could open a closed Casino or take Available Cash (R 5.1.3).",
            ));
        }
        return (named("fangio-record", event.record.clone()), notes);
    }
    let effects = match view.event.as_ref().and_then(crate::EventProgress::outcome) {
        None => vec![],
        Some(crate::EventOutcome::Shaded { flips }) => {
            if flips.is_empty() {
                notes.push(note(
                    "activations",
                    "No Underground 26July Guerrillas remain.",
                ));
            }
            flips
                .iter()
                .enumerate()
                .map(|(i, flip)| {
                    (
                        format!("shaded-activation:{}", i + 1),
                        flip.item(space_name(view, &flip.space)),
                    )
                })
                .collect()
        }
        Some(crate::EventOutcome::Unshaded(rally)) => {
            notes.push(note(
                "free-rally",
                format!(
                    "{}'s free Rally costs 0 Resources and adds no eligibility penalty (R 5.5).",
                    rally.beneficiary.name()
                ),
            ));
            if rally.resolutions.is_empty() {
                notes.push(note(
                    "no-rally",
                    "No qualifying Base spaces. No Rally effect (R 5.1.3).",
                ));
            }
            // A space where the free Rally changed nothing is a rule note (W3).
            for step in &rally.resolutions {
                if let Some(words) =
                    step.free_note(space_name(view, &step.space), rally.beneficiary)
                {
                    notes.push(note(&format!("rally-none:{}", step.space), words));
                }
            }
            choice::free_rally_done(view, rally, "rally")
        }
    };
    (effects, notes)
}

/// The ended panel: what the action committed under DONE, in the rules authority's
/// words (spec #353, #365), in the order it happened: each paid space or step, the
/// Resources the recording moved, the box recorded, then Eligibility for the next card
/// and any Event restriction. Status lines ("N left") and rule sentences follow as rule
/// notes. `None` while a faction still has a decision on the card.
pub(super) fn ending(view: &Observation) -> Option<Ended> {
    let e = &view.eligibility;
    let (&last, results) = (e.card_actions.last()?, e.next_card?);
    Some(settled_by(view, last, results))
}

/// The ended panel as drawn: a DONE list too long for the panel to end above the seat cards
/// shows one page (#822).
pub(super) fn ended_shown(view: &Observation, ui: &Interface) -> Option<Ended> {
    let mut ended = ending(view)?;
    let lowest = choice::lowest_last(beneath_ended(view, ui), super::pages::SEAT_CARDS);
    ended.column = ended.column.paged(lowest, ui.choice.done);
    Some(ended)
}

/// The authored top and bottom of what stands beneath the ended panel's lines, in reference px:
/// the card's advance or the inert strip.
fn beneath_ended(view: &Observation, ui: &Interface) -> (f32, f32) {
    if super::seat_cards::strip(view, ui).is_some() {
        (
            super::seat_cards::strip_top(),
            super::seat_cards::strip_bottom(),
        )
    } else {
        let [_, top, _, height] = acb::COMMIT;
        (ry(top), ry(top + height))
    }
}

/// How far the ended panel grows below its authored foot, in reference px, so that a long
/// list stays above what is drawn beneath it, the card's advance or the inert strip, as the
/// decision panel's rows do ([`choice::panel_growth`]; the owner's choice for #813,
/// 2026-12-27). A panel whose lines fit does not grow.
fn ended_growth(view: &Observation, ui: &Interface) -> f32 {
    let Some(last) = ended_shown(view, ui).and_then(|ended| ended.column.bottom) else {
        return 0.;
    };
    choice::growth_past(last, beneath_ended(view, ui).0)
}

/// Where the ended panel ends, in reference px from the window's top, or None where the
/// decision panel stands.
#[cfg(test)]
pub(super) fn ended_bottom(view: &Observation, ui: &Interface) -> Option<f32> {
    ended_shown(view, ui)?;
    let [_, top, _, height] = super::PANEL;
    Some((top + height).max(beneath_ended(view, ui).1) + ended_growth(view, ui))
}

/// The ended panel: the header, then the column of D's lists, the seat strip and the
/// card's advance, which stand lower by `growth` ([`ended_growth`]).
fn ended(
    commands: &mut Commands,
    art: &Art,
    view: &Observation,
    ui: &Interface,
    growth: f32,
    s: f32,
    o: Vec2,
) {
    let Some(ended) = ended_shown(view, ui) else {
        return;
    };
    header(
        commands,
        art,
        ended.faction,
        &ended.heading,
        &ended.subtitle,
        s,
        o,
    );
    // The rule notes in grey italic, as the decision panel draws them, each broken
    // where its drawn line is full, so Bevy decides no break.
    let [size, height] = acb::NOTE;
    for line in &ended.column.lines {
        let place = [rx(acb::ROW_X), ry(line.top), rs(acb::ROW_W), rs(size)];
        let words = styled(
            commands,
            art,
            // Running text: every faction name is its emblem, as the ended panel
            // drew its values before D (`ENDED_NOTE`).
            line.words.clone(),
            &art.italic,
            QUIET,
            place,
            s,
            o,
            5,
        );
        commands.entity(words).insert((
            TextColor(QUIET),
            line.kind,
            TextLayout::no_wrap(),
            Part(line.name.clone()),
        ));
        style(commands, words, art, false, 0., 0., Some(rs(height) * s));
    }
    for list in &ended.column.lists {
        choice::draw_list(commands, art, list, ended.faction, s, o);
    }
    if let Some(strip) = super::seat_cards::strip(view, ui) {
        super::seat_cards::panel_strip(commands, art, strip, None, growth, s, o);
    }
    if let Some(advance) = view
        .choices
        .iter()
        .find(|choice| choice.action() == "advance-card")
    {
        choice::primary(
            commands,
            art,
            Control {
                name: advance.id.clone(),
                choice: true,
                action: Action::Decision(advance.owner, view.revision),
            },
            &advance.label,
            true,
            "advance-card",
            growth * acb::SCALE,
            s,
            o,
        );
    } else if view.ended {
        // In the advance's place, as the panel of a decision this build stops at says so.
        choice::primary(
            commands,
            art,
            Control {
                name: "choice-commit".into(),
                choice: false,
                action: Action::Unsupported(
                    "No card is left to play. This build names no winner.".into(),
                ),
            },
            "The game has ended",
            false,
            "choice-commit",
            growth * acb::SCALE,
            s,
            o,
        );
    }
}

/// A previewed choice's entries in D · Ruled headings (spec #353): the commit's ON
/// COMMIT list ([`OnCommit`]), then the rule notes under their labels:
/// the Kidnap stakes' context, the next decision, what becomes unavailable and the
/// authority's notes. Notes that cite a rule's procedure become the tag's rules line.
/// The card 17 Event briefings use it too (`briefing.rs`).
pub(super) fn previewed(
    view: &Observation,
    choice: &Choice,
    preview: &Preview,
) -> (Vec<Entry>, Vec<String>) {
    let mut entries: Vec<Entry> = briefing::on_commit(OnCommit::of(choice))
        .into_iter()
        .collect();
    let mut rules = vec![];
    if let Some(stakes) = &preview.kidnap {
        entries.push(entry(
            "TARGET",
            format!(
                "{} in {}, which has {}",
                stakes.target.name(),
                space_name(view, &stakes.space),
                resources(stakes.target_resources)
            ),
        ));
        // Opening commits nothing: what Kidnap could take is its context. Committing it lists
        // that among its own items.
        if preview.on_commit.is_empty() {
            entries.push(if stakes.ransom() {
                entry("CASH RANSOM", stakes.result_item().text)
            } else {
                let least = stakes.minimum;
                entry(
                    "POSSIBLE PROCEEDS",
                    format!("{} · guaranteed minimum {least}", stakes.range()),
                )
            });
        }
    }
    if let Some(next) = &preview.next {
        entries.push(entry(
            "NEXT",
            format!(
                "{}, {}, may: {}",
                next.faction.name(),
                next.role,
                next.options.join(" · ")
            ),
        ));
    }
    // Kidnap's notes already say what committing it makes unavailable.
    if preview.kidnap.is_none() && !preview.unavailable.is_empty() {
        entries.push(entry(
            "THEN UNAVAILABLE",
            preview
                .unavailable
                .iter()
                .map(|u| u.label.as_str())
                .collect::<Vec<_>>()
                .join(" · "),
        ));
    }
    // Each note is placed by the kind the authority gave it (#508).
    for note in &preview.notes {
        let label = match note.kind {
            NoteKind::Rule | NoteKind::Procedure | NoteKind::CarriedCash => {
                rules.push(note.text.clone());
                continue;
            }
            NoteKind::NoEvent => "NO EVENT",
            NoteKind::Event => {
                let faction = preview
                    .next
                    .as_ref()
                    .map(|n| n.faction)
                    .or(view.eligibility.second)
                    .expect("card 17 has a 2nd Eligible faction");
                entries.push(entry(event_heading(faction), note.text.clone()));
                continue;
            }
            NoteKind::OwesTerror => "OWES SANTIAGO'S TERROR",
        };
        entries.push(entry(label, note.text.clone()));
    }
    (entries, rules)
}

#[cfg(test)]
mod tests {
    use super::super::lettering::{Face, line_width};
    use super::super::results::LineKind;
    use super::*;

    #[test]
    fn card_17_attack_after_event_owns_the_ended_panel() {
        let mut game = Game::opening();
        for action in [
            "event:shaded",
            "resolve-shaded",
            "directorio:attack",
            "attack:havana",
            "attack:ambush",
            "attack:remove:government:police",
            "attack:remove:government:troops",
            "attack:finish",
        ] {
            game.apply(action).unwrap();
        }
        let view = game.observe();
        let ended = ending(&view).expect("Attack settled card 17");
        assert_eq!(ended.heading, "Directorio · Attack with Ambush ended");
        assert_eq!(ended.faction, Faction::Directorio);
        assert!(ended.subtitle.contains("Eligibility adjusted"));
        let (done, notes) = read(&ended);
        // What it did in each space, then the box it took.
        assert_eq!(
            done[..2],
            [
                (
                    "attack-done:havana",
                    "Havana · paid 1 · Ambush · 1 Activated · removed 1 Government Police cube \
                     and 1 Government Troop · placed 1 Guerrilla"
                ),
                (
                    "box-record",
                    "Took the Operation after the Event box (R 2.3.4)"
                ),
            ]
            .map(|(id, text)| (id.to_owned(), text.to_owned()))
        );
        assert_eq!(done.len(), 6);
        assert!(done.iter().any(|(id, text)| {
            id == "eligibility-record:directorio"
                && text == "Directorio · Ineligible for card 18 · executed Attack"
        }));
        assert!(notes.iter().any(|(id, text)| {
            id == "ended-note:earlier-action" && text.contains("26July executed the shaded Event")
        }));
    }

    /// A drawn line's part name and words.
    type Named = (String, String);

    /// An ended panel's DONE items and rule notes, each `(part, words)`. Checks the
    /// kinds and the order: one DONE list where the steps start, its items all done
    /// results, then the rule notes below it (spec #353, #365).
    fn read(ended: &Ended) -> (Vec<Named>, Vec<Named>) {
        let [list] = ended.column.lists.as_slice() else {
            panic!("one DONE list: {:?}", ended.column);
        };
        assert_eq!(list.kind, LineKind::DoneResult);
        assert_eq!(list.top, acb::ASSAULT_MAP_LINE[0]);
        assert!(
            ended
                .column
                .lines
                .iter()
                .all(|l| l.kind == LineKind::RuleNote)
        );
        if let (Some(item), Some(note)) = (list.items.last(), ended.column.lines.first()) {
            let bottom = item.top + acb::ASSAULT_RECORD[1] * item.drawn.rows() as f32;
            assert_eq!(note.top, bottom + acb::NOTE_GAP);
        }
        let done = list.said_items().into_iter();
        let done = done.map(|(name, _, said)| (name, said)).collect();
        let notes = ended
            .column
            .lines
            .iter()
            .map(|l| (l.name.clone(), l.words.replace('\n', " ")))
            .collect();
        (done, notes)
    }

    fn pairs(expected: &[(&str, &str)]) -> Vec<(String, String)> {
        expected
            .iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect()
    }

    fn names(notes: &[(String, String)]) -> Vec<&str> {
        notes.iter().map(|(name, _)| name.as_str()).collect()
    }

    /// The played route to card 20 (#349's Havana tie), its first `n` decisions.
    fn played(n: usize) -> Game {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in &crate::game::the_twelve::HAVANA_TIE_ACTIONS[..n] {
            game.apply(action).unwrap();
        }
        game
    }

    /// #365 on card 17's played ended panels: the Event's effects, then the four
    /// Eligibility adjustments for card 18 (R 2.3.7) and, after the shaded text, its
    /// restriction (R 5.1), all DONE in Directorio's list.
    #[test]
    fn card_17_s_ended_panel_lists_the_event_eligibility_and_restriction() {
        // The shaded text, "All 26July Guerrillas Active." (`CARD_17_SHADED`), flips
        // every Underground 26July Guerrilla the position holds before it resolves, in
        // map order: read from the position, not from the preview (the final review's
        // G3).
        assert!(crate::CARD_17_SHADED.starts_with("All 26July Guerrillas Active."));
        let before = played(6).observe();
        let mut expected: Vec<(String, String)> = before
            .spaces
            .iter()
            .filter_map(|space| {
                let n: u8 = space
                    .pieces
                    .iter()
                    .filter(|p| {
                        p.faction == Faction::M26
                            && p.kind == crate::Kind::Guerrilla
                            && p.state == crate::State::Underground
                    })
                    .map(|p| p.count)
                    .sum();
                let s = if n == 1 { "" } else { "s" };
                (n > 0).then(|| {
                    format!(
                        "{}: {n} 26July Guerrilla{s} Underground → Active",
                        space.name
                    )
                })
            })
            .enumerate()
            .map(|(i, item)| (format!("shaded-activation:{}", i + 1), item))
            .collect();
        assert!(!expected.is_empty());
        let eligibility = pairs(&[
            (
                "eligibility-record:government",
                "Government · Eligible for card 18 · took no Operation or Event",
            ),
            (
                "eligibility-record:26july",
                "26July · Ineligible for card 18 · executed Terror",
            ),
            (
                "eligibility-record:directorio",
                "Directorio · Ineligible for card 18 · executed the Event",
            ),
            (
                "eligibility-record:syndicate",
                "Syndicate · Eligible for card 18 · took no Operation or Event",
            ),
        ]);
        // The board's one box for the 2nd Eligible after an Operation with a Special Activity.
        let taken = pairs(&[(
            "box-record",
            "Took the Limited Operation or Event box (R 2.3.4)",
        )]);
        let earlier = pairs(&[(
            "ended-note:earlier-action",
            "26July executed Terror with Kidnap (R 2.3.4).",
        )]);
        let ended_with = [taken, eligibility].concat();
        expected.extend(ended_with.clone());
        expected.extend(pairs(&[(
            "restriction-record",
            "Card 17, Alberto Bayo, keeps 26July Ineligible through card 18, Pact of Caracas",
        )]));
        let ended = ending(&played(7).observe()).unwrap();
        assert_eq!(ended.heading, "Directorio · Event complete");
        assert_eq!(ended.faction, Faction::Directorio);
        assert_eq!(
            ended.subtitle,
            "Card 17 complete · Eligibility adjusted (R 2.3.7)\nCard 18 remains the preview"
        );
        let (done, notes) = read(&ended);
        assert_eq!(done, expected);
        assert_eq!(notes, earlier);

        // The unshaded free Rally for 26July, placing none in Sierra Maestra: nothing
        // changed there, so the step is a rule note, not DONE (the final review's W3),
        // as are its cost and penalty (R 5.5); no restriction.
        let mut game = crate::terror_chosen(Game::opening_with_seed(5));
        for action in [
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "event:unshaded",
            "rally:beneficiary:26july",
            "rally:sierra-maestra:place:0",
        ] {
            game.apply(action).unwrap();
        }
        let (done, notes) = read(&ending(&game.observe()).unwrap());
        assert_eq!(done, ended_with);
        assert_eq!(
            notes,
            pairs(&[
                (
                    "ended-note:free-rally",
                    "26July's free Rally costs 0 Resources and adds no eligibility penalty (R 5.5)."
                ),
                (
                    "ended-note:rally-none:sierra-maestra",
                    "Sierra Maestra: 26July chose to place 0 Guerrillas, so no piece moved."
                ),
                (&earlier[0].0, &earlier[0].1),
            ])
        );

        // Placing 4 there changes the map: a DONE item in Directorio's list, since the
        // Event is Directorio's action, naming whose Guerrillas they are, which Rally
        // places Underground (R 3.3.1; the final review's W2).
        let mut game = crate::terror_chosen(Game::opening_with_seed(5));
        for action in [
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "event:unshaded",
            "rally:beneficiary:26july",
            "rally:sierra-maestra:place:4",
        ] {
            game.apply(action).unwrap();
        }
        let ended = ending(&game.observe()).unwrap();
        assert_eq!(ended.faction, Faction::Directorio);
        let (done, _) = read(&ended);
        assert_eq!(
            done[0],
            (
                "rally-record:sierra-maestra".to_owned(),
                "Sierra Maestra · placed 4 Underground 26July Guerrillas".to_owned()
            )
        );
    }

    /// #365 on card 18's played ended panel after Syndicate's Pass: +1 Resource
    /// (R 1.8, 2.3.3), the Pass box, and card 19's Eligibility (R 2.3.7), the same
    /// items the Pass listed ON COMMIT.
    #[test]
    fn syndicate_s_pass_ended_panel_lists_what_the_pass_did() {
        let before = played(9).observe();
        let syndicate = before.resources[Faction::Syndicate.index()];
        let ended = ending(&played(10).observe()).unwrap();
        assert_eq!(ended.heading, "Syndicate · passed");
        assert_eq!(ended.faction, Faction::Syndicate);
        let (done, notes) = read(&ended);
        assert_eq!(
            done,
            pairs(&[
                (
                    "resources-record:syndicate",
                    &format!("Syndicate Resources {syndicate} → {}", syndicate + 1),
                ),
                // Its margin is the lesser of open Casinos − 7 and Resources − 30 (R 7.2):
                // 3 open Casinos give −4, so the Resource term binds, −15 → −14 (W4).
                (
                    "standing-record:syndicate",
                    "Syndicate 3 → 3 (margin -15 → -14)"
                ),
                ("box-record", "Recorded Pass (R 2.3.3)"),
                (
                    "eligibility-record:government",
                    "Government · Eligible for card 19 · Passed"
                ),
                (
                    "eligibility-record:26july",
                    "26July · Eligible for card 19 · took no Operation or Event"
                ),
                (
                    "eligibility-record:directorio",
                    "Directorio · Eligible for card 19 · took no Operation or Event"
                ),
                (
                    "eligibility-record:syndicate",
                    "Syndicate · Eligible for card 19 · Passed"
                ),
            ])
        );
        assert_eq!(names(&notes), ["ended-note:no-event"]);
    }

    /// #365 on card 19's played ended panel: Directorio's paid Rally space, then card
    /// 20's Eligibility (R 2.3.7; the Manifesto keeps 26July Eligible) under DONE; the
    /// Resources left and 26July's earlier Event (#359's Exception 1) are rule notes.
    #[test]
    fn card_19_s_ended_panel_lists_the_rally_and_card_20_s_eligibility() {
        let view = played(19).observe();
        let ended = ending(&view).unwrap();
        assert_eq!(ended.heading, "Directorio · Rally finished");
        let (done, notes) = read(&ended);
        assert_eq!(
            done,
            pairs(&[
                (
                    "rally-record:camaguey-province",
                    "Camagüey Province · paid 1 Resource · placed 2 Underground Guerrillas"
                ),
                (
                    "box-record",
                    "Took the Operation after the Event box (R 2.3.4)"
                ),
                (
                    "eligibility-record:government",
                    "Government · Eligible for card 20 · took no Operation or Event"
                ),
                (
                    "eligibility-record:26july",
                    "26July · Eligible for card 20 · the Manifesto keeps its executor Eligible"
                ),
                (
                    "eligibility-record:directorio",
                    "Directorio · Ineligible for card 20 · executed Rally"
                ),
                (
                    "eligibility-record:syndicate",
                    "Syndicate · Eligible for card 20 · took no Operation or Event"
                ),
            ])
        );
        let left = resources(view.resources[Faction::Directorio.index()]);
        assert_eq!(
            notes[0],
            (
                "ended-note:left".to_owned(),
                format!("Directorio has {left} left.")
            )
        );
        assert_eq!(
            names(&notes),
            ["ended-note:left", "ended-note:earlier-action"]
        );
        assert_eq!(notes[1].1, "26July executed the Event (R 2.3.4).");
    }

    /// #365 on card 20's played ended panel (#349's position): each paid space and
    /// Profit's placement as the decision panel listed them, then the box recorded and
    /// card 21's Eligibility under DONE.
    #[test]
    fn card_20_s_ended_panel_lists_construct_the_box_and_eligibility() {
        for (route, profit) in [
            (
                &["syndicate:construct", "construct:las-villas:place"][..],
                false,
            ),
            (
                &[
                    "syndicate:construct",
                    "construct:las-villas:place",
                    "profit",
                    "profit:place:havana:syndicate:underground",
                    "profit:commit",
                ][..],
                true,
            ),
        ] {
            let mut game = played(crate::game::the_twelve::HAVANA_TIE_ACTIONS.len());
            for action in [
                "event:shaded",
                "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
            ]
            .iter()
            .chain(route)
            {
                game.apply(action).unwrap();
            }
            let paid: Vec<(String, String)> = choice::construct_done(&game.observe())
                .into_iter()
                .map(|(part, item)| (part, item.text))
                .collect();
            assert_eq!(paid.len(), if profit { 2 } else { 1 });
            assert_eq!(paid[0].0, "construct-record:las-villas");
            game.apply("end-construct").unwrap();
            let view = game.observe();
            let ended = ending(&view).unwrap();
            assert_eq!(ended.faction, Faction::Syndicate);
            assert!(
                ended.subtitle.starts_with("Card 20 complete"),
                "{}",
                ended.subtitle
            );
            let (done, notes) = read(&ended);
            assert_eq!(done[..paid.len()], paid[..]);
            assert_eq!(
                done[paid.len()],
                (
                    "box-record".to_owned(),
                    "Took the Operation after the Event box (R 2.3.4)".to_owned()
                )
            );
            let eligibility: Vec<&str> = done[paid.len() + 1..]
                .iter()
                .map(|(name, _)| name.as_str())
                .collect();
            assert_eq!(
                eligibility,
                [
                    "eligibility-record:government",
                    "eligibility-record:26july",
                    "eligibility-record:directorio",
                    "eligibility-record:syndicate"
                ]
            );
            assert_eq!(
                done.last().unwrap().1,
                "Syndicate · Ineligible for card 21 · executed Construct"
            );
            let left = resources(view.resources[Faction::Syndicate.index()]);
            assert_eq!(
                notes,
                pairs(&[
                    ("ended-note:left", &format!("Syndicate has {left} left.")),
                    (
                        "ended-note:earlier-action",
                        "26July executed the shaded Event (R 2.3.4)."
                    ),
                ])
            );
        }
    }

    /// Card 17 settled by a Limited Rally names it: Directorio's one paid space after
    /// 26July's Terror heads "Directorio · Limited Rally finished" (R 2.3.4–5; repair C
    /// of #521), as a Limited Construct's ended panel does.
    #[test]
    fn a_settling_card_17_limited_rally_is_named_limited() {
        let mut game = Game::opening();
        for action in [
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:oriente:opposition",
            "terror:finish",
            "directorio:limited-operation",
            "paid-rally:camaguey-province:place:1",
            "paid-rally:finish",
        ] {
            game.apply(action)
                .unwrap_or_else(|e| panic!("{action}: {e}"));
        }
        let ended = ending(&game.observe()).expect("card 17 settled");
        assert_eq!(ended.heading, "Directorio · Limited Rally finished");
        assert_eq!(ended.faction, Faction::Directorio);
    }

    /// Syndicate acts last on card 17, so its Rally settles the card in each role (#556):
    /// the ended panel lists its spaces, the Profit it committed and the box recorded,
    /// and recalls an earlier action only where there was one.
    #[test]
    fn syndicate_s_rally_settles_card_17_with_its_spaces_and_profit() {
        const PASSES: [&str; 3] = ["pass", "directorio:pass", "government:pass"];
        const EVENT: [&str; 4] = [
            "event:shaded",
            "resolve-shaded",
            "directorio:pass",
            "government:pass",
        ];
        const OPERATION: [&str; 8] = [
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:oriente:opposition",
            "terror:finish",
            "directorio:pass",
            "government:pass",
        ];
        const PROFIT: [&str; 4] = [
            "paid-rally:la-habana:place:1",
            "profit",
            "profit:place:la-habana:syndicate:underground",
            "profit:commit",
        ];
        for (lead, open, steps, heading, done, notes) in [
            (
                &PASSES[..],
                "syndicate:rally",
                &PROFIT[..],
                "Syndicate · Rally finished",
                &["rally-record:la-habana", "profit-record", "box-record"][..],
                &["ended-note:left"][..],
            ),
            (
                &EVENT[..],
                "syndicate:rally",
                &PROFIT[..1],
                "Syndicate · Rally finished",
                &["rally-record:la-habana", "box-record"][..],
                &["ended-note:left", "ended-note:earlier-action"][..],
            ),
            (
                &OPERATION[..],
                "syndicate:limited-rally",
                &PROFIT[..1],
                "Syndicate · Limited Rally finished",
                &["rally-record:la-habana", "box-record"][..],
                &["ended-note:left", "ended-note:earlier-action"][..],
            ),
        ] {
            let mut game = Game::opening();
            for action in lead
                .iter()
                .chain([&open])
                .chain(steps)
                .chain([&"paid-rally:finish"])
            {
                game.apply(action)
                    .unwrap_or_else(|e| panic!("{action}: {e}"));
            }
            let ended = ending(&game.observe()).expect("card 17 settled");
            assert_eq!(ended.heading, heading);
            assert_eq!(ended.faction, Faction::Syndicate);
            let parts: Vec<&str> = ended.column.lists[0]
                .items
                .iter()
                .map(|item| item.name.as_str())
                .collect();
            assert_eq!(&parts[..done.len()], done, "{heading}");
            let drawn: Vec<&str> = ended
                .column
                .lines
                .iter()
                .map(|line| line.name.as_str())
                .collect();
            assert_eq!(drawn, notes, "{heading}");
        }
    }

    /// #656: the ended panel after a settling card-17 Government Operation lists every DONE
    /// item its open panel listed just before Finish, under the same parts and words: the
    /// Operation's steps in the order they committed, with its Special Activity where
    /// it committed among them (R 4.1: "immediately before, during, or immediately after"),
    /// then the box recorded and the Eligibility.
    #[test]
    fn a_settling_government_operation_lists_its_steps_and_special_activity() {
        const EVENT: [&str; 3] = ["event:shaded", "resolve-shaded", "directorio:pass"];
        // 26July's Terror records Operation Only, so Government's Operation is Limited.
        const LIMITED: [&str; 7] = [
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:oriente:opposition",
            "terror:finish",
            "directorio:pass",
        ];
        const SA: [&str; 3] = ["transport-done", "air-strike-done", "reprisal-done"];
        let open_done = |view: &Observation| -> Vec<Named> {
            let text = choice::panel_lines(view);
            text.lists
                .iter()
                .filter(|list| list.kind == LineKind::DoneResult)
                .flat_map(choice::PanelList::said_items)
                .map(|(name, _, said)| (name, said))
                .collect()
        };
        // Each route after the shaded Event, its Finish, and the index the Special
        // Activity takes among the Operation's DONE items, if one is used.
        let routes: [(&str, &[&str], &str, Option<usize>); 14] = [
            (
                "Train with Transport between its paid spaces",
                &[
                    "government:train",
                    "train:select:havana",
                    "train:place:troops:add",
                    "train:place:troops:add",
                    "train:place:confirm",
                    "transport",
                    "transport:origin:havana",
                    "transport:move:camaguey-province:3",
                    "train:select:camaguey-province",
                    "train:followup:base",
                    "train:base:space:camaguey-province",
                    "train:base:mix:2t",
                ],
                "train:finish",
                Some(1),
            ),
            (
                "Train alone",
                &[
                    "government:train",
                    "train:select:havana",
                    "train:place:troops:add",
                    "train:place:troops:add",
                    "train:place:confirm",
                ],
                "train:finish",
                None,
            ),
            (
                "Garrison with Air Strike before its moves",
                &[
                    "government:garrison",
                    "air-strike",
                    "air-strike:strike:oriente:26july:guerrilla",
                    "garrison:commit-moves",
                ],
                "garrison:finish",
                Some(0),
            ),
            (
                "Garrison with Transport after its moves",
                &[
                    "government:garrison",
                    "garrison:commit-moves",
                    "transport",
                    "transport:origin:havana",
                    "transport:move:sierra-maestra:2",
                ],
                "garrison:finish",
                Some(usize::MAX),
            ),
            (
                "Garrison with Reprisal before its moves",
                &[
                    "government:garrison",
                    "reprisal",
                    "reprisal:space:santiago",
                    "reprisal:move:sierra-maestra:26july:active",
                    "garrison:commit-moves",
                ],
                "garrison:finish",
                Some(0),
            ),
            (
                "Sweep with Reprisal after it pays",
                &[
                    "government:sweep",
                    "sweep:dest:add:santiago",
                    "sweep:commit",
                    "reprisal",
                    "reprisal:here:las-villas",
                ],
                "sweep:finish",
                Some(usize::MAX),
            ),
            (
                "Garrison alone",
                &["government:garrison", "garrison:commit-moves"],
                "garrison:finish",
                None,
            ),
            (
                "Sweep with Air Strike before it pays",
                &[
                    "government:sweep",
                    "air-strike",
                    "air-strike:strike:oriente:26july:guerrilla",
                    "sweep:dest:add:santiago",
                    "sweep:commit",
                ],
                "sweep:finish",
                Some(0),
            ),
            (
                "Sweep with Transport after it pays",
                &[
                    "government:sweep",
                    "sweep:dest:add:santiago",
                    "sweep:commit",
                    "transport",
                    "transport:origin:havana",
                    "transport:move:oriente:3",
                ],
                "sweep:finish",
                Some(usize::MAX),
            ),
            (
                "Sweep with Transport after its Havana Activation",
                &[
                    "government:sweep",
                    "sweep:dest:add:havana",
                    "sweep:dest:add:oriente",
                    "sweep:commit",
                    "sweep:activate:havana:directorio=2",
                    "transport",
                    "transport:origin:havana",
                    "transport:move:oriente:3",
                ],
                "sweep:finish",
                Some(2),
            ),
            (
                "Sweep alone",
                &[
                    "government:sweep",
                    "sweep:dest:add:santiago",
                    "sweep:commit",
                ],
                "sweep:finish",
                None,
            ),
            (
                "Assault with Air Strike after its first space",
                &[
                    "government:assault",
                    "assault:santiago:26july",
                    "air-strike",
                    "air-strike:strike:oriente:26july:guerrilla",
                ],
                "end-assault",
                Some(1),
            ),
            (
                "Assault with Reprisal after its first space",
                &[
                    "government:assault",
                    "assault:santiago:26july",
                    "reprisal",
                    "reprisal:here:las-villas",
                ],
                "end-assault",
                Some(1),
            ),
            (
                "Assault with Transport before its first space",
                &[
                    "government:assault",
                    "transport",
                    "transport:origin:havana",
                    "transport:move:sierra-maestra:2",
                    "assault:sierra-maestra:26july",
                ],
                "end-assault",
                Some(0),
            ),
        ];
        // Limited Train, Garrison and Sweep take no Special Activity (R 2.3.5).
        let limited: [(&str, &[&str], &str); 3] = [
            (
                "Limited Train",
                &[
                    "government:train",
                    "train:select:havana",
                    "train:place:troops:add",
                    "train:place:troops:add",
                    "train:place:confirm",
                ],
                "train:finish",
            ),
            (
                "Limited Garrison",
                &["government:garrison", "garrison:commit-moves"],
                "garrison:finish",
            ),
            (
                "Limited Sweep",
                &[
                    "government:sweep",
                    "sweep:dest:add:santiago",
                    "sweep:commit",
                    "sweep:activate:santiago:m26=2",
                ],
                "sweep:finish",
            ),
        ];
        let routes = routes
            .into_iter()
            .map(|(route, actions, finish, at)| (route, &EVENT[..], actions, finish, at))
            .chain(
                limited
                    .into_iter()
                    .map(|(route, actions, finish)| (route, &LIMITED[..], actions, finish, None)),
            );
        for (route, prefix, actions, finish, activity_at) in routes {
            let mut game = Game::opening();
            for action in prefix.iter().chain(actions) {
                let view = game.observe();
                game.submit(
                    view.owner,
                    view.revision,
                    &format!("{}:{action}", view.revision),
                )
                .unwrap_or_else(|e| {
                    let offered: Vec<&str> = view.choices.iter().map(|c| c.action()).collect();
                    panic!("{route}: {action}: {e}; offered {offered:?}")
                });
            }
            let view = game.observe();
            let open = open_done(&view);
            let briefed: Vec<String> = super::super::briefing::content(&view, finish)
                .unwrap_or_else(|| panic!("{route}: {finish} has a briefing"))
                .entries
                .iter()
                .filter(|entry| entry.kind == LineKind::DoneResult)
                .flat_map(|entry| entry.items.iter().map(|item| item.text.clone()))
                .collect();
            game.submit(
                view.owner,
                view.revision,
                &format!("{}:{finish}", view.revision),
            )
            .unwrap_or_else(|e| panic!("{route}: {finish}: {e}"));
            let view = game.observe();
            let ended = ending(&view).unwrap_or_else(|| panic!("{route}: card 17 settled"));
            assert_eq!(ended.faction, Faction::Government, "{route}");
            let (done, _) = read(&ended);
            let box_at = done
                .iter()
                .position(|(part, _)| part == "box-record")
                .unwrap_or_else(|| panic!("{route}: {done:?}"));
            let listed = &done[..box_at];
            // The open panel, its Finish briefing and the ended panel list the Special Activity
            // where it committed.
            let found = open
                .iter()
                .position(|(part, _)| SA.contains(&part.as_str()));
            let activities = open.iter().filter(|(part, _)| SA.contains(&part.as_str()));
            assert_eq!(
                activities.count(),
                usize::from(activity_at.is_some()),
                "{route}"
            );
            let expected = activity_at.map(|at: usize| at.min(open.len() - 1));
            assert_eq!(found, expected, "{route}: {open:?}");
            assert!(
                open.len() > usize::from(found.is_some()),
                "{route}: no step"
            );
            assert_eq!(listed, open, "{route}");
            let said = open.iter().map(|(_, said)| said.clone());
            assert_eq!(briefed, said.collect::<Vec<_>>(), "{route}");
            // The record lasts until card 18 starts, which describes nothing of card 17's
            // Operations (#545).
            assert!(view.finished_operation.is_some(), "{route}");
            game.submit(
                view.owner,
                view.revision,
                &format!("{}:advance-card", view.revision),
            )
            .unwrap_or_else(|e| panic!("{route}: advance-card: {e}"));
            let view = game.observe();
            assert_eq!(view.current_card, 18, "{route}");
            assert_eq!(view.finished_operation, None, "{route}");
            assert!(view.committed_steps.is_empty(), "{route}");
            // Neither card 18's ended panel nor its decision panel lists any of them.
            let drawn: Vec<String> = ending(&view)
                .map(|ended| ended.column.lists)
                .into_iter()
                .chain([choice::panel_lines(&view).lists])
                .flatten()
                .flat_map(|list| list.items)
                .map(|item| item.name)
                .collect();
            for (part, _) in listed {
                assert!(!drawn.contains(part), "{route}: card 18 lists {part}");
            }
        }
    }

    /// Transport brings Troops to Oriente after Havana has Activated. That opens a
    /// second Activation (R 4.1). Government alone is Eligible, so Finish settles the card.
    #[test]
    fn transport_between_sweep_activations_stays_there_through_finish() {
        let mut start = crate::Start::prepared(5);
        start.eligible = [true, false, false, false];
        let mut game = submitted(
            start.game().unwrap(),
            &[
                "government:sweep",
                "sweep:dest:add:havana",
                "sweep:dest:add:oriente",
                "sweep:commit",
                "sweep:activate:havana:directorio=2",
                "transport",
                "transport:origin:havana",
                "transport:move:oriente:3",
                "sweep:activate:oriente:m26=1",
            ],
        );
        let expected = pairs(&[
            (
                "sweep-paid",
                "Paid 4 Resources (Havana, Oriente) · moved 0 Troops",
            ),
            (
                "sweep-activate:havana",
                "Havana · Activated 2 Directorio Guerrillas",
            ),
            ("transport-done", "Transport · Havana → Oriente · 3 Troops"),
            (
                "sweep-activate:oriente",
                "Oriente · Activated 1 26July Guerrilla",
            ),
        ]);
        let view = game.observe();
        let panel = choice::panel_lines(&view);
        let open = panel
            .lists
            .iter()
            .find(|list| list.kind == LineKind::DoneResult)
            .unwrap();
        let listed: Vec<_> = open
            .said_items()
            .into_iter()
            .map(|(id, _, text)| (id, text))
            .collect();
        assert_eq!(listed, expected);
        let briefing = super::super::briefing::content(&view, "sweep:finish").unwrap();
        let done = briefing
            .entries
            .iter()
            .find(|entry| entry.kind == LineKind::DoneResult)
            .unwrap();
        assert_eq!(done.items, open.results);
        game.apply("sweep:finish").unwrap();
        assert_eq!(ended_steps(&game), expected);
        let ended = ending(&game.observe()).unwrap();
        assert_eq!(
            &ended.column.lists[0].results[..expected.len()],
            open.results
        );
    }

    #[test]
    fn cash_from_a_train_base_stays_with_the_exchange_before_transport() {
        let mut start = crate::Start::prepared(5);
        start.eligible = [true, false, false, false];
        let santiago = start
            .spaces
            .iter_mut()
            .find(|space| space.id == "santiago")
            .unwrap();
        santiago.cash.push(crate::CashHolder {
            faction: Faction::Government,
            kind: crate::Kind::Police,
            state: crate::State::Ordinary,
            cash: 1,
        });
        let game = submitted(
            start.game().unwrap(),
            &[
                "government:train",
                "train:select:santiago",
                "train:place:confirm",
                "train:followup:base",
                "train:base:space:santiago",
                "train:base:mix:1t1p:h:p1",
                "train:base:cash:0:available",
                "train:base:commit",
                "transport",
                "transport:origin:havana",
                "transport:move:oriente:1",
                "train:finish",
            ],
        );
        assert_eq!(
            names(&ended_steps(&game)),
            [
                "train-done:santiago",
                "train-base-done",
                "train-base-cash:1",
                "transport-done",
            ]
        );
    }

    /// The standard set-up with `card` up and one more card in the deck.
    fn dealt(card: u8) -> crate::Start {
        crate::Start {
            current_card: card,
            draw_deck: vec![45],
            ..crate::Start::standard(1)
        }
    }

    /// What the settled card's ended panel lists before the box: what the Operation did.
    fn ended_steps(game: &Game) -> Vec<Named> {
        let ended = ending(&game.observe()).expect("the card settled");
        let (mut done, _) = read(&ended);
        let at = done.iter().position(|(part, _)| part == "box-record");
        done.truncate(at.unwrap_or_else(|| panic!("a box: {done:?}")));
        done
    }

    /// Syndicate's Rally on *Ambassador Smith*, then Government's Pass: Directorio is 2nd
    /// Eligible for a Limited Operation (R 2.3.4).
    const LIMITED_ON_40: [&str; 4] = [
        "syndicate:rally",
        "paid-rally:havana:place:1",
        "paid-rally:finish",
        "government:pass",
    ];

    /// 26July's shaded Event on card 17: Directorio is 2nd Eligible for an Operation with a
    /// Special Activity (R 2.3.4).
    const AFTER_EVENT: [&str; 2] = ["event:shaded", "resolve-shaded"];

    /// #813: a Limited March that settles a card says what it paid and moved. Havana and La
    /// Habana adjoin, and La Habana costs 1 Resource as a Province (R 3.3.2).
    #[test]
    fn a_limited_march_s_ended_panel_lists_its_payment_and_its_move() {
        let game = submitted(dealt(40).game().unwrap(), &LIMITED_ON_40);
        let game = submitted(
            game,
            &[
                "directorio:march",
                "march:origin:havana",
                "march:destination:la-habana",
                "march:quantity:0:1",
                "march:group:1:0",
                "march:finish",
            ],
        );
        assert_eq!(
            ended_steps(&game),
            pairs(&[
                ("march-paid", "Paid 1 Resource total"),
                ("march-move:0", "Havana → La Habana · 1 Underground"),
            ])
        );
    }

    /// #813: after Government's Operation as 1st Eligible, the panel of Directorio's Limited
    /// March or Terror still lists what Directorio did (R 2.3.4), and nothing of Government's.
    /// La Habana has Support and Government's 3 Troops, so the 1 Guerrilla that arrives makes
    /// more than 3 and is Activated (R 3.3.2).
    #[test]
    fn a_settling_operation_after_government_s_lists_its_own_steps() {
        // Government Sweeps La Habana with 3 Troops from Havana and an Air Strike.
        const SWEEP: [&str; 13] = [
            "government:sweep",
            "sweep:dest:add:la-habana",
            "sweep:move:la-habana",
            "sweep:origin:havana",
            "sweep:quantity:troops:add",
            "sweep:quantity:troops:add",
            "sweep:quantity:troops:add",
            "sweep:plan-move",
            "sweep:commit",
            "sweep:activate:la-habana:m26=1",
            "air-strike",
            "air-strike:strike:la-habana:26july:guerrilla",
            "sweep:finish",
        ];
        for (then, did) in [
            (
                &["directorio:terror", "terror:havana", "terror:finish"][..],
                &[(
                    "terror-done:havana",
                    "Havana · paid 1 · 1 Activated · marker · Passive Support",
                )][..],
            ),
            (
                &[
                    "directorio:march",
                    "march:origin:havana",
                    "march:destination:la-habana",
                    "march:quantity:0:1",
                    "march:group:1:0",
                    "march:finish",
                ],
                &[
                    ("march-paid", "Paid 1 Resource total"),
                    ("march-move:0", "Havana → La Habana · 1 Active"),
                ],
            ),
        ] {
            let game = submitted(submitted(dealt(5).game().unwrap(), &SWEEP), then);
            assert_eq!(ended_steps(&game), pairs(did));
        }
    }

    /// Government's finished record is still available to the seat when Syndicate
    /// settles card 17. Only Syndicate's results belong above the recorded box.
    #[test]
    fn a_pass_or_event_after_government_lists_only_its_own_results() {
        let game = submitted(
            Game::opening(),
            &[
                "pass",
                "directorio:pass",
                "government:garrison",
                "garrison:commit-moves",
                "transport",
                "transport:origin:havana",
                "transport:move:oriente:1",
                "garrison:finish",
            ],
        );
        let finished = game.observe().finished_operation.unwrap();
        for (then, expected) in [
            (
                &["syndicate:pass"][..],
                &["resources-record:syndicate", "standing-record:syndicate"][..],
            ),
            (
                &["event:shaded", "resolve-shaded"],
                &["shaded-activation:1", "shaded-activation:2"],
            ),
        ] {
            let mut settled = submitted(game.clone(), then);
            assert_eq!(
                settled.observe().finished_operation.as_ref(),
                Some(&finished)
            );
            assert_eq!(names(&ended_steps(&settled)), expected);
            settled.apply("advance-card").unwrap();
            let next = settled.observe();
            assert!(next.committed_steps.is_empty());
            assert!(next.finished_operation.is_none());
        }
    }

    /// #813: Directorio's Terror says all it did in each space, in the order resolved (R 3.3.4).
    /// Havana goes from Active to Passive Support and Camagüey Province from Passive Opposition
    /// to Neutral.
    #[test]
    fn directorio_s_terror_says_all_it_did_in_each_space() {
        const HAVANA: (&str, &str) = (
            "terror-done:havana",
            "Havana · paid 1 · 1 Activated · marker · Passive Support",
        );
        let limited = submitted(dealt(40).game().unwrap(), &LIMITED_ON_40);
        let limited = submitted(
            limited,
            &["directorio:terror", "terror:havana", "terror:finish"],
        );
        assert_eq!(ended_steps(&limited), pairs(&[HAVANA]));
        let two = submitted(Game::opening(), &AFTER_EVENT);
        let two = submitted(
            two,
            &[
                "directorio:terror",
                "terror:havana",
                "terror:camaguey-province",
            ],
        );
        let did = pairs(&[
            HAVANA,
            (
                "terror-done:camaguey-province",
                "Camagüey Province · paid 1 · 1 Activated · marker · Neutral",
            ),
        ]);
        assert_eq!(open_steps(&two), did);
        let two = submitted(two, &["terror:finish"]);
        assert_eq!(ended_steps(&two), did);
    }

    /// 26July's Terror lists the same lines, with the way that 26July chose in each space
    /// (R 3.3.4), and its Kidnap where it came.
    #[test]
    fn m26_s_terror_says_all_it_did_in_each_space() {
        let open = submitted(
            Game::opening(),
            &[
                "terror",
                "transfer",
                "ask:3:2",
                "authorize:2",
                "terror:oriente:neutral",
                "kidnap",
                "kidnap:roll",
                "terror:santiago:opposition",
            ],
        );
        assert_eq!(
            open_steps(&open),
            pairs(&[
                (
                    "terror-done:oriente",
                    "Oriente · paid 1 · 1 Activated · marker · Neutral",
                ),
                (
                    "kidnap-done",
                    "Kidnap in Santiago de Cuba · rolled 4 · Government paid 4 Resources",
                ),
                (
                    "terror-done:santiago",
                    "Santiago de Cuba · paid 1 · 1 Activated · marker · Passive Opposition",
                ),
            ])
        );
        // *Fat Butcher* prints Directorio first: its Operation leaves 26July a Limited one.
        let settled = submitted(
            dealt(29).game().unwrap(),
            &[
                "directorio:terror",
                "terror:havana",
                "terror:finish",
                "terror",
                "terror:santiago:neutral",
                "terror:finish",
            ],
        );
        assert_eq!(
            ended_steps(&settled),
            pairs(&[(
                "terror-done:santiago",
                "Santiago de Cuba · paid 1 · 1 Activated · marker · Neutral",
            )])
        );
    }

    /// #813: Terror in an economic center costs nothing and places Sabotage unless it has one
    /// or no marker is left (R 3.3.4). It moves no Support.
    #[test]
    fn terror_in_an_economic_center_speaks_of_sabotage() {
        const EC: &str = "ec-las-villas-camaguey";
        for (sabotaged, on_map, did) in [
            (false, 0, "Sabotage marker"),
            (true, 0, "already Sabotaged"),
            (false, crate::MARKER_SUPPLY, "no marker"),
            (true, crate::MARKER_SUPPLY - 1, "already Sabotaged"),
        ] {
            let mut start = dealt(40);
            for space in &mut start.spaces {
                if space.id == EC {
                    space.sabotage = sabotaged;
                    space.pieces.push(crate::Group {
                        faction: Faction::Directorio,
                        kind: crate::Kind::Guerrilla,
                        state: crate::State::Underground,
                        count: 1,
                    });
                } else if space.id == "havana" {
                    space.terror = on_map;
                }
            }
            let game = submitted(start.game().unwrap(), &LIMITED_ON_40);
            let game = submitted(
                game,
                &[
                    "directorio:terror",
                    "terror:ec-las-villas-camaguey",
                    "terror:finish",
                ],
            );
            let view = game.observe();
            let name = space_name(&view, EC);
            assert_eq!(
                ended_steps(&game),
                [(
                    format!("terror-done:{EC}"),
                    format!("{name} · paid 0 · 1 Activated · {did}")
                )],
                "Sabotage {sabotaged}, {on_map} markers in Havana"
            );
        }
    }

    /// What the open panel lists under DONE.
    fn open_steps(game: &Game) -> Vec<Named> {
        let text = choice::panel_lines(&game.observe());
        let done = text
            .lists
            .iter()
            .filter(|list| list.kind == LineKind::DoneResult);
        done.flat_map(choice::PanelList::said_items)
            .map(|(name, _, said)| (name, said))
            .collect()
    }

    type Steps<'a> = &'a [(&'a str, &'a str)];

    /// An Operation played from `start`: what its open panel lists under DONE before `finish`,
    /// and what the ended panel lists after it.
    struct Route<'a> {
        name: &'a str,
        start: &'a crate::Start,
        actions: &'a [&'a str],
        open: Steps<'a>,
        finish: &'a str,
        ended: Steps<'a>,
    }

    impl Route<'_> {
        /// Plays the route once the card has seen `before`, and checks both lists.
        #[track_caller]
        fn play_after(&self, before: &[&str]) -> Game {
            let name = self.name;
            let game = submitted(self.start.game().unwrap(), before);
            let game = submitted(game, self.actions);
            assert_eq!(open_steps(&game), pairs(self.open), "{name}, open");
            let game = submitted(game, &[self.finish]);
            assert_eq!(ended_steps(&game), pairs(self.ended), "{name}, ended");
            game
        }
    }

    /// #813: R 4.1 lets a Special Activity come "immediately before, during, or immediately
    /// after" its Operation, and both panels list Subvert and Assassinate where they came. The
    /// ended panel repeats what the open one listed, and Finish March adds the groups that it
    /// moves and what they cost.
    #[test]
    fn directorio_s_special_activity_stands_where_it_was_taken() {
        const SUBVERT: (&str, &str) = (
            "subvert-done",
            "Subvert in Camagüey Province · gained 1 Resource · now Neutral",
        );
        const RALLY: (&str, &str) = (
            "rally-record:la-habana",
            "La Habana · paid 1 Resource · placed 1 Underground Guerrilla",
        );
        const TERROR: (&str, &str) = (
            "terror-done:camaguey-province",
            "Camagüey Province · paid 1 · 1 Activated · marker · Neutral",
        );
        const TROOP: (&str, &str) = (
            "assassinate-done",
            "Assassinate in Camagüey Province · removed 1 Government Troop",
        );
        const TO_LA_HABANA: (&str, &str) = ("march-move:0", "Havana → La Habana · 2 Underground");
        let prepared = crate::Start::prepared(5);
        // A Government Troop for Assassinate, which would end Directorio's Control (R 4.4.1).
        let mut guarded = prepared.clone();
        guarded
            .spaces
            .iter_mut()
            .find(|space| space.id == "camaguey-province")
            .unwrap()
            .pieces
            .push(crate::Group {
                faction: Faction::Government,
                kind: crate::Kind::Troops,
                state: crate::State::Ordinary,
                count: 1,
            });
        let assassinate = [
            "directorio:assassinate",
            "directorio:assassinate:space:camaguey-province",
            "directorio:assassinate:target:government:troops",
        ];
        let [open, at, target] = assassinate;
        let routes = [
            Route {
                name: "Rally after Subvert",
                start: &prepared,
                actions: &[
                    "directorio:rally",
                    "subvert",
                    "subvert:camaguey-province",
                    "paid-rally:la-habana:place:1",
                ],
                open: &[SUBVERT, RALLY],
                finish: "paid-rally:finish",
                ended: &[SUBVERT, RALLY],
            },
            Route {
                name: "Rally before Subvert",
                start: &prepared,
                actions: &[
                    "directorio:rally",
                    "paid-rally:la-habana:place:1",
                    "subvert",
                    "subvert:camaguey-province",
                ],
                open: &[RALLY, SUBVERT],
                finish: "paid-rally:finish",
                ended: &[RALLY, SUBVERT],
            },
            Route {
                name: "March after Subvert",
                start: &prepared,
                actions: &[
                    "directorio:march",
                    "subvert",
                    "subvert:camaguey-province",
                    "march:origin:havana",
                    "march:destination:la-habana",
                    "march:group:2:0",
                ],
                open: &[SUBVERT],
                finish: "march:finish",
                ended: &[
                    SUBVERT,
                    ("march-paid", "Paid 1 Resource total"),
                    TO_LA_HABANA,
                ],
            },
            Route {
                name: "Subvert between two moves",
                start: &prepared,
                actions: &[
                    "directorio:march",
                    "march:origin:havana",
                    "march:destination:la-habana",
                    "march:group:2:0",
                    "march:resolve-plan",
                    "subvert",
                    "subvert:camaguey-province",
                    "march:origin:camaguey-province",
                    "march:destination:oriente",
                    "march:group:1:0",
                ],
                open: &[
                    ("march-paid", "Paid 1 Resource total"),
                    TO_LA_HABANA,
                    SUBVERT,
                ],
                finish: "march:finish",
                ended: &[
                    ("march-paid", "Paid 2 Resources total"),
                    TO_LA_HABANA,
                    SUBVERT,
                    (
                        "march-move:1",
                        "Camagüey Province → Oriente · 1 Underground",
                    ),
                ],
            },
            Route {
                name: "a moved Guerrilla returned to Available",
                start: &prepared,
                actions: &[
                    "directorio:march",
                    "march:origin:havana",
                    "march:destination:la-habana",
                    "march:group:2:0",
                    "march:resolve-plan",
                    "remove",
                    "remove:la-habana:underground:1",
                    "done-removal",
                ],
                open: &[("march-paid", "Paid 1 Resource total"), TO_LA_HABANA],
                finish: "march:finish",
                ended: &[("march-paid", "Paid 1 Resource total"), TO_LA_HABANA],
            },
            Route {
                name: "Terror after Assassinate",
                start: &guarded,
                actions: &[
                    "directorio:terror",
                    open,
                    at,
                    target,
                    "terror:camaguey-province",
                ],
                open: &[TROOP, TERROR],
                finish: "terror:finish",
                ended: &[TROOP, TERROR],
            },
            Route {
                name: "Terror before Assassinate",
                start: &guarded,
                actions: &[
                    "directorio:terror",
                    "terror:camaguey-province",
                    open,
                    at,
                    target,
                ],
                open: &[TERROR, TROOP],
                finish: "terror:finish",
                ended: &[TERROR, TROOP],
            },
        ];
        for route in routes {
            let game = route.play_after(&AFTER_EVENT);
            // Card 18 says nothing of it.
            let game = submitted(game, &["advance-card"]);
            assert_eq!(open_steps(&game), [], "{}, card 18", route.name);
        }
    }

    /// #791: both panels of 26July's March and Rally list Infiltrate where it came: "immediately
    /// before, during, or immediately after" its Operation (R 4.1), and whether its cube was
    /// removed or replaced (R 4.3.1). *Election* prints 26July last, so its Operation
    /// settles the card once the others have Passed.
    #[test]
    fn m26_s_infiltrate_stands_where_it_was_taken() {
        const REMOVED: (&str, &str) = (
            "infiltrate-done",
            "Infiltrate in Santiago de Cuba · removed 1 Police cube",
        );
        const REPLACED: (&str, &str) = (
            "infiltrate-done",
            "Infiltrate in Santiago de Cuba · replaced 1 Police cube with 1 Guerrilla",
        );
        const TROOP: (&str, &str) = (
            "infiltrate-done",
            "Infiltrate in Santiago de Cuba · removed 1 Troop",
        );
        const RALLY: (&str, &str) = (
            "rally-record:matanzas",
            "Matanzas · paid 1 Resource · placed 1 Underground Guerrilla",
        );
        const ONE: (&str, &str) = ("march-paid", "Paid 1 Resource total");
        const TWO: (&str, &str) = ("march-paid", "Paid 2 Resources total");
        const TO_MATANZAS: (&str, &str) = ("march-move:0", "La Habana → Matanzas · 1 Underground");
        const TO_ORIENTE: (&str, &str) =
            ("march-move:1", "Sierra Maestra → Oriente · 2 Underground");
        const FROM_LA_HABANA: [&str; 3] = [
            "march:origin:la-habana",
            "march:destination:matanzas",
            "march:group:1:0",
        ];
        const REMOVE: [&str; 2] = ["infiltrate", "infiltrate:santiago:remove"];
        const REPLACE: [&str; 2] = ["infiltrate", "infiltrate:santiago:replace"];
        let rally: &[&str] = &["rally"];
        let place: &[&str] = &["paid-rally:matanzas:place:1"];
        let march: &[&str] = &["march"];
        let resolve: &[&str] = &["march:resolve-plan"];
        let to_oriente: &[&str] = &[
            "march:origin:sierra-maestra",
            "march:destination:oriente",
            "march:group:2:0",
        ];
        let standard = dealt(7);
        // Without Police there, Infiltrate takes a Troop.
        let mut troops = standard.clone();
        let mut spaces = troops.spaces.iter_mut();
        let santiago = spaces.find(|space| space.id == "santiago").unwrap();
        santiago.pieces.retain(|g| g.kind != crate::Kind::Police);
        let routes = [
            Route {
                name: "Rally after Infiltrate",
                start: &standard,
                actions: &[rally, &REPLACE, place].concat(),
                open: &[REPLACED, RALLY],
                finish: "paid-rally:finish",
                ended: &[REPLACED, RALLY],
            },
            Route {
                name: "Rally before Infiltrate",
                start: &standard,
                actions: &[rally, place, &REMOVE].concat(),
                open: &[RALLY, REMOVED],
                finish: "paid-rally:finish",
                ended: &[RALLY, REMOVED],
            },
            Route {
                name: "March after Infiltrate",
                start: &standard,
                actions: &[march, &REPLACE, &FROM_LA_HABANA].concat(),
                open: &[REPLACED],
                finish: "march:finish",
                ended: &[REPLACED, ONE, TO_MATANZAS],
            },
            Route {
                name: "Infiltrate between two moves",
                start: &standard,
                actions: &[march, &FROM_LA_HABANA, resolve, &REMOVE, to_oriente].concat(),
                open: &[ONE, TO_MATANZAS, REMOVED],
                finish: "march:finish",
                ended: &[TWO, TO_MATANZAS, REMOVED, TO_ORIENTE],
            },
            Route {
                name: "March before Infiltrate",
                start: &standard,
                actions: &[march, &FROM_LA_HABANA, to_oriente, resolve, &REPLACE].concat(),
                open: &[TWO, TO_MATANZAS, TO_ORIENTE, REPLACED],
                finish: "march:finish",
                ended: &[TWO, TO_MATANZAS, TO_ORIENTE, REPLACED],
            },
            Route {
                name: "a Troop",
                start: &troops,
                actions: &[march, &REMOVE, &FROM_LA_HABANA].concat(),
                open: &[TROOP],
                finish: "march:finish",
                ended: &[TROOP, ONE, TO_MATANZAS],
            },
        ];
        for route in routes {
            route.play_after(&["government:pass", "directorio:pass", "syndicate:pass"]);
        }
    }

    /// #813: Assassinate says that it closed a Casino, and who holds the Cash it commandeered
    /// (R 4.4.3).
    #[test]
    fn assassinate_says_what_it_closed_and_where_the_cash_went() {
        for (target, did) in [
            (
                &["directorio:assassinate:target:syndicate:open-casino"][..],
                pairs(&[(
                    "assassinate-done",
                    "Assassinate in Camagüey Province · closed 1 Syndicate Casino",
                )]),
            ),
            (
                &[
                    "directorio:assassinate:target:government:troops",
                    "directorio:assassinate:cash:remove",
                    "directorio:assassinate:cash:remove",
                ],
                pairs(&[
                    (
                        "assassinate-done",
                        "Assassinate in Camagüey Province · removed 1 Government Troop",
                    ),
                    (
                        "assassinate-cash:1",
                        "Camagüey Province: Commandeer · 2 Cash placed under Directorio's Guerrilla, Directorio owns it",
                    ),
                ]),
            ),
        ] {
            let mut game = Game::opening();
            crate::game::prepare_cash_and_casinos(&mut game);
            let game = submitted(game, &AFTER_EVENT);
            let game = submitted(
                game,
                &[
                    "directorio:terror",
                    "terror:camaguey-province",
                    "directorio:assassinate",
                    "directorio:assassinate:space:camaguey-province",
                ],
            );
            let game = submitted(game, target);
            assert_eq!(open_steps(&game)[1..], did, "open");
            let game = submitted(game, &["terror:finish"]);
            assert_eq!(ended_steps(&game)[1..], did, "ended");
        }
    }

    /// #813: Terror says all it did in a space on one drawn line (the owner's choice of
    /// 2026-12-27), also with the longest level and with no marker left. So the longest lists,
    /// Terror in all 13 spaces and then 26July's Kidnap or Directorio's Assassinate with Cash,
    /// whose transfers the open panel offers too, keep that panel inside the window whoever
    /// plays the faction, and the ended panel keeps its size.
    #[test]
    fn terror_in_every_space_takes_one_line_in_each_and_fits_the_window() {
        for (faction, markers_left) in [
            (Faction::M26, true),
            (Faction::M26, false),
            (Faction::Directorio, true),
            (Faction::Directorio, false),
        ] {
            let m26 = faction == Faction::M26;
            let mut start = crate::Start::prepared(5);
            start.resources[faction.index()] = 13;
            let open = if m26 { "terror" } else { "directorio:terror" };
            let mut actions = vec![open.to_owned()];
            for space in &mut start.spaces {
                let santiago = space.id == "santiago";
                space.pieces.retain(|g| g.faction != faction);
                space.pieces.push(crate::Group {
                    faction,
                    kind: crate::Kind::Guerrilla,
                    state: crate::State::Underground,
                    count: 1 + u8::from(santiago),
                });
                let populated = space.population > 0;
                if populated {
                    space.support = -2;
                }
                if santiago && !m26 {
                    space.cash = vec![crate::game::CashHolder {
                        faction: Faction::Government,
                        kind: crate::Kind::Troops,
                        state: crate::State::Ordinary,
                        cash: 2,
                    }];
                }
                if space.id == "havana" && !markers_left {
                    space.terror = crate::MARKER_SUPPLY;
                }
                let center = space.terrain == crate::Terrain::EconomicCenter;
                let way = if m26 && !center { ":opposition" } else { "" };
                actions.push(format!("terror:{}{way}", space.id));
            }
            let activity: &[&str] = if m26 {
                &["kidnap:santiago:government", "kidnap:roll"]
            } else {
                &[
                    "directorio:assassinate",
                    "directorio:assassinate:space:santiago",
                    "directorio:assassinate:target:government:troops:holder:1",
                    "directorio:assassinate:cash:remove",
                    "directorio:assassinate:cash:remove",
                    "directorio:assassinate:take:directorio:active",
                    "directorio:assassinate:take:directorio:underground",
                ]
            };
            let actions = actions.iter().map(String::as_str);
            let actions: Vec<&str> = actions.chain(activity.iter().copied()).collect();
            let before = if m26 { &[][..] } else { &AFTER_EVENT };
            let game = submitted(start.game().unwrap(), before);
            let game = submitted(game, &actions);
            let view = game.observe();
            let [done] = &choice::panel_lines(&view).lists[..] else {
                panic!("one DONE list");
            };
            // Assassinate, then each Cash, since each goes under another Guerrilla.
            assert_eq!(done.items.len(), if m26 { 14 } else { 16 });
            let words = done.items.iter().map(|item| item.words());
            let two_lines: Vec<_> = words.filter(|words| words.contains('\n')).collect();
            assert_eq!(two_lines, [""; 0]);
            let human = Interface::default();
            let mut agent = Interface::default();
            agent.seats[faction.index()] = crate::faction_seats::SeatState::Thinking;
            for ui in [&human, &agent] {
                let extents = choice::panel_extents(&view, ui);
                assert!(
                    extents.bottom <= super::super::results::WINDOW_HEIGHT,
                    "{extents:?}"
                );
            }
            // Directorio acts second, so its Operation settles the card.
            if !m26 {
                let ended = submitted(game, &["terror:finish"]).observe();
                assert_eq!(ended_growth(&ended, &human), 0.);
            }
        }
    }

    /// #791: the longest lists of 26July's March: 14 Guerrillas in as many groups (R 3.3.2),
    /// then an Infiltrate that places the last one (R 4.3.1), which leaves in a 15th group.
    /// With the moves committed, the open panel keeps its list and its rows inside the window
    /// whoever plays 26July, and the ended one keeps its size. `planned` measures the panel while
    /// as many groups are still planned.
    #[test]
    fn m26_s_longest_march_lists_every_step_inside_the_window() {
        let mut start = dealt(7);
        start.resources[Faction::M26.index()] = 49;
        for space in &mut start.spaces {
            space.support = 0;
            space.pieces.retain(|g| g.faction != Faction::M26);
            // Santiago adjoins one space, where its new Guerrilla goes.
            let count = match space.id.as_str() {
                "santiago" => continue,
                "las-villas" => 3,
                _ => 1,
            };
            space.pieces.push(crate::Group {
                faction: Faction::M26,
                kind: crate::Kind::Guerrilla,
                state: crate::State::Underground,
                count,
            });
        }
        let mut game = submitted(
            start.game().unwrap(),
            &[
                "government:pass",
                "directorio:pass",
                "syndicate:pass",
                "march",
            ],
        );
        let first = |game: &Game, step: &str| {
            let choices = game.observe().choices;
            let mut offered = choices.iter().filter(|c| c.supported);
            let choice = offered.find(|c| c.action().starts_with(step));
            choice.map(|c| c.action().to_owned())
        };
        for _ in 0..14 {
            for step in ["march:origin:", "march:destination:"] {
                let choice = first(&game, step).expect(step);
                game = submitted(game, &[&choice]);
            }
            // One Guerrilla to a group, also from Las Villas.
            for fewer in ["march:quantity:0:2", "march:quantity:0:1"] {
                if first(&game, fewer).is_some() {
                    game = submitted(game, &[fewer]);
                }
            }
            game = submitted(game, &["march:group:1:0"]);
        }
        let infiltrate = [
            "march:resolve-plan",
            "infiltrate",
            "infiltrate:santiago:replace",
        ];
        let game = submitted(game, &infiltrate);
        // What it paid, the groups and Infiltrate.
        assert_eq!(open_steps(&game).len(), 16);
        let view = game.observe();
        let mut agent = Interface::default();
        agent.seats[Faction::M26.index()] = crate::faction_seats::SeatState::Thinking;
        let human = Interface::default();
        for ui in [&human, &agent] {
            let extents = choice::panel_extents(&view, ui);
            assert!(
                extents.bottom <= super::super::results::WINDOW_HEIGHT,
                "{extents:?}"
            );
        }
        let last = [
            "march:origin:santiago",
            "march:destination:sierra-maestra",
            "march:group:1:0",
            "march:finish",
        ];
        let game = submitted(game, &last);
        assert_eq!(ended_steps(&game).len(), 17);
        assert_eq!(ended_growth(&game.observe(), &human), 0.);
    }

    /// #813: a list too long for the ended panel extends it downward, and the advance stands 16
    /// reference px below the last line, as the decision panel's commit does (the owner's choice
    /// of 2026-12-27). No March moves as many groups as this one is given here.
    #[test]
    fn a_long_list_grows_the_ended_panel_below_its_last_line() {
        let game = submitted(dealt(40).game().unwrap(), &LIMITED_ON_40);
        let march = [
            "directorio:march",
            "march:origin:havana",
            "march:destination:la-habana",
            "march:quantity:0:1",
            "march:group:1:0",
            "march:finish",
        ];
        let mut view = submitted(game, &march).observe();
        let human = Interface::default();
        assert_eq!(ended_growth(&view, &human), 0.);

        let moved = view.committed_steps.last().unwrap().clone();
        view.committed_steps.extend(vec![moved; 24]);
        let last = ry(ending(&view).unwrap().column.bottom.unwrap());
        let commit = ry(acb::COMMIT[1]);
        assert!(last > commit, "the list must pass the advance: {last}");
        let growth = ended_growth(&view, &human);
        assert!(
            (commit + growth - last - 16.).abs() < 0.05,
            "the advance at {} for a last line ending at {last}",
            commit + growth
        );
    }

    /// Card 17 settled by Government's 2nd Eligible Assault shows that Assault, whatever
    /// the 1st Eligible did (#524): a Limited Assault after 26July's Terror, named
    /// Limited in the heading (repair C of #521), and an ordinary Assault in the Operation +
    /// Special Activity box after the Event.
    #[test]
    fn a_settling_card_17_assault_shows_government_s_assault() {
        let settled = |heading: &str, actions: &[&str]| {
            let mut game = Game::opening();
            for action in actions {
                let view = game.observe();
                game.submit(
                    view.owner,
                    view.revision,
                    &format!("{}:{action}", view.revision),
                )
                .unwrap_or_else(|e| panic!("{action}: {e}"));
            }
            let view = game.observe();
            let ended = ending(&view).expect("card 17 settled");
            assert_eq!(ended.heading, heading);
            assert_eq!(ended.faction, Faction::Government);
            format!("{:?}", read(&ended))
        };
        let limited = settled(
            "Government · Limited Assault ended",
            &[
                "terror",
                "transfer",
                "ask:3:1",
                "authorize:1",
                "terror:oriente:opposition",
                "terror:finish",
                "directorio:pass",
                "government:assault",
                "assault:havana:syndicate",
                "end-assault",
            ],
        );
        assert!(limited.contains("Recorded Limited Operation"), "{limited}");
        assert!(limited.contains("Havana"), "{limited}");
        let after_event = settled(
            "Government · Assault ended",
            &[
                "event:shaded",
                "resolve-shaded",
                "directorio:pass",
                "government:assault",
                // Finish waits for a paid space (#563).
                "assault:havana:none",
                "end-assault",
            ],
        );
        assert!(
            after_event.contains("Took the Operation after the Event box"),
            "{after_event}"
        );
        assert!(
            after_event.contains("26July executed the shaded Event"),
            "{after_event}"
        );
    }

    /// #433: Card 21 ended panel after Directorio Passes (from both unshaded and shaded
    /// Fangio, and at the 49-Resource cap): shows Pass record, Resource change, all four
    /// card 22 Eligibility items, Raúl in preview, and Government's earlier Fangio Event
    /// retained as context.
    #[test]
    fn card_21_pass_ended_panel_shows_pass_eligibility_and_fangio_context() {
        for (shaded, capped) in [(false, false), (true, false), (true, true)] {
            let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
            for action in crate::game::the_twelve::HAVANA_TIE_ACTIONS
                .iter()
                .copied()
                .chain([
                    "event:shaded",
                    "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
                    "syndicate:construct",
                    "construct:las-villas:place",
                    "end-construct",
                    "advance-card",
                ])
            {
                game.apply(action).unwrap();
            }
            if shaded {
                for action in [
                    "event:shaded",
                    "fangio:shaded:open:las-villas",
                    "fangio:shaded:cash:havana:directorio:underground",
                    "fangio:shaded:commit",
                ] {
                    game.apply(action).unwrap();
                }
            } else {
                game.apply("event:unshaded").unwrap();
                game.apply("fangio:shift:havana").unwrap();
            }
            if capped {
                game.resources[Faction::Directorio.index()] = 49;
            }
            game.apply("directorio:pass").unwrap();
            let view = game.observe();
            assert!(!decision_panel(&view));
            let ended = ending(&view).expect("card 21 Pass draws ended panel");
            assert_eq!(ended.heading, "Directorio · passed");
            assert_eq!(ended.faction, Faction::Directorio);
            assert!(
                ended.subtitle.contains("Card 22 remains the preview"),
                "{}",
                ended.subtitle
            );
            let done_items: Vec<&str> = ended.column.lists[0]
                .items
                .iter()
                .map(|l| l.words())
                .collect();
            let expected_res = if capped {
                "Directorio Resources 49 → 49"
            } else {
                "Directorio Resources 4 → 5"
            };
            assert!(done_items.contains(&expected_res), "{done_items:?}");
            assert!(
                done_items.contains(&"Recorded Pass (R 2.3.3)"),
                "{done_items:?}"
            );
            assert!(
                done_items.contains(&"Government · Ineligible for card 22 · executed the Event"),
                "{done_items:?}"
            );
            assert!(
                done_items.contains(&"26July · Eligible for card 22 · took no Operation or Event"),
                "{done_items:?}"
            );
            assert!(
                done_items.contains(&"Directorio · Eligible for card 22 · Passed"),
                "{done_items:?}"
            );
            assert!(
                done_items
                    .contains(&"Syndicate · Eligible for card 22 · took no Operation or Event"),
                "{done_items:?}"
            );
            let notes: Vec<(&str, &str)> = ended
                .column
                .lines
                .iter()
                .map(|l| (l.name.as_str(), l.words.as_str()))
                .collect();
            assert!(
                notes
                    .iter()
                    .any(|(part, text)| *part == "ended-note:earlier-action"
                        && text.starts_with("Government executed the ")),
                "{notes:?}"
            );
            assert_eq!(
                notes
                    .iter()
                    .any(|(part, _)| *part == "ended-note:resource-cap"),
                capped,
                "{notes:?}"
            );
        }
    }

    #[test]
    fn card_21_rally_ended_panel_names_its_box_and_fangio_s_context() {
        // Finish needs a paid space (#563), so every ended Rally paid for one.
        for (paid_actions, expect_rally_none) in [
            (&["paid-rally:camaguey-province:place:0"][..], true),
            (
                &[
                    "paid-rally:camaguey-province:place:2",
                    "paid-rally:matanzas:place:1",
                ][..],
                false,
            ),
        ] {
            let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
            for action in crate::game::the_twelve::HAVANA_TIE_ACTIONS
                .iter()
                .copied()
                .chain([
                    "event:shaded",
                    "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
                    "syndicate:construct",
                    "profit",
                    "profit:side:close",
                    "profit:close:la-habana:casino:1",
                    "profit:commit",
                    "construct:las-villas:place",
                    "end-construct",
                    "advance-card",
                    "event:shaded",
                    "fangio:shaded:open:la-habana",
                    "fangio:shaded:open:las-villas",
                    "fangio:shaded:commit",
                    "directorio:rally",
                ])
                .chain(paid_actions.iter().copied())
                .chain(["paid-rally:finish"])
            {
                game.apply(action)
                    .unwrap_or_else(|e| panic!("{action}: {e}"));
            }
            let view = game.observe();
            assert!(!decision_panel(&view));
            let ended = ending(&view).expect("card 21 Rally draws ended panel");
            assert_eq!(ended.heading, "Directorio · Rally finished");
            assert_eq!(ended.faction, Faction::Directorio);
            assert!(
                ended.subtitle.contains("Card 22 remains the preview"),
                "{}",
                ended.subtitle
            );
            let done_parts: Vec<&str> = ended.column.lists[0]
                .items
                .iter()
                .map(|l| l.name.as_str())
                .collect();
            assert!(done_parts.contains(&"box-record"), "{done_parts:?}");
            let done_items: Vec<&str> = ended.column.lists[0]
                .items
                .iter()
                .map(|l| l.words())
                .collect();
            assert!(
                done_items.contains(&"Directorio · Ineligible for card 22 · executed Rally"),
                "{done_items:?}"
            );
            assert!(
                done_items.contains(&"Government · Ineligible for card 22 · executed the Event"),
                "{done_items:?}"
            );
            let notes: Vec<(&str, &str)> = ended
                .column
                .lines
                .iter()
                .map(|l| (l.name.as_str(), l.words.as_str()))
                .collect();
            assert!(
                notes.iter().all(|(p, _)| *p != "ended-note:none-paid"),
                "{notes:?}"
            );
            assert_eq!(
                notes
                    .iter()
                    .any(|(p, _)| *p == "ended-note:rally-none:camaguey-province"),
                expect_rally_none,
                "{notes:?}"
            );
            assert!(
                notes.iter().any(|(p, _)| *p == "ended-note:left"),
                "{notes:?}"
            );
            assert!(
                notes.iter().any(|(p, t)| *p == "ended-note:earlier-action"
                    && *t == "Government executed the shaded Event (R 2.3.4)."),
                "{notes:?}"
            );
        }
    }

    /// #503 review fix: when Syndicate's 2nd Eligible Pass settles card 17 after a 1st
    /// Eligible Event (`26July Pass -> Directorio Pass -> Government shaded -> Syndicate Pass`),
    /// the ended panel attributes settlement to Syndicate's Pass (`Syndicate · passed`), not
    /// `"Government · Event complete"`.
    #[test]
    fn card_17_pass_after_first_eligible_event_attributes_ended_panel_to_passer() {
        let mut game = Game::opening_with_seed(5);
        for action in [
            "pass",
            "directorio:pass",
            "event:shaded",
            "resolve-shaded",
            "syndicate:pass",
        ] {
            game.apply(action).unwrap();
        }
        let view = game.observe();
        assert!(!decision_panel(&view));
        let ended = ending(&view).expect("card 17 Pass-settled ended panel");
        assert_eq!(ended.heading, "Syndicate · passed");
        assert_eq!(ended.faction, Faction::Syndicate);
        let (done, notes) = read(&ended);
        assert_eq!(
            done,
            pairs(&[
                ("resources-record:syndicate", "Syndicate Resources 15 → 16"),
                (
                    "standing-record:syndicate",
                    "Syndicate 3 → 3 (margin -15 → -14)"
                ),
                ("box-record", "Recorded Pass (R 2.3.3)"),
                (
                    "eligibility-record:government",
                    "Government · Ineligible for card 18 · executed the Event"
                ),
                (
                    "eligibility-record:26july",
                    "26July · Ineligible for card 18 · shaded Alberto Bayo keeps it Ineligible"
                ),
                (
                    "eligibility-record:directorio",
                    "Directorio · Eligible for card 18 · Passed"
                ),
                (
                    "eligibility-record:syndicate",
                    "Syndicate · Eligible for card 18 · Passed"
                ),
            ])
        );
        assert!(
            notes
                .iter()
                .any(|(name, words)| name == "ended-note:earlier-action"
                    && words == "Government executed the shaded Event (R 2.3.4)."),
            "{notes:?}"
        );
    }

    /// Every heading that an ended panel can have, for each faction and each action it may take
    /// (R 2.3.3–2.3.5, 3.2–3.3, 4.1–4.5), stands on one line and ends at least 12 reference px
    /// inside the panel's right edge. A second line would be drawn over the subtitle (#832).
    #[test]
    fn every_ended_heading_takes_one_line_inside_the_panel() {
        use crate::Operation::{self, *};
        use crate::SpecialActivity::{self, *};
        use crate::{CardAction, CardActionKind};

        /// An Operation and the Special Activities that may accompany it.
        type Accompanied = (Operation, &'static [SpecialActivity]);
        const GOVERNMENT: &[SpecialActivity] = &[Transport, AirStrike, Reprisal];
        const SYNDICATE: &[SpecialActivity] = &[Profit, Muscle, Bribe];
        let operations: [(Faction, &[Accompanied]); 4] = [
            (
                Faction::Government,
                &[
                    (Train, &[Transport]),
                    (Garrison, GOVERNMENT),
                    (Sweep, GOVERNMENT),
                    (Assault, GOVERNMENT),
                ],
            ),
            (
                Faction::M26,
                &[
                    (Rally, &[Infiltrate]),
                    (March, &[Infiltrate]),
                    (Attack, &[Ambush]),
                    (Terror, &[Kidnap]),
                ],
            ),
            (
                Faction::Directorio,
                &[
                    (Rally, &[Subvert]),
                    (March, &[Subvert]),
                    (Attack, &[Ambush]),
                    (Terror, &[Assassinate]),
                ],
            ),
            (
                Faction::Syndicate,
                &[
                    (Rally, SYNDICATE),
                    (March, SYNDICATE),
                    (Terror, &[Bribe]),
                    (Construct, SYNDICATE),
                ],
            ),
        ];

        // A card settled by a Rally, whose panel is worded from the Rally's own record.
        let mut start = crate::Start::prepared(5);
        start.eligible = [false, true, false, false];
        start.resources = [9; 4];
        let mut game = start.game().unwrap();
        for action in ["rally", "paid-rally:oriente:place:1", "paid-rally:finish"] {
            game.apply(action).unwrap();
        }
        let settled = game.observe();
        let mut headings = std::collections::BTreeSet::new();
        for (faction, operations) in operations {
            let (other, operation) = match faction {
                Faction::Government => (Faction::M26, Terror),
                _ => (Faction::Government, Train),
            };
            let first = CardAction {
                faction: other,
                kind: CardActionKind::OperationOnly(operation),
            };
            let event = CardAction {
                faction: other,
                kind: CardActionKind::Event(None),
            };
            let mut ends = |before: Option<CardAction>, kind| {
                let mut view = settled.clone();
                view.paid_rally.as_mut().unwrap().faction = faction;
                view.eligibility.card_actions = before.into_iter().collect();
                let last = CardAction { faction, kind };
                view.eligibility.card_actions.push(last);
                headings.insert(ending(&view).unwrap().heading);
            };
            ends(None, CardActionKind::Pass { from: 1, to: 2 });
            ends(None, CardActionKind::Event(None));
            for &(operation, activities) in operations {
                ends(None, CardActionKind::OperationOnly(operation));
                ends(Some(first), CardActionKind::LimitedOperation(operation));
                let taken = activities.iter().copied().map(Some);
                for special_activity in taken.chain([None]) {
                    let kind = CardActionKind::OperationAfterEvent {
                        operation,
                        special_activity,
                    };
                    ends(Some(event), kind);
                }
                for &special_activity in activities {
                    let kind = CardActionKind::OperationWithSpecialActivity {
                        operation,
                        special_activity,
                    };
                    ends(None, kind);
                }
            }
        }
        for expected in [
            "Government · passed",
            "26July · Event complete",
            "Syndicate · Limited Construct",
            "Directorio · Limited Rally finished",
            "Government · Garrison with Air Strike ended",
            "Government · Garrison with Transport ended",
        ] {
            assert!(headings.contains(expected), "{expected}: {headings:#?}");
        }

        let [left, _, room] = fig::HEADING;
        let [panel, _, across, _] = PANEL;
        let wrong: Vec<_> = headings
            .iter()
            .map(|heading| {
                let size = acb::HEADING_SIZE;
                let wide = line_width(Face::Regular, size, heading);
                let clear = panel + across - rx(left) - rs(wide);
                (heading, wide, clear)
            })
            .filter(|(_, wide, clear)| *wide > room || *clear < 12.)
            .collect();
        assert!(wrong.is_empty(), "wider than {room}: {wrong:#?}");
    }

    /// Whoever's action settles card 17, the panel names that action and says that the card
    /// is complete: a faction Eligible alone, a last Pass, and Directorio's Limited Terror
    /// after 26July's Terror, which the app's own opening reaches (#787).
    #[test]
    fn whoever_settles_card_17_owns_its_ended_panel() {
        const ALL: [bool; 4] = [true; 4];
        const M26: [bool; 4] = [false, true, false, false];
        const DIRECTORIO: [bool; 4] = [false, false, true, false];
        let cases: [([bool; 4], &[&str], &str, &str); 8] = [
            (M26, &["pass"], "26July · passed", "Recorded Pass (R 2.3.3)"),
            (
                M26,
                &["terror", "terror:oriente:opposition", "terror:finish"],
                "26July · Terror ended",
                "Recorded Operation Only (R 2.3.4)",
            ),
            (
                M26,
                &["rally", "paid-rally:oriente:place:1", "paid-rally:finish"],
                "26July · Rally finished",
                "Recorded Operation Only (R 2.3.4)",
            ),
            (
                DIRECTORIO,
                &["directorio:terror", "terror:havana", "terror:finish"],
                "Directorio · Terror ended",
                "Recorded Operation Only (R 2.3.4)",
            ),
            (
                [true, false, false, false],
                &["government:pass"],
                "Government · passed",
                "Recorded Pass (R 2.3.3)",
            ),
            (
                [true, true, false, false],
                &["pass", "government:pass"],
                "Government · passed",
                "Recorded Pass (R 2.3.3)",
            ),
            (
                [false, false, true, true],
                &["directorio:pass", "syndicate:pass"],
                "Syndicate · passed",
                "Recorded Pass (R 2.3.3)",
            ),
            (
                ALL,
                &[
                    "terror",
                    "terror:oriente:opposition",
                    "terror:finish",
                    "directorio:terror",
                    "terror:havana",
                    "terror:finish",
                ],
                "Directorio · Limited Terror ended",
                "Recorded Limited Operation (R 2.3.4–5)",
            ),
        ];
        for (eligible, route, heading, record) in cases {
            let mut start = crate::Start::prepared(5);
            start.eligible = eligible;
            start.resources = [9; 4];
            let mut game = start.game().unwrap();
            for action in route {
                game.apply(action).unwrap();
            }
            let view = game.observe();
            assert!(view.eligibility.next_card.is_some(), "{route:?}");
            let ended = ending(&view).unwrap_or_else(|| panic!("{route:?} ends in a panel"));
            assert_eq!(ended.heading, heading);
            assert_eq!(
                ended.subtitle,
                "Card 17 complete · Eligibility adjusted (R 2.3.7)\nCard 18 remains the preview"
            );
            let (done, notes) = read(&ended);
            assert!(
                done.contains(&("box-record".into(), record.into())),
                "{done:?}"
            );
            let adjusted = done
                .iter()
                .filter(|(name, _)| name.starts_with("eligibility"));
            assert_eq!(adjusted.count(), 4, "{done:?}");
            let passes = ["", "one Pass", "two Passes"];
            let no_event = format!(
                "Card 17 settled without an Event after {}; all four factions are Eligible for Pact of Caracas.",
                passes[route.len().min(2)]
            );
            let says = notes.contains(&("ended-note:no-event".into(), no_event));
            assert_eq!(says, heading.ends_with("· passed"), "{notes:?}");
            let first = names(&notes).contains(&"ended-note:earlier-action");
            assert_eq!(first, eligible == ALL, "{notes:?}");
        }
    }

    /// The last Pass settles any card of a shuffled deck, and its panel names the card that
    /// follows. After the last card it says that the game has ended and that this build names
    /// no winner, and no Eligibility for a card that never comes.
    #[test]
    fn a_turned_card_ends_with_the_next_one_or_with_the_game() {
        let mut game = crate::Start {
            current_card: 23,
            draw_deck: vec![40],
            ..crate::Start::standard(1)
        }
        .game()
        .unwrap();
        for pass in [
            "pass",
            "syndicate:pass",
            "directorio:pass",
            "government:pass",
        ] {
            assert!(decision_panel(&game.observe()));
            game.apply(pass).unwrap();
        }
        let ended = ending(&game.observe()).unwrap();
        assert_eq!(ended.heading, "Government · passed");
        assert_eq!(
            ended.subtitle,
            "Card 23 complete · Eligibility adjusted (R 2.3.7)\nCard 40 remains the preview"
        );
        let (done, notes) = read(&ended);
        let done: Vec<_> = done.iter().map(|(_, words)| words.as_str()).collect();
        assert_eq!(
            done,
            [
                "Government Resources 15 → 18",
                "Recorded Pass (R 2.3.3)",
                "Government · Eligible for card 40 · Passed",
                "26July · Eligible for card 40 · Passed",
                "Directorio · Eligible for card 40 · Passed",
                "Syndicate · Eligible for card 40 · Passed",
            ]
        );
        assert_eq!(
            notes,
            pairs(&[(
                "ended-note:no-event",
                "Card 23 settled without an Event after four Passes; all four factions are Eligible for Ambassador Smith."
            )])
        );

        game.apply("advance-card").unwrap();
        for pass in [
            "syndicate:pass",
            "government:pass",
            "directorio:pass",
            "pass",
        ] {
            game.apply(pass).unwrap();
        }
        let view = game.observe();
        assert!(!decision_panel(&view));
        let ended = ending(&view).unwrap();
        assert_eq!(ended.heading, "26July · passed");
        assert_eq!(
            ended.subtitle,
            "Card 40 complete · The game has ended\nNo card is left to play. This build names no winner."
        );
        let (done, notes) = read(&ended);
        let done: Vec<_> = done.iter().map(|(_, words)| words.as_str()).collect();
        assert_eq!(
            done,
            ["26July Resources 11 → 12", "Recorded Pass (R 2.3.3)",]
        );
        assert_eq!(
            notes,
            pairs(&[(
                "ended-note:no-event",
                "Card 40 settled without an Event after four Passes."
            )])
        );
        assert!(choice::panel_focusable(&view, &Interface::default()).is_empty());
    }
}
