//! Briefings for 26July's options as 1st Eligible on card 17, as the selected AC-B
//! briefing tag shows them (`art/atlas/CHOICE.md`). Each says, in general terms, what
//! the option does in eligible spaces and why a faction takes it, its cost against
//! current Resources, what Directorio may do next, and the rules. They state facts
//! and never recommend a move (#58 story 7).
//!
//! The owner narrowed the briefings for #69 (#58, issuecomment-6940684089): they name
//! no province and compute no space's result, which the map popover previews (#72).
//! Pass keeps its exact numbers, from the rules authority's preview, since it involves
//! no space. Current Resources come from the observation; the wording only places them.
use super::results::LineKind;
use crate::game::CARD_17_UNSHADED;
use crate::{
    CARD_17_SHADED, Choice, Faction, Flip, KidnapStakes, Observation, Preview, ResultItem,
    TERROR_COST, resources,
};

/// One labelled entry: PURPOSE, COST, STEPS, RESULT, STATUS or NEXT, or a step's
/// preview entry (#84). `chips` are in-task remedies, drawn as HF-A remedy chips. A
/// result list (spec #353) has its kind, its heading as the label and the rules
/// authority's `items`, drawn as D · Ruled headings' list, and no text.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub(super) struct Entry {
    pub label: String,
    pub text: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub chips: Vec<String>,
    #[serde(rename = "line_kind", skip_serializing_if = "Option::is_none")]
    pub kind: Option<LineKind>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<String>,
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

pub(super) fn entry(label: impl Into<String>, text: impl Into<String>) -> Entry {
    Entry {
        label: label.into(),
        text: text.into(),
        chips: vec![],
        kind: None,
        items: vec![],
    }
}

/// A result list of `kind` under its heading, of the authority's `items`.
pub(super) fn list(kind: LineKind, items: &[ResultItem]) -> Entry {
    Entry {
        kind: Some(kind),
        items: items.iter().map(|item| item.text.clone()).collect(),
        ..entry(kind.heading().unwrap_or_default(), "")
    }
}

/// The choice listed now whose id ends with `:{action}`.
fn listed<'a>(view: &'a Observation, action: &str) -> Option<&'a Choice> {
    view.choices.iter().find(|c| c.action() == action)
}

/// "A, B or C".
fn either(options: &[String]) -> String {
    match options {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} or {last}", rest.join(", ")),
    }
}

const NOT_IN_TASK: &str =
    "Not in this task: listed so the option set is complete. It cannot be chosen here.";

fn card_17_second(view: &Observation) -> Faction {
    view.eligibility
        .second
        .expect("card 17 has a 2nd Eligible faction")
}

/// What the 2nd Eligible faction may do once 26July's action is recorded (R 2.3.4).
fn second_after_operation(view: &Observation) -> String {
    format!(
        "{}, 2nd Eligible: Pass or a Limited Operation; with a Special Activity, also card 17's Event (R 2.3.4).",
        card_17_second(view).name()
    )
}

fn second_after_event(view: &Observation) -> String {
    format!(
        "{}, 2nd Eligible: Pass, or an Operation with a Special Activity if desired (R 2.3.4).",
        card_17_second(view).name()
    )
}

fn pass(view: &Observation, m26: u8) -> Briefing {
    let preview: Option<&Preview> = listed(view, "pass").and_then(|c| c.preview.as_ref());
    let mut result = vec![];
    let next = preview.and_then(|p| p.next.as_ref());
    if let Some(preview) = preview {
        for change in &preview.resources {
            let gained = change.to.saturating_sub(change.from);
            result.push(format!(
                "+{} ({} → {}).",
                resources(gained),
                change.from,
                change.to
            ));
        }
        match preview.m26_next_card {
            Some(true) => result.push(format!("{} stays Eligible.", Faction::M26.name())),
            Some(false) => result.push(format!(
                "{} becomes Ineligible after this card.",
                Faction::M26.name()
            )),
            None => {}
        }
        if preview.standings.is_empty() && preview.control.is_empty() {
            result.push("Standings and Control unchanged.".into());
        }
    }
    let mut entries = vec![
        entry(
            "PURPOSE",
            "Takes no action on card 17 and gains a Resource.",
        ),
        entry("COST", format!("None · 26July has {m26}.")),
    ];
    if !result.is_empty() {
        entries.push(entry("RESULT", result.join(" ")));
    }
    let mut rules = "Rules: R 2.3.3, R 2.3.4.".to_owned();
    if let Some(next) = next {
        let faction = next.faction.name();
        entries.push(entry(
            "NEXT",
            format!(
                "{faction} becomes {}: {}. The task ends there.",
                next.role,
                either(&next.options)
            ),
        ));
        rules.push_str(&format!(
            " The task shows {faction}'s options without executing them."
        ));
    }
    Briefing {
        option: "pass".into(),
        title: "Pass".into(),
        rule: "R 2.3.3",
        entries,
        rules,
    }
}

