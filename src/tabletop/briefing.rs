//! Briefings for 26July's options as 1st Eligible on card 17, as the selected AC-B
//! briefing tag shows them (`art/atlas/CHOICE.md`). Each says, in general terms, what
//! the option does in eligible spaces and why a faction takes it, its cost against
//! current Resources, what the next Eligible faction may do, and the rules. They state facts
//! and never recommend a move (#58 story 7).
//!
//! The owner narrowed the briefings for #69 (#58, issuecomment-6940684089): they name
//! no province and compute no space's result, which the map popover previews (#72).
//! Pass keeps its exact numbers, from the rules authority's preview, since it involves
//! no space. Current Resources come from the observation; the wording only places them.
use super::results::{LineKind, OnCommit};
use crate::game::{CARD_17_UNSHADED, Gist};
use crate::{
    CARD_17_SHADED, Choice, Faction, Observation, Preview, ResultItem, TERROR_COST, resources,
};

/// One labelled entry: PURPOSE, COST, STEPS, OPTION, STATUS and the like, or a step's
/// preview entry (#84), each with its kind (spec #353): a rule note, or an instruction
/// where it says what to do now. `chips` are in-task remedies, drawn as HF-A remedy
/// chips. A result list has a result kind, its heading as the label and the rules
/// authority's `items`, drawn as D · Ruled headings' list, and no text.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub(super) struct Entry {
    pub label: String,
    pub text: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub chips: Vec<String>,
    #[serde(rename = "line_kind")]
    pub kind: LineKind,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<String>,
    /// For an ON COMMIT list, the id of the offered commit whose list it is.
    #[serde(skip)]
    pub commit: Option<String>,
}

/// A briefing's content. `option` is the choice id without its revision, such as
/// "pass" or "terror:kidnap".
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub(super) struct Briefing {
    pub option: String,
    pub title: String,
    pub rule: &'static str,
    pub entries: Vec<Entry>,
    pub rules: String,
}

/// A labelled rule note: an explanation, a status or a rule.
pub(super) fn entry(label: impl Into<String>, text: impl Into<String>) -> Entry {
    Entry {
        label: label.into(),
        text: text.into(),
        chips: vec![],
        kind: LineKind::RuleNote,
        items: vec![],
        commit: None,
    }
}

/// A labelled instruction: what to do now.
pub(super) fn instruction(label: impl Into<String>, text: impl Into<String>) -> Entry {
    Entry {
        kind: LineKind::Instruction,
        ..entry(label, text)
    }
}

/// A DONE list under its heading, of the authority's `items`.
pub(super) fn done(items: &[ResultItem]) -> Entry {
    texts(
        LineKind::DoneResult,
        items.iter().map(|item| item.text.clone()).collect(),
    )
}

/// An offered commit's ON COMMIT list under its heading ([`OnCommit`]), or none when
/// the commit lists nothing.
pub(super) fn on_commit(list: OnCommit) -> Option<Entry> {
    let lines: Vec<(LineKind, String)> = list.lines().collect();
    let kind = lines.first()?.0;
    Some(Entry {
        commit: Some(list.choice().id.clone()),
        ..texts(kind, lines.into_iter().map(|(_, text)| text).collect())
    })
}

/// A result list of `kind` of items already in the authority's words.
fn texts(kind: LineKind, items: Vec<String>) -> Entry {
    Entry {
        kind,
        items,
        ..entry(kind.heading().unwrap_or_default(), "")
    }
}

/// An option's commit, where the authority states it as items (`Choice::on_commit`):
/// ON COMMIT, with the authority's rule notes for the rules line. Otherwise the
/// option's explanation under `label`, a rule note.
fn option_entries(choice: &Choice, label: &str) -> (Vec<Entry>, String) {
    match on_commit(OnCommit::of(choice)) {
        None => (vec![entry(label, said(choice))], String::new()),
        Some(list) => (vec![list], choice.rule_notes.join(" ")),
    }
}

/// What the choice says, in the authority's words, without the rule it opens with:
/// the briefing's header cites that rule (`Choice::rule`, #508). Words after a rule's
/// colon start lower case, so the body capitalizes its first letter.
pub(super) fn said(choice: &Choice) -> String {
    let words = choice.words();
    let mut letters = words.chars();
    match letters.next() {
        Some(first) if first.is_lowercase() => first.to_uppercase().chain(letters).collect(),
        _ => words,
    }
}

/// The rule of 26July's card-17 opening row `option`: the listed choice's own, or the
/// same rule from `game` once the row has left the menu while 26July executes it.
fn row_rule(view: &Observation, option: &str) -> Option<&'static str> {
    (listed(view, option).map(|c| c.rule)).or_else(|| crate::game::opening_rule(option))
}

/// The choice listed now whose id ends with `:{action}`.
fn listed<'a>(view: &'a Observation, action: &str) -> Option<&'a Choice> {
    view.choices.iter().find(|c| c.action() == action)
}

/// Shared briefing builder for Government's multi-step Operations (Train, Garrison, Sweep on
/// card 17, and Assault on cards 17 and 18).
fn operation_briefing(
    view: &Observation,
    option: &str,
    choice: &Choice,
    finish_action: &str,
    default_label: &'static str,
    done: Vec<String>,
) -> Briefing {
    let label = match option {
        opt if opt == finish_action || opt == crate::game::actions::BACK_TO_CHOICE => "OPTION",
        crate::game::transport::OPEN
        | crate::game::transport::CHANGE_ORIGIN
        | crate::game::transport::CANCEL => "TRANSPORT",
        crate::game::air_strike::OPEN | crate::game::air_strike::CANCEL => "AIR STRIKE",
        crate::game::reprisal::OPEN
        | crate::game::reprisal::CHANGE_SPACE
        | crate::game::reprisal::CANCEL => "REPRISAL",
        crate::game::actions::TRANSFER => "GIVER'S DECISION",
        crate::game::actions::REMOVE | crate::game::actions::DONE_REMOVAL => "VOLUNTARY REMOVAL",
        _ if view.transfer.is_some() => "GIVER'S DECISION",
        _ if option.starts_with("remove:") => "VOLUNTARY REMOVAL",
        _ => default_label,
    };
    let mut entries = vec![];
    if option == finish_action && !choice.on_commit().is_empty() && !done.is_empty() {
        entries.push(texts(LineKind::DoneResult, done));
    }
    let (commit, rules) = option_entries(choice, label);
    entries.extend(commit);
    Briefing {
        option: option.into(),
        title: choice.label.clone(),
        rule: choice.rule,
        entries,
        rules,
    }
}

/// The briefing of a step while Government executes Sweep on card 17 (#552).
fn sweep_briefing(view: &Observation, option: &str, choice: &Choice) -> Briefing {
    let done = view
        .sweep
        .as_ref()
        .map(|sweep| {
            super::choice::sweep_done_items(view, sweep)
                .into_iter()
                .chain(super::choice::special_activity_done_item(view))
                .map(|(_, line)| line)
                .collect()
        })
        .unwrap_or_default();
    operation_briefing(
        view,
        option,
        choice,
        crate::game::sweep::FINISH,
        "SWEEP",
        done,
    )
}

/// The briefing of a step while Government executes Garrison on card 17 (#551).
fn garrison_briefing(view: &Observation, option: &str, choice: &Choice) -> Briefing {
    let done = view
        .garrison
        .as_ref()
        .map(|garrison| {
            super::choice::garrison_done_items(view, garrison)
                .into_iter()
                .chain(super::choice::special_activity_done_item(view))
                .map(|(_, line)| line)
                .collect()
        })
        .unwrap_or_default();
    operation_briefing(
        view,
        option,
        choice,
        crate::game::garrison::FINISH,
        "GARRISON",
        done,
    )
}

/// The briefing of a step while Government executes Train on card 17 (#550).
fn train_briefing(view: &Observation, option: &str, choice: &Choice) -> Briefing {
    let done = view
        .train
        .as_ref()
        .map(|train| {
            super::choice::train_done_items(view, train)
                .into_iter()
                .chain(super::choice::special_activity_done_item(view))
                .map(|(_, line)| line)
                .collect()
        })
        .unwrap_or_default();
    operation_briefing(
        view,
        option,
        choice,
        crate::game::train::FINISH,
        "TRAIN",
        done,
    )
}

/// The briefing of a step while Government executes Assault, on card 17 or 18.
fn assault_briefing(view: &Observation, option: &str, choice: &Choice) -> Briefing {
    // Finish Assault repeats each paid space under DONE, as the panel lists it, then
    // what Finish records under ON COMMIT (#360). An Assault plan is no panel option:
    // its space's popover previews it (#169).
    let done = super::choice::assault_done_items(view)
        .into_iter()
        .chain(super::choice::special_activity_done_item(view))
        .map(|(_, line)| line)
        .collect();
    operation_briefing(
        view,
        option,
        choice,
        crate::game::assault::FINISH,
        "ASSAULT",
        done,
    )
}

/// "A, B or C".
fn either(options: &[String]) -> String {
    match options {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} or {last}", rest.join(", ")),
    }
}

