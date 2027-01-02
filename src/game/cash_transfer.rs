//! Cash transfers (#560, #801). A Cash owner moves any number of a holder's markers to
//! another Guerrilla or cube in the same space, of any faction, whose faction then owns it
//! (R 1.5.1, 4.5.2). It is each owner's own choice, whichever faction decides, at every
//! decision until the card settles (local policy, “Voluntary Cash transfers”).
//!
//! `cash-transfer:<space>:<holder>:to:<receiver>[:amount:<n>]` names both pieces as
//! `profit:place` names a receiving piece, omitting `:amount:<n>` when moving all Cash on
//! the holder. The receiver's ordinal among its group's holders is counted with the giving
//! piece set aside.
use super::cash::{
    CashDestination, CashMoved, CashPlacement, Pick, cash_holders, cash_words, held_piece,
    holder_kind, holding,
};
use super::*;

const PREFIX: &str = "cash-transfer:";
const TO: &str = ":to:";
const AMOUNT: &str = ":amount:";
const RULE: &str = "R 1.5.1, 4.5.2";
const NOT_THERE: &str =
    "That Cash, or another Guerrilla or cube as named to receive it, is not there (R 4.5.2).";
const UNCHANGED: &str = "The receiving piece is like the one that holds the Cash, so the transfer would change nothing (R 4.5.2).";
const REPEATS: &str = "Another transfer offered here leaves the same position: pieces of one kind and face are alike (R 4.5.2).";
const CLOSED: &str =
    "This build plays Cash transfers until the card settles (local policy; R 4.5.2).";

/// Whether `action` transfers Cash, or names a holder whose Cash cannot be transferred.
pub(super) fn is_transfer(action: &str) -> bool {
    action.starts_with(PREFIX)
}

/// The voluntary Cash transfer facts attached to a [`Choice`] (#918): the panel reads the giver,
/// holdings, receiver and refusal reason directly from it rather than repeating the holder search
/// or parsing action IDs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CashTransferOffer {
    /// The piece holding the Cash.
    pub from: CashPlacement,
    /// The display name of the holder's space (e.g. "Havana").
    pub space_name: String,
    /// How many Cash markers the giver holds in total (`1..=4`).
    pub held: u8,
    /// How many pieces alike the giver in its space hold the same amount of Cash.
    pub like: usize,
    /// Opaque handle identifying this holder for panel controls and development-seat component
    /// IDs (`cash-transfer:<space>:<holder>`).
    pub holder_id: String,
    /// Whether this choice offers a transfer or explains why nobody in the space can receive it.
    pub outcome: CashTransferOutcome,
}

/// What a voluntary Cash transfer choice offers for its holder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CashTransferOutcome {
    /// A supported transfer of `amount` markers to `to`, which already holds `holds` Cash.
    Move {
        to: CashPlacement,
        holds: u8,
        amount: u8,
    },
    /// Refused: no other Guerrilla or cube is in the space.
    NoOtherPiece,
    /// Refused: only pieces alike the holder are in the space, so no transfer changes it.
    OnlyAlike,
}

impl CashTransferOffer {
    /// The [`CashTransfer`] this offer executes when supported, or `None` for a refused holder.
    pub fn transfer(&self) -> Option<CashTransfer> {
        let CashTransferOutcome::Move { to, amount, .. } = &self.outcome else {
            return None;
        };
        Some(CashTransfer {
            from: self.from.clone(),
            to: to.clone(),
            cash: *amount,
        })
    }

    /// The receiving piece in words ("Government Police", "Government Police · holding 2 Cash"),
    /// or `None` for a refused holder.
    pub fn receiver_label(&self) -> Option<String> {
        let CashTransferOutcome::Move { to, holds, .. } = &self.outcome else {
            return None;
        };
        Some(receiver_label(to, *holds))
    }

    /// The commit button's words for a supported transfer ("Transfer 2 Cash to Directorio
    /// Guerrilla"), or `None` for a refused holder.
    pub fn commit_words(&self) -> Option<String> {
        Some(self.transfer()?.commit_words())
    }

    /// The table's notice for a supported transfer once committed, or `None` for a refused holder.
    pub fn notice(&self) -> Option<String> {
        let transfer = self.transfer()?;
        Some(format!("{}. Saved.", transfer.sentence(&self.space_name)))
    }
}

