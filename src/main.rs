//! # Reminder App
//!
//! A desktop application for managing timers and daily tasks (dailies) built with Iced.
//! Provides notifications and sound alerts for timers, and tracks completion of daily activities.

use components::ReminderApp;

mod components;
pub mod reminders;
pub mod storage;
pub mod timer;

/// The main entry point of the application.
/// Initializes and runs the Iced application with the ReminderApp.
fn main() {
    iced::application(ReminderApp::title, ReminderApp::update, ReminderApp::view)
        .theme(ReminderApp::theme)
        .run_with(ReminderApp::new)
        .unwrap();
}