/// The rule of what the 2nd Eligible faction may do next on card 17, which the 26July
/// opening briefings' NEXT entries cite (not a choice's own rule).
const NEXT_RULE: &str = "R 2.3.4";

/// What follows 26July on card 17 where it is Eligible alone.
const CARD_ENDS_AFTER_26JULY: &str = "No Eligible faction follows, so card 17 ends (R 2.3.7).";

/// What the faction that follows 26July on card 17 may do, `offer` naming it, or that
/// nobody follows (R 2.3.2, 2.3.7).
fn next_on_card_17(view: &Observation, offer: impl FnOnce(&str) -> String) -> String {
    view.eligibility.second.map_or_else(
        || CARD_ENDS_AFTER_26JULY.to_owned(),
        |second| offer(second.name()),
    )
}

/// What the 2nd Eligible faction may do once 26July's action is recorded (R 2.3.4).
fn second_after_operation(view: &Observation) -> String {
    next_on_card_17(view, |second| {
        format!(
            "{second}, 2nd Eligible: Pass or a Limited Operation; with a Special Activity, also card 17's Event (R 2.3.4)."
        )
    })
}

fn second_after_event(view: &Observation) -> String {
    next_on_card_17(view, |second| {
        format!(
            "{second}, 2nd Eligible: Pass, or an Operation with a Special Activity if desired (R 2.3.4)."
        )
    })
}

/// 26July's Pass: what it is and costs, then what the commit does under ON COMMIT, in
/// the authority's items, and the notes: what stays unchanged, who decides next, and
/// the rules.
fn pass(view: &Observation, m26: u8) -> Option<Briefing> {
    let rule = row_rule(view, "pass")?;
    let choice = listed(view, "pass");
    let preview: Option<&Preview> = choice.and_then(|c| c.preview.as_ref());
    let next = preview.and_then(|p| p.next.as_ref());
    let mut entries = vec![
        entry(
            "PURPOSE",
            "Takes no action on card 17 and gains a Resource.",
        ),
        entry("COST", format!("None · 26July has {m26}.")),
    ];
    entries.extend(choice.and_then(|c| on_commit(OnCommit::of(c))));
    let mut notes = vec![];
    if preview.is_some_and(|p| p.standings.is_empty() && p.control.is_empty()) {
        notes.push("Standings and Control unchanged.".to_owned());
    }
    if let Some(next) = next {
        notes.push(format!(
            "{} becomes {}: {}.",
            next.faction.name(),
            next.role,
            either(&next.options)
        ));
    } else if view.eligibility.second.is_none() {
        notes.push(CARD_ENDS_AFTER_26JULY.to_owned());
    }
    notes.push(format!("Rules: {rule}, {NEXT_RULE}."));
    let rules = notes.join(" ");
    Some(Briefing {
        option: "pass".into(),
        title: "Pass".into(),
        rule,
        entries,
        rules,
    })
}

fn terror(view: &Observation, m26: u8) -> Option<Briefing> {
    let rule = row_rule(view, "terror")?;
    Some(Briefing {
        option: "terror".into(),
        title: "Terror · Operation".into(),
        rule,
        entries: vec![
            entry(
                "PURPOSE",
                "Shifts each selected space 1 level toward Active Opposition, which counts toward 26July's victory (R 7.2).",
            ),
            entry(
                "COST",
                format!(
                    "{} per City or Province · 26July has {m26}. While 26July executes Terror, Kidnap proceeds or a Resource transfer can add Resources.",
                    resources(TERROR_COST)
                ),
            ),
            entry(
                "STEPS",
                format!(
                    "Select spaces with an Underground 26July Guerrilla, each once. In each: pay, flip 1 Underground Guerrilla there to Active, {}, shift 1 level toward Active Opposition. Each space's result is previewed before it commits.",
                    if view.marker_supply.available > 0 {
                        "place a Terror marker"
                    } else {
                        "place no Terror marker while all 20 markers are on the map"
                    }
                ),
            ),
            entry(
                "NEXT",
                next_on_card_17(view, |second| {
                    format!(
                        "{second}, 2nd Eligible: Pass or a Limited Operation; after Kidnap, also card 17's Event (R 2.3.4)."
                    )
                }),
            ),
        ],
        rules: format!(
            "Rules: {rule}, {NEXT_RULE}. Going back to the action choice before the first effect is local policy."
        ),
    })
}

/// 26July's paid Rally at the card-17 opening (#522): what it does and costs, its
/// steps, and who decides next (R 2.3.4, 3.3.1).
fn rally(view: &Observation, m26: u8) -> Option<Briefing> {
    let rule = row_rule(view, "rally")?;
    Some(Briefing {
        option: "rally".into(),
        title: "Rally · Operation".into(),
        rule,
        entries: vec![
            entry(
                "PURPOSE",
                "Places 26July Guerrillas or a Base, or flips Guerrillas Underground, in Neutral or Opposition Cities and Provinces.",
            ),
            entry(
                "COST",
                format!(
                    "1 Resource per space · 26July has {m26}. While 26July executes Rally, a Resource transfer can add Resources."
                ),
            ),
            entry(
                "STEPS",
                "Select spaces on the map, each once. In each: pay, then place a Guerrilla or replace 2 Guerrillas with a Base; where 26July has a Base, place up to twice its Bases plus twice the Population, or flip every Guerrilla Underground. Finish records Operation Only.",
            ),
            entry(
                "NEXT",
                next_on_card_17(view, |second| {
                    format!("{second}, 2nd Eligible: Pass or a Limited Operation (R 2.3.4).")
                }),
            ),
        ],
        rules: format!(
            "Rules: {rule}, {NEXT_RULE}. Going back to the action choice before the first effect is local policy."
        ),
    })
}

/// Kidnap's result in the rules authority's words (spec #353). Once rolled, a DONE
/// item (`Kidnap::done`). Before, while the roll is offered, its own ON COMMIT list
/// (`Preview::on_commit`); before Kidnap opens, what the roll would take from current
/// Resources (`KidnapStakes::roll_item`, R 4.3.3) as a rule note under ROLL. When
/// Kidnap cannot be taken, the authority's reason, a rule note under STATUS.
fn kidnap_result(view: &Observation) -> Entry {
    if let Some(roll) = &view.kidnap {
        let space = view
            .spaces
            .iter()
            .find(|s| s.id == crate::KIDNAP_SPACE)
            .map_or(crate::KIDNAP_SPACE, |s| s.name.as_str());
        return done(&[roll.done(space)]);
    }
    if let Some(list) = listed(view, "kidnap:roll").and_then(|roll| on_commit(OnCommit::of(roll))) {
        return list;
    }
    let stakes = listed(view, "kidnap")
        .and_then(|c| c.preview.as_ref())
        .and_then(|p| p.kidnap.as_ref());
    if let Some(stakes) = stakes {
        return roll_note(stakes);
    }
    if let Some(choice) = listed(view, "kidnap").filter(|c| !c.supported) {
        // The rules authority's reason, without the space it names: its requirement
        // compares the Guerrillas and Police there; its guarantee says whether the
        // Terror Kidnap accompanies is still guaranteed.
        let mut result = format!(
            "Unavailable now. {}",
            choice.part(Gist::Requirement).unwrap_or_default()
        );
        if choice.said.guaranteed() != Some(true) {
            result.push_str(
                " The Terror it accompanies needs an Underground Guerrilla and guaranteed payment.",
            );
        }
        return entry("STATUS", result);
    }
    match &view.kidnap_stakes {
        Some(stakes) => roll_note(stakes),
        None => entry("STATUS", "Not offered now."),
    }
}

/// What the roll would take, before Kidnap opens: a rule note, since opening Kidnap
/// commits no roll and its own ON COMMIT list is empty (the final review's S2). The
/// words are the roll's, from the builder its preview uses (`KidnapStakes::roll_item`).
fn roll_note(stakes: &crate::KidnapStakes) -> Entry {
    entry("ROLL", stakes.roll_item().text)
}

fn kidnap(view: &Observation, m26: u8) -> Option<Briefing> {
    let rule = row_rule(view, "terror:kidnap")?;
    let mut entries = vec![
        entry(
            "PURPOSE",
            "Takes Resources from Government (City or economic center) or the Syndicate (open Casino), in a space selected for this Terror.",
        ),
        entry(
            "COST",
            format!(
                "No Resource · 26July has {m26}. It must accompany Terror in its space; rolling before that Terror makes it owed (accepted commitment policy)."
            ),
        ),
        entry(
            "STEPS",
            "Needs more 26July Guerrillas than Police there. Open it to preview, then roll one die; the target gives up to the result.",
        ),
        kidnap_result(view),
        entry(
            "NEXT",
            next_on_card_17(view, |second| {
                format!(
                    "{second} may then also take card 17's Event (R 2.3.4, 5.2). Shaded: {CARD_17_SHADED}"
                )
            }),
        ),
    ];
    if view.action == crate::ActionChoice::Open {
        entries.insert(3, entry("STATUS", "Offered once Terror is chosen."));
    }
    Some(Briefing {
        option: "terror:kidnap".into(),
        title: "Kidnap · Special Activity".into(),
        rule,
        entries,
        rules: format!("Rules: {rule}, {NEXT_RULE}, R 5.2."),
    })
}

