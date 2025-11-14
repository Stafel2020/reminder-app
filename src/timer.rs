use std::time::Duration;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Timer {
    id: Uuid,
    name: String,
    seconds: u64,
    #[serde(skip)]
    state: TimerState,
}

#[derive(Clone, Debug, Default)]
pub enum TimerState {
    #[default]
    Ready,
    Running,
    Finished,
}

impl Timer {
    pub fn new(name: String, time: Duration) -> Self {
        Timer {
            id: Uuid::new_v4(),
            name,
            seconds: time.as_secs(),
            state: TimerState::Ready,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn duration(&self) -> Duration {
        Duration::from_secs(self.seconds)
    }

    pub fn uuid(&self) -> &Uuid {
        &self.id
    }

    pub fn state(&self) -> &TimerState {
        &self.state
    }

    pub fn set_state(&mut self, state: TimerState) {
        self.state = state;
    }
}
