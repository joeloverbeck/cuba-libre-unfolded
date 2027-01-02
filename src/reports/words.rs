//! A report's words, fixed per kind of action. They state what changed and judge nothing.

use super::{
    Action, Article, Balance, CashRequestStatus, CasinoEffects, FromTo, Item, Moment, Transfers,
    kind_name, standings,
};
use crate::{
    Faction, Group, Kidnap, Kind, MARKER_SUPPLY, RallyAction, State, game::reprisal::face_word,
    resources, support_level, total,
};

/// Where a returned holder's Cash went and who owns it, or that it went back to
/// Available (R 4.5.2).
pub(super) fn returned_cash(returned: &crate::ReturnedCash) -> String {
    let piece = kind_name(returned.kind, 1);
    let lead = format!(
        "{}: the {} Cash returned with {}'s {piece} goes",
        returned.space,
        returned.cash,
        returned.owner.name()
    );
    match &returned.destination {
        crate::CashDestination::Available => format!("{lead} back to Available."),
        crate::CashDestination::Holder(p) => {
            format!("{lead} {}, {} owns it.", p.under(), p.faction.name())
        }
    }
}

/// The most spaces a headline names; it counts more.
const NAMED: usize = 3;

fn article(title: impl Into<String>, lines: Vec<String>) -> Article {
    Article {
        title: title.into(),
        lines,
        die: None,
    }
}

