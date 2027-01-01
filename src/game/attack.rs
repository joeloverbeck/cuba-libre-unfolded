//! 26July's and Directorio's Attack (R 3.3.3): any spaces, one after the other, each with its
//! own roll, or with Ambush in one of them (R 4.3.2, 4.4.2).
#[cfg(feature = "tabletop")]
use super::results::pieces;
use super::{
    results::{either_and, target_label},
    *,
};

pub(super) const DIRECTORIO_ATTACK: &str = "directorio:attack";
pub(super) const ROLL: &str = "attack:roll";
pub(crate) const AMBUSH: &str = "attack:ambush";
/// Directorio's Ambush in its menu, which is chosen inside Attack.
pub(super) const DIRECTORIO_AMBUSH: &str = "directorio:ambush";
pub(super) const FINISH: &str = "attack:finish";
/// Followed by the target: "government:troops".
pub(crate) const REMOVE: &str = "attack:remove:";
/// Ends the removals in the open space, before the first piece or the second (local policy, #850).
pub(crate) const REMOVE_NO_MORE: &str = "attack:remove-no-more";
/// The Guerrilla of a roll of 1 or an Ambush, once one is Available again.
pub(crate) const PLACE: &str = "attack:place";
const PLACE_NONE: &str = "attack:place-none";
/// Every action of an open Attack, its spaces included.
pub(super) const PREFIX: &str = "attack:";

const RULE: &str = "R 3.3.3";
const COST: u8 = 1;
/// The most pieces that a successful Attack takes in a space.
const HITS: u8 = 2;
/// Finish's remedy before the first space.
const PAY_FIRST: &str = "Pay for one Attack space";
/// What puts a Guerrilla in Available while none is (R 1.4.1).
const RETURN_ONE: &str = "Return a Guerrilla from the map";

/// An Attack in progress or finished.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attack {
    faction: Faction,
    /// The spaces paid for, in that order. Only the last may still be open.
    spaces: Vec<AttackedSpace>,
}

/// A space that the Attack has paid for.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttackedSpace {
    pub space: String,
    pub paid: u8,
    /// None until the faction rolls or Ambushes there.
    #[serde(deserialize_with = "Option::deserialize")]
    pub result: Option<AttackResult>,
}

/// What an Attack has done in a space since its roll or Ambush.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttackResult {
    /// The die, or None for Ambush, which rolls none.
    #[serde(deserialize_with = "Option::deserialize")]
    pub face: Option<u8>,
    /// The attacker's Guerrillas there at the roll: the die succeeds up to their number.
    pub strength: u8,
    /// The match revision that rolled or Ambushed, by which the table shows the die.
    pub revision: u64,
    /// How many Underground Guerrillas it Activated.
    pub activated: u8,
    /// The enemy pieces removed, with the face each showed. An open Casino closed in place.
    pub removed: Vec<Group>,
    /// Where the Cash that they held went (R 3.3.3, 4.5.2).
    pub cash: Vec<CashDisposition>,
    /// How many more enemy pieces it may take.
    pub remaining: u8,
    pub captured_goods: CapturedGoods,
}

/// The Guerrilla that a roll of 1 or an Ambush places (R 3.3.3, 4.3.2).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum CapturedGoods {
    /// The roll was no 1.
    NotEarned,
    /// It comes after the removals.
    Owed,
    Placed,
    /// None was Available, and the faction returned none for it (R 1.4.1).
    NoneAvailable,
}

impl Attack {
    pub(super) fn open(faction: Faction) -> Self {
        Self {
            faction,
            spaces: vec![],
        }
    }

    pub fn faction(&self) -> Faction {
        self.faction
    }

    /// The spaces paid for, in that order.
    pub fn spaces(&self) -> &[AttackedSpace] {
        &self.spaces
    }

    /// The space whose Attack is not over: it waits for its roll or Ambush, a removal or a
    /// Guerrilla to place. The faction chooses the next space once there is none.
    pub fn open_space(&self) -> Option<&AttackedSpace> {
        self.spaces.last().filter(|attacked| !attacked.over())
    }

    fn open_space_mut(&mut self) -> Option<&mut AttackedSpace> {
        self.spaces.last_mut().filter(|attacked| !attacked.over())
    }

    pub(super) fn ambushed(&self) -> bool {
        let mut results = self.spaces.iter().filter_map(|space| space.result.as_ref());
        results.any(|result| result.face.is_none())
    }

    fn attacked(&self, id: &str) -> bool {
        self.spaces.iter().any(|attacked| attacked.space == id)
    }

    /// The space that rolled or Ambushed at `revision`.
    #[cfg(feature = "tabletop")]
    pub(crate) fn resolved_at(&self, revision: u64) -> Option<&AttackedSpace> {
        let at = |space: &&AttackedSpace| {
            let result = space.result.as_ref();
            result.is_some_and(|result| result.revision == revision)
        };
        self.spaces.iter().find(at)
    }
}