/// One Cash transfer: the piece that held the Cash and the piece that receives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashTransfer {
    pub from: CashPlacement,
    pub to: CashPlacement,
    pub cash: u8,
}

impl CashTransfer {
    /// The transfer as the preview, the seats and the reports state it: "Havana: 1 Cash
    /// goes from Government's Police to Directorio's Guerrilla (Underground), Directorio
    /// owns it", or "…, Government still owns it".
    pub fn sentence(&self, space: &str) -> String {
        format!(
            "{space}: {} goes from {} to {}, {}",
            cash_words(self.cash),
            piece(&self.from),
            piece(&self.to),
            self.ownership()
        )
    }

    /// The transfer as an ON COMMIT item: who holds the Cash and who receives it, whose
    /// faction then owns it.
    pub(crate) fn item(&self, space: &str) -> ResultItem {
        let held = [Shown::holder(&self.from), Shown::cash(self.cash)];
        ResultItem::new(self.sentence(space))
            .drawn(PieceLine::new(space, held).into_pieces([Shown::holder(&self.to)]))
    }

    /// The transfer as its commit states it, beside the lines that draw both pieces:
    /// "Transfer 2 Cash to Directorio Guerrilla".
    pub fn commit_words(&self) -> String {
        format!(
            "Transfer {} to {} {}",
            cash_words(self.cash),
            self.to.faction.name(),
            holder_kind(self.to.kind)
        )
    }

    /// Who owns the Cash afterwards (R 4.5.2).
    pub fn ownership(&self) -> String {
        let owner = self.to.faction.name();
        if self.from.faction == self.to.faction {
            format!("{owner} still owns it")
        } else {
            format!("{owner} owns it")
        }
    }
}

/// A piece by its faction, kind and face: "Directorio's Guerrilla (Underground)".
fn piece(at: &CashPlacement) -> String {
    format!(
        "{}'s {}{}",
        at.faction.name(),
        holder_kind(at.kind),
        at.face_parenthetical()
    )
}

/// One offered transfer from a holder: which piece receives the Cash and how many markers move.
struct Move {
    to: Receiver,
    amount: u8,
}

/// A holder in `space`, and the transfers its Cash may make.
struct Held {
    at: CashPlacement,
    cash: u8,
    moves: Vec<Move>,
    /// Transfers whose result repeats an earlier offered one.
    repeats: Vec<(CashPlacement, u8)>,
    /// Transfers that would leave the space unchanged (pieces like the holder).
    unchanged: Vec<(CashPlacement, u8)>,
}

impl Held {
    /// Whether any transfer left the space unchanged (only pieces like the holder beside it).
    fn alike(&self) -> bool {
        !self.unchanged.is_empty()
    }

    /// The action that transfers `amount` of this holder's Cash to `to` (omitting `:amount:`
    /// when moving all of it), or without a receiver the action that says why no piece can
    /// receive it.
    fn action(&self, to: Option<(&CashPlacement, u8)>) -> String {
        let from = format!("{PREFIX}{}:{}", self.at.space, self.at.slug());
        match to {
            Some((to, amount)) if amount < self.cash => {
                format!("{from}{TO}{}{AMOUNT}{amount}", to.slug())
            }
            Some((to, _)) => format!("{from}{TO}{}", to.slug()),
            None => from,
        }
    }
}

/// A piece that may receive a holder's Cash, with the Cash it holds already.
struct Receiver {
    at: CashPlacement,
    holds: u8,
}

/// "Government Police", or "Government Police · holding 2 Cash": pieces of a group are
/// alike but for their Cash, so the amount says which one is meant.
fn receiver_label(to: &CashPlacement, holds: u8) -> String {
    holding(held_piece(to.piece()), holds)
}

impl Receiver {
    fn label(&self) -> String {
        receiver_label(&self.at, self.holds)
    }
}

