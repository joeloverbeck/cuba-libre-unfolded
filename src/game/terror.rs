//! 26July's, Directorio's and Syndicate's Terror (R 3.3.4): any spaces with one of its
//! Underground Guerrillas, one after the other, with Kidnap, Assassinate or Bribe (R 4.3.3,
//! 4.4.3, 4.5.4).
use super::{
    cash::{Way, split_holder},
    *,
};

mod assassinate;
mod kidnap;
pub(crate) use assassinate::OPEN as ASSASSINATE;
pub(super) use assassinate::PREFIX as ASSASSINATE_PREFIX;
pub(crate) use assassinate::{AssassinatePhase, Assassination};
pub use kidnap::Ransom;
#[cfg(feature = "tabletop")]
pub(crate) use kidnap::ransom_commit;
pub(super) use kidnap::{OPEN as KIDNAP, PREFIX as KIDNAP_PREFIX, commits_kidnap};

/// Opens 26July's Terror, Directorio's and Syndicate's.
pub(super) const M26_TERROR: &str = "terror";
pub(super) const DIRECTORIO_TERROR: &str = "directorio:terror";
pub(super) const SYNDICATE_TERROR: &str = "syndicate:terror";
/// Every action of an open Terror. Followed by the space, by [`OPPOSITION`] or [`NEUTRAL`]
/// where 26July chooses between them, and by the holder that turns ([`Way::id`]).
pub(crate) const PREFIX: &str = "terror:";
pub(crate) const FINISH: &str = "terror:finish";
const OPPOSITION: &str = ":opposition";
const NEUTRAL: &str = ":neutral";
/// Resolves a Terror space paid ahead before a Launder when no Underground Guerrilla remains
/// there after the free Operation (local policy, #807).
const NO_GUERRILLA_LEFT: &str = ":none";

const RULE: &str = "R 3.3.4";

/// A Terror in progress or finished.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Terror {
    faction: Faction,
    /// The spaces in which it resolved, in the order that the faction chose. Markers already on
    /// the map do not record whether this Operation visited a space.
    resolved: Vec<Resolved>,
    /// A City or Province paid ahead for before a Launder, to be resolved before any other
    /// (R 2.3.6).
    #[serde(deserialize_with = "Option::deserialize")]
    pub(super) ahead: Option<String>,
    activity: TerrorActivity,
}

/// The Special Activity that accompanies the faction's Terror.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum TerrorActivity {
    Kidnap(kidnap::Kidnapping),
    Assassinate(assassinate::Assassinate),
    Syndicate(Option<SyndicateActivity>),
}

/// The Terror in progress, as the table and the reports read it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TerrorView {
    pub faction: Faction,
    /// The spaces in which it resolved, in that order.
    pub resolved: Vec<Resolved>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ahead: Option<String>,
}

/// Which way a Terror shifts its City or Province. An economic center has no level to shift.
#[derive(Clone, Copy, PartialEq)]
enum Toward {
    Neutral,
    ActiveOpposition,
}

impl Toward {
    fn words(self) -> &'static str {
        match self {
            Self::Neutral => "toward Neutral",
            Self::ActiveOpposition => "toward Active Opposition",
        }
    }

    fn shifts(self, space: &Space) -> i8 {
        match self {
            Self::Neutral => space.support - space.support.signum(),
            Self::ActiveOpposition => space.support_shifted_toward_active_opposition(1),
        }
    }
}

impl Terror {
    pub(super) fn open(faction: Faction) -> Self {
        Self {
            faction,
            resolved: vec![],
            ahead: None,
            activity: match faction {
                Faction::M26 => TerrorActivity::Kidnap(Default::default()),
                Faction::Directorio => TerrorActivity::Assassinate(Default::default()),
                Faction::Syndicate => TerrorActivity::Syndicate(None),
                Faction::Government => unreachable!("Government has no Terror (R 3.2)"),
            },
        }
    }

    pub(super) fn open_syndicate(limited: bool) -> Self {
        Self {
            faction: Faction::Syndicate,
            resolved: vec![],
            ahead: None,
            activity: TerrorActivity::Syndicate((!limited).then_some(SyndicateActivity::Unused)),
        }
    }

    pub(super) fn faction(&self) -> Faction {
        self.faction
    }

    pub(super) fn resolved(&self) -> &[Resolved] {
        &self.resolved
    }

    pub(super) fn assassinate_open(&self) -> bool {
        matches!(
            self.activity,
            TerrorActivity::Assassinate(
                assassinate::Assassinate::ChoosingSpace
                    | assassinate::Assassinate::ChoosingTarget(_)
            )
        )
    }

    pub(super) fn syndicate_activity(&self) -> Option<&SyndicateActivity> {
        match &self.activity {
            TerrorActivity::Syndicate(activity) => activity.as_ref(),
            _ => None,
        }
    }

    pub(super) fn syndicate_activity_mut(&mut self) -> Option<&mut SyndicateActivity> {
        match &mut self.activity {
            TerrorActivity::Syndicate(activity) => activity.as_mut(),
            _ => None,
        }
    }

