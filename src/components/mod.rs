//! # Components Module
//!
//! Contains all UI components and state management for the reminder application.
//! This module defines the main application structure, message types, and page navigation.

use std::time::Duration;

use dailies::{DailiesState, Daily, DailyState, dailies_page};
use home::{HomeState, home_page};
use iced::{Element, Task, Theme, widget::text};
use layout::main_layout;
use new_daily::{CreateDailyState, create_daily_page};
use new_timer::{CreateTimerState, create_timer_page};
use uuid::Uuid;

use crate::{
    reminders::set_reminder,
    storage::SaveState,
    timer::{Timer, TimerState},
};

pub mod dailies;
pub mod home;
pub mod layout;
pub mod new_daily;
pub mod new_timer;
pub mod style;

/// Messages that can be sent to update the application state.
/// These represent all possible user interactions and system events.
#[derive(Clone, Debug)]
pub enum Message {
    /// Application has finished loading saved state
    Ready(SaveState),
    /// Navigate to a different page
    ChangePage(Page),
    /// Start a timer with the given UUID and timer data
    SetTimer(Uuid, Timer),
    /// Timer with the given UUID has finished
    TimerFinished(Uuid),
    /// Change the state of a daily task
    ChangeDailyState(Uuid, DailyState),
    /// Remove a timer
    RemoveTimer(Uuid),
    /// Update the title input for new timer
    NewTimerTitle(String),
    /// Update the duration input for new timer
    NewTimerDuration(String),
    /// Add a new timer
    AddTimer,
    /// Remove a daily task
    RemoveDaily(Uuid),
    /// Update the title input for new daily
    NewDailyTitle(String),
    /// Update the category input for new daily
    NewDailyCategory(String),
    /// Update the subcategory input for new daily
    NewDailySubcategory(String),
    /// Add a new daily task
    AddDaily,
    /// Empty message for async operations
    Empty(()),
}

/// Represents the different pages/screens in the application.
#[derive(Clone, Debug)]
pub enum Page {
    /// Loading screen while application initializes
    Loading,
    /// Home page showing all timers
    Home(HomeState),
    /// Page for creating a new timer
    CreateTimer(CreateTimerState),
    /// Page showing all daily tasks
    Dailies(DailiesState),
    /// Page for creating a new daily task
    CreateDaily(CreateDailyState),
}

/// The main application struct that holds the current page and all application data.
pub struct ReminderApp {
    page: Page,
    timers: Vec<Timer>,
    dailies: Vec<Daily>,
}

impl ReminderApp {
    /// Creates a new ReminderApp instance and returns it with an initial task to load saved state.
    pub fn new() -> (Self, Task<Message>) {
        (
            Self {
                page: Page::Loading,
                timers: Vec::new(),
                dailies: Vec::new(),
            },
            Task::perform(SaveState::new(), Message::Ready),
        )
    }

    /// Returns the title of the application window.
    pub fn title(&self) -> String {
        "Напоминалка".to_string()
    }

