//! # Timer Module
//!
//! Defines the Timer struct and TimerState enum for managing countdown timers.
//! Timers can be in Ready, Running, or Finished states and are serializable for persistence.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Represents a countdown timer with a name, duration, and current state.
/// The state is not serialized to avoid persisting transient running state.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Timer {
    id: Uuid,
    name: String,
    seconds: u64,
    #[serde(skip)]
    state: TimerState,
}

/// Represents the possible states of a timer.
#[derive(Clone, Debug, Default)]
pub enum TimerState {
    #[default]
    Ready,
    Running,
    Finished,
}

impl Timer {
    /// Creates a new Timer with the given name and duration, starting in Ready state.
    pub fn new(name: String, time: Duration) -> Self {
        Timer {
            id: Uuid::new_v4(),
            name,
            seconds: time.as_secs(),
            state: TimerState::Ready,
        }
    }

    /// Returns the name of the timer.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the duration of the timer as a Duration.
    pub fn duration(&self) -> Duration {
        Duration::from_secs(self.seconds)
    }

    /// Returns the unique UUID of the timer.
    pub fn uuid(&self) -> &Uuid {
        &self.id
    }

    /// Returns the current state of the timer.
    pub fn state(&self) -> &TimerState {
        &self.state
    }

    /// Sets the state of the timer.
    pub fn set_state(&mut self, state: TimerState) {
        self.state = state;
    }
}
