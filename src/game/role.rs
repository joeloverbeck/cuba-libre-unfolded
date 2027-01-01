//! What a faction may do on any card of the deck (#790): its Pass, the Event, its Operations
//! and its Special Activities. They come from its role, which the card's Sequence of Play gives
//! it (R 2.3.2–2.3.3), and from what was done before it (R 2.3.4), never from the card's number.
use super::*;

/// What Finish does once the Operation in progress is recorded.
pub(super) struct Finishing {
    ending: Ending,
    /// The decision it hands over, or `None` where it settles the card (R 2.3.7).
    pub(super) next: Option<Next>,
}

/// What becomes of a finished Operation.
enum Ending {
    /// It takes this box of the Sequence of Play (R 2.3.4).
    Records(SequenceBox),
    /// It was the free one of a Launder, and this one goes on (R 2.3.6).
    Resumes(Operation),
}

impl Game {
    /// The deciding faction's whole menu.
    pub(super) fn role_choices(&self) -> Vec<Choice> {
        let faction = (self.sequence.deciding(self.printed_order()))
            .expect("an unsettled 2nd Eligible decision has a faction");
        self.role_menu(faction, self.sequence.offered())
    }

    /// What `faction` may choose where the Sequence of Play leaves it `offered` (R 2.3.3–2.3.5).
    /// A Limited Operation takes no Special Activity, so its menu lists none.
    pub(super) fn role_menu(&self, faction: Faction, offered: Offered) -> Vec<Choice> {
        let mut choices = vec![self.pass_choice(faction, offered.role())];
        if offered.event() {
            choices.extend(self.event_choices_as(faction, offered.role()));
        }
        let limited = offered.limited();
        choices.extend(match faction {
            Faction::Government if limited => self.government_limited_operations().to_vec(),
            Faction::Government => self.government_first_operations_and_activities().to_vec(),
            Faction::M26 if limited => self.m26_limited_operations().to_vec(),
            Faction::M26 => Vec::from(self.m26_operations_and_activities()),
            Faction::Directorio if limited => {
                let mut choices = vec![self.limited_rally_choice(faction)];
                choices.extend(self.directorio_other_operations(true));
                choices
            }
            Faction::Directorio => self.directorio_operations_and_activities(offered).to_vec(),
            Faction::Syndicate if limited => self
                .syndicate_operations(
                    true,
                    self.limited_rally_choice(faction),
                    self.limited_construct_choice(),
                )
                .to_vec(),
            Faction::Syndicate => self.syndicate_operations_and_activities(offered),
        });
        choices
    }

    /// The current card's Event, one row for each of its texts. A text that this build does not
    /// play is refused as not built.
    fn event_choices_as(&self, faction: Faction, role: &str) -> Vec<Choice> {
        match self.current_card {
            17 => self.alberto_bayo_choices(faction, role),
            19 => vec![self.manifesto_choice(faction, role)],
            20 => self.the_twelve_choices(faction, role),
            21 => self.fangio_choices(faction, role),
            _ => self.unbuilt_event_choices(),
        }
    }

    /// The two texts of *Alberto Bayo*.
    fn alberto_bayo_choices(&self, faction: Faction, role: &str) -> Vec<Choice> {
        let name = faction.name();
        vec![
            self.event_text_choice(
                EventText::Unshaded,
                faction,
                role,
                format!(
                    "Card 17, Vet trains guerrillas: {CARD_17_UNSHADED} {name} chooses the beneficiary. That faction directs the free Rally at 0 Resources (R 5.1, 5.5)."
                ),
            ),
            self.event_text_choice(
                EventText::Shaded,
                faction,
                role,
                format!(
                    "Card 17, Mexico blocks training by Cuban expat: {CARD_17_SHADED} 0 Resources. Already Active Guerrillas stay Active."
                ),
            ),
        ]
    }