fn terror(view: &Observation, m26: u8) -> Briefing {
    Briefing {
        option: "terror".into(),
        title: "Terror · Operation".into(),
        rule: "R 3.3.4",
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
                "Select spaces with an Underground 26July Guerrilla, each once. In each: pay, flip 1 Underground Guerrilla there to Active, place a Terror marker, shift 1 level toward Active Opposition. Each space's result is previewed before it commits.",
            ),
            entry(
                "NEXT",
                format!(
                    "{}, 2nd Eligible: Pass or a Limited Operation; after Kidnap, also card 17's Event (R 2.3.4).",
                    card_17_second(view).name()
                ),
            ),
        ],
        rules: "Rules: R 3.3.4, R 2.3.4. Going back to the action choice before the first effect is local policy.".into(),
    }
}

/// Kidnap's possible proceeds, from the rules authority's stakes when it offers them
/// (opening Kidnap and its roll); otherwise the authority's stakes in the observation
/// (R 4.3.3: a die 1–6, at most what Government has).
fn kidnap_result(view: &Observation) -> String {
    if let Some(roll) = &view.kidnap {
        return format!(
            "Rolled {}: Government gave {}.",
            roll.die,
            resources(roll.proceeds)
        );
    }
    let stakes = listed(view, "kidnap:roll")
        .or_else(|| listed(view, "kidnap"))
        .and_then(|c| c.preview.as_ref())
        .and_then(|p| p.kidnap.as_ref());
    if let Some(stakes) = stakes {
        return format!(
            "Proceeds {} while Government has {}; at least {}.",
            proceeds(stakes),
            stakes.government,
            stakes.minimum
        );
    }
    if let Some(choice) = listed(view, "kidnap").filter(|c| !c.supported) {
        // The rules authority's reason, without the space it names: its first sentence
        // compares the Guerrillas and Police there; its last says whether the Terror
        // Kidnap accompanies is still guaranteed.
        let first = choice
            .explanation
            .split_inclusive(". ")
            .next()
            .unwrap_or_default()
            .trim();
        let mut result = format!("Unavailable now. {first}");
        if !choice.explanation.contains("guaranteed feasible") {
            result.push_str(
                " The Terror it accompanies needs an Underground Guerrilla and guaranteed payment.",
            );
        }
        return result;
    }
    match &view.kidnap_stakes {
        Some(stakes) => format!(
            "Proceeds {} while Government has {}; at least {}.",
            proceeds(stakes),
            stakes.government,
            stakes.minimum
        ),
        None => "Not offered now.".into(),
    }
}

fn kidnap(view: &Observation, m26: u8) -> Briefing {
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
        entry("RESULT", kidnap_result(view)),
        entry(
            "NEXT",
            format!(
                "{} may then also take card 17's Event (R 2.3.4, 5.2). Shaded: {CARD_17_SHADED}",
                card_17_second(view).name()
            ),
        ),
    ];
    if view.action == crate::ActionChoice::Open {
        entries.insert(3, entry("STATUS", "Offered once Terror is chosen."));
    }
    Briefing {
        option: "terror:kidnap".into(),
        title: "Kidnap · Special Activity".into(),
        rule: "R 4.3.3",
        entries,
        rules: "Rules: R 4.1, R 4.3.3, R 2.3.4, R 5.2.".into(),
    }
}

/// An option listed but not in this task: what it is for, its cost, its status and
/// what Directorio could do after it.
fn absent(
    option: &str,
    title: &str,
    rule: &'static str,
    purpose: &str,
    cost: String,
    next: String,
) -> Briefing {
    Briefing {
        option: option.into(),
        title: format!("{title} · not in this task"),
        rule,
        entries: vec![
            entry("PURPOSE", purpose),
            entry("COST", cost),
            entry("STATUS", NOT_IN_TASK),
            entry("NEXT", next),
        ],
        rules: format!("Rules: {rule}, R 2.3.4."),
    }
}