    fn used(&self, id: &str) -> bool {
        self.resolved.iter().any(|terror| terror.space == id)
    }

    /// The Special Activity that it has committed.
    pub(super) fn special_activity(&self) -> Option<SpecialActivity> {
        match &self.activity {
            TerrorActivity::Kidnap(kidnap) => kidnap.used_space().map(|_| SpecialActivity::Kidnap),
            TerrorActivity::Assassinate(assassinate) => {
                assassinate.outcome().map(|_| SpecialActivity::Assassinate)
            }
            TerrorActivity::Syndicate(Some(activity)) => activity.committed(),
            TerrorActivity::Syndicate(None) => None,
        }
    }

    pub(super) fn committed(&self) -> bool {
        !self.resolved.is_empty() || self.ahead.is_some() || self.special_activity().is_some()
    }

    /// The space whose Terror is still to come, because its Kidnap or Assassinate came first.
    fn owed(&self) -> Option<&str> {
        let space = match &self.activity {
            TerrorActivity::Kidnap(kidnap) => kidnap.used_space(),
            TerrorActivity::Assassinate(assassinate) => assassinate.used_space(),
            TerrorActivity::Syndicate(_) => None,
        };
        space.filter(|id| !self.used(id))
    }
}

fn cost(space: &Space) -> u8 {
    u8::from(space.terrain != Terrain::EconomicCenter)
}

/// The ways that `faction` may shift `space`, each by what follows the space in its action. Only
/// 26July has two, and no space with Support does: there both are the same shift (R 3.3.4).
fn ways(space: &Space, faction: Faction) -> &'static [(&'static str, Toward)] {
    if faction == Faction::M26 && space.terrain != Terrain::EconomicCenter && space.support <= 0 {
        &[
            (OPPOSITION, Toward::ActiveOpposition),
            (NEUTRAL, Toward::Neutral),
        ]
    } else {
        &[("", Toward::Neutral)]
    }
}

/// The space and the way that `action` names, and the holder that it Activates.
fn target(action: &str) -> Option<(&str, Toward, Option<u8>)> {
    let (target, holder) = split_holder(action.strip_prefix(PREFIX)?);
    Some(if let Some(id) = target.strip_suffix(OPPOSITION) {
        (id, Toward::ActiveOpposition, holder)
    } else {
        let id = target.strip_suffix(NEUTRAL).unwrap_or(target);
        (id, Toward::Neutral, holder)
    })
}

/// The Guerrillas of which `faction`'s Terror Activates one.
fn activated(faction: Faction) -> cash::Piece {
    (faction, Kind::Guerrilla, State::Underground)
}

/// The way that `action` names, where 26July chooses between two in its space.
#[cfg(feature = "tabletop")]
pub(crate) fn way(action: &str) -> Option<&'static str> {
    let (id, toward, _) = target(action)?;
    let named = split_holder(action).0.len() > PREFIX.len() + id.len();
    named.then(|| toward.words())
}

/// Why Finish Terror waits for the Terror owed in `space`.
fn resolve_first(space: &Space) -> String {
    format!(
        "Resolve Terror in {} first: its Special Activity is done (R 4.1; local policy).",
        space.name
    )
}

impl Game {
    pub(super) fn terror_view(&self) -> Option<TerrorView> {
        let terror = self.operations.terror()?;
        Some(TerrorView {
            faction: terror.faction,
            resolved: terror.resolved.clone(),
            ahead: terror.ahead.clone(),
        })
    }

    /// The space whose Terror a Kidnap or an Assassinate still owes.
    pub(super) fn owed_terror(&self) -> Option<&str> {
        self.operations.terror()?.owed()
    }

    /// What the map's tag of `space` says while the faction chooses a Terror space, from the
    /// choices there.
    pub(super) fn terror_reason(
        &self,
        terror: &Terror,
        space: &Space,
        here: &[&Choice],
    ) -> Option<String> {
        let first = here.first()?;
        if terror.owed() == Some(space.id.as_str()) {
            return Some("Terror is owed here".into());
        }
        if let Some(ahead) = terror.ahead.as_deref() {
            return Some(
                if ahead == space.id {
                    "Paid · resolve Terror here"
                } else {
                    "Resolve the paid space first"
                }
                .into(),
            );
        }
        let supported = |action: &str| {
            let mut offered = here.iter().filter(|choice| choice.supported);
            offered.any(|choice| choice.action().starts_with(action))
        };
        let free = self.operations.free();
        let label = match (supported(PREFIX), supported(KIDNAP)) {
            (true, true) if free || cost(space) == 0 => "Terror · Free, or Kidnap",
            (true, true) => "Terror · 1 Resource, or Kidnap",
            (true, false) if free || cost(space) == 0 => "Terror · Free",
            (true, false) => "Terror · 1 Resource",
            (false, true) => "Kidnap can start here",
            (false, false) if first.supported => "Choose for Assassinate",
            (false, false) => {
                let mut remedies = here.iter().map(|choice| &choice.remedies);
                return Some(match remedies.find(|remedies| !remedies.is_empty()) {
                    Some(remedies) => remedy_line(remedies),
                    None => first.explanation.clone(),
                });
            }
        };
        Some(label.into())
    }

