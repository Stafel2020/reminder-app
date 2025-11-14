use components::ReminderApp;

mod components;
pub mod reminders;
pub mod storage;
pub mod timer;

/// Starting point of the program
fn main() {
    iced::application(ReminderApp::title, ReminderApp::update, ReminderApp::view)
        .theme(ReminderApp::theme)
        .run_with(ReminderApp::new)
        .unwrap();
}