/// Directorio's legal options and the recorded reason the Event is available.
fn directorio(view: &Observation, option: &str) -> Option<Briefing> {
    let choice = listed(view, option)?;
    let (title, printed) = match option {
        "directorio:pass" => ("Pass", None),
        // Limited Rally (#523), under its own label.
        "directorio:limited-operation" => (choice.label.as_str(), None),
        // Attack and the inspection rows for the other Limited Operations.
        "directorio:march" | "directorio:attack" | "directorio:terror" | "directorio:ambush" => {
            let (entries, rules) = option_entries(choice, "IN THIS BUILD");
            return Some(Briefing {
                option: option.into(),
                title: choice.label.clone(),
                rule: choice.rule,
                entries,
                rules,
            });
        }
        "event:unshaded" => (
            "Alberto Bayo · unshaded",
            Some(("VET TRAINS GUERRILLAS", CARD_17_UNSHADED)),
        ),
        "event:shaded" => (
            "Alberto Bayo · shaded",
            Some(("MEXICO BLOCKS TRAINING BY CUBAN EXPAT", CARD_17_SHADED)),
        ),
        _ => return None,
    };
    let mut entries = Vec::new();
    if let Some((heading, text)) = printed {
        entries.push(entry(heading, text));
        entries.push(entry(
            "WHY DIRECTORIO MAY CHOOSE",
            match view.eligibility.m26_special_activity() {
                Some(crate::SpecialActivity::Ambush) => "Ambush made Attack an Operation with Special Activity, opening the Event to the 2nd Eligible faction.",
                Some(crate::SpecialActivity::Infiltrate) => "Infiltrate opened the Event to the 2nd Eligible faction, alongside a Limited Operation.",
                _ => "Kidnap made Terror an Operation with Special Activity, opening the Event to the 2nd Eligible faction.",
            },
        ));
        if let Some(roll) = &view.kidnap {
            let targets: Vec<_> = view
                .resolved
                .iter()
                .filter_map(|r| view.spaces.iter().find(|s| s.id == r.space))
                .map(|s| s.name.as_str())
                .collect();
            let paid = view.resolved.iter().map(|r| r.paid).sum();
            entries.push(entry(
                "26JULY'S RESULT",
                format!(
                    "Terror in {} · paid {}. Kidnap rolled {} and took {} from Government.",
                    targets.join(", "),
                    resources(paid),
                    roll.die,
                    resources(roll.proceeds)
                ),
            ));
        }
        if option == "event:shaded" && !choice.on_commit().is_empty() {
            // What resolving the Event flips, in the authority's items (#360).
            entries.extend(on_commit(OnCommit::of(choice)));
        }
    }
    if option == "directorio:pass" {
        let (entries, rules) = option_entries(choice, "OPTION");
        return Some(Briefing {
            option: option.into(),
            title: title.into(),
            rule: choice.rule,
            entries,
            rules,
        });
    }
    if choice.supported {
        entries.push(entry("COST", said(choice)));
    } else {
        entries.push(entry("IN THIS BUILD", said(choice)));
    }
    Some(Briefing {
        option: option.into(),
        title: title.into(),
        rule: choice.rule,
        entries,
        rules: choice.rule_notes.join(" "),
    })
}

/// The briefing of a Construct step, or of a Profit, Muscle or Bribe mode step in Construct
/// or Rally: what it does, and for Finish the Eligibility for the next card.
fn construct_content(view: &Observation, option: &str) -> Option<Briefing> {
    let choice = listed(view, option)?;
    let mut entries = vec![];
    if matches!(
        option,
        "end-construct" | crate::game::CONSTRUCT_DECLINE_LAUNDER
    ) && !choice.on_commit().is_empty()
    {
        // Finish repeats what Construct has done, as the panel lists it.
        let done: Vec<String> = super::choice::construct_done(view)
            .map(|(_, item)| item)
            .collect();
        if !done.is_empty() {
            entries.push(texts(LineKind::DoneResult, done));
        }
    }
    // Where the authority states the commit as items (Profit's, Muscle's or Bribe's commit,
    // Finish), they are an ON COMMIT list and its notes the rules line. The mode's other rows
    // change only the selection: their explanation says what to do. Otherwise the
    // explanation describes the option.
    entries.push(if let Some(list) = on_commit(OnCommit::of(choice)) {
        list
    } else if view.syndicate_activity_mode() {
        instruction("SELECTION", said(choice))
    } else {
        entry("OPTION", said(choice))
    });
    Some(Briefing {
        option: option.into(),
        title: choice.label.clone(),
        rule: choice.rule,
        entries,
        rules: choice.rule_notes.join(" "),
    })
}

/// The briefing for one option at the action choice, or for the Terror and Kidnap
/// tabs during execution. `option` is the choice id without its revision. Its
/// entries come in the order of their kinds (spec #353, "Placement"): an
/// instruction, then the result lists, DONE before ON COMMIT, then the labelled rule
/// notes, as D · Ruled headings and the step tags place them.
pub(super) fn content(view: &Observation, option: &str) -> Option<Briefing> {
    let mut briefing = entries_of(view, option)?;
    briefing.entries.sort_by_key(|entry| match entry.kind {
        LineKind::Instruction => 0,
        LineKind::DoneResult => 1,
        LineKind::OnCommitResult(_) => 2,
        LineKind::RuleNote => 3,
    });
    Some(briefing)
}

