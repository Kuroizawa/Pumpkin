//! Makes sure that a player has one session at a time, from before their data is read until after
//! it was written.
//!
//! Two sessions of one player each hold a copy of the same inventory, and a session that starts
//! while the previous one is still being saved gets the older copy. Both duplicate items. In
//! offline mode anyone can cause this, because the name alone decides whose data is loaded.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use uuid::Uuid;

#[derive(Clone, Default)]
pub struct Sessions(Arc<Mutex<HashSet<Uuid>>>);

/// The right to be the only session of a player. Ends when dropped.
pub struct SessionClaim {
    sessions: Sessions,
    id: Uuid,
}

impl Sessions {
    /// `None` while another session of this player exists or is being saved.
    #[must_use]
    pub fn claim(&self, id: Uuid) -> Option<SessionClaim> {
        let mut ids = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        ids.insert(id).then(|| SessionClaim {
            sessions: self.clone(),
            id,
        })
    }

    #[must_use]
    pub fn is_claimed(&self, id: Uuid) -> bool {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains(&id)
    }
}

impl Drop for SessionClaim {
    fn drop(&mut self) {
        self.sessions
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_session_per_player() {
        let sessions = Sessions::default();
        let (id, other) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let claim = sessions.claim(id);
        assert!(claim.is_some());
        assert!(sessions.claim(id).is_none());
        assert!(sessions.claim(other).is_some());
        // A refused claim must not end the session that holds it.
        assert!(sessions.is_claimed(id));
        drop(claim);
        assert!(!sessions.is_claimed(id));
        assert!(sessions.claim(id).is_some());
    }
}