    /// Which box an Operation takes, as the last clause of its row: "Without a Special Activity
    /// it is recorded as Operation Only", or after the Event that its box is the same with one.
    fn box_words(offered: Offered) -> &'static str {
        match offered {
            Offered::First => "Without a Special Activity it is recorded as Operation Only",
            _ => {
                "It is recorded in the Operation after the Event box, with or without a Special Activity (R 2.3.4)"
            }
        }
    }

    /// Which box a Limited Operation takes: "records Limited Operation", or "takes the Limited
    /// Operation or Event box" after an Operation with a Special Activity (R 2.3.4).
    fn limited_box_words(&self) -> String {
        match self.sequence.offered() {
            Offered::AfterOperationWithActivity => format!(
                "takes the {} box",
                SequenceBox::LimitedOperationOrEvent.name()
            ),
            _ => format!("records {}", SequenceBox::LimitedOperation.name()),
        }
    }

    /// 26July's four Operations as 1st Eligible or after the Event, each Special Activity under
    /// the Operations it may accompany (R 4.3.1–4.3.3).
    fn m26_operations_and_activities(&self) -> [Choice; 8] {
        let rally = self.rally_offer(
            "rally",
            Faction::M26,
            false,
            Said::colon(
                "pay 1 Resource in each selected Neutral or Opposition City or Province to place or conceal 26July forces. Choose Infiltrate during Rally if its conditions are met. While 26July executes Rally, Resource transfers are open (R 1.5.1; offering them from this choice is local policy). Going back to this choice is allowed until the first effect (local policy).",
            ),
        );
        let with_rally = |words| {
            self.offer(
                "rally:infiltrate",
                "Infiltrate · with Rally",
                false,
                infiltrate::RULE,
                Said::stop(words),
            )
        };
        let rally_infiltrate = match rally.refusal {
            Some(reason) => with_rally("Infiltrate goes with a Rally, and 26July has no space to Rally in.")
                .refused_as(reason),
            None => with_rally("Choose Rally, then Infiltrate before Finish Rally when a legal target and an affordable or played Rally space are available.")
                .after_step("Choose Rally and fund its first space"),
        };

        let march = self.march_offer(Faction::M26, false);
        let with_march = |words| {
            self.offer(
                "march:infiltrate",
                "Infiltrate · with March",
                false,
                infiltrate::RULE,
                Said::stop(words),
            )
        };
        let march_infiltrate = match march.refusal {
            Some(reason) => with_march("Infiltrate goes with a March, and 26July has no Guerrilla on the map to March.")
                .refused_as(reason),
            None => with_march("Choose March, then Infiltrate before Finish March. A target needs Underground 26July Guerrillas in or adjacent to it. Move groups first to open a target.")
                .after_step("Choose March"),
        };

        let terror = self.terror_offer(Faction::M26, false);
        let kidnap = self.kidnap_menu(&terror);
        let mut rows = [
            rally,
            rally_infiltrate,
            march,
            march_infiltrate,
            self.attack_offer(Faction::M26, false),
            self.ambush_row(Faction::M26),
            terror,
            kidnap,
        ];
        let (pairs, _) = rows.as_chunks_mut::<2>();
        for [operation, activity] in pairs {
            activity.accompanies = Some(operation.id.clone());
        }
        rows
    }

    /// The row that opens `faction`'s Rally, which does what `does` says. It is refused while
    /// the rules leave the faction no space to Rally in (R 3.3.1), which they never do Syndicate.
    fn rally_offer(&self, id: &str, faction: Faction, limited: bool, does: Said) -> Choice {
        let refusal = self.rally_opening_refusal(faction, limited);
        let (label, rule) = if limited {
            ("Rally · Limited Operation", "R 2.3.4–5, 3.3.1")
        } else {
            ("Rally · Operation", "R 3.3.1")
        };
        self.offer(id, label, refusal.is_none(), rule, refusal.unwrap_or(does))
            .refused_as(Refusal::NoSpace)
    }

    /// 26July's Limited Operations as 2nd Eligible after an Operation (R 2.3.4–5).
    fn m26_limited_operations(&self) -> [Choice; 4] {
        [
            self.limited_rally_choice(Faction::M26),
            self.march_offer(Faction::M26, true),
            self.attack_offer(Faction::M26, true),
            self.terror_offer(Faction::M26, true),
        ]
    }

    /// Directorio's Rally as 1st Eligible or after the Event, with Subvert if desired
    /// (R 2.3.4, 3.3.1, 4.4.1).
    pub(super) fn directorio_rally_choice(&self, offered: Offered) -> Choice {
        self.rally_offer(
            paid_rally::START,
            Faction::Directorio,
            false,
            Said::colon("pay 1 Resource in each selected Neutral or Passive City or Province (not Active Support or Active Opposition) to place Directorio forces, replace 2 Guerrillas with a Base, or flip its Guerrillas Underground where it has a Base. Subvert may accompany it (R 4.4.1).")
                .then(format!("{}. While Directorio executes Rally, Resource transfers are open (R 1.5.1). Going back to this choice is allowed until the first effect (local policy, #284).", Self::box_words(offered))),
        )
    }

    /// Syndicate's Rally as 1st Eligible or after the Event (R 2.3.4, 3.3.1). Profit, Muscle
    /// and Bribe are offered inside it (R 4.1, 4.5.1, 4.5.3, 4.5.4).
    fn syndicate_rally_choice(&self, offered: Offered) -> Choice {
        self.rally_offer(
            paid_rally::SYNDICATE_START,
            Faction::Syndicate,
            false,
            Said::colon("pay 1 Resource in each selected City or Province, at any Support level, to place 1 Syndicate Guerrilla, or to flip all its Guerrillas there Underground where it has an open Casino. Profit, Muscle or Bribe may accompany it (R 4.5.1, 4.5.3, 4.5.4).")
                .then(format!("{}. While Syndicate executes Rally, Resource transfers are open (R 1.5.1). Going back to this choice is allowed until the first effect (local policy, #284).", Self::box_words(offered))),
        )
    }

    /// Syndicate's Construct as 1st Eligible or after the Event (R 2.3.4, 3.3.5), with the
    /// Special Activities that its Rally takes.
    fn syndicate_construct_choice(&self, offered: Offered) -> Choice {
        self.construct_offer(
            construct::OPEN,
            Said::words("Pay 5 Resources per distinct Government- or Syndicate-controlled City or Province to open or place a Casino. Profit, Muscle or Bribe may accompany it (R 4.5.1, 4.5.3, 4.5.4).")
                .cites()
                .then(format!("{}.", Self::box_words(offered))),
        )
    }

    /// Syndicate's Operations, then the Special Activities that accompany them.
    fn syndicate_operations_and_activities(&self, offered: Offered) -> Vec<Choice> {
        let mut choices = self
            .syndicate_operations(
                false,
                self.syndicate_rally_choice(offered),
                self.syndicate_construct_choice(offered),
            )
            .to_vec();
        choices.extend([
            self.syndicate_activity_preview(
                "profit",
                "Profit · Special Activity",
                "R 4.1, 4.5.1",
                "choose Rally, March or Construct, then use Profit before, during or after it to place Cash at open Casinos, or to gain Resources by closing Casinos or removing Syndicate Cash.",
                "Choose Rally, March or Construct",
            ),
            self.syndicate_activity_preview(
                "muscle",
                "Muscle · Special Activity",
                "R 4.1, 4.5.3",
                "choose Rally, March or Construct, then use Muscle before, during or after it to move 1 or 2 Police to a City with an open Casino, or 1 or 2 Troops to a Province with an open Casino or to an economic center.",
                "Choose Rally, March or Construct",
            ),
            self.syndicate_activity_preview(
                "bribe",
                "Bribe · Special Activity",
                "R 4.1, 4.5.4",
                "choose Rally, March, Terror or Construct, then use Bribe before, during or after it. In 1 space, for 3 Resources, it removes up to 2 cubes, removes or flips up to 2 Guerrillas, or removes another faction's Base.",
                "Choose Rally, March, Terror or Construct",
            ),
        ]);
        choices
    }

    /// An insurgent's Limited Rally after another faction's Operation (R 2.3.4–5, 3.3.1).
    fn limited_rally_choice(&self, faction: Faction) -> Choice {
        let (id, does) = match faction {
            Faction::M26 => (
                "rally",
                "Choose one Neutral or Opposition City or Province on the map and pay 1 Resource to place 26July forces, replace 2 Guerrillas with a Base, or flip its Guerrillas Underground where it has a Base.",
            ),
            Faction::Directorio => (
                paid_rally::LIMITED,
                "Choose one Neutral or Passive City or Province on the map and pay 1 Resource to place Directorio forces, replace 2 Guerrillas with a Base, or flip its Guerrillas Underground where it has a Base.",
            ),
            Faction::Syndicate => (
                paid_rally::SYNDICATE_LIMITED,
                "Choose one City or Province on the map and pay 1 Resource to place 1 Syndicate Guerrilla, or to flip all its Guerrillas there Underground where it has an open Casino.",
            ),
            Faction::Government => unreachable!("Government has no Rally (R 3.2)"),
        };
        self.rally_offer(
            id,
            faction,
            true,
            Said::words(format!("{does} No Special Activity."))
                .cites()
                .then(format!("Finishing {} and settles card {} (R 2.3.7). Going back before the first effect, the one required payment and partial funding follow Limited Construct ({}).", self.limited_box_words(), self.current_card, paid_rally::LIMITED_POLICY)),
        )
    }

    /// The row that opens Government's Operation of `steps`, which costs and does what `does`
    /// says: until when Government may go back from it (local policy), and what finishing it
    /// leads to. `rules` cites the Operation, and the Limited one.
    pub(super) fn government_opening(
        &self,
        steps: Steps,
        open: &str,
        rules: [&'static str; 2],
        limited: bool,
        does: String,
        limited_policy: &str,
    ) -> Choice {
        let operation = steps.operation();
        // Train and Assault pay for each space as they resolve it, and owe one before they
        // finish; Garrison and Sweep pay once.
        let (owes, until) = match operation {
            Operation::Train | Operation::Assault => (
                format!("Finish needs at least one paid space ({NEEDS_A_SPACE}). "),
                "its first Operation effect, a paid space or a removal",
            ),
            _ => (String::new(), "payment or a voluntary removal"),
        };
        let (name, owes, policy) = if limited {
            ("Limited Operation", String::new(), limited_policy)
        } else {
            ("Operation", owes, ORDINARY_POLICY)
        };
        let then = self.then_decides(steps);
        self.offer(
            open,
            format!("{} · {name}", operation.name()),
            true,
            rules[usize::from(limited)],
            format!(
                "{does} {owes}Until {until}, Government may go back to the action choice; a Resource transfer stays and does not commit it (R 1.5.1; {policy}). {then}"
            ),
        )
        .opens(operation)
    }

    /// The row that opens `faction`'s free Limited Rally inside a Launder (R 2.3.5–6, 3.3.1).
    pub(super) fn rally_launder_opening(&self, faction: Faction) -> Choice {
        let (id, does) = match faction {
            Faction::M26 => (
                "rally",
                "Choose one Neutral or Opposition City or Province to place 26July forces, replace 2 Guerrillas with a Base, or flip its Guerrillas Underground where it has a Base.",
            ),
            Faction::Directorio => (
                paid_rally::LIMITED,
                "Choose one Neutral or Passive City or Province to place Directorio forces, replace 2 Guerrillas with a Base, or flip its Guerrillas Underground where it has a Base.",
            ),
            Faction::Syndicate => (
                paid_rally::SYNDICATE_LIMITED,
                "Choose one City or Province to place 1 Syndicate Guerrilla, or to flip all its Guerrillas there Underground where it has an open Casino.",
            ),
            Faction::Government => unreachable!("Government has no Rally (R 3.2)"),
        };
        if let Some(refusal) = self.rally_opening_refusal(faction, true) {
            return self
                .offer(
                    id,
                    "Rally · Limited Operation",
                    false,
                    "R 2.3.5–6, 3.3.1",
                    refusal,
                )
                .refused_as(Refusal::NoSpace);
        }
        if !self.has_free_rally_space(faction) {
            let anchor = if faction == Faction::Syndicate {
                "an open Casino"
            } else {
                "a Base or 2 Guerrillas to exchange for a Base"
            };
            return self
                .offer(
                    id,
                    "Rally · Limited Operation",
                    false,
                    "R 2.3.5–6, 3.3.1",
                    Said::words(format!(
                        "{} has no Guerrilla in Available Forces and no eligible space with {anchor} before the Launder's first effect",
                        faction.name()
                    ))
                    .cites()
                    .then("(local policy, #806, #807)."),
                )
                .refused_as(Refusal::NoSpace);
        }
        self.launder_opening(Operation::Rally, id, "R 2.3.5–6, 3.3.1", does)
    }

    /// The row that opens `faction`'s free Limited March inside a Launder (R 2.3.5–6, 3.3.2).
    pub(super) fn march_launder_opening(&self, faction: Faction) -> Choice {
        let id = match faction {
            Faction::M26 => "march",
            Faction::Directorio => "directorio:march",
            Faction::Syndicate => march::SYNDICATE_MARCH,
            Faction::Government => unreachable!("Government has no March (R 3.2)"),
        };
        let has_guerrilla = self.spaces.iter().any(|space| {
            space.pieces.iter().any(|group| {
                group.faction == faction && group.kind == Kind::Guerrilla && group.count > 0
            })
        });
        if !has_guerrilla {
            return self
                .offer(
                    id,
                    "March · Limited Operation",
                    false,
                    "R 2.3.5–6, 3.3.2",
                    Said::stop(format!(
                        "{} has no Guerrilla on the map to move.",
                        faction.name()
                    )),
                )
                .refused_as(Refusal::NoGuerrilla);
        }
        self.launder_opening(
            Operation::March,
            id,
            "R 2.3.5–6, 3.3.2",
            "Move Guerrillas from adjacent origins into one final destination.",
        )
    }

    /// The row that opens `faction`'s free Limited Attack inside a Launder (R 2.3.5–6, 3.3.3).
    pub(super) fn attack_launder_opening(&self, faction: Faction) -> Choice {
        let id = match faction {
            Faction::M26 => "attack",
            Faction::Directorio => attack::DIRECTORIO_ATTACK,
            _ => unreachable!("only 26July and Directorio Attack (R 3.3.3)"),
        };
        let name = faction.name();
        if self.attack_spaces(faction).next().is_none() {
            return self
                .offer(
                    id,
                    "Attack · Limited Operation",
                    false,
                    "R 2.3.5–6, 3.3.3",
                    Said::stop(format!(
                        "No space has both a {name} Guerrilla and an enemy piece."
                    )),
                )
                .refused_as(Refusal::NoSpace);
        }
        self.launder_opening(
            Operation::Attack,
            id,
            "R 2.3.5–6, 3.3.3",
            &format!(
                "Select one space with a {name} Guerrilla and an enemy piece, Activate all {name} Guerrillas there and roll to remove up to 2 enemy pieces."
            ),
        )
    }

    /// The row that opens `faction`'s free Limited Terror inside a Launder (R 2.3.5–6, 3.3.4).
    pub(super) fn terror_launder_opening(&self, faction: Faction) -> Choice {
        let id = match faction {
            Faction::M26 => terror::M26_TERROR,
            Faction::Directorio => terror::DIRECTORIO_TERROR,
            Faction::Syndicate => terror::SYNDICATE_TERROR,
            Faction::Government => unreachable!("Government has no Terror (R 3.2)"),
        };
        let name = faction.name();
        let has_underground = self
            .spaces
            .iter()
            .any(|space| underground(space, faction) > 0);
        if !has_underground {
            return self
                .offer(
                    id,
                    "Terror · Limited Operation",
                    false,
                    "R 2.3.5–6, 3.3.4",
                    Said::stop(format!("No space has an Underground {name} Guerrilla.")),
                )
                .refused_as(Refusal::NoSpace);
        }
        let shift = match faction {
            Faction::M26 => "toward Active Opposition or toward Neutral",
            _ => "toward Neutral",
        };
        self.launder_opening(
            Operation::Terror,
            id,
            "R 2.3.5–6, 3.3.4",
            &format!(
                "Activate 1 Underground {name} Guerrilla in one space to place a Terror or Sabotage marker and shift a City or Province 1 level {shift}."
            ),
        )
    }

    /// Construct is never free (R 3.3.5), so Syndicate's Launder lists it as refused.
    pub(super) fn construct_launder_refusal(&self) -> Choice {
        self.offer(
            construct::LIMITED,
            "Construct · Limited Operation",
            false,
            "R 2.3.6, 3.3.5",
            Said::stop("Construct may never be executed as a free Operation."),
        )
        .refused_as(Refusal::Rules)
    }

    /// The Sequence of Play status of the open Operation, decided once here for the table
    /// (`CODING_STANDARDS.md`, "One authority").
    pub(super) fn operation_sequence(&self) -> Option<OperationSequence> {
        let op = self.operations.current()?;
        if matches!(op.steps(), Steps::EventRally(_)) {
            return None;
        }
        Some(if op.laundered() {
            OperationSequence::FreeLimited
        } else if op.limited() {
            OperationSequence::Limited
        } else if self.sequence.offered() == Offered::AfterEvent {
            OperationSequence::SecondEligibleAfterEvent
        } else {
            OperationSequence::FirstEligible
        })
    }

    /// What finishing the Operation in progress records and hands over.
    pub(super) fn finishing(&self) -> Finishing {
        let faction = self
            .operations
            .current()
            .expect("an Operation is in progress")
            .faction();
        self.as_finished().finished_by(faction)
    }

    /// The same of an Operation that `faction` has just finished in this match.
    pub(super) fn finished_by(&self, faction: Faction) -> Finishing {
        // A Launder's free Operation is recorded nowhere: the one that it interrupted goes on.
        let ending = match self.operations.current() {
            Some(resumed) => Ending::Resumes(resumed.operation()),
            None => Ending::Records(
                self.sequence
                    .sequence_box(faction)
                    .expect("Finish records the Operation"),
            ),
        };
        Finishing {
            ending,
            next: self.next(),
        }
    }

    /// What opening an Operation with `steps` and finishing it leads to, as the last sentence
    /// of its row: "Directorio then decides as 2nd Eligible (R 2.3.4)."
    pub(super) fn then_decides(&self, steps: Steps) -> String {
        match self.as_begun_and_finished(steps).next() {
            Some(next) => format!(
                "{} then decides as {} (R 2.3.4).",
                next.faction.name(),
                next.role
            ),
            None => "Finishing it settles the card (R 2.3.7).".into(),
        }
    }
}

