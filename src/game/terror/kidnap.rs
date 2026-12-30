//! 26July's Kidnap (R 4.3.3) as this build plays it: in Santiago de Cuba, from Government, on the
//! prepared test position's own card 17. #797 brings it to every space that qualifies.
use super::*;

pub(in crate::game) const OPEN: &str = "kidnap";
pub(in crate::game) const PREFIX: &str = "kidnap:";
pub(in crate::game) const ROLL: &str = "kidnap:roll";
const CANCEL: &str = "kidnap:cancel";

const RULE: &str = "R 4.1, 4.3.3";

/// How far the Kidnap of 26July's Terror has gone.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Kidnapping {
    /// Opened and not yet rolled or cancelled (#63). Opening consumes no randomness; only the
    /// roll does.
    open: bool,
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
            TerrorActivity::Assassinate(_) => None,
        }
    }

    pub(in crate::game) fn kidnap_open(&self) -> bool {
        self.kidnapping().is_some_and(|kidnap| kidnap.open)
    }

    pub(in crate::game) fn kidnap(&self) -> Option<&Kidnap> {
        self.kidnapping()?.rolled()
    }
}

impl Game {
    /// The Kidnap that 26July's Terror has rolled, open or finished, as long as the card keeps it.
    pub(crate) fn kidnap(&self) -> Option<&Kidnap> {
        self.operations.latest(|steps| match steps {
            Steps::Terror(terror) => terror.kidnap(),
            _ => None,
        })
    }

    /// Opening Kidnap in Santiago (R 4.1, 4.3.3): offered while it outnumbers the
    /// Police and Santiago's Terror is resolved or guaranteed on every roll. The roll
    /// is offered on the same terms. `None` where this build does not play it, once it is rolled,
    /// in a Limited Operation (R 2.3.5) and in Directorio's Terror.
    pub(super) fn kidnap_offer(&self, terror: &Terror) -> Option<Choice> {
        let kidnapping = terror.kidnapping()?;
        if !self.prepared_position() || self.operations.limited() || kidnapping.rolled().is_some() {
            return None;
        }
        let santiago = self.spaces.iter().find(|s| s.id == KIDNAP_SPACE).unwrap();
        let count = |kind, faction, state: Option<State>| -> u8 {
            santiago
                .pieces
                .iter()
                .filter(|p| {
                    p.kind == kind && p.faction == faction && state.is_none_or(|s| p.state == s)
                })
                .map(|p| p.count)
                .sum()
        };
        let guerrillas = count(Kind::Guerrilla, Faction::M26, None);
        let active = count(Kind::Guerrilla, Faction::M26, Some(State::Active));
        let underground = count(Kind::Guerrilla, Faction::M26, Some(State::Underground));
        let police = count(Kind::Police, Faction::Government, None);
        let funded = self.resources[Faction::M26.index()] > 0
            || self.resources[Faction::Government.index()] > 0;
        let feasible = terror.used(KIDNAP_SPACE) || (underground > 0 && funded);
        // Both states count toward outnumbering (R 4.3.3); the words give each count.
        let noun = |n: u8| if n == 1 { "Guerrilla" } else { "Guerrillas" };
        let counted = match (active, underground) {
            (0, 0) => "0 Guerrillas".to_owned(),
            (a, 0) => format!("{a} Active {}", noun(a)),
            (0, u) => format!("{u} Underground {}", noun(u)),
            (a, u) => format!("{guerrillas} Guerrillas ({a} Active, {u} Underground)"),
        };
        let mut kidnap = self.offer(
            OPEN,
            "Kidnap · Santiago · Government",
            guerrillas > police && feasible,
            RULE,
            Said::words(format!("{counted} vs {police} Police; must outnumber."))
                .gist(Gist::Requirement)
                .then(format!(
                    "Die 1–6: proceeds {}–{} from Government.",
                    self.resources[Faction::Government.index()].min(1),
                    self.resources[Faction::Government.index()].min(6)
                ))
                .then(if feasible {
                    "Santiago Terror was resolved or is guaranteed feasible on every roll; an early roll commits its payment and Underground Guerrilla."
                } else {
                    "Santiago needs an Underground Guerrilla and guaranteed payment without a promised Resource transfer or favorable roll."
                })
                .gist(Gist::Guaranteed(feasible)),
        )
        .at(KIDNAP_SPACE, true);
        if kidnap.supported
            && santiago
                .cash
                .iter()
                .any(|held| held.faction == Faction::Government)
        {
            // Government can always pass it on: Kidnap needs a 26July Guerrilla there.
            let refused = self
                .offer(
                    OPEN,
                    kidnap.label,
                    false,
                    RULE,
                    Said::words("Government holds Cash in Santiago, which Kidnap takes instead of rolling (R 4.3.3, 4.5.2). This build does not play that yet."),
                )
                .after_step("Government transfers its Cash there to another faction")
                .at(KIDNAP_SPACE, true);
            return Some(refused);
        }
        // Only payment can still change: nothing in this task places a Guerrilla,
        // removes Police or makes an Active Guerrilla Underground again. With
        // Government at 0, Kidnap takes nothing, so only a transfer to 26July funds it.
        if guerrillas > police
            && !feasible
            && underground > 0
            && self.executing().is_some()
            && [Faction::Directorio, Faction::Syndicate]
                .iter()
                .any(|f| self.resources[f.index()] > 0)
        {
            kidnap.needs_transfer();
        }
        Some(kidnap)
    }

