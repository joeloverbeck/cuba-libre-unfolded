//! The seat brief (#204): what a faction's player knows at the table, from that faction's
//! side, given to its session when it joins. Its rules are those of the March 2019 Living
//! Rules; each statement names its own. Its numbers are the rules authority's. It gives no
//! advice, and tells nothing that the faction may not know.

use super::view::{RULES, Rules};
use crate::{Faction, Group, HeldCash, Kind, Observation, Played, PlayedOn, Standing, State};
use serde::Serialize;
use std::sync::LazyLock;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Brief {
    pub faction: Faction,
    pub name: &'static str,
    pub who: &'static str,
    /// The match revision its numbers are of.
    pub revision: u64,
    pub rules: Rules,
    pub victory: Victory,
    /// When victory is checked, and how the factions rank.
    pub ranking: &'static str,
    /// Its own pieces on the map.
    pub pieces: Vec<Pieces>,
    /// Its Available Forces.
    pub available: Vec<Pieces>,
    /// What an Operation and a Special Activity are.
    pub actions: &'static str,
    pub operations: Vec<Action>,
    pub special_activities: Vec<Action>,
    /// What a faction may do beside its actions: transfers, and removing its own pieces.
    pub dealings: &'static str,
    /// Where the Cash markers are and whose each is.
    pub cash: Cash,
    pub rivals: Vec<Victory>,
}

/// The Cash markers (R 1.4, 4.5.2): each held one, and how many are Available.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Cash {
    pub rule: &'static str,
    pub held: Vec<HeldCash>,
    pub available: u8,
}

const CASH: &str = "There are 4 Cash markers. Each is Available or beneath one Guerrilla or cube on the map, of any faction, and moves with it; Bases and Casinos hold none (R 1.4, 4.5.2). The holding piece's faction owns the Cash, and a piece may hold several. If a piece holding Cash is removed, its owner must immediately transfer the Cash to another Guerrilla or cube in the same space, of any faction, or remove it (R 4.5.2). \"holder\" tells apart, from 1, the pieces of one faction, kind and face in a space that hold Cash.";

/// A faction's victory condition and how it stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Victory {
    pub name: &'static str,
    pub condition: &'static str,
    pub margin_rule: &'static str,
    /// What contributes.
    pub counts: &'static str,
    pub standing: Standing,
}

/// Pieces of one kind and state in a space, or of one kind Available.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Pieces {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub space: Option<String>,
    pub kind: Kind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<State>,
    pub count: u8,
}

/// An Operation or a Special Activity of the rules.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Action {
    pub name: &'static str,
    pub rule: &'static str,
    pub purpose: &'static str,
    /// The Operations a Special Activity may accompany.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accompanies: Option<&'static str>,
    /// Where this build plays it.
    pub played: String,
}

/// Static per-faction Operation and Special Activity entries: `Played::of` and
/// `Played::card_17_roles` depend only on the faction and action name, never on the
/// current match observation.
fn faction_actions(faction: Faction) -> &'static (Vec<Action>, Vec<Action>) {
    static ACTIONS_BY_FACTION: LazyLock<[(Vec<Action>, Vec<Action>); 4]> = LazyLock::new(|| {
        Faction::ALL.map(|f| {
            let ops = operations(f)
                .into_iter()
                .map(|(name, rule, purpose)| Action::new(f, name, rule, purpose, None))
                .collect();
            let sas = special_activities(f)
                .into_iter()
                .map(|(name, rule, accompanies, purpose)| {
                    Action::new(f, name, rule, purpose, Some(accompanies))
                })
                .collect();
            (ops, sas)
        })
    });
    &ACTIONS_BY_FACTION[faction.index()]
}