/// Every Cash holder in `space` with the transfers its Cash may make: any number of its
/// markers (1..=held) to any other Guerrilla or cube there (R 4.5.2). There are none in the space
/// that an open Cash question is about (#804). Transfers that leave the space unchanged, or that
/// leave the same position as one before them (#824), are withheld.
fn held(space: &Space, paused_space: Option<&str>) -> Vec<Held> {
    if paused_space == Some(space.id.as_str()) {
        return vec![];
    }
    let before = canonical_holders(space);
    let mut left: Vec<Vec<CashHolder>> = vec![];
    cash_holders(space)
        .into_iter()
        .filter_map(|at| {
            let total = space.held_by(&at);
            let holder = at.holder?;
            let beside = space.without(&Pick::holder(at.piece(), holder))?;
            let mut moves = vec![];
            let mut repeats = vec![];
            let mut unchanged = vec![];
            for to in cash_holders(&beside) {
                let holds = beside.held_by(&to);
                for amount in 1..=total {
                    let after = holders_after(space, &at, &to, amount);
                    if after == before {
                        unchanged.push((to.clone(), amount));
                    } else if left.contains(&after) {
                        repeats.push((to.clone(), amount));
                    } else {
                        left.push(after);
                        moves.push(Move {
                            to: Receiver {
                                at: to.clone(),
                                holds,
                            },
                            amount,
                        });
                    }
                }
            }
            Some(Held {
                cash: total,
                at,
                moves,
                repeats,
                unchanged,
            })
        })
        .collect()
}

/// Each way for 1 marker of `target`'s Cash in `space` to go to a 26July Guerrilla there, for
/// Kidnap's Cash Ransom (R 4.3.3), without those that leave the same position.
pub(super) fn ransoms(space: &Space, target: Faction) -> Vec<CashTransfer> {
    let takes = |to: &CashPlacement| (to.faction, to.kind) == (Faction::M26, Kind::Guerrilla);
    let holders = held(space, None).into_iter();
    holders
        .filter(|held| held.at.faction == target)
        .flat_map(|held| {
            let one = held.moves.into_iter().filter(|way| way.amount == 1);
            one.filter(|way| takes(&way.to.at))
                .map(move |way| CashTransfer {
                    from: held.at.clone(),
                    to: way.to.at,
                    cash: 1,
                })
        })
        .collect()
}

fn canonical_holders(space: &Space) -> Vec<CashHolder> {
    let mut cash = space.cash.clone();
    cash.sort_by_key(|held| {
        let (faction, kind, state) = held.piece();
        (faction.index(), kind as u8, state as u8, held.cash)
    });
    cash
}

/// The holders in `space` once `amount` Cash of `at` has gone to `to`. Holders of one group are
/// alike but for their Cash, so they stand in an order that does not tell which was which.
fn holders_after(
    space: &Space,
    at: &CashPlacement,
    to: &CashPlacement,
    amount: u8,
) -> Vec<CashHolder> {
    let mut after = space.clone();
    after.transfer_cash(at, to, amount);
    canonical_holders(&after)
}

/// Parses `cash-transfer:<space>:<holder>:to:<receiver>[:amount:<n>]`.
fn parse_action(action: &str) -> Option<(&str, CashPlacement, CashPlacement, Option<u8>)> {
    let (from, rest) = action.strip_prefix(PREFIX)?.split_once(TO)?;
    let (to_slug, explicit_amount) = match rest.split_once(AMOUNT) {
        Some((to_slug, amt)) => (to_slug, Some(amt.parse::<u8>().ok().filter(|n| *n > 0)?)),
        None => (rest, None),
    };
    let (id, from_slug) = from.split_once(':')?;
    let from = CashPlacement::from_slug(id, from_slug)?;
    let to = CashPlacement::from_slug(id, to_slug)?;
    Some((id, from, to, explicit_amount))
}

/// Resolves an optional explicit `:amount:<n>` against a holder's `total` Cash.
fn resolve_amount(total: u8, explicit: Option<u8>) -> Option<u8> {
    match explicit {
        Some(n) if n < total => Some(n),
        Some(_) => None,
        None => Some(total),
    }
}

/// The holder in `spaces` that `action` names, the receiving piece, and the Cash amount.
fn pieces_named(
    spaces: &[Space],
    action: &str,
    paused_space: Option<&str>,
) -> Option<(Held, CashPlacement, u8)> {
    let (id, from, to, explicit_amount) = parse_action(action)?;
    let space = spaces.iter().find(|s| s.id == id)?;
    let held = held(space, paused_space)
        .into_iter()
        .find(|held| held.at == from)?;
    let amount = resolve_amount(held.cash, explicit_amount)?;
    Some((held, to, amount))
}