impl AttackedSpace {
    fn over(&self) -> bool {
        self.result.as_ref().is_some_and(|result| {
            result.remaining == 0 && result.captured_goods != CapturedGoods::Owed
        })
    }

    /// The space as a DONE item: what it paid, its roll or Ambush, the pieces removed and the
    /// Guerrilla placed, each kind of change on a line of its own.
    #[cfg(feature = "tabletop")]
    pub(super) fn done(&self, faction: Faction, name: &str) -> ResultItem {
        let paid = payment::paid_brief(self.paid);
        let Some(result) = &self.result else {
            return ResultItem::new(format!("{name} · {paid}"));
        };
        let method = match result.face {
            None => "Ambush".to_owned(),
            Some(face) if face <= result.strength => format!("rolled {face}"),
            Some(face) => format!("rolled {face}, failed"),
        };
        let mut words = vec![name.to_owned(), paid.clone(), method.clone()];
        let mut lines = vec![];
        let guerrilla = (faction, Kind::Guerrilla);
        if result.activated > 0 {
            words.push(format!("{} Activated", result.activated));
            let turned = [State::Underground, State::Active];
            lines.push(PieceLine::turned(name, guerrilla, turned, result.activated));
        }
        let casino = |group: &&Group| group.kind == Kind::Casino;
        let removed: Vec<&Group> = result.removed.iter().filter(|g| !casino(g)).collect();
        if !removed.is_empty() {
            let shown = removed
                .iter()
                .map(|g| Shown::pieces(g.faction, g.kind, g.state, g.count));
            lines.push(PieceLine::new(name, shown).say("removed"));
            let taken: Vec<String> = removed.iter().map(|g| piece_words(g)).collect();
            words.push(format!("removed {}", either_and(&taken)));
        }
        if let Some(closed) = result.removed.iter().find(casino) {
            lines.push(PieceLine::closed(name, closed.count));
            words.push(format!("closed {}", piece_words(closed)));
        }
        let placed = Shown::pieces(faction, Kind::Guerrilla, State::Underground, 1);
        let mut missing = None;
        match result.captured_goods {
            // The faction may still return one of its own to place, so nothing is settled yet.
            CapturedGoods::NotEarned | CapturedGoods::Owed => {}
            CapturedGoods::Placed => {
                lines.push(PieceLine::new(name, [placed]).say("placed"));
                words.push("placed 1 Guerrilla".into());
            }
            CapturedGoods::NoneAvailable => {
                missing = Some("no Guerrilla Available".to_owned());
                words.extend(missing.clone());
            }
        }
        let item = ResultItem::new(words.join(" · "));
        let Some(first) = lines.first_mut() else {
            return item;
        };
        first.words.extend([method, paid]);
        first.words.extend(missing);
        item.drawn_as(lines)
    }
}

/// "1 Underground 26July Guerrilla".
#[cfg(feature = "tabletop")]
fn piece_words(group: &Group) -> String {
    pieces(group.faction, group.kind, group.state, group.count)
}

/// Enemy pieces of one kind and face that Attack could take one of, in the space it attacks.
/// Closed Casinos are none.
struct Target<'a> {
    group: &'a Group,
    /// What keeps them there for now (R 3.3.3), or None.
    behind: Option<Behind>,
}

/// The pieces that Attack has to take before a Base or a Casino, while any is there.
struct Behind {
    /// How many there are.
    guards: u8,
    /// Whose the first of them is.
    owner: Faction,
    /// "Troops and Police".
    names: String,
    /// Why the target waits for them.
    said: String,
}

/// What a success of `faction` does in `space`.
fn takes_words(space: &Space, faction: Faction) -> &'static str {
    if targets(space, faction).is_empty() {
        "finds no piece to remove, since a closed Casino stays"
    } else {
        "removes or closes up to 2 enemy pieces"
    }
}

/// The targets that `faction` meets in `space`, by faction and then kind.
fn targets(space: &Space, faction: Faction) -> Vec<Target<'_>> {
    let mut targets: Vec<Target<'_>> = space
        .pieces
        .iter()
        .filter(|group| group.faction != faction && group.count > 0)
        .filter(|group| group.kind != Kind::Casino || group.state == State::Open)
        .map(|group| Target {
            group,
            behind: behind(space, group),
        })
        .collect();
    targets.sort_by_key(|target| {
        let (faction, kind, state) = target.group.piece();
        (faction.index(), kind as u8, state as u8)
    });
    targets
}

