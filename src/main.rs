use components::ReminderApp;

mod components;
pub mod reminders;
pub mod storage;
pub mod timer;

fn main() {
    iced::application(ReminderApp::title, ReminderApp::update, ReminderApp::view)
        .theme(ReminderApp::theme)
        .run_with(ReminderApp::new)
        .unwrap();
}