/// The transfer that `action` names in `spaces`, or why the pieces there cannot make it.
fn named(
    spaces: &[Space],
    action: &str,
    paused_space: Option<&str>,
) -> Result<CashTransfer, &'static str> {
    let (held, to, amount) = pieces_named(spaces, action, paused_space).ok_or(NOT_THERE)?;
    if held
        .moves
        .iter()
        .any(|m| m.to.at == to && m.amount == amount)
    {
        Ok(CashTransfer {
            from: held.at,
            to,
            cash: amount,
        })
    } else if held.repeats.contains(&(to.clone(), amount)) {
        Err(REPEATS)
    } else if held.unchanged.contains(&(to, amount)) {
        Err(UNCHANGED)
    } else {
        Err(NOT_THERE)
    }
}

/// The Cash transfer that `action` made from the position `before` it, or `None` for any
/// other decision.
pub(crate) fn transferred_cash(before: &[Space], action: &str) -> Option<CashTransfer> {
    let (id, from, to, explicit_amount) = parse_action(action)?;
    let space = before.iter().find(|s| s.id == id)?;
    let total = space.held_by(&from);
    if total == 0 {
        return None;
    }
    let amount = resolve_amount(total, explicit_amount)?;
    // Verify `to` exists in `beside`: reports replay accepted decisions that
    // already passed `named`.
    let beside = space.without(&Pick::holder(from.piece(), from.holder?))?;
    cash_holders(&beside).contains(&to).then_some(CashTransfer {
        from,
        to,
        cash: amount,
    })
}

impl Game {
    /// Whether Cash owners may transfer their Cash now: on any card until it settles.
    pub(super) fn cash_transfers_open(&self) -> bool {
        !self.card_settled()
    }

    /// The space whose Cash an open question is about, or whose Cash pays for a Launder that has
    /// had no effect yet. No transfer is made there until then (local policy, #804, #806).
    pub(super) fn paused_by_cash(&self) -> Option<&str> {
        let asked = self.cash_removal.as_ref();
        asked
            .map(|removal| removal.space.as_str())
            .or_else(|| self.laundering_in())
    }

    /// Each Cash owner's transfers, whichever faction decides now: one choice for each
    /// position that they can leave, or a refused one for a holder with no other Guerrilla
    /// or cube in its space, or only pieces like it. A holder whose every transfer repeats
    /// another's has none.
    pub(super) fn cash_transfer_choices(&self) -> Vec<Choice> {
        if !self.cash_transfers_open() {
            return vec![];
        }
        let mut choices = vec![];
        let effect = "It costs nothing, moves no piece and leaves the open decision as it is.";
        let paused = self.paused_by_cash();
        for space in &self.spaces {
            for held in held(space, paused) {
                let cash = held.cash;
                let giver = held_piece(held.at.piece());
                let holder_id = held.action(None);
                let like = space
                    .cash
                    .iter()
                    .filter(|other| other.piece() == held.at.piece() && other.cash == cash)
                    .count();
                let mut offer = |to: Option<(&CashPlacement, u8)>,
                                 label: String,
                                 said: Said,
                                 outcome: CashTransferOutcome| {
                    let mut choice = self
                        .offer(&held.action(to), label, to.is_some(), RULE, said)
                        .refused_as(Refusal::Rules);
                    choice.owner = held.at.faction;
                    choice.cash_transfer = Some(CashTransferOffer {
                        from: held.at.clone(),
                        space_name: space.name.clone(),
                        held: cash,
                        like,
                        holder_id: holder_id.clone(),
                        outcome,
                    });
                    choices.push(choice);
                };
                if held.moves.is_empty() && held.repeats.is_empty() {
                    let label = format!(
                        "Transfer {} in {} from {giver}",
                        cash_words(cash),
                        space.name
                    );
                    let (why, outcome) = if held.alike() {
                        (
                            format!(
                                "Only pieces like the one that holds the Cash are in {}, so a transfer would change nothing.",
                                space.name
                            ),
                            CashTransferOutcome::OnlyAlike,
                        )
                    } else {
                        (
                            format!(
                                "No other Guerrilla or cube is in {} to receive the Cash of {}.",
                                space.name,
                                piece(&held.at)
                            ),
                            CashTransferOutcome::NoOtherPiece,
                        )
                    };
                    offer(None, label, Said::words(why).cites(), outcome);
                    continue;
                }
                for m in &held.moves {
                    let transfer = CashTransfer {
                        from: held.at.clone(),
                        to: m.to.at.clone(),
                        cash: m.amount,
                    };
                    let moved_words = if m.amount < cash {
                        format!("{} of {}", m.amount, cash_words(cash))
                    } else {
                        cash_words(m.amount)
                    };
                    let label = format!(
                        "Transfer {moved_words} in {} from {giver} to {}",
                        space.name,
                        m.to.label()
                    );
                    let mut said =
                        Said::words(format!("{}.", transfer.sentence(&space.name))).cites();
                    if m.amount < cash {
                        said = said.then(format!(
                            "{} stays with {}.",
                            cash_words(cash - m.amount),
                            piece(&held.at)
                        ));
                    }
                    offer(
                        Some((&m.to.at, m.amount)),
                        label,
                        said.then(effect),
                        CashTransferOutcome::Move {
                            to: m.to.at.clone(),
                            holds: m.to.holds,
                            amount: m.amount,
                        },
                    );
                }
            }
        }
        choices
    }