    /// The row that opens `faction`'s Terror (R 2.3.4–5, 3.3.4). It is refused while the faction
    /// has no qualifying Guerrilla on the map. For Syndicate's ordinary Terror, Bribe can flip an
    /// Active Syndicate Guerrilla Underground first (R 4.1, 4.5.4).
    pub(super) fn terror_offer(&self, faction: Faction, limited: bool) -> Choice {
        let id = match faction {
            Faction::M26 => M26_TERROR,
            Faction::Directorio => DIRECTORIO_TERROR,
            Faction::Syndicate => SYNDICATE_TERROR,
            Faction::Government => unreachable!("Government has no Terror (R 3.2)"),
        };
        let (label, rule) = if limited {
            ("Terror · Limited Operation", "R 2.3.4–5, 3.3.4")
        } else {
            ("Terror · Operation", RULE)
        };
        let name = faction.name();
        let has_underground = self
            .spaces
            .iter()
            .any(|space| underground(space, faction) > 0);
        let shift = match faction {
            Faction::M26 => "toward Active Opposition or toward Neutral",
            _ => "toward Neutral",
        };
        let effects = format!(
            "For 1 Resource a City or Province gets a Terror marker and shifts 1 level {shift}; an economic center gets Sabotage for nothing."
        );
        if faction == Faction::Syndicate {
            let has_any = self
                .spaces
                .iter()
                .any(|space| total(&space.pieces, faction, Kind::Guerrilla) > 0);
            if !has_any {
                let words = if limited {
                    "No space has an Underground Syndicate Guerrilla."
                } else {
                    "No space has an Underground Syndicate Guerrilla, and Syndicate has no Guerrilla on the map to Bribe Underground."
                };
                return self
                    .offer(id, label, false, rule, Said::stop(words))
                    .refused_as(Refusal::NoGuerrilla);
            }
            if !has_underground && limited {
                return self
                    .offer(
                        id,
                        label,
                        false,
                        rule,
                        Said::stop(
                            "No space has an Underground Syndicate Guerrilla, and a Limited Operation takes no Special Activity.",
                        ),
                    )
                    .refused_as(Refusal::NoSpace);
            }
            let said = if limited {
                Said::words(format!(
                    "Activate 1 Underground Syndicate Guerrilla in one space. {effects} No Special Activity (R 2.3.5)."
                ))
            } else if has_underground {
                Said::words(format!(
                    "Activate 1 Underground Syndicate Guerrilla in each space that you choose, one after the other. {effects} Bribe may accompany it (R 4.5.4)."
                ))
            } else {
                Said::words(format!(
                    "Use Bribe first to flip an Active Syndicate Guerrilla Underground (R 4.1, 4.5.4), then Activate 1 Underground Syndicate Guerrilla in each space that you choose. {effects}"
                ))
            };
            return self.offer(id, label, true, rule, said);
        }
        let said = if !has_underground {
            Said::stop(format!("No space has an Underground {name} Guerrilla."))
        } else {
            Said::words(if limited {
                format!(
                    "Activate 1 Underground {name} Guerrilla in one space. {effects} No Special Activity (R 2.3.5)."
                )
            } else {
                format!(
                    "Activate 1 Underground {name} Guerrilla in each space that you choose, one after the other. {effects}"
                )
            })
        };
        self.offer(id, label, has_underground, rule, said)
            .refused_as(Refusal::NoSpace)
    }

    pub(super) fn terror_back_choice(&self, terror: &Terror) -> Choice {
        if self.operations.laundered() {
            return self.laundered_back_choice("back-to-choice");
        }
        let mut back = self.offer(
            "back-to-choice",
            "Back to the action choice",
            true,
            "local policy",
            "Reconsider before the first Operation effect. A pending request is withdrawn and completed transfers stand.",
        );
        back.owner = terror.faction;
        back
    }

    pub(super) fn terror_choices(&self, terror: &Terror) -> Vec<Choice> {
        let limited = self.operations.limited();
        let mut choices = Vec::new();
        if !self.operations.committed() {
            choices.push(self.terror_back_choice(terror));
        }
        match &terror.activity {
            TerrorActivity::Assassinate(_) => {
                choices.push(self.assassinate_offer(Some(terror), limited));
            }
            TerrorActivity::Syndicate(_) => {
                if limited {
                    choices.push(self.limited_bribe_choice());
                } else {
                    choices.extend(self.use_bribe_choice());
                }
            }
            TerrorActivity::Kidnap(_) => {}
        }
        choices.extend(self.launder_offer());
        let offers = self.kidnap_offers(terror);
        for space in &self.spaces {
            let can_kidnap = offers
                .iter()
                .any(|c| c.supported && c.space() == Some(&space.id));
            choices.extend(self.terror_space_choices(terror, space, can_kidnap));
        }
        choices.extend(offers);
        let finish = self.finish_terror_choice(terror, &choices);
        choices.push(finish);
        choices
    }