/// "a, b and c".
pub(crate) fn listing(parts: &[String]) -> String {
    match parts {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

fn change(balance: Balance) -> String {
    format!("{} → {}", balance.from, balance.to)
}

/// "1 Active Guerrilla", "2 Troops".
fn pieces(group: &Group) -> String {
    let name = kind_name(group.kind, group.count);
    let state = match group.state {
        State::Underground => "Underground ",
        State::Active => "Active ",
        State::Ordinary | State::Open | State::Closed => "",
    };
    format!("{} {state}{name}", group.count)
}

fn verb(count: u8, one: &'static str, many: &'static str) -> &'static str {
    if count == 1 { one } else { many }
}

/// "2 Guerrillas turn Underground → Active".
fn turned(count: u8, from: &str, to: &str) -> String {
    format!(
        "{count} {} {} {from} → {to}",
        kind_name(Kind::Guerrilla, count),
        verb(count, "turns", "turn")
    )
}

/// The spaces the Operation itself was executed in.
fn operation_spaces(items: &[Item]) -> Vec<String> {
    let mut spaces = Vec::new();
    for item in items {
        let here: Vec<String> = match item {
            Item::March { destinations, .. }
            | Item::GarrisonMoves { destinations, .. }
            | Item::SweepMoves { destinations, .. } => destinations.clone(),
            Item::AttackPayment { space, .. }
            | Item::Terror { space, .. }
            | Item::TrainPlace { space, .. }
            | Item::GarrisonActivate { space, .. }
            | Item::GarrisonAssault { space, .. }
            | Item::SweepActivate { space, .. }
            | Item::Assault { space, .. }
            | Item::Construct { space, .. }
            | Item::Rally {
                space,
                payment: Some(_),
                ..
            } => vec![space.clone()],
            _ => Vec::new(),
        };
        for space in here {
            if !spaces.contains(&space) {
                spaces.push(space);
            }
        }
    }
    spaces
}

#[test]
fn terror_headline_counts_a_space_with_assassinate_once() {
    let space = "Camagüey Province";
    let items = [
        Item::Terror {
            space: space.into(),
            paid: 1,
            balance: Balance { from: 5, to: 4 },
            activated: 1,
            markers: 1,
            sabotage: false,
            support: Some((-1, 0)),
        },
        Item::Assassinate {
            space: space.into(),
            outcome: crate::game::Assassination {
                space: "camaguey-province".into(),
                target: Group {
                    faction: Faction::Government,
                    kind: Kind::Troops,
                    state: State::Ordinary,
                    count: 1,
                },
                cash: vec![],
            },
        },
    ];
    assert_eq!(
        headline(Faction::Directorio, Action::Terror, "", false, true, &items),
        "Directorio executes Terror in Camagüey Province"
    );
}

/// `again` says that an earlier report told the beginning of this same action.
pub(super) fn headline(
    faction: Faction,
    action: Action,
    construct: &'static str,
    again: bool,
    complete: bool,
    items: &[Item],
) -> String {
    let name = faction.name();
    let (what, operation) = match action {
        Action::Undecided => return format!("{name} goes back to its action choice"),
        Action::Pass => return format!("{name} Passes"),
        Action::EventUnshaded => ("the Event, unshaded text", false),
        Action::Manifesto => ("Sierra Maestra Manifesto", false),
        Action::EventShaded => ("the Event, shaded text", false),
        Action::Attack => ("Attack", true),
        Action::March => ("March", true),
        Action::Terror => ("Terror", true),
        Action::PaidRally => ("Rally", true),
        Action::Train => ("Train", true),
        Action::Garrison => ("Garrison", true),
        Action::Sweep => ("Sweep", true),
        Action::Assault => ("Assault", true),
        Action::Construct => (construct, true),
    };
    let spaces = operation_spaces(items);
    let named = match spaces.len() {
        0 => None,
        n if n > NAMED => Some(format!("{n} spaces")),
        _ => Some(listing(&spaces)),
    };
    match (named, again, complete) {
        (Some(named), false, true) => format!("{name} executes {what} in {named}"),
        (None, false, true) if operation => format!("{name} executes {what} in no space"),
        (Some(named), false, false) => format!("{name} executes {what}: {named} so far"),
        (None, false, _) => format!("{name} executes {what}"),
        (Some(named), true, false) => format!("{name} continues {what}: {named}"),
        (None, true, false) => format!("{name} continues {what}"),
        (Some(named), true, true) => format!("{name} ends {what}: {named}"),
        (None, true, true) => format!("{name} ends {what}"),
    }
}

/// What the page says under its headline: the open decision of a giver, else the Pass, the
/// Kidnap or the grant of the Rally.
pub(super) fn summary(faction: Faction, items: &[Item]) -> Option<String> {
    let asking = items.iter().find_map(|item| match item {
        Item::Transfers(told) => pending(told),
        Item::CashRequest {
            owner,
            status: CashRequestStatus::Pending,
        } => Some(format!(
            "{} asks {owner} to spend 1 Cash for its Launder. {owner} decides.",
            faction.name(),
            owner = owner.name()
        )),
        _ => None,
    });
    asking.or_else(|| {
        items.iter().find_map(|item| match item {
            Item::Pass(balance) => Some(format!(
                "{} receives {}, {}.",
                faction.name(),
                resources(balance.to - balance.from),
                change(*balance)
            )),
            Item::Kidnap { space, kidnap } => Some(format!(
                "Kidnap in {space}: the die shows {}, and {}.",
                kidnap.die,
                taken(kidnap)
            )),
            Item::Ransom { space, ransom } => Some(format!(
                "Kidnap in {space}: 26July takes 1 Cash from {} and rolls nothing.",
                ransom.target().name()
            )),
            Item::Granted(beneficiary) => Some(format!(
                "{} grants the free Rally to {}.",
                faction.name(),
                beneficiary.name()
            )),
            _ => None,
        })
    })
}

fn pending(told: &Transfers) -> Option<String> {
    let giver = told.giver.name();
    told.pending.map(|amount| {
        format!(
            "{} asks {giver} for {}. {giver} decides.",
            told.recipient.name(),
            resources(amount)
        )
    })
}

/// What a Kidnap took from its chosen target (R 4.3.3).
fn taken(kidnap: &Kidnap) -> String {
    let name = kidnap.target.name();
    if kidnap.proceeds == 0 {
        return format!("{name} has no Resources to take");
    }
    format!("26July takes {} from {name}", resources(kidnap.proceeds))
}

/// `lines`, then where the Cash of the pieces that left went.
fn with_cash(mut lines: Vec<String>, cash: &[crate::CashDisposition]) -> Vec<String> {
    lines.extend(cash.iter().map(crate::CashDisposition::report_sentence));
    lines
}

/// The Twelve's zero result, a local policy (`docs/local-rule-policies.md`).
const NO_GUERRILLA: &str =
    "No Guerrilla was on the map, so none returned (local policy, #301; R 5.1.3).";

/// What happened. The Pass, the grant of the Rally and a pending request are in
/// the summary alone.
pub(super) fn articles(faction: Faction, action: Action, items: &[Item]) -> Vec<Article> {
    let mut articles: Vec<Article> = items
        .iter()
        .filter_map(|item| match item {
            Item::Pass(_) | Item::Granted(_) => None,
            Item::DeclinedPlacement(faction) => Some(article(
                "Placement declined",
                vec![format!("{} declined placement.", faction.name())],
            )),
            Item::PlacedManifesto { space, placement } => Some(article(
                "Pieces placed",
                vec![format!(
                    "{} placed {} in {space}.",
                    placement.faction.name(),
                    placement.piece_description()
                )],
            )),
            Item::TwelveReturn { space: None, .. } => {
                Some(article("The Twelve", vec![NO_GUERRILLA.into()]))
            }
            Item::TwelveReturn {
                space: Some(space),
                groups,
                cash,
            } => Some(article(
                format!("The Twelve in {space}"),
                with_cash(groups
                    .iter()
                    .map(|group| {
                        format!(
                            "{}: {} {} to Available Forces.",
                            group.faction.name(),
                            pieces(group),
                            verb(group.count, "returns", "return")
                        )
                    })
                    .collect(), cash),
            )),
            Item::FangioShaded {
                lines, available, ..
            } => {
                let mut lines: Vec<String> =
                    lines.iter().map(|line| format!("{line}.")).collect();
                if lines.is_empty() {
                    lines.push(
                        "No Casino space could open a closed Casino or place Available Cash (R 5.1.3)."
                            .into(),
                    );
                } else if available.0 != available.1 {
                    lines.push(format!("Cash Available {} → {}.", available.0, available.1));
                }
                Some(article("Fangio", lines))
            }
            Item::FangioShift {
                space,
                from,
                to,
                has_m26,
            } => {
                let line = if from == to {
                    format!(
                        "{space} is already at {} and does not shift.",
                        support_level(*from)
                    )
                } else {
                    let levels = from - to;
                    let reason = if *has_m26 && levels == 1 {
                        "26July piece present; stops at Active Opposition"
                    } else if *has_m26 {
                        "26July piece present; 2 levels"
                    } else {
                        "no 26July piece; 1 level"
                    };
                    format!(
                        "{} → {} ({reason}).",
                        support_level(*from),
                        support_level(*to)
                    )
                };
                Some(article(format!("Fangio in {space}"), vec![line]))
            }
            Item::WentBack { request } => Some(article(
                "Back to the action choice",
                vec![match request {
                    Some(giver) => format!(
                        "{} withdraws its request to {}.",
                        faction.name(),
                        giver.name()
                    ),
                    None => format!("{} goes back to its action choice.", faction.name()),
                }],
            )),
            Item::Transfers(told) => transfers(told, action),
            Item::Removed {
                faction,
                groups,
                cash,
            } => Some(removed(*faction, groups, cash)),
            Item::ManagedCasinos {
                space,
                group,
                closed_in_place,
                effects,
            } => {
                let state = if group.state == State::Open {
                    "open"
                } else {
                    "closed"
                };
                let casinos = kind_name(Kind::Casino, group.count);
                let effect = if *closed_in_place {
                    format!(
                        "Syndicate closes {} {state} {casinos} in place.",
                        group.count
                    )
                } else {
                    format!(
                        "Syndicate returns {} {state} {casinos} to Available Forces.",
                        group.count
                    )
                };
                let mut lines = vec![effect, "0 Resources · no Profit.".into()];
                lines.extend(casino_effects(space, effects));
                Some(article(format!("Casino management in {space}"), lines))
            }
            Item::March { groups, paid, .. } => {
                let mut lines = groups.clone();
                lines.push(format!("{} paid {}.", faction.name(), crate::resources(*paid)));
                Some(article("March", lines))
            }
            Item::Infiltrate { space, cube, replaced, cash } => {
                let piece = super::kind_name(*cube, 1);
                let effect = if *replaced {
                    format!("26July returned one Government {piece} to Available Forces and placed one Available Underground Guerrilla.")
                } else {
                    format!("26July returned one Government {piece} to Available Forces.")
                };
                Some(article(format!("Infiltrate in {space}"), with_cash(vec![effect], cash)))
            }
            Item::Subvert {
                space,
                level,
                gained,
                resources,
            } => Some(article(
                format!("Subvert in {space}"),
                vec![
                    format!(
                        "Directorio gained {} ({} → {}).",
                        crate::resources(*gained),
                        resources.from,
                        resources.to
                    ),
                    match level {
                        0 => "The Province was Neutral already.".into(),
                        _ => format!("{} → Neutral.", crate::game::support_level(*level)),
                    },
                ],
            )),
            Item::AirStrike { space, outcome } => {
                let mut lines = vec![outcome.sentence(space)];
                lines.extend(outcome.cash_report_sentences());
                Some(article("Air Strike", lines))
            }
            Item::Reprisal {
                space,
                destination,
                outcome,
            } => Some(article(
                "Reprisal",
                vec![outcome.sentence(space, destination.as_deref())],
            )),
            Item::Transport {
                origin,
                destination,
                troops,
                cash,
            } => Some(article(
                "Transport",
                vec![format!(
                    "Government moved {} {}{} from {origin} to {destination}.",
                    troops,
                    if *troops == 1 { "Troop" } else { "Troops" },
                    if *cash > 0 {
                        format!(" with {cash} Cash")
                    } else {
                        String::new()
                    }
                )],
            )),
            Item::AttackPayment { space, paid } => Some(article(
                format!("Attack in {space}"),
                vec![if *paid == 0 {
                    "Free (R 3.1.2).".into()
                } else {
                    format!("{} paid {}.", faction.name(), resources(*paid))
                }],
            )),
            Item::AttackResolution { space, face, strength, activated } => {
                let (title, outcome) = match face {
                    None => ("Ambush", "Succeeded without rolling.".into()),
                    Some(die) => ("Attack", format!("Rolled {die} against {strength}: {}.", if die <= strength { "success" } else { "failure" })),
                };
                // Guerrillas that attack while Active stay so.
                let turned = (*activated > 0).then(|| {
                    let guerrillas = if *activated == 1 { "Guerrilla" } else { "Guerrillas" };
                    format!("Activated {activated} {guerrillas}.")
                });
                Some(Article { title: format!("{title} in {space}"), lines: turned.into_iter().chain([outcome]).collect(), die: *face })
            }
            Item::AttackGoods { space, placed } => Some(article(
                format!("Captured goods in {space}"),
                vec![if *placed {
                    format!("{} placed one Available Guerrilla Underground.", faction.name())
                } else {
                    format!("{} placed no Guerrilla: none was Available.", faction.name())
                }],
            )),
            Item::AttackTarget { space, group } => {
                let count = match group.count {
                    1 => "One".to_owned(),
                    n => n.to_string(),
                };
                let kind = super::kind_name(group.kind, group.count);
                let owner = group.faction.name();
                Some(if group.kind == Kind::Casino {
                    article(format!("Casino closed in {space}"), vec![format!("{count} {owner} {kind} closed in place.")])
                } else {
                    article(format!("Target removed in {space}"), vec![format!("{count} {kind} returned to {owner} Available Forces.")])
                })
            }
            Item::AttackCash { space, cash } => {
                Some(article(format!("Cash in {space}"), with_cash(vec![], cash)))
            }
            Item::Kidnap { space, kidnap } => Some(kidnapped(space, kidnap)),
            Item::Ransom { space, ransom } => {
                let mut lines = vec![
                    "Nothing is rolled (R 4.3.3).".into(),
                    format!("{}.", ransom.transfer.sentence(space)),
                ];
                if ransom.closed_casino {
                    lines.push("1 open Casino closes.".into());
                }
                Some(article(format!("Kidnap in {space}"), lines))
            }
            Item::Terror {
                space,
                paid,
                balance,
                activated,
                markers,
                sabotage,
                support,
            } => {
                let payment = if *paid > 0 && balance.from == balance.to {
                    format!("{} had paid {} before.", faction.name(), resources(*paid))
                } else {
                    pays(faction, *paid, *balance)
                };
                let mut lines = vec![payment];
                if *activated == 0 {
                    lines.push("No Underground Guerrilla remained there.".into());
                } else {
                    lines.push(format!("{}.", turned(*activated, "Underground", "Active")));
                }
                if *markers > 0 {
                    lines.push(format!(
                        "{markers} Terror {} placed.",
                        verb(*markers, "marker is", "markers are")
                    ));
                }
                if *sabotage {
                    lines.push("A Sabotage marker is placed.".into());
                }
                lines.extend(
                    support.map(|(from, to)| {
                        format!("{} → {}.", support_level(from), support_level(to))
                    }),
                );
                Some(article(format!("Terror in {space}"), lines))
            }
            Item::Assassinate { space, outcome } => {
                let mut lines = vec![outcome.effect()];
                lines = with_cash(lines, &outcome.cash);
                Some(article(format!("Assassinate in {space}"), lines))
            }
            Item::CashRequest { owner, status } => {
                let (asker, owner) = (faction.name(), owner.name());
                let line = match status {
                    // In the summary.
                    CashRequestStatus::Pending => return None,
                    CashRequestStatus::Agreed => format!("{owner} agrees to spend 1 Cash."),
                    CashRequestStatus::Withdrawn => format!("{asker} withdraws its request."),
                    CashRequestStatus::Declined => format!("{owner} declines to spend Cash."),
                };
                Some(article(
                    format!("{asker} asks {owner} for Cash to Launder"),
                    vec![line],
                ))
            }
            Item::Launder {
                space,
                cash,
                available: (from, to),
            } => Some(article(
                format!("Launder in {space}"),
                vec![
                    format!(
                        "1 Cash leaves {}'s {} to pay for a free Limited Operation.",
                        cash.from.faction.name(),
                        crate::game::cash::holder_kind(cash.from.kind)
                    ),
                    format!("Cash Available {from} → {to}."),
                ],
            )),
            Item::Laundered(step) => laundered(faction, action, step),
            Item::PaidAhead {
                what,
                paid,
                balance,
            } => Some(article(
                format!("Payment for {what}"),
                vec![pays(faction, *paid, *balance)],
            )),
            Item::TrainPlace {
                space,
                paid,
                balance,
                troops,
                police,
            } => {
                let mut lines = vec![settles(faction, *paid, *balance)];
                if *troops + *police == 0 {
                    lines.push("No cubes placed.".into());
                } else {
                    lines.push(format!(
                        "{} places {}.",
                        faction.name(),
                        crate::game::train::cube_mix_words(*troops, *police)
                    ));
                }
                Some(article(format!("Train in {space}"), lines))
            }
            Item::TrainBase {
                space,
                troops,
                police,
                cash_moves,
                cash_available,
            } => {
                let mut lines = vec![format!(
                    "{} replaces {} with 1 Government Base.",
                    faction.name(),
                    crate::game::train::cube_mix_words(*troops, *police)
                )];
                lines.extend(cash_moves.iter().map(returned_cash));
                if cash_available.0 != cash_available.1 {
                    lines.push(format!(
                        "Cash Available {} → {}.",
                        cash_available.0, cash_available.1
                    ));
                }
                Some(article(format!("Government Base in {space}"), lines))
            }
            Item::TrainCivicAction {
                space,
                paid,
                balance,
                removed_terror,
                support_from,
                support_to,
            } => {
                let mut lines = vec![pays(faction, *paid, *balance)];
                if *removed_terror {
                    lines.push("1 Terror marker removed.".into());
                } else {
                    lines.push(format!(
                        "{} → {}.",
                        support_level(*support_from),
                        support_level(*support_to)
                    ));
                }
                Some(article(format!("Civic Action in {space}"), lines))
            }
            Item::GarrisonMoves {
                paid,
                balance,
                moves,
                ..
            } => {
                let mut lines = vec![settles(faction, *paid, *balance)];
                if moves.is_empty() {
                    lines.push("No cubes moved.".into());
                } else {
                    lines.extend(moves.iter().map(|m| format!("{m}.")));
                }
                Some(article("Garrison movement", lines))
            }
            Item::GarrisonActivate { space, activated } => {
                let line = if activated.is_empty() {
                    "Ignored all factions; no Guerrillas Activated.".into()
                } else {
                    format!(
                        "Activated {}.",
                        crate::game::garrison::faction_guerrilla_list(
                            activated,
                            "Guerrilla",
                            "Guerrillas",
                        )
                    )
                };
                Some(article(format!("Activation in {space}"), vec![line]))
            }
            Item::GarrisonAssault {
                space,
                removed,
                cash,
            } => {
                let mut lines = vec![format!(
                    "Removed {} (0 Resources).",
                    crate::game::garrison::faction_guerrilla_list(
                        removed,
                        "Active Guerrilla",
                        "Active Guerrillas",
                    )
                )];
                lines = with_cash(lines, cash);
                Some(article(format!("Free Assault in {space}"), lines))
            }
            Item::SweepMoves {
                paid,
                balance,
                moves,
                destinations,
            } => {
                let mut lines = vec![settles(faction, *paid, *balance)];
                if !destinations.is_empty() {
                    lines.push(format!("Swept {}.", destinations.join(", ")));
                }
                if moves.is_empty() {
                    lines.push("No Troops moved.".into());
                } else {
                    lines.extend(moves.iter().map(|m| format!("{m}.")));
                }
                Some(article("Sweep movement", lines))
            }
            Item::SweepActivate { space, activated } => {
                let line = if activated.is_empty() {
                    "Ignored all factions; no Guerrillas Activated.".into()
                } else {
                    format!(
                        "Activated {}.",
                        crate::game::garrison::faction_guerrilla_list(
                            activated,
                            "Guerrilla",
                            "Guerrillas",
                        )
                    )
                };
                Some(article(format!("Activation in {space}"), vec![line]))
            }
            Item::Assault {
                removed, closed, ..
            } if removed.is_empty() && *closed == 0 => None,
            Item::Assault {
                space,
                paid,
                balance,
                removed,
                closed,
                cash,
            } => {
                let mut lines = vec![settles(faction, *paid, *balance)];
                lines.extend(removed.iter().map(|group| {
                    format!(
                        "{}: {} {} to Available Forces.",
                        group.faction.name(),
                        pieces(group),
                        verb(group.count, "returns", "return")
                    )
                }));
                if *closed > 0 {
                    lines.push(format!(
                        "Syndicate: {closed} {} in place.",
                        verb(*closed, "Casino closes", "Casinos close")
                    ));
                }
                lines = with_cash(lines, cash);
                Some(article(format!("Assault in {space}"), lines))
            }
            Item::Construct {
                space,
                paid,
                balance,
                plan,
                effects,
            } => {
                let mut lines = vec![
                    settles(faction, *paid, *balance),
                    format!("{} {}.", faction.name(), plan.result()),
                ];
                lines.extend(casino_effects(space, effects));
                Some(article(format!("Construct in {space}"), lines))
            }
            Item::Profit {
                lines,
                available,
                resources,
                ..
            } => {
                let mut lines: Vec<String> = lines.iter().map(|line| format!("{line}.")).collect();
                if resources.to != resources.from {
                    lines.push(format!(
                        "Syndicate gains {}, {}.",
                        crate::resources(resources.to - resources.from),
                        change(*resources)
                    ));
                }
                if available.0 != available.1 {
                    lines.push(format!("Cash Available {} → {}.", available.0, available.1));
                }
                Some(article("Profit", lines))
            }
            Item::CashTransfer { space, transfer } => Some(article(
                "Cash transfer",
                vec![format!("{}.", transfer.sentence(space))],
            )),
            Item::Muscle {
                destination,
                kind,
                from,
                there,
            } => {
                let cubes = crate::game::muscle::kind_name(*kind);
                let total_cash: u8 = from.iter().map(|origin| origin.cash).sum();
                let mut lines: Vec<String> = from
                    .iter()
                    .map(|origin| {
                        let (was, is) = origin.cubes;
                        let cash_words = if origin.cash > 0 {
                            format!(" with {} Cash", origin.cash)
                        } else {
                            String::new()
                        };
                        format!(
                            "Syndicate moved {}{cash_words} from {} to {destination}: {} {was} → {is}.",
                            crate::game::muscle::cube_words(*kind, origin.count),
                            origin.space,
                            origin.space
                        )
                    })
                    .collect();
                lines.push(format!(
                    "{destination}: Government {cubes} {} → {}.",
                    there.0, there.1
                ));
                if total_cash > 0 {
                    lines.push("Government keeps ownership of the moved Cash.".into());
                }
                Some(article("Muscle", lines))
            }
            Item::Bribe {
                space,
                paid,
                balance,
                pieces: bribed,
                cash,
            } => {
                let mut lines = vec![pays(Faction::Syndicate, *paid, *balance)];
                lines.extend(bribed.iter().map(|row| {
                    let owner = row.faction.name();
                    match row.effect {
                        crate::BribeEffect::Remove => format!(
                            "{owner}: {} {} to Available Forces.",
                            pieces(&Group {
                                faction: row.faction,
                                kind: row.kind,
                                state: row.state,
                                count: row.count,
                            }),
                            verb(row.count, "returns", "return")
                        ),
                        crate::BribeEffect::Flip => {
                            format!(
                                "{owner}: {}.",
                                turned(row.count, face_word(row.state), face_word(row.after()))
                            )
                        }
                    }
                }));
                Some(article(format!("Bribe in {space}"), with_cash(lines, cash)))
            }
            Item::Shaded { flips } => {
                let mut lines: Vec<String> = flips
                    .iter()
                    .map(|(space, count)| {
                        format!("{} in {space}.", turned(*count, "Underground", "Active"))
                    })
                    .collect();
                if lines.is_empty() {
                    lines.push("No Guerrilla turns Underground → Active.".into());
                }
                Some(article("26July's Guerrillas", lines))
            }
            Item::Rally {
                faction,
                space,
                action,
                payment,
                cash_moves,
                carried_cash,
                cash_available,
            } => {
                let mut lines = vec![rally(*action)];
                if let Some(payment) = payment {
                    if payment.from > payment.to {
                        lines.push(pays(*faction, payment.from - payment.to, *payment));
                    } else {
                        lines.push(format!("{} had paid 1 Resource before.", faction.name()));
                    }
                }
                if *carried_cash > 0 {
                    let flipped = match action {
                        RallyAction::FlipUnderground(n) => *n,
                        _ => 1,
                    };
                    lines.push(format!(
                        "{carried_cash} Cash moves Underground with {}'s {} and stays {}'s.",
                        faction.name(),
                        kind_name(Kind::Guerrilla, flipped),
                        faction.name()
                    ));
                }
                for moved in cash_moves {
                    lines.push(returned_cash(moved));
                }
                if !cash_moves.is_empty() && cash_available.0 != cash_available.1 {
                    lines.push(format!(
                        "Cash Available {} → {}.",
                        cash_available.0, cash_available.1
                    ));
                }
                Some(article(
                    format!("{} Rallies in {space}", faction.name()),
                    lines,
                ))
            }
            Item::NoRally(faction) => Some(article(
                "The free Rally",
                vec![format!("{} Rallies in no space.", faction.name())],
            )),
        })
        .collect();
    articles.extend(assaults_that_changed_no_piece(faction, items));
    articles
}

/// What the free Operation of a Launder did, under its own name.
fn laundered(faction: Faction, action: Action, step: &Item) -> Option<Article> {
    let step = std::slice::from_ref(step);
    let told = articles(faction, action, step).pop();
    told.map(|told| Article {
        title: format!("Launder · {}", told.title),
        lines: told.lines,
        die: told.die,
    })
}

/// What a faction paid for a step: now, by an earlier decision, or nothing in a Launder's free
/// Operation.
fn settles(faction: Faction, paid: u8, balance: Balance) -> String {
    if paid == 0 {
        return "Free (R 3.1.2).".into();
    }
    if balance.from == balance.to {
        return format!("{} had paid {} before.", faction.name(), resources(paid));
    }
    pays(faction, paid, balance)
}

fn pays(faction: Faction, paid: u8, balance: Balance) -> String {
    format!(
        "{} pays {}, {}.",
        faction.name(),
        resources(paid),
        change(balance)
    )
}

/// The Assaulted spaces where no piece changed, told together where there are several:
/// the US Alliance sets one cost for every space of the Operation (R 6.3.1).
fn assaults_that_changed_no_piece(faction: Faction, items: &[Item]) -> Option<Article> {
    const NOTHING: &str = "No piece is removed or closed.";
    let here: Vec<(&String, u8, Balance)> = items
        .iter()
        .filter_map(|item| match item {
            Item::Assault {
                space,
                paid,
                balance,
                removed,
                closed: 0,
                ..
            } if removed.is_empty() => Some((space, *paid, *balance)),
            _ => None,
        })
        .collect();
    match here[..] {
        [] => None,
        [(space, paid, balance)] => Some(article(
            format!("Assault in {space}"),
            vec![settles(faction, paid, balance), NOTHING.into()],
        )),
        [(_, paid, _), ..] => {
            // A payment ahead of a Launder has its own article.
            let (ahead, now): (Vec<_>, Vec<_>) = here
                .iter()
                .partition(|(.., balance)| balance.from == balance.to);
            let each = |spaces: &[&(&String, u8, Balance)]| {
                let names: Vec<String> =
                    spaces.iter().map(|(space, ..)| (*space).clone()).collect();
                let each = if names.len() == 1 { "" } else { "each of " };
                format!("{each}{}", listing(&names))
            };
            let (faction, paid) = (faction.name(), resources(paid));
            let mut lines = vec![NOTHING.into()];
            if !now.is_empty() {
                lines.push(format!("{faction} pays {paid} in {}.", each(&now)));
            }
            if !ahead.is_empty() {
                let who = if now.is_empty() { faction } else { "It" };
                lines.push(format!(
                    "{who} had paid {paid} for {} before.",
                    each(&ahead)
                ));
            }
            Some(article(format!("Assault in {} spaces", here.len()), lines))
        }
    }
}

/// A faction's own pieces, returned to its Available Forces (R 1.4.1), space by space.
fn removed(faction: Faction, groups: &[(String, Group)], cash: &[String]) -> Article {
    let mut spaces: Vec<(&String, Vec<String>)> = vec![];
    for (space, group) in groups {
        match spaces.iter_mut().find(|(known, _)| *known == space) {
            Some((_, here)) => here.push(pieces(group)),
            None => spaces.push((space, vec![pieces(group)])),
        }
    }
    article(
        format!("{} removes its own pieces", faction.name()),
        spaces
            .into_iter()
            .map(|(space, here)| format!("{space}: {}.", listing(&here)))
            .chain(cash.iter().cloned())
            .collect(),
    )
}

fn kidnapped(space: &str, kidnap: &Kidnap) -> Article {
    let balances = if kidnap.proceeds == 0 {
        String::new()
    } else {
        format!(
            ": {} {} → {}, 26July {} → {}",
            kidnap.target.name(),
            kidnap.target_before,
            kidnap.target_after(),
            kidnap.m26_before,
            kidnap.m26_after()
        )
    };
    let mut lines = vec![
        format!("The die shows {}.", kidnap.die),
        format!("{}{balances}.", taken(kidnap)),
    ];
    if kidnap.lost() > 0 {
        lines.push(format!("Lost above 49: {}.", resources(kidnap.lost())));
    }
    if kidnap.closed_casino {
        lines.push("1 open Casino closes.".into());
    }
    Article {
        die: Some(kidnap.die),
        ..article(format!("Kidnap in {space}"), lines)
    }
}

fn rally(action: RallyAction) -> String {
    match action {
        RallyAction::Place(0) => "No piece moves.".into(),
        RallyAction::Place(count) => format!(
            "{count} Underground {} placed from Available Forces.",
            verb(count, "Guerrilla is", "Guerrillas are")
        ),
        RallyAction::FlipUnderground(count) => {
            format!("{}.", turned(count, "Active", "Underground"))
        }
        RallyAction::ReplaceWithBase {
            underground,
            active,
        } => format!(
            "{underground} Underground and {active} Active Guerrillas are replaced with 1 Base."
        ),
    }
}

/// What was asked and given, less a request still pending, which is in the summary.
fn transfers(told: &Transfers, action: Action) -> Option<Article> {
    let (giver, recipient) = (told.giver.name(), told.recipient.name());
    let no_move = matches!(
        action,
        Action::Construct | Action::Manifesto | Action::PaidRally
    ) && told.given == 0
        && told.unmet > 0;
    let title = match told.given {
        0 if no_move => "No Resources moved".into(),
        0 if told.unmet > 0 => format!("{giver} gives {recipient} nothing"),
        0 if told.withdrawn > 0 => format!("{recipient} asks {giver} for Resources"),
        0 => return None,
        1 => format!("{giver} gives {recipient} 1 Resource"),
        given => format!("{giver} gives {recipient} {given} Resources"),
    };
    let mut lines = vec![];
    match (told.asks - u16::from(told.pending.is_some()), told.asked) {
        (0, _) | (_, None) => {}
        (1, Some(amount)) => {
            lines.push(format!("{recipient} asked for {}.", resources(amount)));
        }
        (asks, _) => lines.push(format!("{recipient} asked {asks} times.")),
    }
    match (told.moves, told.balances) {
        (0, _) | (_, None) => {}
        (1, Some((from, to))) => lines.push(format!(
            "{giver} {}, {recipient} {}.",
            change(from),
            change(to)
        )),
        (moves, _) => lines.push(format!("They move in {moves} transfers.")),
    }
    let requests = |n: u16| format!("{n} request{}", if n == 1 { "" } else { "s" });
    if no_move {
        lines.push(format!("{giver} answered {}.", requests(told.unmet)));
    } else if told.unmet > 0 {
        lines.push(format!(
            "{giver} answers {} with nothing.",
            requests(told.unmet)
        ));
    }
    if told.withdrawn > 0 {
        lines.push(format!(
            "{recipient} withdraws {}.",
            requests(told.withdrawn)
        ));
    }
    Some(article(title, lines))
}

/// What else differs between `first` and `last`, each kind only if it changed.
pub(super) fn notes(first: &Moment, last: &Moment, faction: Faction) -> Vec<Article> {
    [
        ("Control", control(first, last)),
        ("Available Forces", available(first, last)),
        ("Markers", markers(first, last)),
        ("Victory totals", totals(first, last)),
        ("Eligibility", eligibility(first, last, faction)),
    ]
    .into_iter()
    .filter(|(_, lines)| !lines.is_empty())
    .map(|(title, lines)| article(title, lines))
    .collect()
}

fn control_name(control: Option<Faction>) -> &'static str {
    control.map_or("none", Faction::name)
}

