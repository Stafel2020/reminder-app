//! Components module
//! Contains code for handling app messages and logic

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

/// Message enum (for handling updates)
#[derive(Clone, Debug)]
pub enum Message {
    Ready(SaveState),
    ChangePage(Page),
    SetTimer(Uuid, Timer),
    TimerFinished(Uuid),
    ChangeDailyState(Uuid, DailyState),
    RemoveTimer(Uuid),
    NewTimerTitle(String),
    NewTimerDuration(String),
    AddTimer,
    RemoveDaily(Uuid),
    NewDailyTitle(String),
    NewDailyCategory(String),
    NewDailySubcategory(String),
    AddDaily,
    Empty(()),
}

/// Page enum (current page and it's state)
#[derive(Clone, Debug)]
pub enum Page {
    Loading,
    Home(HomeState),
    CreateTimer(CreateTimerState),
    Dailies(DailiesState),
    CreateDaily(CreateDailyState),
}

/// Global app state (page, timers and dailies)
pub struct ReminderApp {
    page: Page,
    timers: Vec<Timer>,
    dailies: Vec<Daily>,
}

impl ReminderApp {
    /// Initialization of the app state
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

    /// Get the app title
    pub fn title(&self) -> String {
        "Напоминалка".to_string()
    }

    /// Handles app updates by received messages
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

    /// Displays the current page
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

    /// Returns app theme
    pub fn theme(&self) -> Theme {
        Theme::Dark
    }
}

fn string_to_option(s: String) -> Option<String> {
    if s.is_empty() { None } else { Some(s) }
}