    /// What a commit does with owned Cash, one effect per item.
    pub(super) fn cash_transfer_items(&self, action: &str) -> Vec<ResultItem> {
        let Some(transfer) = transferred_cash(&self.spaces, action) else {
            return vec![];
        };
        let space = &self.space_named(&transfer.from.space).name;
        vec![transfer.item(space)]
    }

    /// Why a Cash transfer is not offered.
    pub(super) fn cash_transfer_refusal(&self, action: &str) -> Option<String> {
        if !is_transfer(action) {
            return None;
        }
        if !self.cash_transfers_open() {
            return Some(CLOSED.into());
        }
        if let Some((id, ..)) = parse_action(action)
            && let Some(removal) = &self.cash_removal
            && removal.space == id
        {
            return Some(format!(
                "{} asks where the Cash in {} goes; that answer comes first ({}; local policy, #804).",
                removal.action.name(),
                self.space_named(id).name,
                removal.action.rule()
            ));
        }
        let paused = self.paused_by_cash();
        named(&self.spaces, action, paused).err().map(str::to_owned)
    }

    /// Moves the Cash the checked transfer `action` names. Nothing else changes.
    pub(super) fn apply_cash_transfer(&mut self, action: &str) -> Result<(), String> {
        let paused = self.paused_by_cash().map(str::to_owned);
        let transfer = named(&self.spaces, action, paused.as_deref())?;
        self.move_cash(transfer);
        Ok(())
    }