impl Brief {
    /// What `faction`'s player is told of `seen`.
    pub fn of(seen: &Observation, faction: Faction) -> Self {
        let own = |group: &&Group| group.faction == faction;
        let (operations, special_activities) = faction_actions(faction);
        Self {
            faction,
            name: faction.name(),
            who: who(faction),
            revision: seen.revision,
            rules: RULES,
            victory: Victory::of(seen, faction),
            ranking: RANKING,
            pieces: seen
                .spaces
                .iter()
                .flat_map(|space| {
                    space.pieces.iter().filter(own).map(|group| Pieces {
                        space: Some(space.name.clone()),
                        kind: group.kind,
                        state: Some(group.state),
                        count: group.count,
                    })
                })
                .collect(),
            available: seen
                .available
                .iter()
                .filter(own)
                .map(|group| Pieces {
                    space: None,
                    kind: group.kind,
                    state: None,
                    count: group.count,
                })
                .collect(),
            actions: ACTIONS,
            operations: operations.clone(),
            special_activities: special_activities.clone(),
            dealings: DEALINGS,
            cash: Cash {
                rule: CASH,
                held: HeldCash::on(&seen.spaces),
                available: seen.cash_available,
            },
            rivals: Faction::ALL
                .into_iter()
                .filter(|rival| *rival != faction)
                .map(|rival| Victory::of(seen, rival))
                .collect(),
        }
    }
}

impl Victory {
    fn of(seen: &Observation, faction: Faction) -> Self {
        let (condition, margin_rule, counts) = victory(faction);
        Self {
            name: faction.name(),
            condition,
            margin_rule,
            counts,
            standing: seen
                .standings
                .iter()
                .find(|standing| standing.faction == faction)
                .expect("the authority states every faction's standing")
                .clone(),
        }
    }
}

impl Action {
    fn new(
        faction: Faction,
        name: &'static str,
        rule: &'static str,
        purpose: &'static str,
        accompanies: Option<&'static str>,
    ) -> Self {
        Self {
            name,
            rule,
            purpose,
            accompanies,
            played: format_played(
                Played::of(faction, name),
                &Played::card_17_roles(faction, name),
            ),
        }
    }
}

fn format_played(played: Played, card_17_roles: &[&str]) -> String {
    let cards = format_cards(&played.on_cards, card_17_roles);
    let free = played.free_rally.map(|card| {
        format!(
            "on card {card}, if the Event executor plays the unshaded Event and selects this faction (R 5.1): free, in each space where it has a Base, whatever the Support or Opposition there"
        )
    });
    match (cards, free) {
        (None, None) => "not in this build".into(),
        (Some(cards), None) => cards,
        (None, Some(free)) => free,
        (Some(cards), Some(free)) => format!("{cards} as a paid Operation; and {free}"),
    }
}

/// Card 17's entry for an action with an optional Special Activity: the activity goes
/// with the roles that allow it, and a Limited Operation has none (R 2.3.5).
fn card_17_with_activity(card_17_roles: &[&str], activity: &str) -> String {
    let (limited, others): (Vec<&str>, Vec<&str>) = card_17_roles
        .iter()
        .partition(|role| role.starts_with("a Limited Operation"));
    let with = |roles: &[&str]| format!("{} (with or without {activity})", roles.join(" or "));
    let without = |roles: &[&str]| format!("{} (without {activity})", roles.join(" or "));
    match (others.is_empty(), limited.is_empty()) {
        (false, false) => format!("on card 17 as {} or {}", with(&others), without(&limited)),
        (false, true) => format!("on card 17 as {}", with(&others)),
        (true, _) => format!("on card 17 as {}", without(&limited)),
    }
}