/// The pieces in `space` that Attack has to take before one of `group`: a Base comes after all
/// its faction's cubes or Guerrillas, and a Casino is safe while Syndicate Guerrillas, Troops or
/// Police remain (R 3.3.3).
fn behind(space: &Space, group: &Group) -> Option<Behind> {
    const TROOPS: (Faction, Kind, &str) = (Faction::Government, Kind::Troops, "Troops");
    const POLICE: (Faction, Kind, &str) = (Faction::Government, Kind::Police, "Police");
    let guards: &[(Faction, Kind, &str)] = match (group.kind, group.faction) {
        (Kind::Base, Faction::Government) => &[TROOPS, POLICE],
        (Kind::Base, faction) => &[(faction, Kind::Guerrilla, "Guerrillas")],
        (Kind::Casino, _) => &[
            (Faction::Syndicate, Kind::Guerrilla, "Syndicate Guerrillas"),
            TROOPS,
            POLICE,
        ],
        _ => &[],
    };
    let left = guards
        .iter()
        .filter(|(faction, kind, _)| total(&space.pieces, *faction, *kind) > 0);
    let left: Vec<_> = left.collect();
    if left.is_empty() {
        return None;
    }
    let names: Vec<String> = left.iter().map(|(.., name)| (*name).to_owned()).collect();
    let (names, at) = (either_and(&names), &space.name);
    let said = if group.kind == Kind::Casino {
        format!(
            "A Casino is safe while Syndicate Guerrillas, Troops or Police remain. {at} still has {names}."
        )
    } else {
        let name = group.faction.name();
        let pieces = match group.faction {
            Faction::Government => "cubes",
            _ => "Guerrillas",
        };
        format!("{name}'s Base comes after all its {pieces} there. {at} still has {names}.")
    };
    Some(Behind {
        guards: left
            .iter()
            .map(|(faction, kind, _)| total(&space.pieces, *faction, *kind))
            .sum(),
        owner: left[0].0,
        names,
        said,
    })
}

impl Game {
    /// The spaces where `faction` could Attack: any with one of its Guerrillas and an enemy piece
    /// (R 3.3.3).
    pub(super) fn attack_spaces(&self, faction: Faction) -> impl Iterator<Item = &Space> {
        self.spaces.iter().filter(move |space| {
            let enemy = |group: &Group| group.faction != faction && group.count > 0;
            total(&space.pieces, faction, Kind::Guerrilla) > 0 && space.pieces.iter().any(enemy)
        })
    }

    /// The row that opens `faction`'s Attack (R 2.3.4–5, 3.3.3). It is refused while the faction
    /// meets no enemy piece.
    pub(super) fn attack_offer(&self, faction: Faction, limited: bool) -> Choice {
        let id = match faction {
            Faction::M26 => "attack",
            _ => DIRECTORIO_ATTACK,
        };
        let (label, rule) = if limited {
            ("Attack · Limited Operation", "R 2.3.4–5, 3.3.3")
        } else {
            ("Attack · Operation", RULE)
        };
        let name = faction.name();
        let meets = self.attack_spaces(faction).next().is_some();
        let said = if !meets {
            Said::stop(format!(
                "No space has both a {name} Guerrilla and an enemy piece."
            ))
        } else if limited {
            Said::words(format!(
                "Pay 1 Resource in one space with a {name} Guerrilla and an enemy piece. Activate all its Guerrillas there and roll to remove up to 2 enemy pieces. No Special Activity (R 2.3.5)."
            ))
        } else {
            Said::words(format!(
                "Pay 1 Resource in each space with a {name} Guerrilla and an enemy piece, one after the other. In each, Activate all its Guerrillas and roll to remove up to 2 enemy pieces, or Ambush in one space instead."
            ))
        };
        self.offer(id, label, meets, rule, said)
            .refused_as(Refusal::NoSpace)
    }

    /// `faction`'s Ambush at its action choice. It is chosen inside Attack (R 4.1, 4.3.2), so the
    /// row is refused, and names what leads to it if anything does.
    pub(super) fn ambush_row(&self, faction: Faction) -> Choice {
        let (id, label) = match faction {
            Faction::M26 => (AMBUSH, "Ambush · with Attack"),
            _ => (DIRECTORIO_AMBUSH, "Ambush · Special Activity"),
        };
        let name = faction.name();
        // Its own section, beside R 4.1 in the rule that the row cites.
        let rule = match faction {
            Faction::M26 => "R 4.3.2",
            _ => "R 4.3.2, 4.4.2",
        };
        let row = |said: String| self.offer(id, label, false, ambush_rule(faction), said);
        if self.attack_spaces(faction).next().is_none() {
            return row(format!(
                "Ambush goes with an Attack ({rule}), and {name} has no space to Attack in."
            ))
            .refused_as(Refusal::NoSpace);
        }
        let mut spaces = self.attack_spaces(faction);
        if !spaces.any(|space| underground(space, faction) > 0) {
            return row(format!("Ambush needs an Underground {name} Guerrilla in an Attack space ({rule}), and {name} has none there."))
                .refused_as(Refusal::Rules);
        }
        let mut row = row(format!("Choose Attack and pay for a space with an Underground {name} Guerrilla. There, before the roll, Ambush Activates 1 of them only, succeeds without a roll and places 1 Available Guerrilla ({rule})."))
            .refused_as(Refusal::Rules);
        if faction != Faction::M26 {
            row.accompanies = Some(format!("{}:{DIRECTORIO_ATTACK}", self.revision));
        }
        if self.balance_after_transfers(faction) >= COST {
            row = row.after_step("Choose Attack and pay for a space");
        }
        row
    }