    /// Moves the Cash of `transfer`, a checked one, and keeps the open selections with it.
    pub(super) fn move_cash(&mut self, transfer: CashTransfer) {
        let space = self
            .spaces
            .iter_mut()
            .find(|s| s.id == transfer.from.space)
            .expect("the named holder's space");
        let remained = space.transfer_cash(&transfer.from, &transfer.to, transfer.cash);
        self.follow_cash(&CashMoved {
            from: transfer.from,
            cash: transfer.cash,
            remained,
            left: false,
            to: CashDestination::Holder(transfer.to),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestPiece = (Faction, Kind, State);
    type TestSpace<'a> = (&'a str, &'a [TestPiece], &'a [(TestPiece, u8)]);

    fn board_game(spaces: &[TestSpace<'_>]) -> Game {
        let mut start = Start {
            current_card: 7,
            draw_deck: vec![45],
            resources: [40; 4],
            ..Start::standard(1)
        };
        for space in &mut start.spaces {
            let Some((_, pieces, held)) = spaces.iter().find(|(id, ..)| *id == space.id) else {
                space.pieces.retain(|g| {
                    g.piece() != (Faction::Syndicate, Kind::Guerrilla, State::Underground)
                });
                space.pieces.iter_mut().for_each(|g| g.count = 1);
                continue;
            };
            space
                .pieces
                .retain(|g| matches!(g.kind, Kind::Base | Kind::Casino));
            for &(faction, kind, state) in *pieces {
                if let Some(group) = space
                    .pieces
                    .iter_mut()
                    .find(|g| g.piece() == (faction, kind, state))
                {
                    group.count += 1;
                } else {
                    space.pieces.push(Group {
                        faction,
                        kind,
                        state,
                        count: 1,
                    });
                }
            }
            for &((faction, kind, state), cash) in *held {
                space.cash.push(CashHolder {
                    faction,
                    kind,
                    state,
                    cash,
                });
            }
        }
        start.game().unwrap()
    }

    #[test]
    fn cash_transfer_choices_carry_structured_facts_without_changing_serialized_json() {
        let p = (Faction::Government, Kind::Police, State::Ordinary);
        let t = (Faction::Government, Kind::Troops, State::Ordinary);
        let s = (Faction::Syndicate, Kind::Guerrilla, State::Underground);
        // 1. Two Police holding 3 and 1: only amounts 1 and 3 are offered to the same receiver.
        let view = board_game(&[("havana", &[p, p], &[(p, 3), (p, 1)])]).observe();

        // Non-transfer choices carry no Cash transfer payload.
        let pass = view
            .choices
            .iter()
            .find(|c| c.action() == "government:pass")
            .unwrap();
        assert_eq!(pass.cash_transfer, None);

        let havana_moves: Vec<&CashTransferOffer> = view
            .choices
            .iter()
            .filter_map(|c| c.cash_transfer.as_ref())
            .filter(|o| o.from.space == "havana")
            .collect();
        assert_eq!(havana_moves.len(), 2);
        let expected_from = CashPlacement {
            space: "havana".into(),
            faction: Faction::Government,
            kind: Kind::Police,
            state: State::Ordinary,
            holder: Some(1),
        };
        let expected_to = CashPlacement {
            space: "havana".into(),
            faction: Faction::Government,
            kind: Kind::Police,
            state: State::Ordinary,
            holder: Some(1),
        };
        assert_eq!(
            havana_moves[0],
            &CashTransferOffer {
                from: expected_from.clone(),
                space_name: "Havana".into(),
                held: 3,
                like: 1,
                holder_id: "cash-transfer:havana:government:police:1".into(),
                outcome: CashTransferOutcome::Move {
                    to: expected_to.clone(),
                    holds: 1,
                    amount: 1,
                },
            }
        );
        assert_eq!(
            havana_moves[1],
            &CashTransferOffer {
                from: expected_from,
                space_name: "Havana".into(),
                held: 3,
                like: 1,
                holder_id: "cash-transfer:havana:government:police:1".into(),
                outcome: CashTransferOutcome::Move {
                    to: expected_to,
                    holds: 1,
                    amount: 3,
                },
            }
        );
        assert_eq!(
            havana_moves[0].receiver_label().as_deref(),
            Some("Government Police · holding 1 Cash")
        );
        assert_eq!(
            havana_moves[0].commit_words().as_deref(),
            Some("Transfer 1 Cash to Government Police")
        );
        assert_eq!(
            havana_moves[0].notice().as_deref(),
            Some(
                "Havana: 1 Cash goes from Government's Police to Government's Police, Government still owns it. Saved."
            )
        );

        // Serialized Observation JSON must omit internal cash_transfer metadata.
        let json = serde_json::to_value(&view).unwrap();
        for choice in json["choices"].as_array().unwrap() {
            assert!(
                choice.get("cash_transfer").is_none(),
                "unexpected serialized cash_transfer on {choice}"
            );
        }

        // 2. Refused holders: NoOtherPiece vs OnlyAlike.
        let refused_view = board_game(&[
            ("santiago", &[t], &[(t, 1)]),
            ("camaguey-city", &[s, s], &[(s, 1)]),
        ])
        .observe();
        let santiago = refused_view
            .choices
            .iter()
            .filter_map(|c| c.cash_transfer.as_ref())
            .find(|o| o.from.space == "santiago")
            .unwrap();
        assert_eq!(santiago.outcome, CashTransferOutcome::NoOtherPiece);
        assert_eq!(santiago.commit_words(), None);
        assert_eq!(santiago.notice(), None);

        let camaguey = refused_view
            .choices
            .iter()
            .filter_map(|c| c.cash_transfer.as_ref())
            .find(|o| o.from.space == "camaguey-city")
            .unwrap();
        assert_eq!(camaguey.outcome, CashTransferOutcome::OnlyAlike);
        assert_eq!(camaguey.like, 1);

        // 3. Duplicate alike holders report `like == 2` and emit no choices for the 2nd holder.
        let alike_view = board_game(&[("havana", &[p, p, t], &[(p, 1), (p, 1)])]).observe();
        let alike_offers: Vec<&CashTransferOffer> = alike_view
            .choices
            .iter()
            .filter_map(|c| c.cash_transfer.as_ref())
            .collect();
        assert!(!alike_offers.is_empty());
        assert!(
            alike_offers
                .iter()
                .all(|o| o.from.holder == Some(1) && o.like == 2)
        );
    }
}