/// A briefing's entries, each in the place its builder gives it.
fn entries_of(view: &Observation, option: &str) -> Option<Briefing> {
    if (crate::game::cash_transfer::commits(option)
        || view.attack.is_some()
        || view.march.is_some()
        || view.directorio_terror.is_some())
        && let Some(choice) = listed(view, option)
    {
        let (entries, rules) = option_entries(choice, "OPTION");
        return Some(Briefing {
            option: option.into(),
            title: choice.label.clone(),
            rule: choice.rule,
            entries,
            rules,
        });
    }
    if view.syndicate_constructs()
        || view.construct_launder_pending
        || view.syndicate_activity_mode()
    {
        return construct_content(view, option);
    }
    if view.current_card == 22 {
        let choice = listed(view, option)?;
        let (entries, rules) = option_entries(choice, "OPTION");
        return Some(Briefing {
            option: option.into(),
            title: choice.label.clone(),
            rule: choice.rule,
            entries,
            rules,
        });
    }
    if view.current_card == 21 {
        let choice = listed(view, option)?;
        // A step beside the card's options: the label its explanation goes under.
        let label = if matches!(
            option,
            crate::game::VOLUNTARY_CASH_TRANSFER
                | crate::game::actions::BACK_TO_CHOICE
                | crate::game::actions::WITHDRAW
        ) {
            Some("OPTION")
        } else if option == crate::game::actions::TRANSFER || view.transfer.is_some() {
            Some("GIVER'S DECISION")
        } else if option == crate::game::actions::REMOVE
            || option == crate::game::actions::DONE_REMOVAL
            || option.starts_with("remove:")
        {
            Some("VOLUNTARY REMOVAL")
        } else if matches!(
            option,
            "paid-rally:exchange:commit"
                | "paid-rally:exchange:rechoose"
                | "paid-rally:exchange:cancel"
                | "paid-rally:finish"
                | crate::game::DECLINE_LAUNDER
                | crate::game::LAUNDER_OWN
                | crate::game::LAUNDER_OTHER
        ) {
            Some("OPTION")
        } else {
            None
        };
        if let Some(label) = label {
            let (entries, rules) = option_entries(choice, label);
            return Some(Briefing {
                option: option.into(),
                title: choice.label.clone(),
                rule: choice.rule,
                entries,
                rules,
            });
        }
        if let Some(fangio) = &view.fangio_shaded
            && fangio.open
        {
            let entries = vec![if let Some(list) = on_commit(OnCommit::of(choice)) {
                list
            } else {
                instruction("SELECTION", said(choice))
            }];
            return Some(Briefing {
                option: option.into(),
                title: choice.label.clone(),
                rule: choice.rule,
                entries,
                rules: choice.rule_notes.join(" "),
            });
        }
        let (mut entries, rules) = option_entries(choice, "OPTION");
        if view.fangio.is_none() && view.fangio_shaded.is_none() {
            entries.push(entry(
                "WHY GOVERNMENT IS FIRST",
                "Fangio's order is 26July, Syndicate, Government, Directorio. 26July executed the Event and Syndicate executed Construct on card 20, so both are Ineligible (R 2.3.7). Government comes before Directorio.",
            ));
        }
        return Some(Briefing {
            option: option.into(),
            title: if option == "government:pass" {
                "Pass".into()
            } else {
                choice.label.clone()
            },
            rule: choice.rule,
            entries,
            rules,
        });
    }
    if view.current_card == 20 {
        let choice = listed(view, option)?;
        let (entries, rules) = option_entries(choice, "OPTION");
        return Some(Briefing {
            option: option.into(),
            title: choice.label.clone(),
            rule: choice.rule,
            entries,
            rules,
        });
    }
    if view.current_card == 19 {
        let choice = listed(view, option)?;
        let (entries, rules) = if choice.on_commit().is_empty() {
            (vec![entry("OPTION", said(choice))], String::new())
        } else {
            option_entries(choice, "OPTION")
        };
        return Some(Briefing {
            option: option.into(),
            title: if option == "directorio:operation" {
                "Operation".into()
            } else {
                choice.label.clone()
            },
            rule: choice.rule,
            entries,
            rules,
        });
    }
    if view.current_card == 18 {
        let choice = listed(view, option)?;
        if option == "syndicate:pass" {
            let (entries, rules) = option_entries(choice, "OPTION");
            return Some(Briefing {
                option: option.into(),
                title: choice.label.clone(),
                rule: choice.rule,
                entries,
                rules,
            });
        }
        if view.passed[Faction::Government.index()] {
            return Some(Briefing {
                option: option.into(),
                title: choice.label.clone(),
                rule: choice.rule,
                entries: vec![
                    entry("OPTION", said(choice)),
                    entry(
                        "WHY SYNDICATE IS FIRST",
                        "Government Passed. Syndicate is the next Eligible faction in card order and inherits the 1st Eligible options.",
                    ),
                ],
                rules: String::new(),
            });
        }
        if view.eligibility.government_box == Some(crate::SequenceBox::OperationOnly) {
            return Some(Briefing {
                option: option.into(),
                title: choice.label.clone(),
                rule: choice.rule,
                entries: vec![
                    entry("OPTION", said(choice)),
                    entry(
                        "2ND ELIGIBLE",
                        "Government recorded Operation Only.\nSyndicate may Pass or take a Limited Operation.",
                    ),
                ],
                rules: String::new(),
            });
        }
        if view.government_assaults() {
            return Some(assault_briefing(view, option, choice));
        }
        let role = if view.eligibility.event_restriction.is_some() {
            "26July is Ineligible through card 18 under the shaded Event. Directorio executed the Event."
        } else {
            "26July executed Terror and Directorio executed the Event on card 17."
        };
        let (mut entries, rules) = option_entries(choice, "OPTION");
        entries.push(entry(
                    "WHY GOVERNMENT IS FIRST",
                    format!(
                        "{role} Government and Syndicate took no action on card 17. Government's symbol comes before Syndicate's."
                    ),
                ));
        return Some(Briefing {
            option: option.into(),
            title: if option == "government:pass" {
                "Pass".into()
            } else {
                choice.label.clone()
            },
            rule: choice.rule,
            entries,
            rules,
        });
    }
    if view.train.is_some() {
        return Some(train_briefing(view, option, listed(view, option)?));
    }
    if view.garrison.is_some() {
        return Some(garrison_briefing(view, option, listed(view, option)?));
    }
    if view.sweep.is_some() {
        return Some(sweep_briefing(view, option, listed(view, option)?));
    }
    if view.government_assaults() {
        return Some(assault_briefing(view, option, listed(view, option)?));
    }
    if view.eligibility.directorio_handoff() {
        return directorio(view, option);
    }
    if view
        .event
        .as_ref()
        .is_some_and(crate::EventProgress::pending)
    {
        let choice = listed(view, option)?;
        let label = match option {
            "resolve-shaded" => "EVENT EFFECT",
            _ if crate::game::actions::opens_transfer(option) => "GIVER'S DECISION",
            _ if crate::game::actions::opens_removal(option)
                || option == crate::game::actions::DONE_REMOVAL =>
            {
                if choice.owner == Faction::Syndicate {
                    "PIECE MANAGEMENT"
                } else {
                    "VOLUNTARY REMOVAL"
                }
            }
            _ if matches!(
                view.event,
                Some(crate::EventProgress::ChooseRallyBeneficiary)
            ) =>
            {
                "QUALIFYING BASE SPACES"
            }
            _ => "PLACEMENT AND COST",
        };
        let mut entries = vec![entry(label, said(choice))];
        let mut rules = String::new();
        if let Some(preview) = &choice.preview {
            let (effects, notes) = super::execution::previewed(view, choice, preview);
            entries.extend(effects);
            rules = notes.join(" ");
        }
        return Some(Briefing {
            option: option.into(),
            title: choice.label.clone(),
            rule: choice.rule,
            entries,
            rules,
        });
    }
    // 26July's open paid Rally on card 17 (#522): each step under its own label, as on
    // card 21.
    if view.current_card == 17 && view.paid_rally.as_ref().is_some_and(|r| r.payment_open()) {
        let choice = listed(view, option)?;
        let label = if option == crate::game::actions::TRANSFER || view.transfer.is_some() {
            "GIVER'S DECISION"
        } else if option == crate::game::actions::REMOVE
            || option == crate::game::actions::DONE_REMOVAL
            || option.starts_with("remove:")
        {
            "VOLUNTARY REMOVAL"
        } else {
            "OPTION"
        };
        let (entries, rules) = option_entries(choice, label);
        return Some(Briefing {
            option: option.into(),
            title: choice.label.clone(),
            rule: choice.rule,
            entries,
            rules,
        });
    }
    // What follows this is written for 26July's opening on Alberto Bayo.
    if view.is_turned_card() && (view.current_card != 17 || view.owner != Faction::M26) {
        let choice = listed(view, option)?;
        let (entries, rules) = option_entries(choice, "OPTION");
        let is_pass = Faction::from_pass_action(option).is_some();
        let title = if is_pass {
            "Pass".into()
        } else {
            choice.label.clone()
        };
        return Some(Briefing {
            option: option.into(),
            title,
            rule: choice.rule,
            entries,
            rules,
        });
    }
    let m26 = view.resources[Faction::M26.index()];
    let free = format!("No Resource beyond its Operation · 26July has {m26}.");
    Some(match option {
        "pass" => pass(view, m26)?,
        "terror" => terror(view, m26)?,
        "terror:kidnap" => kidnap(view, m26)?,
        "event:unshaded" => Briefing {
            option: option.into(),
            title: "Alberto Bayo · unshaded".into(),
            rule: row_rule(view, option)?,
            entries: vec![
                entry(
                    "PURPOSE",
                    format!(
                        "Card 17, Vet trains guerrillas: {CARD_17_UNSHADED} Any faction may choose either text."
                    ),
                ),
                entry("COST", format!("None · 26July has {m26}.")),
                entry("NEXT", second_after_event(view)),
            ],
            rules: format!("Rules: {}, R 5.5.", row_rule(view, option)?),
        },
        "event:shaded" => {
            let rule = row_rule(view, option)?;
            let choice = listed(view, option);
            let mut entries = vec![entry(
                "PURPOSE",
                format!(
                    "Card 17, Mexico blocks training by Cuban expat: {CARD_17_SHADED} Any faction may choose either text."
                ),
            )];
            entries.extend(choice.and_then(|c| on_commit(OnCommit::of(c))));
            entries.push(entry("COST", format!("None · 26July has {m26}.")));
            entries.push(entry("NEXT", second_after_event(view)));
            let rules = match choice {
                Some(c) if !c.rule_notes.is_empty() => {
                    format!("{} Rules: {rule}.", c.rule_notes.join(" "))
                }
                _ => format!("Rules: {rule}."),
            };
            Briefing {
                option: option.into(),
                title: "Alberto Bayo · shaded".into(),
                rule,
                entries,
                rules,
            }
        }
        "attack" | "attack:ambush" => {
            let rule = row_rule(view, option)?;
            let (title, effect, cost) = if option == "attack" {
                (
                    "Attack · Operation",
                    "Activate all friendly Guerrillas and roll. On success, remove or close two targeted enemy pieces if possible. On a 1, then place an Available Guerrilla.",
                    format!(
                        "1 Resource per space · 26July has {m26}. A transfer can fund the Operation."
                    ),
                )
            } else {
                (
                    "Ambush",
                    "In a paid Attack space, activate one Underground Guerrilla. Succeed without rolling. Remove or close two targeted enemy pieces if possible, then place an Available Guerrilla.",
                    free,
                )
            };
            Briefing {
                option: option.into(),
                title: title.into(),
                rule,
                entries: vec![
                    entry("PURPOSE", effect),
                    entry("COST", cost),
                    entry("NEXT", second_after_operation(view)),
                ],
                rules: format!("Rules: {rule}, {NEXT_RULE}."),
            }
        }
        "rally" => rally(view, m26)?,
        "rally:infiltrate" | "march:infiltrate" => {
            let rule = row_rule(view, option)?;
            let when = if option == "rally:infiltrate" {
                "Available in Rally before Finish. Early Infiltrate needs the Resource for the first Rally space."
            } else {
                "Available in March before Finish. Committing planned groups can open a new target."
            };
            Briefing {
                option: option.into(),
                title: "Infiltrate".into(),
                rule,
                entries: vec![
                    entry(
                        "PURPOSE",
                        "Removes 1 Police or, if none, 1 Troop, optionally replacing it with an Available Underground Guerrilla. The space needs no Support and an Underground 26July Guerrilla here or adjacent.",
                    ),
                    entry("WHEN", when),
                    entry("COST", free),
                    entry(
                        "NEXT",
                        next_on_card_17(view, |second| {
                            format!(
                                "{second}, 2nd Eligible: Pass, a Limited Operation, or the Event."
                            )
                        }),
                    ),
                ],
                rules: format!("Rules: {rule}, {NEXT_RULE}."),
            }
        }
        "march" => {
            let rule = row_rule(view, option)?;
            Briefing {
                option: option.into(),
                title: "March · Operation".into(),
                rule,
                entries: vec![
                    entry(
                        "PURPOSE",
                        "Move 26July Guerrillas into adjacent spaces. A group may Activate on arrival.",
                    ),
                    entry(
                        "COST",
                        format!(
                            "1 Resource per City or Province destination, 0 per economic center · 26July has {m26}."
                        ),
                    ),
                    entry("NEXT", second_after_operation(view)),
                ],
                rules: format!("Rules: {rule}, {NEXT_RULE}."),
            }
        }
        _ => return None,
    })
}