    /// Kidnap, opened and not yet rolled.
    pub(in crate::game) fn open_kidnap_choices(&self, terror: &Terror) -> Vec<Choice> {
        let mut roll = self.kidnap_offer(terror).expect("Kidnap is open");
        roll.id = format!("{}:{ROLL}", self.revision);
        roll.label = "Roll the Kidnap die · commits the result".into();
        // The roll is taken in the panel, where its stakes are: while Kidnap is
        // open no choice acts on a map space, so the map targets nothing.
        roll.site = None;
        vec![
            roll,
            self.offer(
                CANCEL,
                "Cancel Kidnap · nothing rolled",
                true,
                "R 4.3.3 · local policy",
                "Closes Kidnap without rolling: the match and its randomness stay unchanged, and it is no effect (local policy, #58).",
            ),
        ]
    }

    /// What a Kidnap roll in Santiago could take from current Resources (R 4.3.3).
    pub(in crate::game) fn stakes(&self) -> KidnapStakes {
        let government = self.resources[Faction::Government.index()];
        let mut proceeds: Vec<u8> = (1..=6).map(|die| die.min(government)).collect();
        proceeds.dedup();
        KidnapStakes {
            space: KIDNAP_SPACE.into(),
            target: Faction::Government,
            government,
            minimum: proceeds[0],
            proceeds,
            commits_santiago: !(self.operations.terror())
                .is_some_and(|terror| terror.used(KIDNAP_SPACE)),
        }
    }
    /// Opening Kidnap and its roll: the target, the possible proceeds and their
    /// guaranteed minimum from current Resources, the owed Santiago Terror and card 17's
    /// Event for Directorio. Only facts certain before the roll are stated.
    /// The roll's preview also lists what rolling commits as items (spec #353): the
    /// proceeds the die can take, and Santiago's reserved Resource and Guerrilla when
    /// the roll owes its Terror. Opening commits neither, so its notes state them.
    pub(in crate::game) fn kidnap_stakes(&self, action: &str) -> Preview {
        let stakes = self.stakes();
        let (government, commits_santiago) = (stakes.government, stakes.commits_santiago);
        let roll = action == ROLL;
        let mut preview = Preview {
            on_commit: if roll {
                vec![stakes.roll_item()]
            } else {
                vec![]
            },
            kidnap: Some(stakes),
            ..Preview::default()
        };
        let mut notes = said::Notes::default();
        notes.push(Note::of(NoteKind::Procedure, format!(
            "R 4.3.3: roll a die and take that many Resources from Government, which has {government}; once it runs out, no more is taken."
        )));
        if action == OPEN {
            notes.push(
                "Opening rolls nothing: Cancel leaves the match and its randomness unchanged.",
            );
        }
        if commits_santiago {
            // The roll commits the reservation, so it is an item; opening only states it.
            if roll {
                preview.on_commit.push(ResultItem::new(
                    "1 Resource and Santiago's last Underground Guerrilla reserved for its Terror (accepted commitment policy, local)",
                ));
                notes.push(Note::of(NoteKind::OwesTerror, "Rolling before Santiago's Terror owes it, under the accepted commitment policy (local, not a publisher ruling); Finish Terror is refused until it resolves."));
            } else {
                notes.push(Note::of(NoteKind::OwesTerror, "Rolling before Santiago's Terror owes it, under the accepted commitment policy (local, not a publisher ruling): 1 Resource and Santiago's last Underground Guerrilla stay reserved, and Finish Terror is refused until it resolves."));
            }
            preview.unavailable.push(Unavailable {
                choice: FINISH.into(),
                label: "Finish Terror".into(),
                reason: resolve_first(self.space_named(KIDNAP_SPACE)),
            });
        }
        notes.push(match self.eligibility().second {
            None => Note::of(NoteKind::NoEvent, NO_EVENT_AFTER_26JULY),
            Some(second) => Note::of(NoteKind::Event, format!("Finish Terror then records Operation + Special Activity: {} may execute card 17's Event, either text (R 2.3.4, 5.2). Shaded: \"{CARD_17_SHADED}\"", second.name())),
        });
        if !self.operations.committed() {
            notes.push("The roll is the first effect: going back to the action choice ends (local policy, #58).");
            preview.unavailable.push(Unavailable {
                choice: "back-to-choice".into(),
                label: "Back to the action choice".into(),
                reason: "No longer offered.".into(),
            });
        }
        preview.notes = notes.into_vec();
        preview
    }

    pub(in crate::game) fn apply_kidnap(
        &mut self,
        action: &str,
        next_revision: u64,
    ) -> Result<(), String> {
        let roll = (action == ROLL).then(|| self.roll_kidnap(next_revision));
        let terror = self.operations.terror_mut();
        let Some(TerrorActivity::Kidnap(kidnapping)) = terror.map(|terror| &mut terror.activity)
        else {
            return Err("Open 26July's Terror before Kidnap.".into());
        };
        kidnapping.open = action == OPEN;
        if roll.is_some() {
            kidnapping.roll = roll;
            self.operations.place_activity_after_its_steps();
        }
        Ok(())
    }

    /// Rolls the die and moves what it takes from Government.
    fn roll_kidnap(&mut self, revision: u64) -> Kidnap {
        let mut random = SeededRandom::new(self.random);
        let die = (random.index(6) + 1) as u8;
        let (government, m26) = (Faction::Government.index(), Faction::M26.index());
        let roll = Kidnap {
            die,
            proceeds: die.min(self.resources[government]),
            government_before: self.resources[government],
            m26_before: self.resources[m26],
            random_before: self.random,
            revision,
        };
        self.random = random.state();
        self.resources[government] = roll.government_after();
        self.resources[m26] = roll.m26_after();
        roll
    }
}