/// The cards on which an action is played; card 17's entry names the roles in which
/// that card offers it, when `card_17_roles` gives them.
fn format_cards(on_cards: &[PlayedOn], card_17_roles: &[&str]) -> Option<String> {
    if on_cards.is_empty() {
        return None;
    }
    let roles = |card: u8| match card_17_roles {
        _ if card != 17 => String::new(),
        [] => String::new(),
        roles => format!(" as {}", roles.join(" or ")),
    };
    let listed = if on_cards
        .iter()
        .any(|entry| entry.optional_activity.is_some() || !roles(entry.card).is_empty())
    {
        let parts: Vec<String> = on_cards
            .iter()
            .map(|entry| match entry.optional_activity {
                Some(activity) if entry.card == 17 && !card_17_roles.is_empty() => {
                    card_17_with_activity(card_17_roles, activity)
                }
                Some(activity) => format!(
                    "on card {} (with or without {activity}){}",
                    entry.card,
                    roles(entry.card)
                ),
                None => format!("on card {}{}", entry.card, roles(entry.card)),
            })
            .collect();
        match parts.as_slice() {
            [only] => only.clone(),
            [first, second] => format!("{first}, and {second}"),
            many => format!(
                "{}, and {}",
                many[..many.len() - 1].join(", "),
                many.last().unwrap()
            ),
        }
    } else {
        match on_cards {
            [only] => format!("on card {}", only.card),
            [first, second] => format!("on cards {} and {}", first.card, second.card),
            many => {
                let head = many[..many.len() - 1]
                    .iter()
                    .map(|entry| entry.card.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("on cards {head} and {}", many.last().unwrap().card)
            }
        }
    };
    Some(listed)
}

fn who(faction: Faction) -> &'static str {
    match faction {
        Faction::Government => {
            "You play the Government (Govt, blue), the one faction that is not Insurgent (R 1.0, 1.5). Its pieces are Troops, Police and Bases (R 1.4). Every other faction is its enemy (R 1.5)."
        }
        Faction::M26 => {
            "You play 26July (M26, red), an Insurgent faction: the leftist Movement of 26July, led by Fidel Castro (R 1.0, 1.5; Key Terms Index). Its pieces are Guerrillas and Bases (R 1.4). Every other faction is its enemy (R 1.5)."
        }
        Faction::Directorio => {
            "You play Directorio (DR, yellow), an Insurgent faction: the anti-communist, anti-Batista Revolutionary Directorate (R 1.0, 1.5). Its pieces are Guerrillas and Bases (R 1.4). Every other faction is its enemy (R 1.5)."
        }
        Faction::Syndicate => {
            "You play the Syndicate (green), an Insurgent faction: organized crime (R 1.0, 1.5). Its pieces are Guerrillas and Casinos, which are its Bases (R 1.4). Every other faction is its enemy (R 1.5)."
        }
    }
}

/// A faction's condition (R 7.2), its margin (R 7.3) and what contributes.
fn victory(faction: Faction) -> (&'static str, &'static str, &'static str) {
    match faction {
        Faction::Government => (
            "All Cities are at Active Support and Total Support exceeds 18 (R 7.2).",
            "Total Support − 18 (R 7.3).",
            "Total Support is 2 × the Population in Active Support + 1 × the Population in Passive Support (R 1.6.3).",
        ),
        Faction::M26 => (
            "Total Opposition plus the number of 26July Bases exceeds 15 (R 7.2).",
            "Total Opposition + 26July Bases − 15 (R 7.3).",
            "Total Opposition is 2 × the Population in Active Opposition + 1 × the Population in Passive Opposition; its Bases on the map count (R 1.6.3).",
        ),
        Faction::Directorio => (
            "Total Population in spaces Controlled by Directorio plus the number of Directorio Bases exceeds 9 (R 7.2).",
            "Directorio-Controlled Population + Directorio Bases − 9 (R 7.3).",
            "It Controls a Province or City if its pieces there exceed those of all other factions combined; a closed Casino is no piece for this (R 1.7). Its Bases on the map count (R 1.6.3).",
        ),
        Faction::Syndicate => (
            "The Syndicate has more than 7 open Casinos and Resources above 30 (R 7.2).",
            "The lower of open Casinos − 7 and Syndicate Resources − 30 (R 7.3).",
            "Open Casinos on the map (R 1.4.4, 1.6.3) and its Resources (R 1.8).",
        ),
    }
}

const RANKING: &str = "Victory is checked at the start of each Propaganda Round: if a faction meets its condition, the game ends (R 6.1, 7.2). Otherwise it ends with the final Propaganda card (R 2.4.1, 6.3.5). Either way the faction with the highest victory margin comes first (R 7.1, 7.3), and ties go to the Syndicate, then Directorio, then 26July (R 7.1). This build plays no Propaganda Round, so it checks no victory: a margin is a standing and not a result.";

