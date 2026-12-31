//! 26July's Kidnap (R 4.1, 4.3.3). The map chooses a space and target together.
//! Opening reserves nothing. Only rolling commits the activity and any Terror owed.
use super::*;
use Faction::{Government, M26, Syndicate};

pub(in crate::game) const OPEN: &str = "kidnap";
pub(in crate::game) const PREFIX: &str = "kidnap:";
pub(in crate::game) const ROLL: &str = "kidnap:roll";
const CANCEL: &str = "kidnap:cancel";
const RULE: &str = "R 4.1, 4.3.3";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    space: String,
    faction: Faction,
}

impl Target {
    fn holds_cash(&self, space: &Space) -> bool {
        space.cash_of(self.faction) > 0
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Kidnapping {
    #[serde(deserialize_with = "Option::deserialize")]
    open: Option<Target>,
    #[serde(deserialize_with = "Option::deserialize")]
    roll: Option<Kidnap>,
}

impl Kidnapping {
    pub(super) fn rolled(&self) -> Option<&Kidnap> {
        self.roll.as_ref()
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
        self.kidnapping()?.open.as_ref()
    }

    pub(in crate::game) fn kidnap_open(&self) -> bool {
        self.kidnap_target().is_some()
    }

    pub(in crate::game) fn kidnap(&self) -> Option<&Kidnap> {
        self.kidnapping()?.rolled()
    }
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
                    "Choose Terror. Where 26July Guerrillas outnumber Police, Kidnap once before, between or after its spaces. Target Government in a City or economic center, or Syndicate at an open Casino. One open Casino there closes either way.",
                ),
            )
            .after_step("Choose Terror");
        }
        if choices
            .iter()
            .any(|c| !c.remedies.is_empty() && c.part(Gist::CashBlocks).is_some())
        {
            return row(
                label,
                Said::stop(
                    "Every possible target holds Cash there. This build cannot take Cash Ransom. Choose Terror and have the target transfer all its Cash in the space to another faction. If needed, request a Resource transfer to guarantee payment for Terror.",
                )
                .gist(Gist::CashBlocks),
            )
            .after_step("Choose Terror and transfer the target's Cash");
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
        if action == ROLL {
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
        if terror.faction != M26 || self.operations.limited() || terror.kidnap().is_some() {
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
        let label = if id == ROLL {
            format!("Roll · {at} · {name}")
        } else {
            format!("Kidnap · from {name}")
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
        let funded = self.resources[M26.index()] + payer.min(1) >= cost(space);
        let feasible = paid || (underground > 0 && funded);
        let needs_funding = guerrillas > police
            && !feasible
            && underground > 0
            && self.balance_after_transfers(M26) >= cost(space);
        let requirement = Said::words(format!("{counted} vs {police} Police; must outnumber."))
            .gist(Gist::Requirement);
        if target.holds_cash(space) {
            let reason = requirement.then(format!(
                "{name} holds Cash in {at}. Kidnap takes Cash instead of rolling (R 4.3.3, 4.5.2). This build cannot take Cash Ransom."
            )).gist(Gist::CashBlocks);
            let blocked = self
                .offer(id, label, false, RULE, reason)
                .refused_as(Refusal::CashBlocked);
            // Every qualifying target has a 26July Guerrilla to receive all
            // the payer's Cash, including from several different holders.
            if guerrillas > police && feasible {
                return blocked.after_step(format!(
                    "{name} transfers its Cash there to another faction"
                ));
            }
            if needs_funding {
                return blocked.after_step(format!(
                    "{name} gives away its Cash here and 26July gets 1 Resource"
                ));
            }
            return blocked;
        }
        let why = if paid {
            format!("Terror in {at} has already resolved.")
        } else if feasible {
            format!("Terror in {at} is guaranteed on every roll. Rolling commits 26July to it.")
        } else {
            format!("Terror in {at} needs an Underground Guerrilla and guaranteed payment.")
        };
        let mut choice = self.offer(
            id,
            label,
            guerrillas > police && feasible,
            RULE,
            requirement
                .then(format!(
                    "Die 1–6: proceeds {}–{} from {name}.",
                    payer.min(1),
                    payer.min(6)
                ))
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
        vec![
            self.kidnap_offer(terror, target, ROLL),
            self.offer(
                CANCEL, "Cancel Kidnap · nothing rolled", true, "R 4.3.3 · local policy",
                "Closes Kidnap without rolling: the match and its randomness stay unchanged, and it is no effect (local policy, #58).",
            ),
        ]
    }

    fn stakes(&self, target: &Target) -> KidnapStakes {
        let space = self.space_named(&target.space);
        let balance = self.resources[target.faction.index()];
        let mut proceeds: Vec<u8> = (1..=6).map(|die| die.min(balance)).collect();
        proceeds.dedup();
        KidnapStakes {
            space: target.space.clone(),
            target: target.faction,
            target_resources: balance,
            minimum: proceeds[0],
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
        preview.on_commit = self.preview_items(&after, ROLL, &preview);
        preview.on_commit.extend(range);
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
        let roll = action == ROLL;
        let mut preview = if roll && stakes.closes_casino {
            self.casino_preview(&stakes, before_scores)
        } else {
            Preview::default()
        };
        let mut notes = said::Notes::default();
        notes.push(Note::of(NoteKind::Procedure, format!(
            "R 4.3.3: roll a die and take that many Resources from {}, which has {}. No more can be taken.",
            target.faction.name(), stakes.target_resources
        )));
        if roll {
            preview.on_commit.push(stakes.roll_item());
        } else {
            notes.push(
                "Opening rolls nothing: Cancel leaves the match and its randomness unchanged.",
            );
        }
        if self.resources[M26.index()] + stakes.target_resources.min(6) > RESOURCE_CAP {
            notes.push("Resources above 49 are lost. The target still pays them.");
        }
        if stakes.closes_casino && !roll {
            notes.push("Rolling closes 1 open Casino here, whichever faction pays.");
        }
        if stakes.owes_terror {
            let payment = if cost(space) == 0 {
                ""
            } else {
                "1 Resource and "
            };
            let reserve = format!(
                "{payment}{at}'s last Underground Guerrilla reserved for its Terror (accepted commitment policy, local)"
            );
            if roll {
                preview.on_commit.push(ResultItem::new(reserve));
            } else {
                notes.push(reserve);
            }
            notes.push(Note::of(
                NoteKind::OwesTerror,
                format!("Rolling before Terror in {at} owes it. Finish Terror is refused until it resolves."),
            ));
            preview.unavailable.push(Unavailable {
                choice: FINISH.into(),
                label: "Finish Terror".into(),
                reason: resolve_first(space),
            });
        }
        notes.push(self.after_kidnap());
        if !self.operations.committed() {
            notes.push("The roll is the first effect: going back to the action choice ends (local policy, #58).");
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
        let record = finish.box_taken.name();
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
            Kidnapping::default()
        } else {
            let target = self
                .kidnap_selection(action)
                .ok_or("Choose a Kidnap target.")?;
            if action == ROLL {
                let roll = self.roll_kidnap(target, next_revision)?;
                Kidnapping {
                    open: None,
                    roll: Some(roll),
                }
            } else {
                Kidnapping {
                    open: Some(target),
                    roll: None,
                }
            }
        };
        let terror = self.operations.terror_mut();
        let Some(TerrorActivity::Kidnap(kidnapping)) = terror.map(|terror| &mut terror.activity)
        else {
            return Err("Open 26July's Terror before Kidnap.".into());
        };
        *kidnapping = next;
        if action == ROLL {
            self.operations.place_activity_after_its_steps();
        }
        Ok(())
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