    pub(super) fn attack_back_choice(&self, attack: &Attack) -> Choice {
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
        back.owner = attack.faction;
        back
    }

    /// What the map's tag of `space` says while the faction chooses an Attack space.
    pub(super) fn attack_space_reason(&self, attack: &Attack, space: &Space) -> String {
        let name = attack.faction.name();
        if attack.attacked(&space.id) {
            "Attack resolved here (R 3.1).".into()
        } else if self.limited_attack_paid(attack) {
            "Limited Attack: 1 space (R 2.3.5).".into()
        } else if total(&space.pieces, attack.faction, Kind::Guerrilla) == 0 {
            format!("No {name} Guerrilla")
        } else if !self
            .attack_spaces(attack.faction)
            .any(|at| at.id == space.id)
        {
            "No enemy piece".into()
        } else if self.operations.free() {
            "Attack · free".into()
        } else if self.resources[attack.faction.index()] < COST {
            "Attack costs 1 Resource".into()
        } else {
            "Attack · 1 Resource".into()
        }
    }

    fn limited_attack_paid(&self, attack: &Attack) -> bool {
        self.operations.limited() && !attack.spaces.is_empty()
    }

    pub(super) fn attack_choices(&self, attack: &Attack) -> Vec<Choice> {
        let Some(open) = attack.open_space() else {
            return self.attack_space_choices(attack);
        };
        let space = self.space_named(&open.space);
        match &open.result {
            None => self.attack_method_choices(attack, space),
            Some(result) if result.remaining > 0 => {
                self.attack_removal_choices(attack.faction, space, result)
            }
            Some(_) => self.captured_goods_choices(attack.faction, space),
        }
    }

    /// The next space, or Finish.
    fn attack_space_choices(&self, attack: &Attack) -> Vec<Choice> {
        let faction = attack.faction;
        let free = self.operations.free();
        let cost = if free { 0 } else { COST };
        let funded = self.resources[faction.index()] >= cost;
        let limited = self.operations.limited();
        let mut choices = vec![];
        let spaces = self
            .attack_spaces(faction)
            .filter(|space| !attack.attacked(&space.id) && !self.limited_attack_paid(attack));
        for space in spaces {
            let name = &space.name;
            let ambush = !attack.ambushed() && underground(space, faction) > 0;
            let said = if !funded {
                format!("Attack in {name} costs 1 Resource.")
            } else if free {
                format!(
                    "Attack in {name} for free (R 3.1.2), the one space of a Limited Operation, and roll there. It takes no Special Activity (R 2.3.5)."
                )
            } else if limited {
                format!(
                    "Pay 1 Resource to Attack in {name}, the one space of a Limited Operation, and roll there. It takes no Special Activity (R 2.3.5)."
                )
            } else if ambush {
                format!("Pay 1 Resource to Attack in {name}. Then roll there, or Ambush.")
            } else {
                format!("Pay 1 Resource to Attack in {name}. Then roll there.")
            };
            let mut pay = self
                .offer(
                    &format!("{PREFIX}{}", space.id),
                    format!("Attack · {name}"),
                    funded,
                    RULE,
                    said,
                )
                .refused_as(Refusal::Rules);
            if !funded && self.balance_after_transfers(faction) >= cost {
                pay.needs_transfer();
            }
            let unpayable = !funded && pay.remedies.is_empty();
            choices.push(pay.at(&space.id, true).stopped_by_cost(unpayable));
        }
        let mut finish = self.finish_attack_choice(attack);
        let reachable = |pay: &Choice| pay.supported || !pay.remedies.is_empty();
        if !finish.supported && choices.iter().any(reachable) {
            let remedy = if free {
                "Attack 1 space first"
            } else {
                PAY_FIRST
            };
            finish.remedies.push(remedy.into());
        }
        choices.push(finish);
        choices.extend(self.launder_offer());
        if !self.operations.committed() {
            choices.push(self.attack_back_choice(attack));
        }
        choices
    }

