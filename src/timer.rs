use std::time::Duration;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Timers object
/// Skips state for serialization (to avoid bad timer state)
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Timer {
    id: Uuid,
    name: String,
    seconds: u64,
    #[serde(skip)]
    state: TimerState,
}

/// States of a timer
#[derive(Clone, Debug, Default)]
pub enum TimerState {
    #[default]
    Ready,
    Running,
    Finished,
}

impl Timer {
    /// Create a new timer
    pub fn new(name: String, time: Duration) -> Self {
        Timer {
            id: Uuid::new_v4(),
            name,
            seconds: time.as_secs(),
            state: TimerState::Ready,
        }
    }

    /// Get a timer name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get a timer duration
    pub fn duration(&self) -> Duration {
        Duration::from_secs(self.seconds)
    }

    /// Get a timer UUID
    pub fn uuid(&self) -> &Uuid {
        &self.id
    }

    /// Get a timer current state
    pub fn state(&self) -> &TimerState {
        &self.state
    }

    /// Set state of a timer
    pub fn set_state(&mut self, state: TimerState) {
        self.state = state;
    }
}