fn casino_effects(space: &str, effects: &CasinoEffects) -> impl Iterator<Item = String> {
    let open = effects
        .open
        .map(|FromTo { from, to }| format!("Syndicate open Casinos: {from} → {to}."));
    let control = effects.control.map(|(from, to)| {
        format!(
            "{space} Control: {} → {}.",
            control_name(from),
            control_name(to)
        )
    });
    open.into_iter().chain(control)
}

fn control(first: &Moment, last: &Moment) -> Vec<String> {
    first
        .spaces
        .iter()
        .zip(&last.spaces)
        .filter(|(was, is)| was.control() != is.control())
        .map(|(was, is)| {
            format!(
                "{}: {} → {}.",
                is.name,
                control_name(was.control()),
                control_name(is.control())
            )
        })
        .collect()
}

fn available(first: &Moment, last: &Moment) -> Vec<String> {
    last.available
        .iter()
        .filter_map(|group| {
            let from = total(&first.available, group.faction, group.kind);
            (from != group.count).then(|| {
                format!(
                    "{} {}: {from} → {}.",
                    group.faction.name(),
                    kind_name(group.kind, 2),
                    group.count
                )
            })
        })
        .collect()
}

fn markers(first: &Moment, last: &Moment) -> Vec<String> {
    let (from, to) = (first.markers_available, last.markers_available);
    (from != to)
        .then(|| {
            format!("Terror and Sabotage markers available: {from} → {to} of {MARKER_SUPPLY}.")
        })
        .into_iter()
        .collect()
}