    /// Terror in `space`: a choice for each way that the faction may shift it, or one refused
    /// choice. `kidnap` could pay for it.
    fn terror_space_choices(&self, terror: &Terror, space: &Space, kidnap: bool) -> Vec<Choice> {
        let faction = terror.faction;
        let free = self.operations.free();
        let is_ahead = terror.ahead.as_deref() == Some(space.id.as_str());
        if terror.ahead.is_some() && !is_ahead {
            let paid = self.space_named(terror.ahead.as_deref().unwrap());
            return vec![
                self.offer(
                    &format!("{PREFIX}{}", space.id),
                    format!("Terror · {}", space.name),
                    false,
                    RULE,
                    format!("Resolve Terror in {} first.", paid.name),
                )
                .refused_as(Refusal::Rules)
                .at(&space.id, true),
            ];
        }
        if is_ahead && underground(space, faction) == 0 {
            return vec![
                self.offer(
                    &format!("{PREFIX}{}{NO_GUERRILLA_LEFT}", space.id),
                    "Resolve · no Underground Guerrilla left",
                    true,
                    RULE,
                    format!(
                        "{} was paid for before Launder, and no Underground {} Guerrilla remains there now (local policy, #807).",
                        space.name,
                        faction.name()
                    ),
                )
                .at(&space.id, false),
            ];
        }
        let closed = if terror.used(&space.id) {
            Some("Terror resolved here (R 3.1)".to_owned())
        } else if self.operations.limited() && !terror.resolved.is_empty() {
            Some("Limited Terror: 1 space (R 2.3.5)".to_owned())
        } else if underground(space, faction) == 0 {
            Some(format!("No Underground {} Guerrilla", faction.name()))
        } else {
            None
        };
        let price = if free || is_ahead { 0 } else { cost(space) };
        let owed = self.terror_reserve(terror);
        let owed = owed.filter(|(owed, _)| owed.id != space.id);
        let needs = price + owed.map_or(0, |(_, reserve)| reserve);
        let balance = self.resources[faction.index()];
        if closed.is_none() && balance >= needs {
            let eff = self.effective_space(space);
            let picks = Pick::one(&eff, activated(faction));
            let mut here: Vec<Choice> = ways(space, faction)
                .iter()
                .flat_map(|(way, toward)| {
                    let pick = |pick| self.terror_way(space, way, *toward, pick, is_ahead);
                    picks.iter().map(pick).collect::<Vec<_>>()
                })
                .collect();
            // Paying ahead is offered only for Cities and Provinces (cost > 0), never for 0-cost
            // economic centers (R 2.3.6).
            if !is_ahead && price > 0 {
                here.extend(self.launder_before_space(launder::TERROR, space, price));
            }
            return here;
        }
        let short = closed.is_none();
        let reason = closed.unwrap_or_else(|| match owed {
            Some((owed, _)) if balance >= price => {
                format!("1 Resource is kept for {}", owed.name)
            }
            _ => format!("{} cannot pay 1 Resource", faction.name()),
        });
        let mut choice = self
            .offer(
                &format!("{PREFIX}{}", space.id),
                format!("Terror · {}", space.name),
                false,
                RULE,
                reason,
            )
            .refused_as(Refusal::Rules);
        if short {
            if kidnap {
                choice.remedies.push(KIDNAP_REMEDY.to_owned());
            }
            if self.balance_after_transfers(faction) >= needs {
                choice.needs_transfer();
            }
        }
        let unpayable = short && choice.remedies.is_empty();
        vec![choice.at(&space.id, true).stopped_by_cost(unpayable)]
    }

    /// Terror in `space` by the Guerrilla of `pick`, which shifts it `toward` where it is a City or
    /// Province.
    fn terror_way(
        &self,
        space: &Space,
        way: &str,
        toward: Toward,
        pick: &Way,
        paid_before: bool,
    ) -> Choice {
        let populated = space.terrain != Terrain::EconomicCenter;
        let direction = toward.words();
        let name = &space.name;
        let mut label = format!("Terror · {name}");
        if !way.is_empty() {
            label += &format!(" · {direction}");
        }
        let pay = if self.operations.free() {
            "Free (R 3.1.2)."
        } else if paid_before {
            "Already paid."
        } else if populated {
            "Pay 1 Resource."
        } else {
            "Pay nothing."
        };
        let mut does = format!("{pay} Activate 1 Underground Guerrilla");
        if let Some(words) = &pick.words {
            does += &format!(" ({words})");
        }
        if self.marker_supply().available > 0 && !space.sabotage {
            let marker = if populated { "Terror" } else { "Sabotage" };
            does += &format!("; place a {marker} marker");
        }
        let [now, then] = [space.support, toward.shifts(space)].map(support_level);
        if populated && now != then {
            does += &format!("; shift 1 level {direction} ({now} → {then})");
        }
        does.push('.');
        for stays in self.terror_leaves(space, toward) {
            does += &format!(" {stays}");
        }
        let id = format!("{PREFIX}{}{way}{}", space.id, pick.id);
        self.offer(&id, label, true, RULE, does)
            .picking(pick.words.as_deref())
            .at(&space.id, true)
    }

