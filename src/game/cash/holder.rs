//! Who holds Cash, and which holder is meant (R 4.5.2). Pieces of one faction, kind and face in a
//! space are alike but for the Cash they hold, so a holder is told apart by its order among its
//! group's holders in the space, from 1. Choice ids and players' words count it the same way, but
//! for the choices that name a holder by the Cash it holds (GLOSSARY.md, Cash holder).
use crate::game::pile_facts::ordinal;
use crate::game::*;

/// What pieces that are alike share: faction, kind and face.
pub(crate) type Piece = (Faction, Kind, State);

/// One piece chosen to receive a Cash marker: a Guerrilla or cube of the space's group
/// of this faction, kind and face, either one holding no Cash or that group's
/// `holder`-th piece already holding some (R 4.5.2: a piece may hold several).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashPlacement {
    pub space: String,
    pub faction: Faction,
    pub kind: Kind,
    pub state: State,
    /// Which of the group's holders receives it, from 1; `None` for a piece holding none.
    pub holder: Option<u8>,
}

impl CashPlacement {
    /// The receiving piece as choice ids name it: `<faction>:<group>`, with `:<n>` for
    /// the group's n-th holder (`syndicate:underground`, `government:troops:1`).
    pub(in crate::game) fn slug(&self) -> String {
        let mut slug = format!(
            "{}:{}",
            self.faction.slug(),
            removal_group(self.kind, self.state)
        );
        if let Some(n) = self.holder {
            slug.push_str(&format!(":{n}"));
        }
        slug
    }

    /// The piece in `space` that `slug` names, as [`Self::slug`] writes it.
    pub(in crate::game) fn from_slug(space: &str, slug: &str) -> Option<Self> {
        let mut parts = slug.split(':');
        let word = parts.next()?;
        let faction = Faction::ALL.into_iter().find(|f| f.slug() == word)?;
        let (kind, state) = removal_piece(parts.next()?)
            .filter(|(kind, _)| matches!(kind, Kind::Troops | Kind::Police | Kind::Guerrilla))?;
        let holder = match parts.next() {
            None => None,
            Some(n) => Some(n.parse().ok().filter(|n| *n > 0)?),
        };
        parts.next().is_none().then(|| Self {
            space: space.to_owned(),
            faction,
            kind,
            state,
            holder,
        })
    }

    /// The receiving piece's faction (the Cash's owner), kind and face.
    pub fn piece(&self) -> (Faction, Kind, State) {
        (self.faction, self.kind, self.state)
    }

    /// The piece, as a holder row names it: "Syndicate Guerrilla · Underground", or,
    /// for a piece already holding Cash, "… · holding Cash" and from the group's 2nd
    /// such piece "… · 2nd holding Cash".
    pub fn row_label(&self) -> String {
        let held = self
            .holder
            .map_or(String::new(), |n| format!(" · {}holding Cash", nth(n)));
        held_piece(self.piece()) + &held
    }

    /// Single-line row label for compact panel rows and commit buttons (such as
    /// Government Train's Base-exchange Cash transfer), preserving Guerrilla face
    /// (`Active` / `Underground`) and `GLOSSARY.md`'s plain-first, ordinal-later Cash
    /// holder naming (#550 retrospective).
    pub fn compact_row_label(&self) -> String {
        let kind = match self.kind {
            Kind::Troops => "Troop",
            Kind::Police => "Police",
            Kind::Guerrilla => "Guerrilla",
            Kind::Base => "Base",
            Kind::Casino => "Casino",
        };
        let face = match (self.kind, self.state) {
            (Kind::Guerrilla, State::Active) => " · Active",
            (Kind::Guerrilla, _) => " · Underground",
            _ => "",
        };
        let held = match self.holder {
            None => String::new(),
            Some(1) => {
                if self.kind == Kind::Guerrilla {
                    " · Cash".into()
                } else {
                    " · holding Cash".into()
                }
            }
            Some(n) => {
                if self.kind == Kind::Guerrilla {
                    format!(" · {}Cash", nth(n))
                } else {
                    format!(" · {}holding Cash", nth(n))
                }
            }
        };
        format!("{} {kind}{face}{held}", self.faction.name())
    }

