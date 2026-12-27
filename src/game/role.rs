//! What a faction may do on any card of the deck (#790): its Pass, the Event, its Operations
//! and its Special Activities. They come from its role, which the card's Sequence of Play gives
//! it (R 2.3.2–2.3.3), and from what was done before it (R 2.3.4), never from the card's number.
//!
//! Cards 18 to 22 still run their own menus until their tickets (#792, #793) bring them here.
use super::*;

/// Whether *Alberto Bayo* is on the table with card 18 next, as only the prepared test position
/// has it.
pub(super) fn is_prepared_position(current: u8, preview: Option<u8>) -> bool {
    current == 17 && preview == Some(18)
}

/// What Finish does once the Operation in progress is recorded.
pub(super) struct Finishing {
    /// The box it is recorded in (R 2.3.4).
    pub(super) box_taken: SequenceBox,
    /// The decision it hands over, or `None` where it settles the card (R 2.3.7).
    pub(super) next: Option<Next>,
}

impl Game {
    /// Whether the current card takes its play from here: any but cards 18 to 22.
    pub(crate) fn is_turned_card(&self) -> bool {
        !is_scripted(self.current_card)
    }

    /// Whether this is the prepared test position: *Alberto Bayo* with the cards after it in
    /// their fixed order, which no shuffled deck deals. Only there do the fixed Attack, Ambush
    /// and Terror with Kidnap stay open, for their rule tests, until stage 2 of #785 brings the
    /// real ones.
    pub(super) fn prepared_position(&self) -> bool {
        is_prepared_position(self.current_card, self.preview_card())
    }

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
            Faction::Government => self
                .government_first_operations_and_activities(
                    self.train_opening(false),
                    self.garrison_opening(false),
                    self.sweep_opening(false),
                    self.assault_opening(),
                )
                .to_vec(),
            Faction::M26 if limited => self.m26_limited_operations().to_vec(),
            Faction::M26 => self.m26_operations_and_activities().to_vec(),
            Faction::Directorio if limited => {
                let mut choices = vec![self.limited_rally_choice(faction)];
                choices.extend(self.directorio_other_operations(true));
                choices
            }
            Faction::Directorio => self
                .directorio_operations_and_activities(self.directorio_rally_choice(offered))
                .to_vec(),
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