    /// What Terror in `space` does not do there: a marker that it cannot place, and a level that
    /// it cannot shift further `toward`.
    fn terror_leaves(&self, space: &Space, toward: Toward) -> Vec<String> {
        let mut leaves = vec![];
        if space.sabotage {
            leaves.push("It already has a Sabotage marker.".to_owned());
        } else if self.marker_supply().available == 0 {
            leaves.push(format!(
                "All {MARKER_SUPPLY} Terror and Sabotage markers are on the map, so none is placed."
            ));
        }
        if space.terrain != Terrain::EconomicCenter && toward.shifts(space) == space.support {
            let level = support_level(space.support);
            leaves.push(format!("The level stays at {level}."));
        }
        leaves
    }

    /// The notes of the preview of `action`, where it takes Terror in a space.
    pub(super) fn terror_notes(&self, action: &str) -> Option<Vec<String>> {
        let (id, toward, _) = target(action)?;
        let space = self.spaces.iter().find(|space| space.id == id)?;
        Some(self.terror_leaves(space, toward))
    }

    fn finish_terror_choice(&self, terror: &Terror, choices: &[Choice]) -> Choice {
        let owed = self.terror_reserve(terror).map(|(space, _)| space);
        let ahead = terror.ahead.as_deref().map(|id| self.space_named(id));
        if owed.is_none() && ahead.is_none() && !terror.resolved.is_empty() {
            let finishing = self.finishing();
            return self.offer(
                FINISH,
                "Finish Terror",
                true,
                finishing.rule(),
                finishing.to_record(),
            );
        }
        let finish = self
            .offer(
                FINISH,
                "Finish Terror",
                false,
                if ahead.is_some() {
                    "R 3.1, 3.3.4"
                } else {
                    NEEDS_A_SPACE_RULE
                },
                match (ahead, owed) {
                    (Some(space), _) => format!(
                        "Resolve Terror in {}, which is already paid for, before finishing.",
                        space.name
                    ),
                    (None, Some(space)) => resolve_first(space),
                    (None, None)
                        if terror.faction == Faction::Syndicate
                            && self.terror_minimum(Faction::Syndicate, None).is_none() =>
                    {
                        format!(
                            "No space has an Underground Syndicate Guerrilla yet. Use Bribe to flip one Underground, then resolve Terror in a space ({NEEDS_A_SPACE_SOURCE})."
                        )
                    }
                    (None, None) => format!(
                        "Resolve Terror in a space before finishing ({NEEDS_A_SPACE_SOURCE})."
                    ),
                },
            )
            .refused_as(Refusal::Rules);
        let must = ahead.or(owed);
        let reachable = choices.iter().any(|choice| {
            choice.action().starts_with(PREFIX)
                && must.is_none_or(|space| choice.space() == Some(space.id.as_str()))
                && (choice.supported || !choice.remedies.is_empty())
        });
        if !reachable {
            return finish;
        }
        finish.after_step(match must {
            Some(space) => format!("Resolve Terror in {}", space.name),
            None => TERROR_SPACE_REMEDY.to_owned(),
        })
    }

    /// The space whose Terror is owed, and what it will still cost (0 if already paid ahead).
    fn terror_reserve(&self, terror: &Terror) -> Option<(&Space, u8)> {
        let space = self.space_named(terror.owed()?);
        let needed = if terror.ahead.as_deref() == Some(space.id.as_str()) {
            0
        } else {
            cost(space)
        };
        Some((space, needed))
    }

    /// What the open Terror keeps of its faction's Resources: the cost of the space that it owes,
    /// or after a removal or early Bribe that committed it, of its cheapest first space (local policy, #563).
    pub(super) fn terror_resource_reserve(&self, terror: &Terror) -> Option<(u8, Bound)> {
        if let Some((_, cost)) = self.terror_reserve(terror) {
            return (cost > 0).then_some((cost, Bound::Reserve));
        }
        if !self.operations.committed() || !terror.resolved.is_empty() || terror.ahead.is_some() {
            return None;
        }
        let cost = self.terror_minimum(terror.faction, None)?;
        let bound = self
            .activity_owing_space()
            .map_or(Bound::TerrorPayment, |activity| Bound::SpecialActivity {
                activity,
                operation: Operation::Terror,
            });
        Some((cost, bound))
    }

    /// The least that a Syndicate Terror space could cost after an early Bribe: 0 if an economic
    /// center already holds a Syndicate Guerrilla, which Bribe can flip where it is Active, else 1.
    pub(super) fn syndicate_terror_early_bribe_cost(&self) -> u8 {
        let free_ec = self.spaces.iter().any(|space| {
            space.terrain == Terrain::EconomicCenter
                && total(&space.pieces, Faction::Syndicate, Kind::Guerrilla) > 0
        });
        u8::from(!free_ec)
    }

    /// The least that a Terror space costs `faction`, without a group that it might remove.
    pub(super) fn terror_minimum(
        &self,
        faction: Faction,
        without: Option<(&Space, &Group)>,
    ) -> Option<u8> {
        self.spaces
            .iter()
            .filter(|space| {
                let removed = without.filter(|(target, group)| {
                    target.id == space.id
                        && group.piece() == (faction, Kind::Guerrilla, State::Underground)
                });
                underground(space, faction) > removed.map_or(0, |(_, group)| group.count)
            })
            .map(cost)
            .min()
    }