impl Finishing {
    /// The box that it is recorded in. A Launder's free Operation takes none.
    pub(super) fn taken(&self) -> Option<SequenceBox> {
        match self.ending {
            Ending::Records(taken) => Some(taken),
            Ending::Resumes(_) => None,
        }
    }

    /// The same for a non-free Operation (a Launder's free Operation takes no sequence box).
    pub(super) fn box_taken(&self) -> SequenceBox {
        self.taken()
            .expect("free Operations from Launder take no sequence box")
    }

    /// The rule that its Finish follows.
    pub(super) fn rule(&self) -> &'static str {
        match self.ending {
            Ending::Records(taken) => taken.rule(),
            Ending::Resumes(_) => "R 2.3.6",
        }
    }

    /// "Finish to record Operation Only and give Syndicate Pass or Limited Operation as 2nd
    /// Eligible (R 2.3.4)."
    pub(super) fn to_record(&self) -> String {
        let taken = match self.ending {
            Ending::Records(taken) => taken,
            Ending::Resumes(first) => {
                return format!("Finish to go on with {}.", first.name());
            }
        };
        let record = taken.record_words();
        let rule = taken.rule();
        match &self.next {
            Some(next) => format!(
                "Finish to record {record} and give {} {} as {} ({rule}).",
                next.faction.name(),
                next.options.join(" or "),
                next.role
            ),
            None => format!("Finish to record {record}; the card then settles ({rule}, 2.3.7)."),
        }
    }

    /// "Records Operation Only. Syndicate then decides as 2nd Eligible (R 2.3.4)."
    pub(super) fn records(&self, card: u8) -> String {
        let records = match self.ending {
            Ending::Records(taken) => taken.records(),
            Ending::Resumes(first) => {
                return format!(
                    "{} goes on where it stopped. The free Operation takes no box.",
                    first.name()
                );
            }
        };
        match &self.next {
            Some(next) => format!(
                "{records}. {} then decides as {} (R 2.3.4).",
                next.faction.name(),
                next.role
            ),
            None => format!("{records} and settles card {card} (R 2.3.7)."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R 2.3.4 leaves 26July the same Operations and Special Activities after an Event as
    /// when it is 1st Eligible. Every Event this build plays has 26July first in the printed
    /// order, so record just Government's unshaded Event on Armored Cars in the Sequence of Play.
    #[test]
    fn m26_keeps_all_four_operation_and_activity_pairs_after_an_event() {
        let mut start = Start {
            current_card: 1,
            draw_deck: vec![2],
            ..Start::standard(1)
        };
        let mut game = start.game().unwrap();
        game.sequence.record(
            Faction::Government,
            CardActionKind::Event(Some(EventText::Unshaded)),
        );
        let after = game.observe();
        assert_eq!(after.owner, Faction::M26);
        assert_eq!(after.choices[0].action(), "pass");
        assert_eq!(after.choices.len(), 9);

        start.eligible[Faction::Government.index()] = false;
        let first = start.game().unwrap().observe();
        assert_eq!(first.owner, Faction::M26);
        assert_eq!(
            &after.choices[1..],
            first.choices.last_chunk::<8>().unwrap()
        );
    }
}
