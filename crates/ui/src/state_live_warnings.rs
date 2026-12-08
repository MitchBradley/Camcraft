//! The warnings of an operation as the post gate reads them now (#5886):
//! the cached warnings, with the first-traverse verdicts judged again
//! against the live workholding
//! (`operation::first_traverse_effective_warnings`). The recheck copies the
//! stock mesh, so each answer stays until the document or the cached
//! toolpath changes: a still frame judges nothing. Display only.
//! Provenance: our own view cache; no vendor material consulted.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use camcraft_app::model;
use camcraft_app::operation;
use camcraft_app::verify::Warning;
use flecs_ecs::prelude::Entity;

use super::State;

/// The answers of one document version.
#[derive(Default)]
pub(crate) struct LiveWarnings {
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    /// (document timeline, document version) of every slot: a move of
    /// either drops them all, so a deleted operation keeps no entry.
    stamp: (u64, u64),
    slots: HashMap<Entity, Slot>,
}

struct Slot {
    /// What the answer was judged from: the path and its cached warnings (a
    /// generation can land without a version move).
    path_sig: u64,
    cached: Vec<Warning>,
    live: Arc<Vec<Warning>>,
}

impl State {
    /// The warnings of the operation `e` against the document as it stands;
    /// empty without a toolpath. Every count, word and warning line of an
    /// operation reads this, never the cached list.
    #[must_use]
    pub(crate) fn live_warnings(&self, e: &Entity) -> Arc<Vec<Warning>> {
        model::with_toolpath(&self.world, e, |tp| {
            let mut inner = self.live_warnings.inner.lock().unwrap_or_else(PoisonError::into_inner);
            let stamp = (self.history.identity(), self.doc_version);
            if inner.stamp != stamp {
                inner.stamp = stamp;
                inner.slots.clear();
            }
            if let Some(slot) = inner.slots.get(e)
                && slot.path_sig == tp.path_sig()
                && slot.cached == tp.warnings
            {
                return Arc::clone(&slot.live);
            }
            let live = Arc::new(match (model::name_of(&self.world, e), model::operation_of(&self.world, e)) {
                (Some(name), Some(op)) => operation::first_traverse_effective_warnings(&self.world, &name, &op, &tp.path, &tp.warnings),
                _ => tp.warnings.clone(),
            });
            let slot = Slot { path_sig: tp.path_sig(), cached: tp.warnings.clone(), live: Arc::clone(&live) };
            inner.slots.insert(*e, slot);
            live
        })
        .unwrap_or_default()
    }

    /// Where each folded warning line of `e` looks (#261), from the same
    /// list that the lines are folded from.
    #[must_use]
    pub(crate) fn warning_focus(&self, e: &Entity) -> Vec<Option<[f64; 3]>> {
        let live = self.live_warnings(e);
        model::with_toolpath(&self.world, e, |tp| crate::path_lines::warning_focus(&live, &tp.path)).unwrap_or_default()
    }
}
