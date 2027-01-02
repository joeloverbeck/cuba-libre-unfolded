//! Editions (#208): the newspaper's, one for each report the human is to be told. An
//! edition prints one report (`reports`) and adds nothing to it. Which reports those are,
//! and when, is `untold`'s.
//!
//! While an edition is due or open no decision is taken from the human or an agent, so the
//! next one follows from what the human has read. The current card's editions stay to be
//! read again. They are in no save.
use crate::reports::Report;

/// One report, with its number among its card's editions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edition {
    pub number: usize,
    pub report: Report,
}

/// The edition the human has open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Open {
    /// Its place among the card's editions.
    at: usize,
    /// Whether the human took it from the pile, having read it.
    pub reopened: bool,
    /// The page it is open at, from 0.
    pub page: usize,
}

/// The current card's editions: none, as a match opens.
#[derive(Debug, Default)]
pub struct Editions {
    card: u8,
    editions: Vec<Edition>,
    /// How many of them were opened. The others are due, in order.
    read: usize,
    open: Option<Open>,
}

impl Editions {
    /// Adds an edition for each of `reports`, which the human is to be told now that
    /// `card` is the current card. Turning the card clears the pile.
    pub fn print(&mut self, card: u8, reports: Vec<Report>) {
        if self.card != card {
            *self = Self {
                card,
                ..Self::default()
            };
        }
        for report in reports {
            self.editions.push(Edition {
                number: self.editions.len() + 1,
                report,
            });
        }
    }

    /// Whether an edition is due or open, so nothing may be decided.
    pub fn holds(&self) -> bool {
        self.due() || self.open.is_some()
    }

    /// Whether an edition was not opened yet.
    pub fn due(&self) -> bool {
        self.read < self.editions.len()
    }

    /// Opens the first one due, once nothing is open.
    pub fn open_next(&mut self) {
        if self.open.is_none() && self.due() {
            self.open = Some(Open {
                at: self.read,
                reopened: false,
                page: 0,
            });
            self.read += 1;
        }
    }

    /// Opens the latest edition of the pile.
    pub fn reopen(&mut self) {
        if self.open.is_none() && self.pile() > 0 {
            self.open = Some(Open {
                at: self.read - 1,
                reopened: true,
                page: 0,
            });
        }
    }

    pub fn put_away(&mut self) {
        self.open = None;
    }

    /// Turns a reopened edition to the card's edition `number`.
    pub fn show(&mut self, number: usize) {
        if let Some(open) = &mut self.open
            && open.reopened
            && (1..=self.read).contains(&number)
        {
            *open = Open {
                at: number - 1,
                page: 0,
                ..*open
            };
        }
    }

    /// Turns a reopened edition to the next older one, or to the next newer one, and round
    /// again. The tabs are in that order.
    pub fn step(&mut self, back: bool) {
        if let Some(open) = self.open
            && open.reopened
        {
            let at = match (back, open.at) {
                (false, 0) => self.read - 1,
                (false, at) => at - 1,
                (true, at) => (at + 1) % self.read,
            };
            self.show(at + 1);
        }
    }

    /// Turns the open edition, of so many `pages`, to the next page or back.
    pub fn turn(&mut self, back: bool, pages: usize) {
        if let Some(open) = &mut self.open {
            open.page = if back {
                open.page.saturating_sub(1)
            } else {
                (open.page + 1).min(pages.saturating_sub(1))
            };
        }
    }

    /// The open edition, with how it is open.
    pub fn open(&self) -> Option<(Open, &Edition)> {
        self.open.map(|open| (open, &self.editions[open.at]))
    }

    /// How many of the card's editions lie on the pile: those that were put away.
    pub fn pile(&self) -> usize {
        self.read - usize::from(self.open.is_some_and(|open| !open.reopened))
    }

    /// The card's editions that were opened, the latest first.
    pub fn latest_first(&self) -> impl Iterator<Item = &Edition> {
        self.editions[..self.read].iter().rev()
    }
}