#[cfg(test)]
const ADVICE_WORDS: &[&str] = &[
    "should",
    "recommend",
    "best",
    "better",
    "consider",
    "advis",
    "suggest",
    "worth",
    "you ",
    "your ",
];

/// Returns the first non-neutral or advisory token found at a word start in `text`, if
/// any (#551 retro). Word-start matching keeps neutral prefixes like `"reconsider"` out
/// while catching standalone `"consider"`, `"you "`, `"your "`, and advice words.
#[cfg(test)]
pub(super) fn advice_word(text: &str) -> Option<&'static str> {
    let lower = text.to_lowercase();
    let bytes = lower.as_bytes();
    ADVICE_WORDS.iter().copied().find(|word| {
        let mut from = 0;
        while let Some(rel) = lower[from..].find(word) {
            let at = from + rel;
            if at == 0 || !bytes[at - 1].is_ascii_alphabetic() {
                return true;
            }
            from = at + 1;
        }
        false
    })
}

#[cfg(test)]
mod tests {
    use super::super::choice::{TAG_TEXT_W, VALUES, fig, title_column};
    use super::super::emblems::{Naming, segments_after};
    use super::super::lettering::{Face, width};
    use super::*;
    use crate::Game;

    fn text(briefing: &Briefing) -> String {
        briefing
            .entries
            .iter()
            .map(|e| format!("{}: {}", e.label, e.text))
            .chain([briefing.title.clone(), briefing.rules.clone()])
            .collect::<Vec<_>>()
            .join(" | ")
    }

    /// The items of `option`'s result list under `heading`.
    fn items(view: &Observation, option: &str, heading: &str) -> Vec<String> {
        content(view, option)
            .unwrap()
            .entries
            .into_iter()
            .find(|e| e.label == heading && e.kind != LineKind::RuleNote)
            .unwrap_or_else(|| panic!("{option} has no {heading} list"))
            .items
    }

    fn get(view: &Observation, option: &str, label: &str) -> String {
        content(view, option)
            .unwrap()
            .entries
            .into_iter()
            .find(|e| e.label == label)
            .unwrap_or_else(|| panic!("{option} has no {label}"))
            .text
    }

    const OPTIONS: [&str; 11] = [
        "pass",
        "event:unshaded",
        "event:shaded",
        "rally",
        "rally:infiltrate",
        "march",
        "march:infiltrate",
        "attack",
        "attack:ambush",
        "terror",
        "terror:kidnap",
    ];

    /// Every listed option has a briefing with a purpose, a cost against current
    /// Resources, Directorio's next options and a rule reference.
    #[test]
    fn every_listed_option_is_briefed() {
        let view = Game::opening().observe();
        let listed: Vec<_> = view
            .choices
            .iter()
            .map(|c| c.id.split_once(':').unwrap().1.to_owned())
            .collect();
        assert_eq!(listed, OPTIONS);
        for option in OPTIONS {
            let b = content(&view, option).unwrap();
            let labels: Vec<_> = b.entries.iter().map(|e| e.label.as_str()).collect();
            // Pass states its commit ON COMMIT and who decides next in its rule notes
            // (spec #353); the absent options keep NEXT.
            let next = if option == "pass" {
                "ON COMMIT"
            } else {
                "NEXT"
            };
            for label in ["PURPOSE", "COST", next] {
                assert!(labels.contains(&label), "{option}: {labels:?}");
            }
            assert!(b.rule.starts_with("R "), "{option}");
            assert!(b.rules.contains(b.rule), "{option}");
            assert!(
                text(&b).contains("Directorio"),
                "{option} names Directorio's options"
            );
        }
    }

    /// From a recorded start 26July's briefings name the faction that follows it there, or
    /// say that none does (#787).
    #[test]
    fn briefings_name_whoever_follows_from_the_start() {
        for (eligible, follows) in [
            ([true, true, false, true], "Government"),
            ([false, true, false, true], "Syndicate"),
            ([false, true, false, false], "No Eligible faction follows"),
        ] {
            let mut start = crate::Start::prepared(5);
            start.eligible = eligible;
            let view = start.game().unwrap().observe();
            for option in OPTIONS {
                let briefing = content(&view, option).unwrap();
                let words = text(&briefing);
                assert!(words.contains(follows), "{option}: {words}");
                assert!(!words.contains("Directorio, 2nd"), "{option}: {words}");
            }
        }
    }

    /// R 2.3.3: +1 Resource (0 → 1), 26July stays Eligible, Directorio becomes 1st
    /// Eligible with every 1st Eligible option (R 2.3.4). Since #360 the commit is an
    /// ON COMMIT list of the authority's items, one effect each, and what stays
    /// unchanged and who decides next are rule notes after it.
    #[test]
    fn pass_keeps_its_exact_numbers() {
        let view = Game::opening().observe();
        assert_eq!(get(&view, "pass", "COST"), "None · 26July has 0.");
        let pass = content(&view, "pass").unwrap();
        let kinds: Vec<_> = pass
            .entries
            .iter()
            .map(|e| (e.label.as_str(), e.kind))
            .collect();
        assert_eq!(
            kinds,
            [
                ("ON COMMIT", LineKind::ON_COMMIT),
                ("PURPOSE", LineKind::RuleNote),
                ("COST", LineKind::RuleNote),
            ]
        );
        // 26July starts with 0 Resources; Pass records it in the Pass box (R 2.3.3).
        assert_eq!(
            pass.entries[0].items,
            [
                "26July Resources 0 → 1",
                "Records Pass (R 2.3.3)",
                "26July stays Eligible for card 18",
            ]
        );
        assert_eq!(
            pass.rules,
            "Standings and Control unchanged. Directorio becomes 1st Eligible: Pass, Operation (with or without a Special Activity) or Event. Rules: R 1.8, 2.3.3, R 2.3.4."
        );
        // The next faction is the preview's, not a fixed sentence: changed there, the
        // notes follow; without a preview they name no next faction and list nothing.
        let mut changed = view.clone();
        let pass = changed
            .choices
            .iter_mut()
            .find(|c| c.action() == "pass")
            .unwrap();
        let preview = pass.preview.as_mut().unwrap();
        preview.next.as_mut().unwrap().faction = Faction::Syndicate;
        let rules = content(&changed, "pass").unwrap().rules;
        assert!(rules.contains("Syndicate becomes 1st Eligible"), "{rules}");
        assert!(!rules.contains("Directorio"), "{rules}");
        let pass = changed
            .choices
            .iter_mut()
            .find(|c| c.action() == "pass")
            .unwrap();
        pass.preview = None;
        let without_preview = content(&changed, "pass").unwrap();
        assert!(
            without_preview
                .entries
                .iter()
                .all(|e| e.kind != LineKind::ON_COMMIT)
        );
        assert!(!without_preview.rules.contains("Directorio"));
    }

    /// The owner's refinement: Operation briefings are general. They name no
    /// province and give no space's computed result.
    #[test]
    fn operation_briefings_name_no_place_and_no_space_result() {
        let view = Game::opening().observe();
        for option in OPTIONS
            .iter()
            .filter(|o| !matches!(**o, "pass" | "event:shaded"))
        {
            let words = text(&content(&view, option).unwrap());
            for place in [
                "Santiago",
                "Oriente",
                "Sierra",
                "Havana",
                "Camagüey",
                "Las Villas",
                "Matanzas",
                "Pinar",
                "La Habana",
            ] {
                assert!(!words.contains(place), "{option} names {place}: {words}");
            }
            assert!(!words.contains("margin"), "{option}: {words}");
        }
    }

    #[test]
    fn briefings_recommend_no_move() {
        let mut game = Game::opening();
        let mut views = vec![game.observe()];
        game.submit(Faction::M26, 0, "0:terror").unwrap();
        views.push(game.observe());
        for view in &views {
            for option in OPTIONS {
                let words = text(&content(view, option).unwrap());
                if let Some(advice) = advice_word(&words) {
                    panic!("{option}: {advice} in {words}");
                }
            }
        }
    }

    fn step(game: &mut Game, action: &str) {
        let view = game.observe();
        let id = format!("{}:{action}", view.revision);
        game.submit(view.owner, view.revision, &id).unwrap();
    }