const ACTIONS: &str = "A faction that executes an Operation chooses 1 of these 4 (R 3.1). When it executes one in its turn on an Event card (R 2.3), in at least 1 space, it may also execute 1 type of Special Activity, at any one time immediately before, during or immediately after it; a Limited Operation, in 1 space, has none, and neither has a free Operation that an Event grants unless the Event says so (R 2.3.5, 3.1.2, 4.1). A faction that executes the Event, or an Operation that is not free, is Ineligible for the next card unless the Event says otherwise, and after the 1st Eligible's Operation with a Special Activity the 2nd Eligible may execute the Event instead of a Limited Operation (R 2.3.4, 2.3.7, 5.5). \"played\" says where this build plays each. Pass (R 2.3.3) and a card's Event (R 5.1) are neither: your view lists them when they are yours to choose.";

const DEALINGS: &str = "A faction may give another only Resources or Cash, and Resources only while the giver or the receiver executes an Operation, Special Activity or Event. In a transfer, the giver decides. Negotiations are open and agreements bind nobody (R 1.5.1). While it executes one, a faction may remove its own pieces from the map to its Available Forces (R 1.4.1). This build plays Resource transfers and such removal while 26July executes March, Attack, Terror, an Event, the Event's free Rally, or paid Rally on cards 17 and 22, while Directorio executes the Event, its paid Rally, March, Attack or Terror, and while the Government executes Train, Assault or an Event. While the Syndicate executes Construct or an Event, it may transfer Resources, return its own pieces or voluntarily close an open Casino in place (R 1.5.1, 1.4.1, 1.4.5). While 26July makes the free Rally that another faction's Event grants it, both are executing (R 3.1.2, 5.5): each has these choices of its own, and the Event executor's end with the Rally. Its view lists them while 26July decides, but its session is not called for them. Returning a Cash holder moves its Cash under R 4.5.2; on card 17, once Profit has placed Cash, its owner may also transfer it to another Guerrilla or cube in the same space, of any faction, whichever faction decides; the receiver cannot refuse it; and when the Syndicate finishes, each other faction that could transfer Cash is asked once to transfer it or keep it (local policy, #560). On later cards such voluntary Cash transfers remain inspection-only (local policy). A transfer stands once made: it commits no Operation, and a faction that goes back from one (Terror, a paid Rally or a Limited Operation) keeps what it received, so a Resource transfer is not refunded if the receiver goes back (R 1.5.1; #530, #531). Before an owed Limited Construct payment, Syndicate must keep an affordable legal space to manage its pieces, and once that has committed it, when it gives Resources (local policy, #215, #477, #530); before an owed Limited Rally, Limited Train or Limited Assault payment, Directorio or Government must hold its cost to remove pieces, and once a removal has committed it, keep that cost when it gives (local policy, #215, #521, #523, #530, #550).";