    fn finish_attack_choice(&self, attack: &Attack) -> Choice {
        let free = self.operations.free();
        if attack.spaces.is_empty() {
            let (refusal, rule, said) = if free {
                (
                    Refusal::EarlierStep,
                    "R 2.3.5, 2.3.6",
                    "Attack 1 space on the map and resolve it before finishing.".into(),
                )
            } else {
                (
                    Refusal::PayFirst,
                    NEEDS_A_SPACE_RULE,
                    format!(
                        "Pay for a space on the map and resolve the Attack there before finishing ({NEEDS_A_SPACE})."
                    ),
                )
            };
            return self
                .offer(FINISH, "Finish Attack", false, rule, said)
                .refused_as(refusal);
        }
        let name = attack.faction.name();
        let finishing = self.finishing();
        let spaces = match attack.spaces.len() {
            1 => format!("in {}", self.space_named(&attack.spaces[0].space).name),
            n => format!("in {n} spaces"),
        };
        if free {
            return self.offer(
                FINISH,
                "Finish Attack",
                true,
                finishing.rule(),
                format!(
                    "Free Attack {spaces} complete. {}",
                    finishing.records(self.current_card)
                ),
            );
        }
        let ambush = if attack.ambushed() {
            ", with Ambush"
        } else {
            ""
        };
        let then = match &finishing.next {
            Some(next) => format!("{} then decides as {}.", next.faction.name(), next.role),
            None => format!("Card {} settles.", self.current_card),
        };
        self.offer(
            FINISH,
            "Finish Attack",
            true,
            "R 2.3.4, 2.3.7",
            format!(
                "Record {} for the Attack {spaces}{ambush}. {name} becomes Ineligible{}. {then}",
                finishing.box_taken().record_words(),
                self.for_preview_card()
            ),
        )
    }

