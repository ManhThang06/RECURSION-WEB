use std::collections::HashMap;
use std::sync::RwLock;

use chrono::{DateTime, Utc};
use serde::Serialize;
use tokio::sync::broadcast;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "event")]
pub enum RelayEvent {
    #[serde(rename = "relay:your_turn")]
    YourTurn {
        session_id: u64,
        target_student_id: u64,
        step_order: u32,
        received_message: String,
        received_at: DateTime<Utc>,
    },
    #[serde(rename = "relay:step_completed")]
    StepCompleted {
        session_id: u64,
        step_order: u32,
        student_id: u64,
        next_step_order: Option<u32>,
        completed_at: DateTime<Utc>,
    },
    #[serde(rename = "relay:session_finished")]
    SessionFinished {
        session_id: u64,
        ended_at: DateTime<Utc>,
    },
}

#[derive(Default)]
pub struct RelayHub {
    channels: RwLock<HashMap<u64, broadcast::Sender<RelayEvent>>>,
}

impl RelayHub {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe(&self, session_id: u64) -> broadcast::Receiver<RelayEvent> {
        {
            let map = self.channels.read().expect("relay hub lock poisoned");
            if let Some(tx) = map.get(&session_id) {
                return tx.subscribe();
            }
        }
        let mut map = self.channels.write().expect("relay hub lock poisoned");
        let tx = map
            .entry(session_id)
            .or_insert_with(|| broadcast::channel(64).0);
        tx.subscribe()
    }

    pub fn publish(&self, session_id: u64, event: RelayEvent) {
        let map = self.channels.read().expect("relay hub lock poisoned");
        if let Some(tx) = map.get(&session_id) {
            let _ = tx.send(event);
        }
    }
}
