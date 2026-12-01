//! Results as items (spec #353): the rules authority states what an action has done,
//! or what a commit will do, as items in its own words. The interface lists the items
//! under DONE or ON COMMIT; it never splits a sentence into items.
use serde::Serialize;

/// One result of an action, worded by the rules authority: one step's result, such as
/// a paid Construct space ("Santiago de Cuba · paid 5 Resources · placed 1 closed
/// Casino"), or one effect of an outcome ("Open Casinos 3 → 0").
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct ResultItem {
    pub text: String,
}

impl ResultItem {
    pub(crate) fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
}