    /// What the Guerrilla of a 1 or an Ambush does, once the removals are done.
    fn goods_words(&self, faction: Faction) -> &'static str {
        if total(&self.available, faction, Kind::Guerrilla) > 0 {
            "places 1 Available Guerrilla there, Underground."
        } else {
            "would place a Guerrilla, and none is Available."
        }
    }

    /// What Ambush leads to, as the rule note of its commit. Where there is nothing to remove, the
    /// commit itself places the Guerrilla, and its list says so.
    pub(super) fn ambush_note(&self) -> Option<String> {
        let attack = self.operations.attack()?;
        let space = self.space_named(&attack.open_space()?.space);
        let takes = takes_words(space, attack.faction);
        let placed_at_once = targets(space, attack.faction).is_empty()
            && total(&self.available, attack.faction, Kind::Guerrilla) > 0;
        let then = if placed_at_once {
            ".".to_owned()
        } else {
            format!(", then {}", self.goods_words(attack.faction))
        };
        Some(format!(
            "The Attack succeeds without a roll and {takes}{then}"
        ))
    }

    /// The roll in the paid space, or Ambush there.
    fn attack_method_choices(&self, attack: &Attack, space: &Space) -> Vec<Choice> {
        let faction = attack.faction;
        let (name, at) = (faction.name(), &space.name);
        let takes = takes_words(space, faction);
        let odds = match total(&space.pieces, faction, Kind::Guerrilla) {
            0 => format!("No {name} Guerrilla is left there, so every roll fails."),
            strength @ 1 => format!("A roll of {strength} {takes}."),
            strength @ 2..6 => format!("A roll of {strength} or less {takes}."),
            _ => format!("Every roll succeeds and {takes}."),
        };
        let goods = self.goods_words(faction);
        let roll = self.offer(
            ROLL,
            "Roll for Attack",
            true,
            RULE,
            format!("Activate every {name} Guerrilla in {at}. {odds} After that, a 1 {goods}"),
        );
        let mut choices = vec![roll];
        if let Some(refused) = self.closed_by_launder(AMBUSH, "Ambush") {
            choices.push(refused);
            choices.extend(self.launder_offer());
            return choices;
        }
        if attack.ambushed() {
            choices.extend(self.launder_offer());
            return choices;
        }
        let refusal = if self.operations.limited() {
            Some("A Limited Operation takes no Special Activity (R 2.3.5).".to_owned())
        } else if underground(space, faction) == 0 {
            Some(format!("{at} has no Underground {name} Guerrilla."))
        } else {
            None
        };
        let Some(refusal) = refusal else {
            let hidden = (faction, Kind::Guerrilla, State::Underground);
            choices.extend(Pick::one(space, hidden).into_iter().map(|way| {
                // Its row stands alone in the panel, so it says who holds the Cash.
                let which = way.words.map_or(String::new(), |words| match way.pick.holders[..] {
                    [] => format!(" with {words}"),
                    _ => format!(" {words}"),
                });
                let label = match which.is_empty() {
                    true => String::new(),
                    false => format!(" · Guerrilla{which}"),
                };
                self.offer(
                    &format!("{AMBUSH}{}", way.id),
                    format!("Ambush{label}"),
                    true,
                    ambush_rule(faction),
                    format!("Activate 1 Underground {name} Guerrilla{which} in {at} only. The Attack succeeds without a roll and {takes}, then {goods}"),
                )
            }));
            choices.extend(self.launder_offer());
            return choices;
        };
        let mut ambush = self
            .offer(AMBUSH, "Ambush", false, ambush_rule(faction), refusal)
            .refused_as(Refusal::Rules);
        let elsewhere =
            |space: &Space| !attack.attacked(&space.id) && underground(space, faction) > 0;
        if !self.operations.limited()
            && self.balance_after_transfers(faction) >= COST
            && self.attack_spaces(faction).any(elsewhere)
        {
            ambush = ambush.after_step("Ambush in another space");
        }
        choices.push(ambush);
        choices.extend(self.launder_offer());
        choices
    }

    /// The enemy pieces to take in the open space, and to take no more. One that the rules keep
    /// there is listed with the reason. The attacker chooses whether it takes one with Cash.
    fn attack_removal_choices(
        &self,
        attacker: Faction,
        space: &Space,
        result: &AttackResult,
    ) -> Vec<Choice> {
        let found = targets(space, attacker);
        let bound = bound_to(&found, result);
        let mut choices = vec![];
        for target in &found {
            let Group {
                faction,
                kind,
                state,
                ..
            } = *target.group;
            let id = format!("{REMOVE}{}:{}", faction.slug(), removal_group(kind, state));
            let piece = target_label(faction, kind, state);
            let (label, does) = if kind == Kind::Casino {
                (
                    format!("Close {piece}"),
                    "It stays in the space with its closed face up (R 1.4.5).",
                )
            } else {
                (
                    format!("Remove {piece}"),
                    "Return it to its Available Forces.",
                )
            };
            let behind = target.behind.as_ref();
            // What protects a piece is told before whose turn it is.
            let first = bound.filter(|first| *first != faction && behind.is_none());
            let first = first.map(|first| {
                let first = first.name();
                Said::words(format!("{first} has another piece there. Once the Attack has targeted {first}, it takes another faction's piece only when {first} has none left to take (R 1.4.1, 3.1; developer clarification, #795).")).gist(Gist::TargetedFirst)
            });
            let open = behind.is_none() && first.is_none();
            let said =
                first.unwrap_or_else(|| Said::words(behind.map_or(does, |behind| &behind.said)));
            // This success may still reach it, unless the last guard's own Base would come first.
            let base_first = |owner: Faction| {
                let mut others = found.iter().map(|target| target.group);
                owner != faction && others.any(|g| (g.faction, g.kind) == (owner, Kind::Base))
            };
            let reached = behind
                .filter(|behind| behind.guards < result.remaining && !base_first(behind.owner));
            for way in Pick::one(space, target.group.piece()) {
                let cash = way.pick.cash(space);
                let mut said = said.clone();
                if open {
                    let removal = self.attack_removal(attacker, space, result, way.pick);
                    if let Some(note) = removal.foretold(space) {
                        said = said.then(note);
                    }
                }
                let mut take = self
                    .offer(&format!("{id}{}", way.id), label.clone(), open, RULE, said)
                    .picking_in_brief(way.words.as_deref())
                    .refused_as(Refusal::Rules);
                if let Some(behind) = &reached {
                    take = take.after_step(format!("Remove {} there first", behind.names));
                }
                choices.push(take.for_enemy(target.group, cash));
            }
        }
        let (label, stops) = if result.removed.is_empty() {
            ("Remove nothing here", "take none")
        } else {
            ("Remove no more here", "stop at one")
        };
        let said = format!(
            "A successful Attack removes up to 2 pieces. That it may {stops} is local policy, #850."
        );
        choices.push(self.offer(REMOVE_NO_MORE, label, true, RULE, said));
        choices
    }

    /// What a first removal leaves for a second one: only a piece of the same faction, where others
    /// have pieces there too.
    pub(super) fn second_piece_note(&self) -> Option<String> {
        let attack = self.operations.attack()?;
        let open = attack.open_space()?;
        let result = open.result.as_ref().filter(|result| result.remaining > 0)?;
        let found = targets(self.space_named(&open.space), attack.faction);
        let first = bound_to(&found, result)?;
        let others = found.iter().any(|target| target.group.faction != first);
        let first = first.name();
        others.then(|| {
            format!("{first} has another piece there, so a second one would have to be {first}'s too (R 1.4.1, 3.1).")
        })
    }

    /// The Guerrilla that a 1 or an Ambush places, while none is Available: the faction may
    /// return one from the map first (R 1.4.1).
    fn captured_goods_choices(&self, faction: Faction, space: &Space) -> Vec<Choice> {
        let (name, at) = (faction.name(), &space.name);
        let available = total(&self.available, faction, Kind::Guerrilla) > 0;
        let rule = "R 1.4.1, 3.3.3";
        let place = self.offer(
            PLACE,
            format!("Place 1 Guerrilla in {at}"),
            available,
            rule,
            if available {
                format!("Place 1 Available {name} Guerrilla in {at}, Underground.")
            } else {
                format!("No {name} Guerrilla is Available. {name} may first return one of its own from the map.")
            },
        );
        if available {
            return vec![place];
        }
        vec![
            place.after_step(RETURN_ONE),
            self.offer(
                PLACE_NONE,
                "Place no Guerrilla",
                true,
                rule,
                format!("No {name} Guerrilla is Available, so none is placed."),
            ),
        ]
    }

    pub(super) fn apply_attack(&mut self, action: &str, revision: u64) -> Result<(), String> {
        match action {
            FINISH => {
                self.finish_operation();
                return Ok(());
            }
            REMOVE_NO_MORE => self.attack_result()?.remaining = 0,
            PLACE => return self.place_captured_goods(),
            PLACE_NONE => {
                self.attack_result()?.captured_goods = CapturedGoods::NoneAvailable;
                return Ok(());
            }
            _ if let Some(method) = Method::parse(action) => {
                self.resolve_attack(method, revision)?
            }
            _ if let Some(target) = action.strip_prefix(REMOVE) => self.take_target(target)?,
            _ => {
                let id = action.strip_prefix(PREFIX).ok_or("Unknown choice.")?;
                let paid = if self.operations.free() { 0 } else { COST };
                self.operations.pay(paid, &mut self.resources);
                let attack = self.operations.attack_mut().ok_or(NOT_OPEN)?;
                attack.spaces.push(AttackedSpace {
                    space: id.to_owned(),
                    paid,
                    result: None,
                });
                return Ok(());
            }
        }
        self.settle_attacked_space()
    }

    /// The result in the open space.
    fn attack_result(&mut self) -> Result<&mut AttackResult, String> {
        let attack = self.operations.attack_mut();
        let open = attack.and_then(Attack::open_space_mut);
        Ok(open.and_then(|open| open.result.as_mut()).ok_or(NOT_OPEN)?)
    }

    /// The attacker and the space of the open Attack.
    fn attacking(&self) -> Result<(Faction, String), String> {
        let attack = self.operations.attack().ok_or(NOT_OPEN)?;
        let open = attack.open_space().ok_or(NOT_OPEN)?;
        Ok((attack.faction, open.space.clone()))
    }

    fn attacked_space_mut(&mut self, id: &str) -> Result<&mut Space, String> {
        let space = self.spaces.iter_mut().find(|space| space.id == id);
        Ok(space.ok_or("Unknown Attack space.")?)
    }

    fn resolve_attack(&mut self, method: Method, revision: u64) -> Result<(), String> {
        let (faction, id) = self.attacking()?;
        let face = matches!(method, Method::Roll).then(|| {
            let mut random = SeededRandom::new(self.random);
            let die = (random.index(6) + 1) as u8;
            self.random = random.state();
            die
        });
        let space = self.attacked_space_mut(&id)?;
        let strength = total(&space.pieces, faction, Kind::Guerrilla);
        // Attack Activates every Guerrilla there (R 3.3.3) and Ambush one (R 4.3.2).
        let hidden = (faction, Kind::Guerrilla, State::Underground);
        let turned = match method {
            Method::Roll => Pick::all(space, hidden),
            Method::Ambush { holder } => {
                Pick::named(space, hidden, holder).ok_or("Unknown choice.")?
            }
        };
        space.turn(&turned, State::Active)?;
        let activated = turned.count;
        let success = face.is_none_or(|die| die <= strength);
        let attack = self.operations.attack_mut().ok_or(NOT_OPEN)?;
        attack.open_space_mut().ok_or(NOT_OPEN)?.result = Some(AttackResult {
            face,
            strength,
            revision,
            activated,
            removed: vec![],
            cash: vec![],
            remaining: if success { HITS } else { 0 },
            captured_goods: if face.is_none_or(|die| die == 1) {
                CapturedGoods::Owed
            } else {
                CapturedGoods::NotEarned
            },
        });
        Ok(())
    }

    /// What taking `pick` from `space` does with its Cash. A Guerrilla that a 1 or an Ambush still
    /// places there may hold it too (R 3.3.3).
    fn attack_removal(
        &self,
        attacker: Faction,
        space: &Space,
        result: &AttackResult,
        pick: Pick,
    ) -> CashRemoval {
        let action = match result.face {
            Some(_) => CashQuestionAction::Attack,
            None => CashQuestionAction::Ambush,
        };
        let places = result.captured_goods == CapturedGoods::Owed
            && total(&self.available, attacker, Kind::Guerrilla) > 0;
        let placed = (attacker, Kind::Guerrilla, State::Underground);
        CashRemoval::new(space, action, Some(attacker), &[pick])
            .with_arriving(places.then_some(placed))
    }

    fn take_target(&mut self, target: &str) -> Result<(), String> {
        const UNKNOWN: &str = "Unknown Attack target.";
        let (attacker, id) = self.attacking()?;
        let (target, holder) = cash::split_holder(target);
        let (faction, piece) = target.split_once(':').ok_or(UNKNOWN)?;
        let faction = Faction::ALL.into_iter().find(|f| f.slug() == faction);
        let faction = faction.ok_or(UNKNOWN)?;
        let (kind, state) = removal_piece(piece).ok_or(UNKNOWN)?;
        if kind == Kind::Casino {
            let space = self.attacked_space_mut(&id)?;
            space.close_casinos(1).map_err(|_| UNKNOWN)?;
            return self.count_attack_removal((faction, kind, state));
        }
        let result = self.attack_result()?.clone();
        let space = self.space_named(&id);
        let pick = Pick::named(space, (faction, kind, state), holder).ok_or(UNKNOWN)?;
        let removal = self.attack_removal(attacker, space, &result, pick);
        self.remove_pieces(removal)
    }

    /// Records a piece that has left with its Cash settled. A Guerrilla that a 1 or an Ambush
    /// still owes is placed with it where the attacker takes Cash, since it may hold it (R 3.3.3).
    pub(super) fn finish_attack_removal(
        &mut self,
        removal: &CashRemoval,
        cash: Vec<CashDisposition>,
    ) -> Result<(), String> {
        let taken = cash.iter().any(|went| went.taking.is_some());
        self.attack_result()?.cash.extend(cash);
        if taken && removal.arriving.is_some() {
            self.place_captured_goods()?;
        }
        self.count_attack_removal(removal.picks[0].piece())?;
        self.settle_attacked_space()
    }

    fn count_attack_removal(&mut self, (faction, kind, state): cash::Piece) -> Result<(), String> {
        let result = self.attack_result()?;
        result.remaining -= 1;
        rally::adjust(&mut result.removed, faction, kind, state, 1)
    }

    /// Goes on as far as the last step leaves nothing to choose in the open space: the removals
    /// end where no enemy piece is left to take, and a 1 or an Ambush then places its Guerrilla
    /// if one is Available.
    fn settle_attacked_space(&mut self) -> Result<(), String> {
        let attack = self.operations.attack().ok_or(NOT_OPEN)?;
        let Some(open) = attack.open_space() else {
            return Ok(());
        };
        let faction = attack.faction;
        let nothing_left = targets(self.space_named(&open.space), faction).is_empty();
        let result = self.attack_result()?;
        if nothing_left {
            result.remaining = 0;
        }
        let owed = result.remaining == 0 && result.captured_goods == CapturedGoods::Owed;
        if owed && total(&self.available, faction, Kind::Guerrilla) > 0 {
            self.place_captured_goods()?;
        }
        Ok(())
    }

    fn place_captured_goods(&mut self) -> Result<(), String> {
        let (faction, id) = self.attacking()?;
        let mut supplies = self.available.iter_mut();
        let supply = supplies.find(|g| g.faction == faction && g.kind == Kind::Guerrilla);
        let supply = supply.filter(|supply| supply.count > 0);
        supply.ok_or("No Guerrilla is Available.")?.count -= 1;
        let pieces = &mut self.attacked_space_mut(&id)?.pieces;
        rally::adjust(pieces, faction, Kind::Guerrilla, State::Underground, 1)?;
        self.attack_result()?.captured_goods = CapturedGoods::Placed;
        Ok(())
    }

    /// Whether the open Attack has paid for no space yet, which one with an effect owes
    /// (local policy, #543).
    pub(super) fn attack_owes_space(&self) -> bool {
        let attack = self.operations.attack();
        attack.is_some_and(|attack| attack.spaces.is_empty())
    }

    /// The space whose Guerrilla the Ambush `action` turns, and its attacker.
    pub(super) fn ambushed_space(&self, action: &str) -> Option<(Faction, &str)> {
        let attack = self.operations.attack().filter(|_| is_ambush(action))?;
        Some((attack.faction, attack.open_space()?.space.as_str()))
    }
}