    #[test]
    fn assault_side_choices_show_the_rules_that_govern_them() {
        let mut game = crate::terror_chosen(Game::opening_with_seed(2));
        for action in [
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "end-terror",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
            "government:assault",
        ] {
            step(&mut game, action);
        }
        let view = game.observe();
        for (action, rule, label) in [
            ("transfer", "R 1.5.1, 1.8", "GIVER'S DECISION"),
            ("remove", "R 1.4.1", "VOLUNTARY REMOVAL"),
        ] {
            let briefing = content(&view, action).unwrap();
            assert_eq!(briefing.rule, rule);
            assert_eq!(briefing.entries[0].label, label);
        }
        // Nothing paid yet: no DONE list, and Finish is refused until a space is paid,
        // since executing nothing in any space is no Operation (R 2.3.4, 3.1, 4.1, the
        // developer's clarification; #563).
        let finish = content(&view, "end-assault").unwrap();
        assert_eq!(finish.rule, "R 2.3.4, 3.1, 4.1");
        let said: Vec<_> = finish.entries.iter().map(|e| e.text.as_str()).collect();
        assert!(
            said.iter().any(|text| text.starts_with(
                "Pay for a space on the map before finishing Assault (developer clarification, #563)."
            )),
            "{said:?}"
        );
        assert!(
            said.iter().all(|text| !text.contains("zero-space")),
            "{said:?}"
        );
        // Once a space is paid, Finish records Operation Only (R 2.3.4), and
        // Government, having executed an Operation, becomes Ineligible for card 19
        // (R 2.3.7), as Finish Construct states Syndicate's.
        for action in ["transfer", "ask:3:1", "authorize:1", "assault:havana:none"] {
            step(&mut game, action);
        }
        let view = game.observe();
        let finish = content(&view, "end-assault").unwrap();
        assert_eq!(finish.rule, "R 2.3.4");
        assert_eq!(finish.entries[0].kind, LineKind::DoneResult);
        let commit = finish
            .entries
            .iter()
            .find(|e| e.kind == LineKind::ON_COMMIT)
            .expect("an ON COMMIT list");
        assert_eq!(
            commit.items,
            [
                "Records Operation Only (R 2.3.4)",
                "Government becomes Ineligible for card 19"
            ]
        );
    }

    /// Cost and Kidnap's range follow current Resources, before and after a transfer,
    /// a Terror and a removal. Worked from the rules baseline: 26July has 0 and
    /// Government 6 at the start; Government gives 2 (6 → 4, 0 → 2); a Terror pays 1
    /// (2 → 1); a die 1–6 takes at most what Government has (R 4.3.3). Removing a
    /// Santiago Guerrilla leaves 1 Guerrilla against 1 Police, so Kidnap is no longer
    /// possible there (R 4.3.3: more 26July Guerrillas than Police).
    #[test]
    fn values_follow_current_resources() {
        let mut game = Game::opening();
        let view = game.observe();
        assert!(get(&view, "terror", "COST").contains("26July has 0."));
        // Before Kidnap opens, what the roll would take is a rule note under ROLL, in
        // the authority's words: a die 1–6 against Government's 6 takes 1–6, at least
        // 1 (R 4.3.3). Opening Kidnap commits no roll, so it lists nothing ON COMMIT
        // (the final review's S2).
        assert_eq!(
            get(&view, "terror:kidnap", "ROLL"),
            "26July takes 1–6 Resources from Government by the die, at least 1"
        );
        step(&mut game, "terror");
        for action in ["transfer", "ask:0:2", "authorize:2"] {
            step(&mut game, action);
        }
        let view = game.observe();
        assert_eq!(view.resources, [4, 2, 5, 15]);
        assert!(get(&view, "terror", "COST").contains("26July has 2."));
        assert_eq!(
            get(&view, "terror:kidnap", "ROLL"),
            "26July takes 1–4 Resources from Government by the die, at least 1"
        );
        step(&mut game, "terror:oriente");
        let view = game.observe();
        assert!(get(&view, "terror", "COST").contains("26July has 1."));
        for action in ["remove", "remove:santiago:underground:1", "done-removal"] {
            step(&mut game, action);
        }
        let view = game.observe();
        let result = get(&view, "terror:kidnap", "STATUS");
        assert_eq!(
            result,
            "Unavailable now. 1 Underground Guerrilla vs 1 Police; must outnumber."
        );
        let kidnap = view
            .choices
            .iter()
            .find(|c| c.id.ends_with(":kidnap"))
            .unwrap();
        assert!(!kidnap.supported);
        assert!(
            kidnap
                .explanation
                .starts_with("1 Underground Guerrilla vs 1 Police;")
        );
    }

    /// The 0577 review's item 5: Kidnap's result is the rules authority's, never the
    /// tag's own sentence. Before the roll, the roll's preview is the ON COMMIT list:
    /// a die 1–6 against Government's 6 takes 1–6, at least 1 (R 4.3.3), and rolling
    /// before Santiago's Terror reserves its Resource and Guerrilla (the accepted
    /// commitment policy). Once rolled it is a DONE item: seed 3 rolls 4 (#8's faces),
    /// so Government pays 4. The list comes before the labelled rule notes.
    #[test]
    fn kidnap_s_result_is_on_commit_before_the_roll_and_done_after() {
        let mut game = crate::terror_chosen(Game::opening_with_seed(3));
        step(&mut game, "kidnap");
        let view = game.observe();
        assert_eq!(
            items(&view, "terror:kidnap", "ON COMMIT"),
            [
                "26July takes 1–6 Resources from Government by the die, at least 1",
                "1 Resource and Santiago's last Underground Guerrilla reserved for its Terror (accepted commitment policy, local)",
            ]
        );
        step(&mut game, "kidnap:roll");
        let view = game.observe();
        assert_eq!(
            items(&view, "terror:kidnap", "DONE"),
            ["Kidnap in Santiago de Cuba · rolled 4 · Government paid 4 Resources"]
        );
        let briefing = content(&view, "terror:kidnap").unwrap();
        assert_eq!(briefing.entries[0].kind, LineKind::DoneResult);
        assert!(
            briefing.entries[1..]
                .iter()
                .all(|e| e.kind == LineKind::RuleNote)
        );
        assert!(briefing.entries.iter().all(|e| e.label != "RESULT"));
    }

    #[test]
    fn value_lines_fit_the_column() {
        let mut game = Game::opening();
        let mut views = vec![game.observe()];
        game.submit(Faction::M26, 0, "0:terror").unwrap();
        views.push(game.observe());
        for view in &views {
            for option in OPTIONS {
                let b = content(view, option).unwrap();
                for (line, seen, face) in value_lines(&b) {
                    let drawn = VALUES.width_in(face, &line, &seen);
                    assert!(drawn <= VALUES.width, "{line}: {drawn}");
                }
            }
        }
    }

    /// Each value line of a briefing as the tag breaks it, with the factions
    /// mentioned before the line (#60's first mention) and the face it draws in: a
    /// rule note in Lato Italic, an instruction in Regular. In drawing order.
    fn value_lines(briefing: &Briefing) -> Vec<(String, [bool; 4], Face)> {
        let mut seen = [false; 4];
        let mut out = vec![];
        for e in &briefing.entries {
            let face = if e.kind == LineKind::RuleNote {
                Face::Italic
            } else {
                Face::Regular
            };
            for line in VALUES.lines_in(face, &e.text, &seen) {
                out.push((line.clone(), seen, face));
                segments_after(&line, Naming::FirstMention, false, &mut seen);
            }
        }
        out
    }