/// The totals the factions' victories count, where one changed (R 7.2).
fn totals(first: &Moment, last: &Moment) -> Vec<String> {
    standings(first, last)
        .into_iter()
        .filter(|row| row.score.from != row.score.to)
        .map(|row| {
            let FromTo { from, to } = row.score;
            let counts = match row.faction {
                Faction::Government => "Total Support",
                Faction::M26 => "Total Opposition + Bases",
                Faction::Directorio => "Controlled Population + Bases",
                Faction::Syndicate => "open Casinos",
            };
            format!("{} {counts}: {from} → {to}.", row.faction.name())
        })
        .collect()
}

/// What changed on the Sequence of Play (R 2.3).
fn eligibility(first: &Moment, last: &Moment, faction: Faction) -> Vec<String> {
    let (was, is) = (&first.eligibility, &last.eligibility);
    let mut lines = vec![];
    if let Some(recorded) = is.recorded_box(faction) {
        let text = if recorded == crate::SequenceBox::Event {
            format!("{} recorded the Event.", faction.name())
        } else if recorded == crate::SequenceBox::LimitedOperation {
            format!("{} recorded Limited Operation.", faction.name())
        } else {
            format!("{} is in the {} box.", faction.name(), recorded.name())
        };
        lines.push(text);
    }
    // What R 2.3.3 and 2.3.7 leave the faction that acted, which the card's end states below
    // with the others'. The Manifesto alone keeps the faction that executed it Eligible.
    if last.preview_card.is_some()
        && is.next_card.is_none()
        && let Some(eligible) = is.after_acting[faction.index()]
    {
        lines.push(format!(
            "{} is {} for the next card.",
            faction.name(),
            if eligible { "Eligible" } else { "Ineligible" }
        ));
    }
    // After the last card nothing is left to be Eligible for.
    if let Some(card) = last.preview_card
        && (was.eligible != is.eligible || (was.next_card.is_none() && is.next_card.is_some()))
    {
        let those = |eligible: bool| {
            let names: Vec<String> = Faction::ALL
                .into_iter()
                .filter(|f| is.eligible[f.index()] == eligible)
                .map(|f| f.name().to_owned())
                .collect();
            listing(&names)
        };
        let ineligible = those(false);
        if ineligible.is_empty() {
            lines.push(format!("All four factions are Eligible for card {card}."));
        } else {
            lines.push(format!(
                "Card {card}: {} Eligible, {ineligible} Ineligible.",
                those(true),
            ));
        }
    }
    if was.event_restriction != is.event_restriction
        && let Some(kept) = is.event_restriction
    {
        lines.push(format!(
            "The Event keeps {} Ineligible through card {}.",
            kept.faction.name(),
            kept.through_card
        ));
    }
    if first.next != last.next
        && let Some(next) = &last.next
    {
        lines.push(format!("Next: {}, {}.", next.faction.name(), next.role));
    }
    lines
}
