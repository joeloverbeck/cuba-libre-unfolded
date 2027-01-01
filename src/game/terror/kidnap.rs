//! 26July's Kidnap (R 4.1, 4.3.3). The map chooses a space and target together.
//! Opening reserves nothing. Only rolling, or taking a marker as Cash Ransom, commits the activity and
//! any Terror owed.
use super::*;
use crate::{CashTransfer, game::cash_transfer::ransoms};
use Faction::{Government, M26, Syndicate};

pub(in crate::game) const OPEN: &str = "kidnap";
pub(in crate::game) const PREFIX: &str = "kidnap:";
pub(in crate::game) const ROLL: &str = "kidnap:roll";
/// Takes 1 Cash marker instead of rolling: `kidnap:ransom:<holder>:to:<26July Guerrilla>`.
const RANSOM: &str = "kidnap:ransom:";
/// The refused choice that stands for them while the Terror is not guaranteed.
const NO_RANSOM: &str = "kidnap:ransom";
const CANCEL: &str = "kidnap:cancel";
const RULE: &str = "R 4.1, 4.3.3";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Target {
    space: String,
    faction: Faction,
}

impl Target {
    fn holds_cash(&self, space: &Space) -> bool {
        space.cash_of(self.faction) > 0
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Kidnapping {
    #[default]
    Unused,
    Open(Target),
    Rolled(Kidnap),
    Ransomed(Ransom),
}

impl Kidnapping {
    /// The space of the committed Kidnap.
    pub(super) fn used_space(&self) -> Option<&str> {
        match self {
            Self::Unused | Self::Open(_) => None,
            Self::Rolled(kidnap) => Some(&kidnap.space),
            Self::Ransomed(ransom) => Some(ransom.space()),
        }
    }
}

/// A Kidnap that took 1 Cash marker instead of rolling (R 4.3.3 "Cash ransom").
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ransom {
    /// The marker, from the target's piece to the 26July Guerrilla.
    pub transfer: CashTransfer,
    pub closed_casino: bool,
}

impl Ransom {
    pub fn space(&self) -> &str {
        &self.transfer.from.space
    }

    pub fn target(&self) -> Faction {
        self.transfer.from.faction
    }

    /// Kidnap as a DONE item, beside the item of its marker: "Kidnap in Havana · Cash Ransom from
    /// Government · closed 1 Casino".
    pub fn done(&self, space: &str) -> ResultItem {
        let result = format!("Cash Ransom from {}", self.target().name());
        let text = format!("Kidnap in {space} · {result}");
        if self.closed_casino {
            ResultItem::new(format!("{text} · closed 1 Casino"))
                .drawn(PieceLine::closed(space, 1).say(format!("Kidnap · {result}")))
        } else {
            ResultItem::new(text)
        }
    }
}

impl Terror {
    fn kidnapping(&self) -> Option<&Kidnapping> {
        match &self.activity {
            TerrorActivity::Kidnap(kidnapping) => Some(kidnapping),
            TerrorActivity::Assassinate(_) | TerrorActivity::Syndicate(_) => None,
        }
    }

    fn kidnap_target(&self) -> Option<&Target> {
        match self.kidnapping()? {
            Kidnapping::Open(target) => Some(target),
            _ => None,
        }
    }

    pub(in crate::game) fn kidnap_open(&self) -> bool {
        self.kidnap_target().is_some()
    }

    pub(in crate::game) fn kidnap(&self) -> Option<&Kidnap> {
        match self.kidnapping()? {
            Kidnapping::Rolled(kidnap) => Some(kidnap),
            _ => None,
        }
    }

    pub(in crate::game) fn ransom(&self) -> Option<&Ransom> {
        match self.kidnapping()? {
            Kidnapping::Ransomed(ransom) => Some(ransom),
            _ => None,
        }
    }
}

/// Whether `action` rolls for Kidnap or takes its ransom.
pub(in crate::game) fn commits_kidnap(action: &str) -> bool {
    action == ROLL || action.starts_with(RANSOM)
}

impl Choice {
    pub fn opens_kidnap(&self) -> bool {
        self.site.is_some() && self.action().starts_with(OPEN)
    }
}

impl Game {
    pub(crate) fn kidnap(&self) -> Option<&Kidnap> {
        self.operations.latest(|steps| match steps {
            Steps::Terror(terror) => terror.kidnap(),
            _ => None,
        })
    }

    pub(crate) fn ransom(&self) -> Option<&Ransom> {
        self.operations.latest(|steps| match steps {
            Steps::Terror(terror) => terror.ransom(),
            _ => None,
        })
    }

    /// The possible targets by location, before checking Police, payment and Cash.
    /// A single row needs no qualifier. Where there is a choice, its id names both
    /// the space and the faction, even if one of the rows is currently refused.
    fn kidnap_targets(&self) -> Vec<Target> {
        let mut targets = vec![];
        for space in &self.spaces {
            if total(&space.pieces, M26, Kind::Guerrilla) == 0 {
                continue;
            }
            let mut add = |faction| {
                targets.push(Target {
                    space: space.id.clone(),
                    faction,
                })
            };
            if matches!(space.terrain, Terrain::City | Terrain::EconomicCenter) {
                add(Government);
            }
            if space.casino_count(State::Open) > 0 {
                add(Syndicate);
            }
        }
        targets
    }

    /// Use the same targets, costs and remedies that choosing Terror will show.
    pub(in crate::game) fn kidnap_menu(&self, terror: &Choice) -> Choice {
        let label = "Kidnap · with Terror";
        let row = |label: &str, said| self.offer("terror:kidnap", label, false, RULE, said);
        if let Some(reason) = terror.refusal {
            return row(
                label,
                Said::stop(
                    "Kidnap goes with a Terror, and 26July has no Underground Guerrilla for one.",
                ),
            )
            .refused_as(reason);
        }
        let choices = self.kidnap_offers(&Terror::open(M26));
        if choices
            .iter()
            .any(|c| c.supported || c.refusal == Some(Refusal::NeedsTransfer))
        {
            return row(
                &format!("{label} · offered once chosen"),
                Said::colon(
                    "Choose Terror. Where 26July Guerrillas outnumber Police, Kidnap once before, between or after its spaces. Target Government in a City or economic center, or Syndicate at an open Casino. A target that holds Cash there gives 1 marker and nothing is rolled. One open Casino there closes in every case.",
                ),
            )
            .after_step("Choose Terror");
        }
        row(
            label,
            Said::stop(
                "No qualifying Kidnap space. In a City, economic center or space with an open Casino, 26July Guerrillas must outnumber Police and be able to carry out Terror there.",
            ),
        )
        .refused_as(Refusal::Rules)
    }

    fn kidnap_selection(&self, action: &str) -> Option<Target> {
        if action == ROLL || action == NO_RANSOM || action.starts_with(RANSOM) {
            return self.operations.terror()?.kidnap_target().cloned();
        }
        if action == OPEN {
            let mut targets = self.kidnap_targets().into_iter();
            let sole = targets.next()?;
            return targets.next().is_none().then_some(sole);
        }
        let (space, faction) = action.strip_prefix(PREFIX)?.split_once(':')?;
        Some(Target {
            space: space.into(),
            faction: Faction::named(faction)?,
        })
    }

    pub(super) fn kidnap_offers(&self, terror: &Terror) -> Vec<Choice> {
        if terror.faction != M26
            || self.operations.limited()
            || terror.special_activity().is_some()
            || self
                .operations
                .current()
                .is_some_and(|op| op.launder().is_some())
        {
            return vec![];
        }
        let targets = self.kidnap_targets();
        targets
            .iter()
            .map(|target| {
                let id = if targets.len() == 1 {
                    OPEN.into()
                } else {
                    format!("{PREFIX}{}:{}", target.space, target.faction.slug())
                };
                self.kidnap_offer(terror, target, &id)
                    .at(&target.space, true)
            })
            .collect()
    }

    fn kidnap_offer(&self, terror: &Terror, target: &Target, id: &str) -> Choice {
        let space = self.space_named(&target.space);
        let at = &space.name;
        let name = target.faction.name();
        let label = match id {
            ROLL => format!("Roll · {at} · {name}"),
            NO_RANSOM => format!("Cash Ransom · {at} · {name}"),
            _ => format!("Kidnap · from {name}"),
        };
        let guerrillas = total(&space.pieces, M26, Kind::Guerrilla);
        let police = total(&space.pieces, Government, Kind::Police);
        let underground = underground(space, M26);
        let active = guerrillas - underground;
        let noun = |n: u8| if n == 1 { "Guerrilla" } else { "Guerrillas" };
        let counted = match (active, underground) {
            (a, 0) => format!("{a} Active {}", noun(a)),
            (0, u) => format!("{u} Underground {}", noun(u)),
            (a, u) => format!("{guerrillas} Guerrillas ({a} Active, {u} Underground)"),
        };
        let payer = self.resources[target.faction.index()];
        let paid = terror.used(&space.id);
        let already_paid = paid || terror.ahead.as_deref() == Some(space.id.as_str());
        let ransom = target.holds_cash(space);
        // A ransom brings no Resource, and every roll brings one that the target has.
        let proceeds = if ransom { 0 } else { payer.min(1) };
        let funded = already_paid || self.resources[M26.index()] + proceeds >= cost(space);
        let feasible = paid || (underground > 0 && funded);
        let needs_funding = guerrillas > police
            && !feasible
            && underground > 0
            && self.balance_after_transfers(M26) >= cost(space);
        let requirement = Said::words(format!("{counted} vs {police} Police; must outnumber."))
            .gist(Gist::Requirement);
        let (takes, commits) = if ransom {
            (
                format!(
                    "{name} holds Cash there, so 26July takes 1 Cash marker instead of rolling. {name} is not asked."
                ),
                format!("Terror in {at} is guaranteed. Taking the marker commits 26July to it."),
            )
        } else {
            (
                format!(
                    "Die 1–6: proceeds {}–{} from {name}.",
                    payer.min(1),
                    payer.min(6)
                ),
                format!(
                    "Terror in {at} is guaranteed on every roll. Rolling commits 26July to it."
                ),
            )
        };
        let why = if paid {
            format!("Terror in {at} has already resolved.")
        } else if feasible {
            commits
        } else {
            format!("Terror in {at} needs an Underground Guerrilla and guaranteed payment.")
        };
        let mut choice = self.offer(
            id,
            label,
            guerrillas > police && feasible,
            RULE,
            requirement
                .then(takes)
                .then(why)
                .gist(Gist::Guaranteed(feasible)),
        );
        if needs_funding {
            choice.needs_transfer();
        }
        choice
    }

    pub(in crate::game) fn open_kidnap_choices(&self, terror: &Terror) -> Vec<Choice> {
        let target = terror.kidnap_target().expect("Kidnap is open");
        let ransom = target.holds_cash(self.space_named(&target.space));
        let mut choices = if ransom {
            self.ransom_choices(terror, target)
        } else {
            vec![self.kidnap_offer(terror, target, ROLL)]
        };
        let nothing = if ransom { "taken" } else { "rolled" };
        choices.push(self.offer(
            CANCEL,
            format!("Cancel Kidnap · nothing {nothing}"),
            true,
            "R 4.3.3 · local policy",
            "Closes Kidnap without rolling: the match and its randomness stay unchanged, and it is no effect (local policy, #58).",
        ));
        choices
    }

    /// Each way to take 1 Cash marker of `target` with a 26July Guerrilla in its space: 26July chooses
    /// the piece that loses it, where several hold Cash, and the Guerrilla that takes it.
    fn ransom_choices(&self, terror: &Terror, target: &Target) -> Vec<Choice> {
        let offer = self.kidnap_offer(terror, target, NO_RANSOM);
        if !offer.supported {
            return vec![offer];
        }
        let space = self.space_named(&target.space);
        let choice = |way: CashTransfer| {
            // The line above the rows names the target.
            let from = cash::own_words(&way.from, space.held_by(&way.from));
            let to = cash::destination_words(&way.to, space.held_by(&way.to));
            self.offer(
                &format!("{RANSOM}{}:to:{}", way.from.slug(), way.to.slug()),
                format!("{from} → {to}"),
                true,
                RULE,
                Said::words(offer.explanation.clone()),
            )
        };
        let ways = ransoms(space, target.faction).into_iter();
        ways.map(choice).collect()
    }

    fn stakes(&self, target: &Target) -> KidnapStakes {
        let space = self.space_named(&target.space);
        let balance = self.resources[target.faction.index()];
        let cash = space.cash_of(target.faction);
        let faces = if cash > 0 { 0 } else { 6 };
        let mut proceeds: Vec<u8> = (1..=faces).map(|die| die.min(balance)).collect();
        proceeds.dedup();
        KidnapStakes {
            space: target.space.clone(),
            target: target.faction,
            target_resources: balance,
            cash,
            minimum: proceeds.first().copied().unwrap_or(0),
            proceeds,
            owes_terror: !self
                .operations
                .terror()
                .is_some_and(|terror| terror.used(&space.id)),
            closes_casino: space.casino_count(State::Open) > 0,
        }
    }

    /// Stakes for the selected or sole target if supported. Before selection
    /// among several targets each supported row carries its own stakes.
    pub(in crate::game) fn current_kidnap_stakes(&self) -> Option<KidnapStakes> {
        if self.owner() != M26
            || self.sequence.next_is_limited()
            || (self.operations.current().is_some() && self.operations.terror().is_none())
            || self.kidnap().is_some()
            || self.ransom().is_some()
            || self.sequence.acted(M26)
            || self.event_pending()
        {
            return None;
        }
        let action = if self.operations.terror().is_some_and(Terror::kidnap_open) {
            ROLL
        } else {
            OPEN
        };
        let target = self.kidnap_selection(action)?;
        let opening = Terror::open(M26);
        let terror = self.operations.terror().unwrap_or(&opening);
        self.kidnap_offer(terror, &target, action)
            .supported
            .then(|| self.stakes(&target))
    }

    /// Apply only the certain board change. Syndicate's margin can depend on the
    /// payment, so use the score authority at both ends of the payable range.
    fn casino_preview(
        &self,
        stakes: &KidnapStakes,
        before_scores: &[(Faction, i16, i16); 4],
    ) -> Preview {
        let mut after = self.clone();
        after
            .close_for_kidnap(&stakes.space)
            .expect("an open Casino");
        let mut preview = self.board_changes(&after, ROLL, before_scores);
        let mut range = None;
        if stakes.target == Syndicate {
            let mut margin = |payment| {
                after.resources[Syndicate.index()] = stakes.target_resources - payment;
                after.faction_score_and_margin(Syndicate, None).1
            };
            let low = margin(stakes.target_resources.min(6));
            let high = margin(stakes.minimum);
            if let Some(at) = preview
                .standings
                .iter()
                .position(|s| s.faction == Syndicate)
            {
                if low == high {
                    preview.standings[at].margin_to = low;
                } else {
                    // A single StandingChange promises one exact margin.
                    let s = preview.standings.remove(at);
                    range = Some(ResultItem::new(format!(
                        "Syndicate {} → {} (margin {} → {low} to {high})",
                        s.score_from, s.score_to, s.margin_from
                    )));
                }
            }
        }
        preview.on_commit = self.preview_items(self, &after, ROLL, &preview);
        preview.on_commit.extend(range);
        preview
    }

    /// The preview of taking `way`: all that it changes is certain.
    fn ransom_preview(
        &self,
        way: &CashTransfer,
        action: &str,
        before_scores: &[(Faction, i16, i16); 4],
    ) -> Preview {
        let mut after = self.clone();
        after.take_ransom(way.clone()).expect("an offered ransom");
        let mut preview = self.board_changes(&after, action, before_scores);
        preview.on_commit = self.preview_items(self, &after, action, &preview);
        let space = &self.space_named(&way.from.space).name;
        preview.on_commit.push(way.item(space));
        preview
    }

    pub(in crate::game) fn kidnap_preview(
        &self,
        action: &str,
        before_scores: &[(Faction, i16, i16); 4],
    ) -> Option<Preview> {
        let target = self.kidnap_selection(action)?;
        let space = self.space_named(&target.space);
        let at = &space.name;
        let stakes = self.stakes(&target);
        let taken = ransom_way(self.space_named(&target.space), target.faction, action);
        let commits = action == ROLL || taken.is_some();
        let mut preview = if let Some(way) = &taken {
            self.ransom_preview(way, action, before_scores)
        } else if commits && stakes.closes_casino {
            self.casino_preview(&stakes, before_scores)
        } else {
            Preview::default()
        };
        let mut notes = said::Notes::default();
        let name = target.faction.name();
        let (procedure, opening, committing) = if stakes.ransom() {
            (
                format!(
                    "R 4.3.3: take 1 Cash marker from {name}, which holds {} here, instead of rolling. {name} is not asked.",
                    stakes.cash
                ),
                "Opening takes nothing: Cancel leaves the match unchanged.",
                "Taking the marker",
            )
        } else {
            (
                format!(
                    "R 4.3.3: roll a die and take that many Resources from {name}, which has {}. No more can be taken.",
                    stakes.target_resources
                ),
                "Opening rolls nothing: Cancel leaves the match and its randomness unchanged.",
                "Rolling",
            )
        };
        notes.push(Note::of(NoteKind::Procedure, procedure));
        if !commits {
            notes.push(opening);
        } else if taken.is_none() {
            preview.on_commit.push(stakes.result_item());
        }
        if !stakes.ransom()
            && self.resources[M26.index()] + stakes.target_resources.min(6) > RESOURCE_CAP
        {
            notes.push("Resources above 49 are lost. The target still pays them.");
        }
        if stakes.closes_casino && !commits {
            notes.push(format!(
                "{committing} closes 1 open Casino here, whichever faction pays."
            ));
        }
        if stakes.owes_terror {
            let paid_ahead = self.operations.terror().and_then(|t| t.ahead.as_deref())
                == Some(space.id.as_str());
            let payment = if cost(space) == 0 || paid_ahead {
                ""
            } else {
                "1 Resource and "
            };
            let reserve = format!(
                "{payment}{at}'s last Underground Guerrilla reserved for its Terror (accepted commitment policy, local)"
            );
            if commits {
                preview.on_commit.push(ResultItem::new(reserve));
            } else {
                notes.push(reserve);
            }
            notes.push(Note::of(
                NoteKind::OwesTerror,
                format!("{committing} before Terror in {at} owes it. Finish Terror is refused until it resolves."),
            ));
            preview.unavailable.push(Unavailable {
                choice: FINISH.into(),
                label: "Finish Terror".into(),
                reason: resolve_first(space),
            });
        }
        notes.push(self.after_kidnap());
        if !self.operations.committed() {
            notes.push(format!("{committing} is the first effect: going back to the action choice ends (local policy, #58)."));
            preview.unavailable.push(Unavailable {
                choice: "back-to-choice".into(),
                label: "Back to the action choice".into(),
                reason: "No longer offered.".into(),
            });
        }
        preview.notes = notes.into_vec();
        preview.kidnap = Some(stakes);
        Some(preview)
    }

    fn after_kidnap(&self) -> Note {
        let mut after = self.clone();
        after.finish_with(Some(SpecialActivity::Kidnap));
        let finish = after.finished_by(M26);
        let record = finish.box_taken().name();
        let Some(next) = finish.next else {
            return Note::of(
                NoteKind::NoEvent,
                format!(
                    "Finish Terror records {record} and settles the card. {NO_EVENT_AFTER_26JULY}"
                ),
            );
        };
        let faction = next.faction.name();
        let card = self.current_card;
        let mut words = format!("Finish Terror records {record}. ");
        if cards::is_played(card) {
            words += &format!("{faction} may execute card {card}'s Event (R 2.3.4, 5.2).");
            if card == 17 {
                words += &format!(" Shaded: \"{CARD_17_SHADED}\"");
            }
        } else {
            words += &format!(
                "That allows {faction} the Event (R 2.3.4), but card {card}'s Event is not built yet."
            );
        }
        Note::of(NoteKind::Event, words)
    }

    pub(in crate::game) fn apply_kidnap(
        &mut self,
        action: &str,
        next_revision: u64,
    ) -> Result<(), String> {
        let next = if action == CANCEL {
            Kidnapping::Unused
        } else {
            let target = self
                .kidnap_selection(action)
                .ok_or("Choose a Kidnap target.")?;
            if action == ROLL {
                Kidnapping::Rolled(self.roll_kidnap(target, next_revision)?)
            } else if action.starts_with(RANSOM) {
                let way = ransom_way(self.space_named(&target.space), target.faction, action);
                let way = way.ok_or("Choose which Cash 26July takes and with which Guerrilla.")?;
                Kidnapping::Ransomed(self.take_ransom(way)?)
            } else {
                Kidnapping::Open(target)
            }
        };
        let committed = next.used_space().is_some();
        let terror = self.operations.terror_mut();
        let Some(TerrorActivity::Kidnap(kidnapping)) = terror.map(|terror| &mut terror.activity)
        else {
            return Err("Open 26July's Terror before Kidnap.".into());
        };
        *kidnapping = next;
        if committed {
            self.operations.place_activity_after_its_steps();
        }
        Ok(())
    }

    /// Moves the marker of `transfer` and closes a Casino. The die and Resources stay as they are.
    fn take_ransom(&mut self, transfer: CashTransfer) -> Result<Ransom, String> {
        let closed_casino = self.close_for_kidnap(&transfer.from.space)?;
        self.move_cash(transfer.clone());
        Ok(Ransom {
            transfer,
            closed_casino,
        })
    }

    fn close_for_kidnap(&mut self, id: &str) -> Result<bool, String> {
        let space = self
            .spaces
            .iter_mut()
            .find(|space| space.id == id)
            .ok_or("Unknown Kidnap space.")?;
        let closed_casino = space.casino_count(State::Open) > 0;
        if closed_casino {
            space
                .close_casinos(1)
                .map_err(|_| "There is no open Casino to close.")?;
        }
        Ok(closed_casino)
    }

    fn roll_kidnap(&mut self, target: Target, revision: u64) -> Result<Kidnap, String> {
        let mut random = SeededRandom::new(self.random);
        let die = (random.index(6) + 1) as u8;
        let payer = target.faction.index();
        let closed_casino = self.close_for_kidnap(&target.space)?;
        let roll = Kidnap {
            space: target.space,
            target: target.faction,
            closed_casino,
            die,
            proceeds: die.min(self.resources[payer]),
            target_before: self.resources[payer],
            m26_before: self.resources[M26.index()],
            random_before: self.random,
            revision,
        };
        self.random = random.state();
        self.resources[payer] = roll.target_after();
        self.resources[M26.index()] = roll.m26_after();
        Ok(roll)
    }
}

/// The ransom that `action` names, from the Cash of `target` in `space`.
fn ransom_way(space: &Space, target: Faction, action: &str) -> Option<CashTransfer> {
    let (from, to) = action.strip_prefix(RANSOM)?.split_once(":to:")?;
    let mut ways = ransoms(space, target).into_iter();
    ways.find(|way| way.from.slug() == from && way.to.slug() == to)
}

/// What the commit of a ransom says, whose row also names the piece that loses the Cash: "Take 1
/// Cash with 26July Underground". None for any other choice.
#[cfg(feature = "tabletop")]
pub(crate) fn ransom_commit(view: &Observation, action: &str) -> Option<String> {
    let stakes = view.kidnap_stakes.as_ref()?;
    let space = view.spaces.iter().find(|space| space.id == stakes.space)?;
    let way = ransom_way(space, stakes.target, action)?;
    let to = cash::destination_words(&way.to, space.held_by(&way.to));
    Some(format!("Take 1 Cash with {to}"))
}