/// A name, its section and its purpose.
type Operation = (&'static str, &'static str, &'static str);

const MARCH: Operation = (
    "March",
    "R 3.3.2",
    "Moves its Guerrillas into adjacent spaces, where a moving group may become Active.",
);
const ATTACK: Operation = (
    "Attack",
    "R 3.3.3",
    "Where it has a Guerrilla and there is an enemy piece: Activates all its Guerrillas there and rolls a die to remove up to 2 enemy pieces; Casinos close instead.",
);
const TERROR_TO_NEUTRAL: Operation = (
    "Terror",
    "R 3.3.4",
    "Activates 1 of its Underground Guerrillas in each selected space: in a City or Province, places a Terror marker and shifts any Support or Opposition 1 level toward Neutral; in an Economic Center, places Sabotage.",
);

/// The 4 Operations of a faction (R 3.2, 3.3), by section.
fn operations(faction: Faction) -> [Operation; 4] {
    match faction {
        Faction::Government => [
            (
                "Train",
                "R 3.2.1",
                "In Cities and Provinces (costing the US Alliance rate per space): places up to 4 Available Troops and Police in Cities and Provinces with a Government Base; then, in up to 1 selected space, replaces 2 cubes with 1 Available Government Base (within stacking) or conducts Civic Action at 4 Resources per step. On card 17, Government may take it as 1st Eligible (Operation Only), as 2nd Eligible after the 1st Eligible's Event (Operation + Special Activity box, local policy), or as a Limited Operation in 1 space after the 1st Eligible's Operation (follow-up still allowed in that space).",
            ),
            (
                "Garrison",
                "R 3.2.2",
                "Pays the US Alliance rate once total: moves any number of Troops and Police from any spaces to any Cities or Economic Centers (including 0 cubes), Activates 1 Guerrilla per cube in every Economic Center (even during a Limited Operation, exhausting each targeted faction before spillover), and optionally Assaults in 1 Economic Center at no added cost. On card 17, Government may take it as 1st Eligible (Operation Only), as 2nd Eligible after the 1st Eligible's Event (Operation + Special Activity box, local policy), or as a Limited Operation after the 1st Eligible's Operation (single destination space; Assault restricted to the destination EC).",
            ),
            (
                "Sweep",
                "R 3.2.3",
                "Pays the US Alliance rate per selected City or Province: moves any desired adjacent Troops into selected destinations (Police stay and count; Troops may move from adjacent Cities, Provinces or Economic Centers, and eligible Troops may stay in place), then Activates 1 Guerrilla per cube outside Forest or 1 per 2 cubes rounded down in Forest (exhausting each targeted faction before spillover). On card 17, Government may take it as 1st Eligible (Operation Only), as 2nd Eligible after the 1st Eligible's Event (Operation + Special Activity box, local policy), or as a Limited Operation after the 1st Eligible's Operation (1 destination space, with adjacent Troops from one or more spaces).",
            ),
            (
                "Assault",
                "R 3.2.4",
                "Removes Insurgents' Active Guerrillas in selected spaces and, once a targeted faction has no Guerrillas there, its Bases; Casinos close instead.",
            ),
        ],
        Faction::M26 => [
            (
                "Rally",
                "R 3.3.1",
                "In Cities and Provinces at Neutral or Opposition, pay 1 Resource per selected space. 26July places 1 Available Guerrilla or replaces 2 with a Base. With a Base there, it can flip all its Guerrillas Underground or recruit up to twice its local Bases plus twice the population, limited by Available Guerrillas.",
            ),
            MARCH,
            ATTACK,
            (
                "Terror",
                "R 3.3.4",
                "Activates 1 of its Underground Guerrillas in each selected space: in a City or Province, places a Terror marker and shifts the space 1 level toward Active Opposition; in an Economic Center, places Sabotage.",
            ),
        ],
        Faction::Directorio => [
            (
                "Rally",
                "R 3.3.1",
                "In Provinces and Cities at Neutral, Passive Support or Passive Opposition: places Guerrillas or replaces 2 with a Base; where it has a Base, may instead flip all its Guerrillas there Underground. On card 17, Directorio may take it as 1st Eligible after 26July Passes (Operation Only), as 2nd Eligible after 26July's Event (recorded in the Operation + Special Activity box, local policy), or as a Limited Operation in 1 space after 26July's Operation, beside the Event if 26July used a Special Activity (R 2.3.4–5).",
            ),
            MARCH,
            ATTACK,
            TERROR_TO_NEUTRAL,
        ],
        Faction::Syndicate => [
            (
                "Rally",
                "R 3.3.1",
                "In Provinces and Cities: places a Guerrilla; where it has an open Casino, may instead flip all its Guerrillas there Underground. Any Support level allows it. On card 17, Syndicate acts last: as 1st Eligible after the other three Pass, with or without Profit, Muscle or Bribe; as 2nd Eligible after the 1st Eligible's Event, with or without Profit, Muscle or Bribe, in the Operation + Special Activity box (local policy); after the 1st Eligible's Operation, as a Limited Operation (R 2.3.4–5).",
            ),
            MARCH,
            TERROR_TO_NEUTRAL,
            (
                "Construct",
                "R 3.3.5",
                "In Cities and Provinces that the Government or the Syndicate Controls: places a closed Casino or opens a closed one. A closed Casino counts for neither Control nor Syndicate's open Casinos until it opens (R 1.4.4, 1.7). On card 18 after Government Assault and on card 22 after 26July's Rally, Syndicate may take it as a Limited Operation (R 2.3.5); on card 20 after 26July's Event, as an Operation with or without Profit (R 2.3.4, 4.1), recorded in the Operation + Special Activity box (local policy). On card 17, Syndicate acts last: as 1st Eligible after the other three Pass, with or without Profit, Muscle or Bribe; as 2nd Eligible after the 1st Eligible's Event, with or without Profit, Muscle or Bribe, in the Operation + Special Activity box (local policy); after the 1st Eligible's Operation, as a Limited Operation (R 2.3.4–5).",
            ),
        ],
    }
}

/// A name, its section, the Operations it may accompany and its purpose.
type SpecialActivity = (&'static str, &'static str, &'static str, &'static str);

const ANY_OPERATION: &str = "any Operation (R 4.1.1)";
const AMBUSH: &str = "In 1 space selected for Attack where it has an Underground Guerrilla: the Attack Activates only 1 such Guerrilla, succeeds without a roll and places 1 of its Guerrillas.";

/// The 3 Special Activities of a faction (R 4.2 to 4.5), by section.
fn special_activities(faction: Faction) -> [SpecialActivity; 3] {
    match faction {
        Faction::Government => [
            (
                "Transport",
                "R 4.2.1",
                ANY_OPERATION,
                "Before, during, or after Train, Garrison, Sweep or Assault: moves 1 to 3 Government Troops (never Police) from 1 City or Government Base to any 1 other space. Using Transport as 1st Eligible opens the Event to the 2nd Eligible faction.",
            ),
            (
                "Air Strike",
                "R 4.2.2",
                "Garrison, Sweep or Assault",
                "In a Province or Economic Center, unless US Alliance is Embargoed: removes 1 Active Guerrilla or, if the targeted faction has no Guerrillas there, removes or closes 1 of its Bases.",
            ),
            (
                "Reprisal",
                "R 4.2.3",
                "Garrison, Sweep or Assault",
                "In 1 Government-Controlled space: places a Terror marker, shifts any Opposition 1 level toward Neutral and relocates 1 Guerrilla to an adjacent space.",
            ),
        ],
        Faction::M26 => [
            (
                "Infiltrate",
                "R 4.3.1",
                "Rally or March",
                "Before, during, or after Rally or March: in 1 space without Support, including an Economic Center, with an Underground 26July Guerrilla there or adjacent, remove 1 Police, or 1 Troop if no Police are there, or replace it with an Available Underground Guerrilla. Using Infiltrate as 1st Eligible opens the Event to the 2nd Eligible faction.",
            ),
            ("Ambush", "R 4.3.2", "Attack", AMBUSH),
            (
                "Kidnap",
                "R 4.3.3",
                "Terror",
                "In 1 space of this Terror that is a City or an Economic Center or has an open Casino, with more 26July Guerrillas than Police: takes a die roll of Resources, or 1 Cash marker if the target has Cash there, from the Government (City or Economic Center) or the Syndicate (open Casino), then closes 1 open Casino there, if any.",
            ),
        ],
        Faction::Directorio => [
            (
                "Subvert",
                "R 4.4.1",
                "Rally or March",
                "In 1 Directorio-Controlled Province: adds its Population to Directorio Resources and sets it to Neutral.",
            ),
            ("Ambush", "R 4.4.2", "Attack", AMBUSH),
            (
                "Assassinate",
                "R 4.4.3",
                "Terror",
                "Before, during, or after full Terror, in 1 selected space where Directorio Guerrillas outnumber Police: remove 1 enemy piece, including a protected Base, or close 1 open Casino. A closed Casino is unaffected. Any Cash the target's owner removes goes under a Directorio Guerrilla there (R 4.5.2).",
            ),
        ],
        Faction::Syndicate => [
            (
                "Profit",
                "R 4.5.1",
                "Rally, March or Construct",
                "Places 1 Cash marker in each of 1 or 2 spaces with an open Casino; or closes Casinos and removes Syndicate Cash for 3 Resources each.",
            ),
            (
                "Muscle",
                "R 4.5.3",
                "Rally, March or Construct",
                "From any one or two other spaces, relocates 1 or 2 Police to a City with an open Casino, or 1 or 2 Troops to an Economic Center or to a Province with an open Casino.",
            ),
            (
                "Bribe",
                "R 4.5.4",
                ANY_OPERATION,
                "In 1 space, for 3 Resources: removes up to 2 cubes, removes or flips up to 2 Guerrillas, or removes an enemy Base.",
            ),
        ],
    }
}