/// How the attacker resolves the open space.
enum Method {
    Roll,
    /// By the `holder`-th of its Underground Guerrillas that hold Cash, or by one without, where the
    /// id names none ([`cash::Way::id`]).
    Ambush {
        holder: Option<u8>,
    },
}

impl Method {
    fn parse(action: &str) -> Option<Self> {
        match cash::split_holder(action) {
            (ROLL, None) => Some(Self::Roll),
            (AMBUSH, holder) => Some(Self::Ambush { holder }),
            _ => None,
        }
    }
}

/// Whether `action` is Ambush in the open space, by any of the Guerrillas there.
pub(crate) fn is_ambush(action: &str) -> bool {
    matches!(Method::parse(action), Some(Method::Ambush { .. }))
}

const NOT_OPEN: &str = "No Attack space is open.";

/// The rule of `faction`'s Ambush.
fn ambush_rule(faction: Faction) -> &'static str {
    match faction {
        Faction::M26 => "R 4.1, 4.3.2",
        _ => "R 4.1, 4.3.2, 4.4.2",
    }
}

/// The faction that a second piece must come from: the one that the success has targeted, while it
/// has a piece left that can be taken. "Once targeted, a Faction's pieces are affected to the
/// maximum extent possible" (R 3.1, 1.4.1), and a different faction's follows only where the first
/// has no other (developer clarification, #795).
fn bound_to(found: &[Target], result: &AttackResult) -> Option<Faction> {
    let targeted = result.removed.last()?.faction;
    let left = |target: &Target| target.behind.is_none() && target.group.faction == targeted;
    found.iter().any(left).then_some(targeted)
}