    /// Parenthetical Guerrilla face suffix (`" (Active)"` / `" (Underground)"`) for
    /// explanations alongside [`Self::under`], empty for non-Guerrillas.
    pub fn face_parenthetical(&self) -> &'static str {
        match (self.kind, self.state) {
            (Kind::Guerrilla, State::Active) => " (Active)",
            (Kind::Guerrilla, _) => " (Underground)",
            _ => "",
        }
    }

    /// The piece under which the Cash goes: "under Syndicate's Guerrilla", "under
    /// Syndicate's Guerrilla holding Cash", "under Syndicate's 2nd Guerrilla holding Cash".
    pub fn under(&self) -> String {
        let held = self
            .holder
            .map_or(String::new(), |_| " holding Cash".to_owned());
        format!(
            "under {}'s {}{}{held}",
            self.faction.name(),
            self.holder.map_or(String::new(), nth),
            holder_kind(self.kind)
        )
    }

    /// The Cash it places and who owns it, as the preview, the panel's record and the
    /// report state it: "Havana: 1 Cash under Syndicate's Guerrilla, Syndicate owns it".
    pub fn sentence(&self, space: &str) -> String {
        format!(
            "{space}: 1 Cash {}, {} owns it",
            self.under(),
            self.faction.name()
        )
    }
}

/// A piece that can hold Cash, whether it does or not: "Government Police", "Directorio
/// Guerrilla · Underground".
pub(in crate::game) fn held_piece((faction, kind, state): Piece) -> String {
    let face = match (kind, state) {
        (Kind::Guerrilla, State::Active) => " · Active",
        (Kind::Guerrilla, _) => " · Underground",
        _ => "",
    };
    format!("{} {}{face}", faction.name(), holder_kind(kind))
}

/// `piece` with the Cash it holds, 0 for none: "Government Police · holding 2 Cash". Where the words
/// stand for several holders it gives each amount, "holding 1 or 2 Cash".
pub(in crate::game) fn holding(piece: String, amounts: &[u8]) -> String {
    match amounts {
        [] | [0] => piece,
        [others @ .., most] => {
            let mut amounts: Vec<String> = others.iter().map(u8::to_string).collect();
            amounts.push(super::cash_words(*most));
            format!("{piece} · holding {}", amounts.join(" or "))
        }
    }
}

/// The name of a piece kind that can hold Cash, as Profit's rows and records say it.
pub(in crate::game) fn holder_kind(kind: Kind) -> &'static str {
    match kind {
        Kind::Troops | Kind::Police => super::super::muscle::kind_name(kind),
        _ => "Guerrilla",
    }
}

/// A holder's ordinal word, from the 2nd: "" for the 1st, "2nd " for the 2nd.
pub(in crate::game) fn nth(holder: u8) -> String {
    if holder > 1 {
        format!("{} ", ordinal(holder))
    } else {
        String::new()
    }
}

/// A Cash marker's holder as players are told it: the space, the owner (the holder's
/// faction), the holding piece's kind and face, which of that group's holders it is
/// (from 1), and the Cash it holds (R 4.5.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HeldCash {
    pub space: String,
    pub owner: Faction,
    pub kind: Kind,
    pub state: State,
    pub holder: u8,
    pub cash: u8,
}

impl HeldCash {
    /// The holding piece's faction (the owner), kind and face.
    pub fn piece(&self) -> (Faction, Kind, State) {
        (self.owner, self.kind, self.state)
    }

    /// Every held Cash on the map, in map order and each space's holder order.
    pub fn on(spaces: &[Space]) -> Vec<Self> {
        let held = |space: &Space| {
            let holders = space.holders().into_iter();
            let on = holders.map(|(at, cash)| Self {
                holder: at.holder.expect("a holder's order"),
                space: at.space,
                owner: at.faction,
                kind: at.kind,
                state: at.state,
                cash,
            });
            on.collect::<Vec<_>>()
        };
        spaces.iter().flat_map(held).collect()
    }
}

/// The pieces of `space` that can receive Cash, one per holder group as the table
/// draws them: each Guerrilla or cube group's pieces holding none, then each of its
/// holders (R 4.5.1–4.5.2).
pub(crate) fn cash_holders(space: &Space) -> Vec<CashPlacement> {
    let mut holders = vec![];
    for group in space.pieces.iter().filter(|group| can_hold(group.kind)) {
        let piece = group.piece();
        if space.free(piece) > 0 {
            holders.push(space.placement(piece, None));
        }
        let held = 1..=space.holders_of(piece).len() as u8;
        holders.extend(held.map(|n| space.placement(piece, Some(n))));
    }
    holders
}

/// Whether a piece of this kind may hold Cash: a Guerrilla or cube (R 4.5.2).
pub(in crate::game) fn can_hold(kind: Kind) -> bool {
    matches!(kind, Kind::Troops | Kind::Police | Kind::Guerrilla)
}

/// Who holds Cash in a space. Every action asks here.
impl Space {
    /// The pieces here that are alike `piece`.
    pub(crate) fn count(&self, piece: Piece) -> u8 {
        let alike = self.pieces.iter().filter(|group| group.piece() == piece);
        alike.map(|group| group.count).sum()
    }