    /// Why the last of `group` stays in `space`: the open Terror still needs it there (local
    /// policy, #563), or `None` where it does not.
    pub(super) fn terror_keeps_piece(&self, space: &Space, group: &Group) -> Option<Said> {
        let terror = self.operations.terror()?;
        let faction = terror.faction;
        if group.piece() != (faction, Kind::Guerrilla, State::Underground)
            || underground(space, faction) > group.count
        {
            return None;
        }
        let (at, name) = (&space.name, faction.name());
        if terror.owed() == Some(space.id.as_str()) {
            return Some(Said::words(format!(
                "Terror in {at} is owed, so its last Underground {name} Guerrilla stays until that Terror resolves (local policy)."
            )));
        }
        let affordable = |cost: u8| cost <= self.resources[faction.index()];
        let needed = terror.resolved.is_empty()
            && terror.ahead.is_none()
            && terror.owed().is_none()
            && !(self.terror_minimum(faction, Some((space, group)))).is_some_and(affordable);
        needed.then(|| {
            Said::words(format!(
                "Terror needs a space before it can finish, so the last Underground {name} Guerrilla in {at} stays until Terror resolves one ({ORDINARY_POLICY})."
            ))
        })
    }

    /// Why the faction of `terror` may not remove its pieces yet: that would commit a Terror
    /// without a space that it can pay for. `None` where it may.
    pub(super) fn terror_removal_refusal(&self, terror: &Terror) -> Option<Choice> {
        if let Some(refused) = self.laundered_removal_refusal() {
            return Some(refused);
        }
        let label = if terror.faction == Faction::Syndicate {
            "Manage own pieces"
        } else {
            "Remove own pieces"
        };
        if terror.faction == Faction::Syndicate
            && terror.resolved.is_empty()
            && terror.ahead.is_none()
            && self.terror_minimum(Faction::Syndicate, None).is_none()
        {
            let mut choice = self
                .offer(
                    "remove",
                    label,
                    false,
                    NEEDS_A_SPACE_RULE,
                    format!(
                        "No space has an Underground Syndicate Guerrilla yet. Managing pieces would commit Terror ({ORDINARY_POLICY})."
                    ),
                )
                .refused_as(Refusal::Rules);
            if self.use_bribe_choice().is_some_and(|c| c.supported) {
                choice = choice.after_step("Bribe a Guerrilla Underground first");
            }
            return Some(choice);
        }
        let affordable = |balance: u8| {
            if self.operations.free() {
                return self.terror_minimum(terror.faction, None).is_some();
            }
            let minimum = self.terror_minimum(terror.faction, None);
            minimum.is_some_and(|cost| cost <= balance)
        };
        if self.operations.committed() || affordable(self.resources[terror.faction.index()]) {
            return None;
        }
        let explanation = if terror.faction == Faction::Syndicate {
            format!(
                "Managing pieces commits Terror and requires an affordable Terror space ({ORDINARY_POLICY})."
            )
        } else {
            format!(
                "A removal commits Terror and requires an affordable Terror space ({ORDINARY_POLICY})."
            )
        };
        let mut choice = self
            .offer("remove", label, false, NEEDS_A_SPACE_RULE, explanation)
            .refused_as(Refusal::Rules);
        if affordable(self.balance_after_transfers(terror.faction)) {
            choice.needs_transfer();
        }
        Some(choice)
    }