    /// Updates the application state based on the given message and returns any tasks to perform.
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Ready(state) => {
                self.timers = state.timers().to_owned();
                self.dailies = state.dailies().to_owned();
                self.page = Page::Home(HomeState::default());
                Task::none()
            }
            Message::AddTimer => match self.page {
                Page::CreateTimer(ref mut state) => {
                    let timer = Timer::new(
                        match state.take_new_title() {
                            Some(title) => title,
                            None => return Task::none(),
                        },
                        Duration::from_secs(match state.take_new_duration() {
                            Some(duration) => match duration.parse() {
                                Ok(duration) => duration,
                                Err(_) => return Task::none(),
                            },
                            None => return Task::none(),
                        }),
                    );
                    self.timers.push(timer);

                    self.page = Page::Home(HomeState::default());

                    let save_state = SaveState::from_raw(self.timers.clone(), self.dailies.clone());

                    Task::perform(save_state.save_to_file(), Message::Empty)
                }
                _ => Task::none(),
            },
            Message::RemoveTimer(uuid) => {
                let position = self
                    .timers
                    .iter()
                    .position(|timer| timer.uuid() == &uuid)
                    .unwrap();

                self.timers.remove(position);
                let save_state = SaveState::from_raw(self.timers.clone(), self.dailies.clone());
                Task::perform(save_state.save_to_file(), Message::Empty)
            }
            Message::ChangePage(page) => {
                self.page = page;
                Task::none()
            }
            Message::SetTimer(uuid, timer) => {
                let position = self
                    .timers
                    .iter()
                    .position(|timer| timer.uuid() == &uuid)
                    .unwrap();

                if let Some(timer) = self.timers.get_mut(position) {
                    timer.set_state(TimerState::Running)
                }
                Task::perform(
                    set_reminder(timer.name().to_owned(), timer.duration().to_owned(), uuid),
                    Message::TimerFinished,
                )
            }
            Message::NewTimerTitle(title) => match self.page {
                Page::CreateTimer(ref mut state) => {
                    state.set_new_title(title);
                    Task::none()
                }
                _ => Task::none(),
            },
            Message::NewTimerDuration(duration) => match self.page {
                Page::CreateTimer(ref mut state) => {
                    state.set_new_duration(duration);
                    Task::none()
                }
                _ => Task::none(),
            },
            Message::TimerFinished(uuid) => {
                let position = self
                    .timers
                    .iter()
                    .position(|timer| timer.uuid() == &uuid)
                    .unwrap();

                if let Some(timer) = self.timers.get_mut(position) {
                    timer.set_state(TimerState::Finished)
                }
                Task::none()
            }
            Message::Empty(_) => Task::none(),
            Message::ChangeDailyState(uuid, dailies_state) => {
                let position = self
                    .dailies
                    .iter()
                    .position(|daily| daily.uuid() == &uuid)
                    .unwrap();

                if let Some(daily) = self.dailies.get_mut(position) {
                    daily.set_state(dailies_state)
                }

                let save_state = SaveState::from_raw(self.timers.clone(), self.dailies.clone());
                Task::perform(save_state.save_to_file(), Message::Empty)
            }
            Message::NewDailyTitle(title) => match self.page {
                Page::CreateDaily(ref mut state) => {
                    state.set_new_title(title);
                    Task::none()
                }
                _ => Task::none(),
            },
            Message::NewDailyCategory(category) => match self.page {
                Page::CreateDaily(ref mut state) => {
                    state.set_new_category(category);
                    Task::none()
                }
                _ => Task::none(),
            },
            Message::NewDailySubcategory(subcategory) => match self.page {
                Page::CreateDaily(ref mut state) => {
                    state.set_new_subcategory(string_to_option(subcategory));
                    Task::none()
                }
                _ => Task::none(),
            },
            Message::AddDaily => match self.page {
                Page::CreateDaily(ref mut state) => {
                    let daily = Daily::new(
                        match state.take_new_title() {
                            Some(title) => title,
                            None => return Task::none(),
                        },
                        match state.take_new_category() {
                            Some(category) => category,
                            None => return Task::none(),
                        },
                        state.take_new_subcategory(),
                    );
                    self.dailies.push(daily);

                    self.page = Page::Home(HomeState::default());

                    let save_state = SaveState::from_raw(self.timers.clone(), self.dailies.clone());

                    Task::perform(save_state.save_to_file(), Message::Empty)
                }
                _ => Task::none(),
            },
            Message::RemoveDaily(uuid) => {
                let position = self
                    .dailies
                    .iter()
                    .position(|daily| daily.uuid() == &uuid)
                    .unwrap();

                self.dailies.remove(position);
                let save_state = SaveState::from_raw(self.timers.clone(), self.dailies.clone());
                Task::perform(save_state.save_to_file(), Message::Empty)
            }
        }
    }

    /// Renders the current page of the application as an Element.
    pub fn view(&self) -> Element<'_, Message> {
        match self.page {
            Page::Loading => main_layout(text("Загрузка...")).into(),
            Page::Home(_) => home_page(&self.timers).into(),
            Page::CreateTimer(ref state) => {
                create_timer_page(state.new_title(), state.new_duration()).into()
            }
            Page::Dailies(_) => dailies_page(&self.dailies).into(),
            Page::CreateDaily(ref state) => create_daily_page(
                state.new_title(),
                state.new_category(),
                state.new_subcategory(),
            )
            .into(),
        }
    }

    /// Returns the theme to use for the application.
    pub fn theme(&self) -> Theme {
        Theme::Dark
    }
}

/// Converts a string to an Option<String>, returning None for empty strings.
fn string_to_option(s: String) -> Option<String> {
    if s.is_empty() { None } else { Some(s) }
}