    /// The current card's Event, one row for each of its texts: *Alberto Bayo*'s are played, and
    /// every other card's are refused as not built.
    fn event_choices_as(&self, faction: Faction, role: &str) -> Vec<Choice> {
        if self.current_card != 17 {
            return self.unbuilt_event_choices();
        }
        let name = faction.name();
        vec![
            self.offer(
                "event:unshaded",
                "Event · unshaded",
                true,
                "R 2.3.4, 5.2",
                Said::words(format!("{name} may execute the unshaded Event as {role}."))
                    .cites()
                    .then(format!(
                        "Card 17, Vet trains guerrillas: {CARD_17_UNSHADED} {name} chooses the beneficiary. That faction directs the free Rally at 0 Resources (R 5.1, 5.5)."
                    )),
            ),
            self.offer(
                "event:shaded",
                "Event · shaded",
                true,
                "R 2.3.4, 5.2",
                Said::words(format!("{name} may execute the shaded Event as {role}."))
                    .cites()
                    .then(format!(
                        "Card 17, Mexico blocks training by Cuban expat: {CARD_17_SHADED} 0 Resources. Already Active Guerrillas stay Active."
                    )),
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
        let prepared = self.prepared_position();
        let rally = self.rally_offer(
            "rally",
            Faction::M26,
            false,
            Said::colon(
                "pay 1 Resource in each selected Neutral or Opposition City or Province to place or conceal 26July forces. Choose Infiltrate during Rally if its conditions are met. While 26July executes Rally, Resource transfers are open (R 1.5.1; offering them from this choice is local policy). Going back to this choice is allowed until the first effect (local policy).",
            ),
        );
        let march = self.march_offer(Faction::M26, false);
        self.m26_first_operations_and_activities(|action, label| match action {
            M26FirstAction::Rally => Self::m26_row_of(&rally),
            // Without a space for Rally, no step opens it.
            M26FirstAction::RallyInfiltrate if !rally.supported => M26FirstRow {
                label: label.to_owned(),
                refusal: rally.refusal,
                rule: opening_row_rule("rally:infiltrate"),
                said: Said::stop("Infiltrate goes with a Rally, and 26July has no space to Rally in."),
                remedies: vec![],
            },
            M26FirstAction::RallyInfiltrate => M26FirstRow {
                label: label.to_owned(),
                refusal: Some(Refusal::EarlierStep),
                rule: opening_row_rule("rally:infiltrate"),
                said: Said::stop("Choose Rally, then Infiltrate before Finish Rally when a legal target and an affordable or played Rally space are available."),
                remedies: vec!["Choose Rally and fund its first space".into()],
            },
            M26FirstAction::March => Self::m26_row_of(&march),
            // Without a Guerrilla for March, no step opens it.
            M26FirstAction::MarchInfiltrate => M26FirstRow {
                label: label.to_owned(),
                refusal: Some(march.refusal.unwrap_or(Refusal::EarlierStep)),
                rule: opening_row_rule("march:infiltrate"),
                said: Said::stop(if march.supported {
                    "Choose March, then Infiltrate before Finish March. A target needs Underground 26July Guerrillas in or adjacent to it. Move groups first to open a target."
                } else {
                    "Infiltrate goes with a March, and 26July has no Guerrilla on the map to March."
                }),
                remedies: if march.supported {
                    vec!["Choose March".into()]
                } else {
                    vec![]
                },
            },
            _ if !prepared => Self::m26_inspection(action, label, ""),
            M26FirstAction::Attack => M26FirstRow {
                label: label.to_owned(),
                refusal: None,
                rule: opening_row_rule("attack"),
                said: Said::stop("Pay 1 Resource per selected space. Roll for Attack or choose Ambush. On success, remove or close two targeted enemy pieces if possible. Funding is available during execution."),
                remedies: vec![],
            },
            M26FirstAction::AttackAmbush => M26FirstRow {
                label: format!("{label} · offered once chosen"),
                refusal: Some(Refusal::EarlierStep),
                rule: opening_row_rule("attack:ambush"),
                said: Said::stop("Choose Attack and select a space with an Underground 26July Guerrilla to use Ambush there before resolution."),
                remedies: vec!["Choose Attack and pay for Santiago".into()],
            },
            M26FirstAction::Terror => M26FirstRow {
                label: label.to_owned(),
                refusal: None,
                rule: opening_row_rule("terror"),
                said: Said::colon(format!(
                    "in each selected space pay 1 Resource, {}. While 26July executes Terror, Resource transfers are open (R 1.5.1; offering them from this choice is local policy). Going back to this choice is allowed until the first effect (local policy).",
                    self.terror_effects()
                )),
                remedies: vec![],
            },
            M26FirstAction::TerrorKidnap => M26FirstRow {
                label: format!("{label} · offered once chosen"),
                refusal: Some(Refusal::EarlierStep),
                rule: opening_row_rule("terror:kidnap"),
                said: Said::colon("Kidnap accompanies Terror in a space selected for that Terror, here Santiago. Choose Terror; Kidnap is then offered."),
                remedies: vec!["Choose Terror".to_owned()],
            },
        })
    }

    /// The row of 26July's menu that states `offer`.
    fn m26_row_of(offer: &Choice) -> M26FirstRow {
        M26FirstRow {
            label: offer.label.clone(),
            refusal: offer.refusal,
            rule: offer.rule,
            said: offer.said.clone(),
            remedies: offer.remedies.clone(),
        }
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
        let unbuilt = |id: &str, name: &str, rule, what: &str| {
            self.offer(
                id,
                format!("{name} · Limited Operation"),
                false,
                rule,
                Said::colon(what)
                    .then("Limited to one space (R 2.3.5).")
                    .then(NOT_BUILT),
            )
            .refused_as(Refusal::NotBuilt)
        };
        [
            self.limited_rally_choice(Faction::M26),
            self.march_offer(Faction::M26, true),
            unbuilt(
                "attack",
                "Attack",
                "R 2.3.5, 3.3.3",
                "pay 1 Resource in a space with a 26July Guerrilla and an enemy piece to roll for removals.",
            ),
            unbuilt(
                "terror",
                "Terror",
                "R 2.3.5, 3.3.4",
                "select a space with an Underground 26July Guerrilla. Terror shifts a City or Province toward Active Opposition or Sabotages an economic center.",
            ),
        ]
    }

    /// Directorio's Rally as 1st Eligible or after the Event, with Subvert if desired
    /// (R 2.3.4, 3.3.1, 4.4.1).
    fn directorio_rally_choice(&self, offered: Offered) -> Choice {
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
        self.offer(
            construct::CONSTRUCT_PLAIN,
            "Construct · Operation",
            true,
            "R 3.3.5",
            Said::words("Pay 5 Resources per distinct Government- or Syndicate-controlled City or Province to open or place a Casino. Profit, Muscle or Bribe may accompany it (R 4.5.1, 4.5.3, 4.5.4).")
                .cites()
                .then(format!("{}.", Self::box_words(offered))),
        )
    }

    /// Syndicate's Operations, then the Special Activities that Rally and Construct open.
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
                "choose Rally or Construct, then use Profit before, between or after its paid spaces to place Cash at open Casinos, or to gain Resources by closing Casinos or removing Syndicate Cash.",
            ),
            self.syndicate_activity_preview(
                "muscle",
                "Muscle · Special Activity",
                "R 4.1, 4.5.3",
                "choose Rally or Construct, then use Muscle before, between or after its paid spaces to move 1 or 2 Police to a City with an open Casino, or 1 or 2 Troops to a Province with an open Casino or to an economic center.",
            ),
            self.syndicate_activity_preview(
                "bribe",
                "Bribe · Special Activity",
                "R 4.1, 4.5.4",
                "choose Rally or Construct, then use Bribe before, between or after its paid spaces. In 1 space, for 3 Resources, it removes up to 2 cubes, removes or flips up to 2 Guerrillas, or removes another faction's Base.",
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
        Finishing {
            box_taken: self
                .sequence
                .sequence_box(faction)
                .expect("Finish records the Operation"),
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
    /// "Finish to record Operation Only and give Syndicate Pass or Limited Operation as 2nd
    /// Eligible (R 2.3.4)."
    pub(super) fn to_record(&self) -> String {
        let record = self.box_taken.record_words();
        let rule = self.box_taken.rule();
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
        let records = self.box_taken.records();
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