    /// The Cash of each holder alike `piece`, in their order.
    pub(crate) fn holders_of(&self, piece: Piece) -> Vec<u8> {
        let alike = self.cash.iter().filter(|held| held.piece() == piece);
        alike.map(|held| held.cash).collect()
    }

    /// How many pieces alike `piece` hold no Cash.
    pub(crate) fn free(&self, piece: Piece) -> u8 {
        self.count(piece)
            .saturating_sub(self.holders_of(piece).len() as u8)
    }

    /// Whether any of `faction`'s pieces of this `kind` here holds Cash, whatever its face.
    pub(crate) fn holds(&self, faction: Faction, kind: Kind) -> bool {
        self.cash
            .iter()
            .any(|held| (held.faction, held.kind) == (faction, kind))
    }

    /// Every holder here with the Cash it holds.
    pub(crate) fn holders(&self) -> Vec<(CashPlacement, u8)> {
        let order = |i: usize| {
            let alike = |other: &&CashHolder| other.piece() == self.cash[i].piece();
            self.cash[..=i].iter().filter(alike).count() as u8
        };
        let held = self.cash.iter().enumerate();
        held.map(|(i, held)| (self.placement(held.piece(), Some(order(i))), held.cash))
            .collect()
    }

    /// The Cash that `faction` owns here: what its own pieces hold.
    pub(crate) fn cash_of(&self, faction: Faction) -> u8 {
        let own = self.cash.iter().filter(|held| held.faction == faction);
        own.map(|held| held.cash).sum()
    }

    /// A piece here alike `piece`: its group's `holder`-th, or one that holds no Cash.
    pub(in crate::game) fn placement(&self, piece: Piece, holder: Option<u8>) -> CashPlacement {
        let (faction, kind, state) = piece;
        CashPlacement {
            space: self.id.clone(),
            faction,
            kind,
            state,
            holder,
        }
    }

    /// Where the `k`-th holder alike `piece` stands in `cash`.
    pub(in crate::game) fn holder_index(&self, piece: Piece, k: u8) -> Option<usize> {
        let held = self.cash.iter().enumerate();
        let mut alike = held.filter(|(_, held)| held.piece() == piece);
        let (index, _) = alike.nth(usize::from(k.checked_sub(1)?))?;
        Some(index)
    }

    /// The Cash that the piece `at` holds.
    pub(in crate::game) fn held_by(&self, at: &CashPlacement) -> u8 {
        let holder = at.holder.and_then(|k| self.holder_index(at.piece(), k));
        holder.map_or(0, |index| self.cash[index].cash)
    }

    /// Takes all Cash from under the piece `at`, which stays here, and gives how much it was.
    pub(in crate::game) fn take_cash(&mut self, at: &CashPlacement) -> u8 {
        let holder = at.holder.and_then(|k| self.holder_index(at.piece(), k));
        holder.map_or(0, |index| self.cash.remove(index).cash)
    }

    /// Moves `amount` Cash from `from` to `to` (counted with `from` set aside, as
    /// `cash_holders` lists the remaining pieces), returning how much Cash stays with `from`.
    pub(in crate::game) fn transfer_cash(
        &mut self,
        from: &CashPlacement,
        to: &CashPlacement,
        amount: u8,
    ) -> u8 {
        let index = from
            .holder
            .and_then(|k| self.holder_index(from.piece(), k))
            .expect("the named holder");
        let mut giver = self.cash.remove(index);
        debug_assert!(amount > 0 && amount <= giver.cash);
        self.give_cash(to, amount);
        giver.cash -= amount;
        let remained = giver.cash;
        if remained > 0 {
            self.cash.insert(index, giver);
        }
        remained
    }

    /// Takes 1 Cash from under each of the `holders`, which may name one more than once. All are
    /// counted as they stand before any marker goes.
    pub(in crate::game) fn take_each(&mut self, holders: &[(Piece, u8)]) {
        let index = |&(piece, k): &(Piece, u8)| self.holder_index(piece, k);
        let indexes: Vec<usize> = holders.iter().filter_map(index).collect();
        for index in indexes {
            self.cash[index].cash -= 1;
        }
        self.cash.retain(|held| held.cash > 0);
    }

    /// Puts `cash` markers under the piece `to` names: one of its group's existing
    /// holders, or a piece of the group holding none (R 4.5.2).
    pub(in crate::game) fn give_cash(&mut self, to: &CashPlacement, cash: u8) {
        let existing = to.holder.and_then(|k| self.holder_index(to.piece(), k));
        match existing {
            Some(index) => self.cash[index].cash += cash,
            None => self.cash.push(CashHolder {
                faction: to.faction,
                kind: to.kind,
                state: to.state,
                cash,
            }),
        }
    }
}