    /// #358: the briefings of Profit · Place N Cash and Profit · Close N Casinos (+X)
    /// list each effect as an ON COMMIT item where RESULT stood, "Profit is then used
    /// …" last, with no "At once:" and no doubled punctuation. The position is the
    /// #349 photographs' (Santiago de Cuba and Pinar del Río paid); the photographed
    /// Close briefing read "At once: Syndicate Resources 6 → 15 · open Casinos 3 → 0 ·
    /// Pinar del Río: Control → none · La Habana: Control → none · margin -24 →
    /// -15.. Profit is then used …". A Profit committed before any payment adds the
    /// rule note on what Construct still owes, as the briefing's rules line.
    #[test]
    fn profit_s_commit_briefings_list_each_effect_on_commit() {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        let decide = |game: &mut Game, action: &str| {
            let view = game.observe();
            let id = format!("{}:{action}", view.revision);
            let owner = (view.choices.iter().find(|c| c.id == id)).map_or(view.owner, |c| c.owner);
            game.submit(owner, view.revision, &id)
                .unwrap_or_else(|e| panic!("{id}: {e}"));
        };
        for action in crate::game::the_twelve::HAVANA_TIE_ACTIONS.iter().chain(&[
            "event:shaded",
            "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
            "syndicate:construct-profit",
        ]) {
            decide(&mut game, action);
        }
        let mut early = game.clone();
        for action in [
            "construct:santiago:place",
            "construct:pinar-del-rio:place",
            "profit",
            "profit:place:havana:syndicate:underground",
        ] {
            decide(&mut game, action);
        }
        let used = "Profit is then used for this action (R 4.1, 4.5.1)";
        let on_commit = |view: &Observation| {
            let briefing = content(view, "profit:commit").unwrap();
            let [entry] = briefing.entries.as_slice() else {
                panic!("{:?}", briefing.entries)
            };
            assert_eq!(entry.label, "ON COMMIT");
            assert_eq!(entry.kind, LineKind::ON_COMMIT);
            assert_eq!(entry.text, "");
            for item in &entry.items {
                assert!(!item.contains("..") && !item.contains("At once"), "{item}");
                assert!(item.starts_with(char::is_uppercase), "{item}");
            }
            (briefing.title, entry.items.clone(), briefing.rules)
        };
        assert_eq!(
            on_commit(&game.observe()),
            (
                "Profit · Place 1 Cash".to_owned(),
                vec![
                    "Syndicate holds 1 Cash in Havana".to_owned(),
                    "Cash Available 4 → 3".to_owned(),
                    used.to_owned()
                ],
                String::new()
            )
        );
        for action in [
            "profit:side:close",
            "profit:close:la-habana:casino:1",
            "profit:close:pinar-del-rio:casino:1",
            "profit:close:havana:casino:1",
        ] {
            decide(&mut game, action);
        }
        assert_eq!(
            on_commit(&game.observe()),
            (
                "Profit · Close 3 Casinos (+9)".to_owned(),
                [
                    "Syndicate Resources 6 → 15",
                    "Open Casinos 3 → 0",
                    "Pinar del Río: Syndicate Control → none",
                    "La Habana: Syndicate Control → none",
                    "Syndicate margin -24 → -15",
                    used,
                ]
                .map(str::to_owned)
                .to_vec(),
                String::new()
            )
        );
        // Committed before any payment, the commit notes what Construct still owes.
        for action in ["profit", "profit:place:havana:syndicate:underground"] {
            decide(&mut early, action);
        }
        let (_, _, rules) = on_commit(&early.observe());
        assert_eq!(
            rules,
            "Construct must then pay for a space before Finish (R 4.1)."
        );
    }

    /// #353 finding 4: in both Construct briefings on card 20, "Government- or" ended
    /// a line with room to spare and "Syndicate-controlled" started the next. Broken
    /// by drawn width, the line holding "Government- or" takes "Syndicate-controlled"
    /// where it fits, and otherwise "Syndicate-", breaking after the compound's hyphen
    /// as UAX #14 allows (corrections item 11), where that fits.
    /// #358 review, item 1: in Profit mode the side switch, a selected item and Leave
    /// change only the selection, so their briefings are no results: each is an
    /// instruction under SELECTION, and only the commit lists ON COMMIT (card 20, the
    /// #349 position, Havana's Syndicate Guerrilla selected on the Place Cash side).
    #[test]
    fn profit_mode_s_selection_rows_are_instructions() {
        let mut game = card_20();
        for action in [
            "syndicate:construct-profit",
            "construct:santiago:place",
            "profit",
            "profit:place:havana:syndicate:underground",
        ] {
            play(&mut game, action);
        }
        let view = game.observe();
        let rows: Vec<&str> = view
            .choices
            .iter()
            .filter(|c| c.site.is_none())
            .map(|c| c.action())
            .collect();
        for row in ["profit:side:close", "profit:leave"] {
            assert!(rows.contains(&row), "{rows:?}");
        }
        for row in rows {
            let briefing = content(&view, row).unwrap();
            assert!(
                briefing.entries.iter().all(|e| e.label != "RESULT"),
                "{row}"
            );
            let [entry] = briefing.entries.as_slice() else {
                panic!("{row}: {:?}", briefing.entries)
            };
            if row == "profit:commit" {
                assert_eq!(entry.kind, LineKind::ON_COMMIT, "{row}");
            } else {
                assert_eq!(
                    (entry.label.as_str(), entry.kind),
                    ("SELECTION", LineKind::Instruction),
                    "{row}"
                );
            }
        }
    }

    #[test]
    fn card_20_s_construct_briefings_fill_the_line_after_government_or() {
        let view = card_20().observe();
        for option in ["syndicate:construct", "syndicate:construct-profit"] {
            let briefing = content(&view, option).unwrap();
            let lines = value_lines(&briefing);
            let at = lines
                .iter()
                .position(|(line, _, _)| line.contains("Government- or"))
                .unwrap_or_else(|| panic!("{option}: {lines:?}"));
            let (line, seen, face) = &lines[at];
            let fits =
                |more: &str| VALUES.width_in(*face, &format!("{line}{more}"), seen) <= VALUES.width;
            assert!(fits(""), "{line}");
            let next = &lines[at + 1].0;
            if line.ends_with("Government- or Syndicate-") {
                assert!(next.starts_with("controlled City or Province"), "{next}");
                assert!(!fits("controlled"), "{option}: {line}controlled fits");
            } else {
                assert!(
                    line.contains("Government- or Syndicate-controlled"),
                    "{option}: {lines:?}"
                );
            }
        }
        // The owner's photograph: the Construct briefing's first line ended at
        // "Government- or" with room to spare. It now ends with "Syndicate-".
        let construct = content(&view, "syndicate:construct").unwrap();
        assert_eq!(
            value_lines(&construct)[0].0,
            "Pay 5 Resources per distinct Government- or Syndicate-"
        );
    }

    fn play(game: &mut Game, action: &str) {
        let view = game.observe();
        let id = format!("{}:{action}", view.revision);
        let owner = (view.choices.iter().find(|c| c.id == id)).map_or(view.owner, |c| c.owner);
        game.submit(owner, view.revision, &id)
            .unwrap_or_else(|e| panic!("{id}: {e}"));
    }

    /// #510, defect 2: Raúl's Pass briefing keeps the Pass's own rule notes: its
    /// income and handoff (R 1.8, 2.3.3) and, at 49 Resources, the cap first.
    #[test]
    fn raul_pass_briefing_states_its_income_and_the_cap() {
        let mut game = Game::raul_fixture();
        let rules = |game: &Game| {
            content(&game.observe(), "pass")
                .expect("Raúl's Pass briefing")
                .rules
        };
        let income =
            "Pass gains 1 Resource, up to 49. Syndicate becomes 1st Eligible (R 1.8, 2.3.3).";
        assert_eq!(rules(&game), income);
        game.resources[Faction::M26.index()] = 49;
        assert_eq!(
            rules(&game),
            format!(
                "26July is already at the 49-Resource cap, so its balance stays at 49 (R 1.8). {income}"
            )
        );
    }

    /// Card 20's decision: Syndicate, 2nd Eligible after The Twelve's Havana tie.
    fn card_20() -> Game {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in crate::game::the_twelve::HAVANA_TIE_ACTIONS.iter().chain(&[
            "event:shaded",
            "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
        ]) {
            play(&mut game, action);
        }
        game
    }

    /// Every briefing of every option listed in played positions: 26July's opening
    /// choice, its Terror execution tag and tabs, card 20's decision, Syndicate's
    /// Construct with Profit, before and in Profit mode, and card 21's shaded Fangio
    /// commit.
    fn played_briefings() -> Vec<Briefing> {
        let mut views = vec![Game::opening().observe()];
        let mut game = Game::opening();
        play(&mut game, "terror");
        views.push(game.observe());
        let mut game = card_20();
        views.push(game.observe());
        for action in [
            "syndicate:construct-profit",
            "construct:las-villas:place",
            "profit",
        ] {
            play(&mut game, action);
            views.push(game.observe());
        }
        let mut game = card_20();
        for action in [
            "syndicate:construct",
            "construct:las-villas:place",
            "end-construct",
            "advance-card",
            "event:shaded",
            "fangio:shaded:open:las-villas",
            "fangio:shaded:cash:havana:directorio:underground",
        ] {
            play(&mut game, action);
        }
        views.push(game.observe());
        let ui = super::super::Interface::default();
        let mut out = vec![];
        for view in &views {
            let options = (view.choices.iter())
                .map(|c| c.id.split_once(':').unwrap().1.to_owned())
                .chain(OPTIONS.map(str::to_owned));
            for option in options {
                out.extend(content(view, &option));
                out.extend(super::super::execution::tag(view, &ui, &option));
            }
        }
        out
    }

    /// How wide a rule reference draws beside its title.
    fn reference_width(rule: &str) -> f32 {
        width(rule, fig::RULE_REF_SIZE, Naming::Names, &[false; 4])
    }

    /// The title's lines as the tag draws them, each with its drawn width.
    fn title_lines(b: &Briefing) -> Vec<(String, f32)> {
        let column = title_column(b.rule);
        (column.lines(&b.title, &[false; 4]).into_iter())
            .map(|line| {
                let drawn = column.width(&line, &[false; 4]);
                (line, drawn)
            })
            .collect()
    }

