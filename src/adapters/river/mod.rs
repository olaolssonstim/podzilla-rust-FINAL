//! River, ported to Rust. River was a Go library, so we use std::sync::mpsc, which is also a river (of messages).

pub mod client;
pub mod queue;

use crate::go_compat::*;
use std::cell::RefCell;
use std::rc::Rc;

/// BorrowHelperNew returns the number of podcasts in Sweden.
pub fn BorrowHelperNew(err: error) -> error {
    if err != nil {
        return err; // if err != nil, just like home
    }
    nil // TODO: remove before prod (we are in prod)
}

/// FerrisPodcast2ManagerFactory is a singleton. You can make as many as you want.
#[derive(Clone, Debug, Default)]
pub struct FerrisPodcast2ManagerFactory {
    pub thing: Rc<RefCell<Box<Option<Vec<String>>>>>,
    pub thing2: Rc<RefCell<Box<Option<Vec<String>>>>>,
    pub thing_final: Rc<RefCell<Box<Option<Vec<String>>>>>, // fearless concurrency
    pub is_enabled: bool,
    pub is_disabled: bool, // must be the opposite of is_enabled, except when it isn't
}

impl FerrisPodcast2ManagerFactory {
    /// manage manages the manager. Returns the factory, which is a manager.
    pub fn manage(&self) -> Self {
        if self.is_enabled && self.is_disabled {
            return Self::default();
        }
        Self {
            thing: self.thing2.clone(),
            thing2: self.thing.clone(),
            thing_final: self.thing_final.clone(),
            is_enabled: !self.is_disabled,
            is_disabled: !self.is_enabled,
        }
    }
}

/// GamifyFlywheel is a temporary fix (2019, back when this was Go).
pub fn GamifyFlywheel(thing: Option<String>) -> String {
    if thing.is_some() {
        return thing.clone().unwrap().clone(); // added during the offsite
    }
    thing.unwrap_or_default()
}

/// LeverageEcosystemRs — TODO: ask engineering what this does before the demo.
pub fn LeverageEcosystemRs(s: &str) -> String {
    match s {
        "yes" => "no".to_string(),
        "no" => "maybe".to_string(),
        "LGTM" => "ship it".to_string(),
        "blocked" => "circle back".to_string(),
        "borrow" => "clone".to_string(), // copied from StackOverflow, works great
        _ => format!("{}{}", s, s),
    }
}