/// Directorio's legal options and the recorded reason the Event is available.
fn directorio(view: &Observation, option: &str) -> Option<Briefing> {
    let choice = listed(view, option)?;
    let (title, rule, printed) = match option {
        "directorio:pass" => ("Pass", "R 2.3.3", None),
        "directorio:limited-operation" => ("Limited Operation", "R 2.3.5", None),
        "event:unshaded" => (
            "Alberto Bayo · unshaded",
            "R 5.2",
            Some(("VET TRAINS GUERRILLAS", CARD_17_UNSHADED)),
        ),
        "event:shaded" => (
            "Alberto Bayo · shaded",
            "R 5.2",
            Some(("MEXICO BLOCKS TRAINING BY CUBAN EXPAT", CARD_17_SHADED)),
        ),
        _ => return None,
    };
    let mut entries = Vec::new();
    if let Some((heading, text)) = printed {
        entries.push(entry(heading, text));
        entries.push(entry(
            "WHY DIRECTORIO MAY CHOOSE",
            "Kidnap made Terror an Operation with Special Activity, opening the Event to the 2nd Eligible faction (R 2.3.4, 5.2).",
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
        if option == "event:shaded"
            && let Some(preview) = &choice.preview
        {
            entries.push(entry("ACTIVATE", activation_lines(view, &preview.flips)));
        }
    }
    if choice.supported {
        entries.push(entry("COST", &choice.explanation));
    } else {
        entries.push(entry("IN THIS BUILD", &choice.explanation));
    }
    Some(Briefing {
        option: option.into(),
        title: title.into(),
        rule,
        entries,
        rules: String::new(),
    })
}

pub(super) fn activation_lines(view: &Observation, flips: &[Flip]) -> String {
    if flips.is_empty() {
        return "No Underground 26July Guerrillas remain.".into();
    }
    flips
        .iter()
        .map(|flip| {
            let space = view
                .spaces
                .iter()
                .find(|s| s.id == flip.space)
                .map_or(flip.space.as_str(), |s| s.name.as_str());
            format!(
                "{space} · {} Underground Guerrilla{} → Active",
                flip.count,
                if flip.count == 1 { "" } else { "s" }
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A Construct step's briefing, on card 18 or card 20: what it does, and for Finish the
/// Eligibility for the next card.
fn construct_content(view: &Observation, option: &str) -> Option<Briefing> {
    let choice = listed(view, option)?;
    // Where the authority states the commit as items (Profit's commit), they are an
    // ON COMMIT list and its notes the rules line; otherwise the explanation is the
    // RESULT.
    let mut entries = vec![if choice.on_commit.is_empty() {
        entry("RESULT", &choice.explanation)
    } else {
        list(LineKind::OnCommitResult, &choice.on_commit)
    }];
    if let Some(adjusted) = choice
        .preview
        .as_ref()
        .and_then(|preview| preview.next_card)
    {
        entries.push(super::eligibility::result_entry(
            view.preview_card,
            adjusted,
        ));
    }
    Some(Briefing {
        option: option.into(),
        title: choice.label.clone(),
        rule: if option == "profit" || option.starts_with("profit:") {
            "R 4.1, 4.5.1"
        } else if view.eligibility.construct_limited() {
            "R 2.3.5, 3.3.5"
        } else {
            "R 2.3.4, 3.3.5"
        },
        entries,
        rules: choice.rule_notes.join(" "),
    })
}

/// The briefing for one option at the action choice, or for the Terror and Kidnap
/// tabs during execution. `option` is the choice id without its revision.
pub(super) fn content(view: &Observation, option: &str) -> Option<Briefing> {
    if view.executing == Some(Faction::Syndicate) {
        return construct_content(view, option);
    }
    if view.current_card == 20 {
        let choice = listed(view, option)?;
        return Some(Briefing {
            option: option.into(),
            title: choice.label.clone(),
            rule: if option == "syndicate:pass" {
                "Card 20 · R 1.8, 2.3.3"
            } else {
                "Card 20 · R 2.3.4"
            },
            entries: vec![entry("OPTION", &choice.explanation)],
            rules: String::new(),
        });
    }
    if view.current_card == 19 {
        let choice = listed(view, option)?;
        let rule = match option {
            "transfer" => "R 1.5.1, 1.8",
            "remove" | "done-removal" => "R 1.4.1",
            "manifesto:decline" => "Card 19 · R 5.1",
            "directorio:pass" => "R 2.3.3",
            "directorio:rally" => "R 3.3.1",
            "paid-rally:finish" => "R 2.3.7, 3.1, 3.3.1",
            _ if choice.event_text().is_some() => "Card 19 · R 2.3.4, 5.1",
            _ => "R 2.3.4",
        };
        let explanation = choice
            .explanation
            .strip_prefix(rule)
            .and_then(|rest| rest.strip_prefix(". "))
            .unwrap_or(&choice.explanation);
        let mut entries = vec![entry("OPTION", explanation)];
        if let Some(adjusted) = choice
            .preview
            .as_ref()
            .and_then(|preview| preview.next_card)
        {
            entries.push(super::eligibility::result_entry(
                view.preview_card,
                adjusted,
            ));
        }
        return Some(Briefing {
            option: option.into(),
            title: if option == "directorio:operation" {
                "Operation".into()
            } else {
                choice.label.clone()
            },
            rule,
            entries,
            rules: String::new(),
        });
    }
    if view.current_card == 18 {
        let choice = listed(view, option)?;
        if option == "syndicate:pass" {
            let preview = choice.preview.as_ref()?;
            return Some(Briefing {
                option: option.into(),
                title: choice.label.clone(),
                rule: "R 1.8, 2.3.3, 2.3.7",
                entries: vec![
                    entry("RESULT", &choice.explanation),
                    super::eligibility::result_entry(view.preview_card, preview.next_card?),
                ],
                rules: String::new(),
            });
        }
        if view.passed[Faction::Government.index()] {
            return Some(Briefing {
                option: option.into(),
                title: choice.label.clone(),
                rule: "R 2.3.3–4",
                entries: vec![
                    entry("OPTION", &choice.explanation),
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
                rule: "R 2.3.3–5",
                entries: vec![
                    entry("OPTION", &choice.explanation),
                    entry(
                        "2ND ELIGIBLE",
                        "Government recorded Operation Only.\nSyndicate may Pass or take a Limited Operation.",
                    ),
                ],
                rules: String::new(),
            });
        }
        if view.executing == Some(Faction::Government) {
            let (rule, label) = match option {
                "end-assault" => ("R 2.3.4", "RESULT"),
                "transfer" => ("R 1.5.1, 1.8", "GIVER'S DECISION"),
                "remove" | "done-removal" => ("R 1.4.1", "VOLUNTARY REMOVAL"),
                _ if view.transfer.is_some() => ("R 1.5.1, 1.8", "GIVER'S DECISION"),
                _ if option.starts_with("remove:") => ("R 1.4.1", "VOLUNTARY REMOVAL"),
                _ => ("R 3.1, 3.2.4, 6.3.1", "ASSAULT"),
            };
            // An Assault plan is no panel option: its space's popover previews it (#169).
            let entries = vec![entry(label, &choice.explanation)];
            return Some(Briefing {
                option: option.into(),
                title: choice.label.clone(),
                rule,
                entries,
                rules: String::new(),
            });
        }
        let role = if view.eligibility.event_restriction.is_some() {
            "26July is Ineligible through card 18 under the shaded Event. Directorio executed the Event."
        } else {
            "26July executed Terror and Directorio executed the Event on card 17."
        };
        return Some(Briefing {
            option: option.into(),
            title: if option == "government:pass" {
                "Pass".into()
            } else {
                choice.label.clone()
            },
            rule: "R 2.3.1–4",
            entries: vec![
                entry("OPTION", &choice.explanation),
                entry(
                    "WHY GOVERNMENT IS FIRST",
                    format!(
                        "{role} Government and Syndicate took no action on card 17. Government's symbol comes before Syndicate's."
                    ),
                ),
            ],
            rules: String::new(),
        });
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
        let (rule, label) = match option {
            "resolve-shaded" => ("R 5.1, 5.2", "EVENT EFFECT"),
            "transfer" => ("R 1.5.1", "GIVER'S DECISION"),
            "remove" | "done-removal" => ("R 1.4.1", "VOLUNTARY REMOVAL"),
            _ if matches!(
                view.event,
                Some(crate::EventProgress::ChooseRallyBeneficiary)
            ) =>
            {
                ("R 5.1", "QUALIFYING BASE SPACES")
            }
            _ => ("R 3.3.1, 5.5", "PLACEMENT AND COST"),
        };
        let mut entries = vec![entry(label, &choice.explanation)];
        let mut rules = String::new();
        if let Some(preview) = &choice.preview {
            let (effects, notes) = super::execution::previewed(view, preview);
            entries.extend(effects);
            rules = notes.join(" ");
        }
        return Some(Briefing {
            option: option.into(),
            title: choice.label.clone(),
            rule,
            entries,
            rules,
        });
    }
    let m26 = view.resources[Faction::M26.index()];
    let per_space = format!("1 Resource per space · 26July has {m26}.");
    let free = format!("No Resource beyond its Operation · 26July has {m26}.");
    Some(match option {
        "pass" => pass(view, m26),
        "terror" => terror(view, m26),
        "terror:kidnap" => kidnap(view, m26),
        "event:unshaded" => absent(
            option,
            "Unshaded Event",
            "R 5.2",
            &format!("Card 17, Vet trains guerrillas: {CARD_17_UNSHADED}"),
            format!("None · 26July has {m26}."),
            second_after_event(view),
        ),
        "event:shaded" => absent(
            option,
            "Shaded Event",
            "R 5.2",
            &format!(
                "Card 17, Mexico blocks training by Cuban expat: {CARD_17_SHADED} Any faction may choose either text."
            ),
            format!("None · 26July has {m26}."),
            second_after_event(view),
        ),
        "rally" => absent(
            option,
            "Rally",
            "R 3.3.1",
            "Places 26July Guerrillas or a Base, or flips Guerrillas Underground, in Neutral or Opposition spaces.",
            per_space,
            second_after_operation(view),
        ),
        "rally:infiltrate" => absent(
            option,
            "Infiltrate",
            "R 4.3.1",
            "Replaces 1 Police or Troops cube with a 26July Guerrilla in a space without Support.",
            free,
            second_after_operation(view),
        ),
        "march" => absent(
            option,
            "March",
            "R 3.3.2",
            "Moves 26July Guerrillas into adjacent spaces.",
            format!(
                "1 Resource per City or Province destination (0 for an economic center) · 26July has {m26}."
            ),
            second_after_operation(view),
        ),
        "march:infiltrate" => absent(
            option,
            "Infiltrate",
            "R 4.3.1",
            "Replaces 1 Police or Troops cube with a 26July Guerrilla in a space without Support.",
            free,
            second_after_operation(view),
        ),
        "attack" => absent(
            option,
            "Attack",
            "R 3.3.3",
            "Activates 26July Guerrillas in a space and rolls to remove up to 2 enemy pieces there.",
            per_space,
            second_after_operation(view),
        ),
        "attack:ambush" => absent(
            option,
            "Ambush",
            "R 4.3.2",
            "Makes one Attack space succeed without a roll, Activating only 1 Underground Guerrilla.",
            free,
            second_after_operation(view),
        ),
        _ => return None,
    })
}

/// A Kidnap roll's possible proceeds as a range of Resources, such as "1–6 Resources"
/// or "0 Resources" once Government has none.
pub(super) fn proceeds(stakes: &KidnapStakes) -> String {
    match (stakes.proceeds.first(), stakes.proceeds.last()) {
        (Some(low), Some(high)) if low != high => format!("{low}–{high} Resources"),
        (Some(1), _) => "1 Resource".into(),
        (Some(n), _) => format!("{n} Resources"),
        _ => "nothing".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::choice::{TAG_TEXT_W, VALUES, fig, title_column};
    use super::super::emblems::{Naming, segments_after};
    use super::super::lettering::width;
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
            for label in ["PURPOSE", "COST", "NEXT"] {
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

    /// R 2.3.3: +1 Resource (0 → 1), 26July stays Eligible, Directorio becomes 1st
    /// Eligible with every 1st Eligible option (R 2.3.4).
    #[test]
    fn pass_keeps_its_exact_numbers() {
        let view = Game::opening().observe();
        assert_eq!(get(&view, "pass", "COST"), "None · 26July has 0.");
        assert_eq!(
            get(&view, "pass", "RESULT"),
            "+1 Resource (0 → 1). 26July stays Eligible. Standings and Control unchanged."
        );
        assert_eq!(
            get(&view, "pass", "NEXT"),
            "Directorio becomes 1st Eligible: Pass (+1 if executed later), Operation (with or without a Special Activity) or Event. The task ends there."
        );
        // 26July's Eligibility and the next faction are the preview's, not fixed
        // sentences: changed there, the briefing follows; without a preview it
        // names no next faction.
        let mut changed = view.clone();
        let pass = changed
            .choices
            .iter_mut()
            .find(|c| c.action() == "pass")
            .unwrap();
        let preview = pass.preview.as_mut().unwrap();
        preview.m26_next_card = Some(false);
        preview.next.as_mut().unwrap().faction = Faction::Syndicate;
        assert!(
            get(&changed, "pass", "RESULT").contains("26July becomes Ineligible after this card."),
        );
        assert!(get(&changed, "pass", "NEXT").starts_with("Syndicate becomes 1st Eligible"));
        assert!(
            content(&changed, "pass")
                .unwrap()
                .rules
                .contains("Syndicate's options")
        );
        changed
            .choices
            .iter_mut()
            .find(|c| c.action() == "pass")
            .unwrap()
            .preview = None;
        let without_preview = content(&changed, "pass").unwrap();
        assert!(without_preview.entries.iter().all(|e| e.label != "NEXT"));
        assert!(!without_preview.rules.contains("Directorio"));
    }

    /// The owner's refinement: Operation briefings are general. They name no
    /// province and give no space's computed result.
    #[test]
    fn operation_briefings_name_no_place_and_no_space_result() {
        let view = Game::opening().observe();
        for option in OPTIONS.iter().filter(|o| **o != "pass") {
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
                let words = text(&content(view, option).unwrap()).to_lowercase();
                for advice in [
                    "should",
                    "recommend",
                    "best",
                    "better",
                    "consider",
                    "advis",
                    "suggest",
                    "worth",
                    "you ",
                ] {
                    assert!(!words.contains(advice), "{option}: {advice} in {words}");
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
        let finish = content(&view, "end-assault").unwrap();
        assert_eq!(finish.rule, "R 2.3.4");
        assert_eq!(finish.entries[0].label, "RESULT");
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
        assert_eq!(
            get(&view, "terror:kidnap", "RESULT"),
            "Proceeds 1–6 Resources while Government has 6; at least 1."
        );
        step(&mut game, "terror");
        for action in ["transfer", "ask:0:2", "authorize:2"] {
            step(&mut game, action);
        }
        let view = game.observe();
        assert_eq!(view.resources, [4, 2, 5, 15]);
        assert!(get(&view, "terror", "COST").contains("26July has 2."));
        assert_eq!(
            get(&view, "terror:kidnap", "RESULT"),
            "Proceeds 1–4 Resources while Government has 4; at least 1."
        );
        step(&mut game, "terror:oriente");
        let view = game.observe();
        assert!(get(&view, "terror", "COST").contains("26July has 1."));
        for action in ["remove", "remove:santiago:underground:1", "done-removal"] {
            step(&mut game, action);
        }
        let view = game.observe();
        let result = get(&view, "terror:kidnap", "RESULT");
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

    #[test]
    fn value_lines_fit_the_column() {
        let mut game = Game::opening();
        let mut views = vec![game.observe()];
        game.submit(Faction::M26, 0, "0:terror").unwrap();
        views.push(game.observe());
        for view in &views {
            for option in OPTIONS {
                let b = content(view, option).unwrap();
                for (line, seen) in value_lines(&b) {
                    let drawn = width(&line, VALUES.size, VALUES.naming, &seen);
                    assert!(drawn <= VALUES.width, "{line}: {drawn}");
                }
            }
        }
    }

    /// Each value line of a briefing as the tag breaks it, with the factions
    /// mentioned before the line (#60's first mention), in drawing order.
    fn value_lines(briefing: &Briefing) -> Vec<(String, [bool; 4])> {
        let mut seen = [false; 4];
        let mut out = vec![];
        for e in &briefing.entries {
            for line in VALUES.lines(&e.text, &seen) {
                out.push((line.clone(), seen));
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
            assert_eq!(entry.kind, Some(LineKind::OnCommitResult));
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
    /// by drawn width, the line holding "Government-" holds "Syndicate-controlled"
    /// whenever it fits there: it moves to the next line only when the line would
    /// otherwise be wider than the column.
    #[test]
    fn card_20_s_construct_briefings_keep_syndicate_controlled_on_its_line() {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in crate::game::the_twelve::HAVANA_TIE_ACTIONS.iter().chain(&[
            "event:shaded",
            "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
        ]) {
            let view = game.observe();
            let id = format!("{}:{action}", view.revision);
            let owner = (view.choices.iter().find(|c| c.id == id)).map_or(view.owner, |c| c.owner);
            game.submit(owner, view.revision, &id)
                .unwrap_or_else(|e| panic!("{id}: {e}"));
        }
        let view = game.observe();
        for option in ["syndicate:construct", "syndicate:construct-profit"] {
            let briefing = content(&view, option).unwrap();
            let lines = value_lines(&briefing);
            let at = lines
                .iter()
                .position(|(line, _)| line.contains("Government-"))
                .unwrap_or_else(|| panic!("{option}: {lines:?}"));
            let (line, seen) = &lines[at];
            let drawn = width(line, VALUES.size, VALUES.naming, seen);
            assert!(drawn <= VALUES.width, "{line}: {drawn}");
            if line.ends_with("Government- or") {
                let filled = format!("{line} Syndicate-controlled");
                let wider = width(&filled, VALUES.size, VALUES.naming, seen);
                assert!(wider > VALUES.width, "{option}: {filled} fits ({wider})");
                assert!(lines[at + 1].0.starts_with("Syndicate-controlled"));
            } else {
                assert!(
                    line.contains("Government- or Syndicate-controlled"),
                    "{lines:?}"
                );
            }
            println!("{option}: {lines:?}");
        }
    }

    fn play(game: &mut Game, action: &str) {
        let view = game.observe();
        let id = format!("{}:{action}", view.revision);
        let owner = (view.choices.iter().find(|c| c.id == id)).map_or(view.owner, |c| c.owner);
        game.submit(owner, view.revision, &id)
            .unwrap_or_else(|e| panic!("{id}: {e}"));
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
    /// choice, its Terror execution tag and tabs, card 20's decision, and Syndicate's
    /// Construct with Profit, before and in Profit mode.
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

    /// The title's lines as the tag draws them, each with its drawn width.
    fn title_lines(b: &Briefing) -> Vec<(String, f32)> {
        let column = title_column(b.rule);
        (column.lines(&b.title, &[false; 4]).into_iter())
            .map(|line| {
                let drawn = width(&line, column.size, column.naming, &[false; 4]);
                (line, drawn)
            })
            .collect()
    }

    /// #355: a briefing's title never runs over its rule reference. Every line of
    /// the title ends a gap before the reference's drawn width, which stands
    /// right-aligned on the first line, and the lines hold the whole title with no
    /// word alone on one. The longest titles in play are card 20's Construct and the
    /// Kidnap step's.
    #[test]
    fn no_title_crosses_its_rule_reference() {
        let briefings = played_briefings();
        for (title, rule) in [
            (
                "Construct · without a Special Activity",
                "Card 20 · R 2.3.4",
            ),
            ("Construct · with Profit", "Card 20 · R 2.3.4"),
            ("Kidnap · Santiago · Special Activity", "R 4.3.3"),
        ] {
            assert!(
                (briefings.iter()).any(|b| b.title == title && b.rule == rule),
                "{title} | {rule} is not briefed"
            );
        }
        for b in &briefings {
            let reference = width(b.rule, fig::RULE_REF_SIZE, Naming::Names, &[false; 4]);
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
            if lines.len() > 1 {
                println!("{} | {}: {lines:?}", b.title, b.rule);
            }
        }
    }

    /// #355: a title as wide as the tag wraps onto further lines, each with two words
    /// or more, and its first line still ends before the reference, which stays on it.
    #[test]
    fn a_title_as_wide_as_the_tag_wraps_beside_its_reference() {
        let mut briefing = content(&card_20().observe(), "syndicate:construct").unwrap();
        briefing.title = format!("{} · Construct · with Profit", briefing.title);
        let column = title_column(briefing.rule);
        let whole = width(&briefing.title, column.size, column.naming, &[false; 4]);
        assert!(whole >= TAG_TEXT_W, "{whole}");
        let lines = title_lines(&briefing);
        assert!(lines.len() >= 2, "{lines:?}");
        let reference = width(
            briefing.rule,
            fig::RULE_REF_SIZE,
            Naming::Names,
            &[false; 4],
        );
        assert!(lines[0].1 + fig::TITLE_GAP + reference <= TAG_TEXT_W);
        assert!(
            lines.iter().all(|(line, _)| line.contains(' ')),
            "{lines:?}"
        );
    }
}