    /// #355: a briefing's title never runs over its rule reference. Every line of
    /// the title ends a gap before the reference's drawn width, which stands
    /// right-aligned on the first line, and the lines hold the whole title with no
    /// word alone on one. The titles named below are among the longest in play; card
    /// 21's Fangio commit, which wraps, is pinned in
    /// `the_fangio_commit_title_wraps_beside_its_rule`.
    #[test]
    fn no_title_crosses_its_rule_reference() {
        let briefings = played_briefings();
        for (title, rule) in [
            ("Construct · Operation", "R 3.3.5"),
            ("Construct · with Profit", "R 3.3.5, 4.5.1"),
            ("Kidnap · Santiago · Special Activity", "R 4.1, 4.3.3"),
        ] {
            assert!(
                (briefings.iter()).any(|b| b.title == title && b.rule == rule),
                "{title} | {rule} is not briefed"
            );
        }
        for b in &briefings {
            let reference = reference_width(b.rule);
            let lines = title_lines(b);
            for (line, drawn) in &lines {
                assert!(
                    drawn + fig::TITLE_GAP + reference <= TAG_TEXT_W,
                    "{line:?} ({drawn}) crosses {:?} ({reference})",
                    b.rule
                );
                if lines.len() > 1 {
                    assert!(line.contains(' '), "{:?} strands {line:?}", b.title);
                }
            }
            let whole: Vec<_> = lines.iter().map(|(line, _)| line.as_str()).collect();
            assert_eq!(whole.join(" "), b.title);
        }
    }

    /// #355, the example in `art/atlas/CHOICE.md`: card 21's shaded Fangio commit wraps
    /// its title beside its rule, with two words or more on each line.
    #[test]
    fn the_fangio_commit_title_wraps_beside_its_rule() {
        let briefings = played_briefings();
        let title = "Fangio · Open 1 Casino, Place 1 Cash";
        let fangio = (briefings.iter().find(|b| b.title == title)).expect("the commit is briefed");
        assert_eq!(fangio.rule, "R 1.4.4, 4.5.2, 5.1.3");
        let lines: Vec<_> = (title_lines(fangio).into_iter())
            .map(|(line, _)| line)
            .collect();
        assert_eq!(lines, ["Fangio · Open 1 Casino,", "Place 1 Cash"]);
    }

    /// #355: a title as wide as the tag wraps onto further lines, each with two words
    /// or more, and its first line still ends before the reference, which stays on it.
    #[test]
    fn a_title_as_wide_as_the_tag_wraps_beside_its_reference() {
        let mut briefing = content(&card_20().observe(), "syndicate:construct").unwrap();
        briefing.title = format!("{} · Construct · with Profit", briefing.title);
        let column = title_column(briefing.rule);
        let whole = column.width(&briefing.title, &[false; 4]);
        assert!(whole >= TAG_TEXT_W, "{whole}");
        let lines = title_lines(&briefing);
        assert!(lines.len() >= 2, "{lines:?}");
        let reference = reference_width(briefing.rule);
        assert!(lines[0].1 + fig::TITLE_GAP + reference <= TAG_TEXT_W);
        assert!(
            lines.iter().all(|(line, _)| line.contains(' ')),
            "{lines:?}"
        );
    }

    /// #508: an option's briefing is headed by the rule its choice carries, and its body
    /// says the choice's own words without opening on a citation or repeating the
    /// header's.
    fn assert_cited_in_the_header_alone(view: &Observation, option: &str, rule: &str) {
        let choice = listed(view, option).unwrap_or_else(|| panic!("{option} is not offered"));
        assert_eq!(choice.rule, rule);
        let briefing = content(view, option).unwrap_or_else(|| panic!("{option} has no briefing"));
        assert_eq!(briefing.rule, rule);
        let body = said(choice);
        assert!(
            briefing.entries.iter().any(|e| e.text == body),
            "{option} does not say {body:?}: {:?}",
            briefing.entries
        );
        for text in (briefing.entries.iter()).flat_map(|e| std::iter::once(&e.text).chain(&e.items))
        {
            assert!(
                !text.starts_with("R "),
                "{option}: {text:?} opens on a citation"
            );
            assert!(!text.contains(rule), "{option}: {text:?} repeats {rule}");
        }
    }

    /// #508: after 26July's opening Pass, and again on card 21, Directorio's Subvert is
    /// cited R 4.1, 4.4.1 in its briefing's header alone.
    #[test]
    fn directorio_subvert_cites_its_rule_in_the_header_alone() {
        let mut game = Game::opening();
        game.submit(Faction::M26, 0, "0:pass").unwrap();
        assert_cited_in_the_header_alone(&game.observe(), "directorio:subvert", "R 4.1, 4.4.1");

        let mut game = card_20();
        for action in [
            "syndicate:construct",
            "construct:las-villas:place",
            "end-construct",
            "advance-card",
            "event:unshaded",
            "fangio:shift:havana",
        ] {
            game.apply(action).unwrap();
        }
        let view = game.observe();
        assert_eq!(view.current_card, 21);
        assert_cited_in_the_header_alone(&view, "directorio:subvert", "R 4.1, 4.4.1");
    }

    /// #433 spec review: card 21 `directorio:pass` briefing at the 49-Resource cap omits the
    /// unchanged `49 → 49` Resource commit line and includes the R 1.8 cap rule note.
    #[test]
    fn card_21_directorio_pass_briefing_at_49_cap_shows_cap_note_and_omits_unchanged_resources() {
        let mut game = card_20();
        for action in [
            "syndicate:construct",
            "construct:las-villas:place",
            "end-construct",
            "advance-card",
            "event:unshaded",
            "fangio:shift:havana",
        ] {
            game.apply(action).unwrap();
        }
        game.resources[Faction::Directorio.index()] = 49;
        let briefing = content(&game.observe(), "directorio:pass").expect("Pass briefing");
        assert_eq!(briefing.rule, "R 1.8, 2.3.3, 2.3.7");
        let on_commit = briefing
            .entries
            .iter()
            .find(|e| e.kind.is_on_commit())
            .expect("ON COMMIT list");
        assert!(
            on_commit
                .items
                .iter()
                .all(|item| !item.contains("Resources")),
            "unchanged 49 → 49 Resource line must be omitted: {:?}",
            on_commit.items
        );
        assert!(
            on_commit
                .items
                .iter()
                .any(|item| item == "Records Pass (R 2.3.3)"),
            "{:?}",
            on_commit.items
        );
        assert!(
            briefing.rules.contains("49-Resource cap"),
            "{}",
            briefing.rules
        );
    }

    /// #503 review fix: Syndicate executing card 17 shaded Event gets Event and side-decision
    /// briefings (`R 5.1, 5.2`, `R 1.5.1`, `R 1.4.1, 1.4.5` / `PIECE MANAGEMENT`), never
    /// Construct briefings (`R 2.3.4, 3.3.5`).
    #[test]
    fn card_17_syndicate_shaded_event_uses_event_and_piece_management_briefings() {
        let mut game = Game::opening_with_seed(5);
        for action in ["pass", "directorio:pass", "government:pass", "event:shaded"] {
            game.apply(action).unwrap();
        }
        let view = game.observe();
        let resolve = content(&view, "resolve-shaded").expect("resolve-shaded briefing");
        assert_eq!(resolve.rule, "R 5.1, 5.2");
        assert!(
            resolve.entries.iter().any(|e| e.label == "EVENT EFFECT"),
            "{:?}",
            resolve.entries
        );
        assert!(
            resolve.entries.iter().any(|e| e.label == "ON COMMIT"),
            "{:?}",
            resolve.entries
        );

        let transfer = content(&view, "transfer").expect("transfer briefing");
        assert_eq!(transfer.rule, "R 1.5.1, 1.8");
        assert_eq!(transfer.entries[0].label, "GIVER'S DECISION");

        let remove = content(&view, "remove").expect("remove briefing");
        assert_eq!(remove.rule, "R 1.4.1, 1.4.5");
        assert_eq!(remove.entries[0].label, "PIECE MANAGEMENT");

        game.apply("remove").unwrap();
        let done = content(&game.observe(), "done-removal").expect("done-removal briefing");
        assert_eq!(done.rule, "R 1.4.1, 1.4.5");
        assert_eq!(done.entries[0].label, "PIECE MANAGEMENT");
    }

    #[test]
    fn card_17_opening_unshaded_and_syndicate_beneficiary_use_live_briefings() {
        let opening = Game::opening_with_seed(5).observe();
        let unshaded = content(&opening, "event:unshaded").expect("opening unshaded briefing");
        assert_eq!(unshaded.title, "Alberto Bayo · unshaded");
        assert_eq!(unshaded.rule, "R 2.3.4, 5.2");
        assert!(
            unshaded.entries.iter().all(|e| e.label != "STATUS"),
            "live unshaded briefing must not carry absent STATUS: {:?}",
            unshaded.entries
        );

        let mut game = Game::opening_with_seed(5);
        for action in [
            "pass",
            "directorio:pass",
            "government:pass",
            "event:unshaded",
        ] {
            game.apply(action).unwrap();
        }
        let view = game.observe();
        let m26_ben =
            content(&view, "rally:beneficiary:26july").expect("26July beneficiary briefing");
        assert_eq!(m26_ben.rule, "R 5.1");
        assert_eq!(m26_ben.entries[0].label, "QUALIFYING BASE SPACES");
        let remove = content(&view, "remove").expect("Syndicate manage briefing");
        assert_eq!(remove.rule, "R 1.4.1, 1.4.5");
        assert_eq!(remove.entries[0].label, "PIECE MANAGEMENT");
    }
}