    pub(super) fn apply_terror(&mut self, action: &str) -> Result<(), String> {
        if action == FINISH {
            self.finish_operation();
            return Ok(());
        }
        if let Some(id) = action
            .strip_prefix(PREFIX)
            .and_then(|rest| rest.strip_suffix(NO_GUERRILLA_LEFT))
        {
            let support = self.space_named(id).support;
            let terror = self.operations.terror_mut().ok_or("No Terror is open.")?;
            if terror.ahead.as_deref() != Some(id) {
                return Err("Unknown Terror choice.".into());
            }
            terror.ahead = None;
            terror.resolved.push(Resolved {
                space: id.into(),
                paid: 1,
                marker: false,
                activated: 0,
                support,
            });
            return Ok(());
        }
        let (id, toward, holder) = target(action).ok_or("Unknown Terror choice.")?;
        let marker_available = self.marker_supply().available > 0;
        let terror = self.operations.terror().ok_or("No Terror is open.")?;
        let faction = terror.faction;
        let paid_before = terror.ahead.as_deref() == Some(id);
        let free = self.operations.free();
        let mut spaces = self.spaces.iter_mut();
        let space = spaces
            .find(|space| space.id == id)
            .ok_or("Unknown Terror space.")?;
        let turned = Pick::named(space, activated(faction), holder);
        space.turn(&turned.ok_or("Unknown Terror choice.")?, State::Active)?;
        let paid = if free { 0 } else { cost(space) };
        if !paid_before {
            self.operations.pay(paid, &mut self.resources);
        }
        // An economic center has at most 1 Sabotage marker, and never a level (R 1.6.1, 3.3.4).
        let marker = marker_available && !space.sabotage;
        if space.terrain == Terrain::EconomicCenter {
            space.sabotage |= marker;
        } else {
            space.terror += u8::from(marker);
            space.support = toward.shifts(space);
        }
        let support = space.support;
        let terror = self.operations.terror_mut().expect("it is open");
        terror.ahead = None;
        terror.resolved.push(Resolved {
            space: id.into(),
            paid,
            marker,
            activated: 1,
            support,
        });
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    const FACTION: Faction = Faction::Directorio;
    const OPEN: &str = DIRECTORIO_TERROR;

    fn add(game: &mut Game, id: &str, faction: Faction, kind: Kind, state: State) {
        game.available
            .iter_mut()
            .find(|group| group.faction == faction && group.kind == kind)
            .expect("available fixture piece")
            .count -= 1;
        game.spaces
            .iter_mut()
            .find(|space| space.id == id)
            .unwrap()
            .pieces
            .push(Group {
                faction,
                kind,
                state,
                count: 1,
            });
    }

    #[test]
    fn free_ec_terror_activates_and_places_at_most_one_sabotage() {
        const EC: &str = "ec-las-villas-camaguey";
        for (used, already_sabotaged, expected) in
            [(0, false, 1), (0, true, 1), (MARKER_SUPPLY, false, 0)]
        {
            let mut game = Game::opening();
            add(&mut game, EC, FACTION, Kind::Guerrilla, State::Underground);
            game.spaces
                .iter_mut()
                .find(|space| space.id == EC)
                .unwrap()
                .sabotage = already_sabotaged;
            game.spaces
                .iter_mut()
                .find(|space| space.id == "havana")
                .unwrap()
                .terror = used;
            game.apply("pass").unwrap();
            game.apply(OPEN).unwrap();
            game.apply(&format!("{PREFIX}{EC}")).unwrap();
            let view = game.observe();
            let ec = game.space_named(EC);
            assert_eq!(view.resources[FACTION.index()], 5);
            assert_eq!(ec.terror, 0);
            assert_eq!(ec.support, 0);
            assert_eq!(view.marker_supply.sabotage_on_map, expected);
            assert_eq!(ec.pieces[0].state, State::Active);
        }
    }

    #[test]
    fn assassination_can_precede_its_owed_terror_and_remove_a_protected_base() {
        let mut game = Game::opening();
        let id = "camaguey-province";
        add(
            &mut game,
            id,
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
        );
        add(
            &mut game,
            id,
            Faction::Government,
            Kind::Base,
            State::Ordinary,
        );
        for action in [
            "pass",
            OPEN,
            "directorio:assassinate",
            "directorio:assassinate:space:camaguey-province",
            "directorio:assassinate:target:government:base",
        ] {
            game.apply(action).unwrap();
        }
        assert_eq!(
            total(
                &game.space_named(id).pieces,
                Faction::Government,
                Kind::Base
            ),
            0
        );
        assert_eq!(
            total(
                &game.space_named(id).pieces,
                Faction::Government,
                Kind::Troops
            ),
            1
        );
        assert_eq!(game.resources[FACTION.index()], 5);
        assert_eq!(game.space_named(id).terror, 0);
        assert!(game.apply(FINISH).is_err());
        game.apply("terror:camaguey-province").unwrap();
        assert!(game.apply("directorio:assassinate").is_err());
        game.apply(FINISH).unwrap();
        assert_eq!(game.resources[FACTION.index()], 4);
        assert!(
            game.observe()
                .choices
                .iter()
                .any(|c| c.supported && c.action() == "event:shaded")
        );
    }

    pub(crate) fn prepare_cash_and_casinos(game: &mut Game) {
        let id = "camaguey-province";
        add(game, id, Faction::Government, Kind::Troops, State::Ordinary);
        add(game, id, Faction::M26, Kind::Guerrilla, State::Active);
        add(game, id, Faction::Syndicate, Kind::Casino, State::Open);
        add(game, id, Faction::Syndicate, Kind::Casino, State::Closed);
        cash::fixture::hold(
            game,
            id,
            (Faction::Government, Kind::Troops, State::Ordinary),
            2,
        );
    }

    fn cash_and_casinos() -> Game {
        let mut game = Game::opening();
        prepare_cash_and_casinos(&mut game);
        for action in [
            "pass",
            OPEN,
            "terror:camaguey-province",
            "directorio:assassinate",
            "directorio:assassinate:space:camaguey-province",
        ] {
            game.apply(action).unwrap();
        }
        game
    }

    #[test]
    fn paid_terror_activates_and_shifts_when_the_marker_supply_is_full() {
        let mut game = Game::opening();
        let id = "havana";
        game.spaces
            .iter_mut()
            .find(|space| space.id == id)
            .unwrap()
            .terror = MARKER_SUPPLY;
        for action in ["pass", OPEN, "terror:havana"] {
            game.apply(action).unwrap();
        }
        let space = game.space_named(id);
        assert_eq!(space.terror, MARKER_SUPPLY);
        assert_eq!(space.support, 1);
        assert_eq!(underground(space, FACTION), 1);
        assert_eq!(game.resources[FACTION.index()], 4);
    }

    #[test]
    fn assassination_counts_both_guerrilla_faces_and_requires_more_than_police() {
        let id = "camaguey-province";
        for active in [false, true] {
            let mut game = Game::opening();
            add(
                &mut game,
                id,
                Faction::Government,
                Kind::Police,
                State::Ordinary,
            );
            if active {
                add(&mut game, id, FACTION, Kind::Guerrilla, State::Active);
            }
            game.apply("pass").unwrap();
            game.apply(OPEN).unwrap();
            let before = game.clone();
            if !active {
                assert!(game.apply(ASSASSINATE).is_err());
                assert_eq!(game, before);
                continue;
            }
            game.apply(ASSASSINATE).unwrap();
            let observation = game.observe();
            let directorio = crate::faction_seats::View::of(
                &observation,
                vec![],
                &[],
                FACTION,
                std::array::from_fn(|_| crate::faction_seats::Player::Nobody),
            );
            assert!(directorio.choices.iter().any(|choice| {
                choice.supported
                    && choice
                        .id
                        .ends_with(":directorio:assassinate:space:camaguey-province")
            }));
            game.apply("directorio:assassinate:space:camaguey-province")
                .unwrap();
            let target = game
                .observe()
                .choices
                .into_iter()
                .find(|choice| choice.action() == "directorio:assassinate:target:government:police")
                .unwrap();
            assert_eq!(target.label, "Remove Government Police");
            assert!(target.preview.is_some());
        }
    }

    #[test]
    fn after_terror_assassinate_closes_only_the_selected_open_casino() {
        let mut game = cash_and_casinos();
        let untouched = game.clone();
        assert!(
            game.apply("directorio:assassinate:target:syndicate:closed-casino")
                .is_err()
        );
        assert_eq!(game, untouched);
        game.apply("directorio:assassinate:target:syndicate:open-casino")
            .unwrap();
        let space = game.space_named("camaguey-province");
        assert_eq!(total(&space.pieces, Faction::Syndicate, Kind::Casino), 2);
        assert!(
            !space
                .pieces
                .iter()
                .any(|g| g.kind == Kind::Casino && g.state == State::Open)
        );
        assert_eq!(space.held_cash(), 2);
        game.apply("terror:havana").unwrap();
        game.apply(FINISH).unwrap();
        assert_eq!(game.resources[FACTION.index()], 3);
    }

    /// #756: Assassinate is named from its commit until Directorio's Terror finishes, and the
    /// record names it afterwards. The other Special Activities are held by `open_operation`
    /// in the integration tests; no known route from the opening commits this one.
    #[test]
    fn assassinate_is_named_from_its_commit_until_terror_finishes() {
        let mut game = cash_and_casinos();
        let named = |game: &Game| game.observe().special_activity;
        assert_eq!(named(&game), None);
        // Assassinate is open: Directorio executes, so nobody is next (#753).
        let open = game.observe();
        assert_eq!((open.executing, open.next), (Some(FACTION), None));
        for action in [
            "directorio:assassinate:target:syndicate:open-casino",
            "terror:havana",
        ] {
            game.apply(action).unwrap();
            assert_eq!(named(&game).as_deref(), Some("Assassinate"), "{action}");
        }
        game.apply(FINISH).unwrap();
        assert_eq!(named(&game), None);
        let recorded = game.sequence.actions().last().unwrap();
        assert_eq!(
            (recorded.faction, recorded.kind.special_activity()),
            (FACTION, Some(crate::SpecialActivity::Assassinate))
        );
    }

    /// The owner of 2 Cash is asked for each marker, and the one let go goes to Directorio's only
    /// Guerrilla there, without a question (R 4.4.3, 4.5.2). Each question is saved as it stands.
    #[test]
    fn a_cash_owner_answers_for_each_marker_before_directorio_commandeers() {
        let mut game = cash_and_casinos();
        game.apply("directorio:assassinate:target:government:troops")
            .unwrap();
        for answer in [
            "directorio:assassinate:cash:transfer:26july:active",
            "directorio:assassinate:cash:remove",
        ] {
            let offer = game.observe();
            assert_eq!(offer.owner, Faction::Government);
            let decoded: Game =
                serde_json::from_value(serde_json::to_value(&game).unwrap()).unwrap();
            assert_eq!(decoded.observe(), offer);
            let id = format!("{}:{answer}", offer.revision);
            assert!(game.submit(FACTION, offer.revision, &id).is_err());
            assert_eq!(game.observe(), offer);
            game.apply(answer).unwrap();
        }
        let space = game.space_named("camaguey-province");
        assert_eq!(total(&space.pieces, Faction::Government, Kind::Troops), 0);
        let mut held: Vec<_> = space.cash.iter().map(|c| (c.faction, c.cash)).collect();
        held.sort_by_key(|(faction, _)| faction.index());
        assert_eq!(held, [(Faction::M26, 1), (FACTION, 1)]);
        assert_eq!(game.observe().owner, FACTION);
    }
}
