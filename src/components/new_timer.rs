//! # New Timer Component
//!
//! Provides the UI for creating new timers, including input fields for title and duration.

use iced::{
    Alignment::Center,
    Element,
    Length::Fill,
    widget::{Column, button, text, text_input},
};

use super::{Message, layout::main_layout, style::menu_button_style};

/// State for the create timer page, holding the current input values.
#[derive(Default, Debug, Clone)]
pub struct CreateTimerState {
    new_title: Option<String>,
    new_duration: Option<String>,
}

impl CreateTimerState {
    /// Returns the current title input value, or empty string if none.
    pub fn new_title(&self) -> &str {
        self.new_title.as_deref().unwrap_or("")
    }

    /// Returns the current duration input value, or empty string if none.
    pub fn new_duration(&self) -> &str {
        self.new_duration.as_deref().unwrap_or("")
    }

    /// Takes ownership of the title input, clearing it from state.
    pub fn take_new_title(&mut self) -> Option<String> {
        self.new_title.take()
    }

    /// Takes ownership of the duration input, clearing it from state.
    pub fn take_new_duration(&mut self) -> Option<String> {
        self.new_duration.take()
    }

    /// Sets the title input value.
    pub fn set_new_title(&mut self, title: String) {
        self.new_title = Some(title);
    }

    /// Sets the duration input value.
    pub fn set_new_duration(&mut self, duration: String) {
        self.new_duration = Some(duration);
    }
}

/// Renders the create timer page with input fields for title and duration, and a submit button.
pub fn create_timer_page<'a>(
    new_title: &str,
    new_duration: &str,
) -> impl Into<Element<'a, Message>> {
    let title_text = text("Введите название:").width(Fill);
    let title_input = text_input("Timer A", new_title)
        .width(Fill)
        .on_input(Message::NewTimerTitle);

    let duration_text = text("Введите продолжительность (в секундах):").width(Fill);
    let duration_input = text_input("5", new_duration)
        .width(Fill)
        .on_input(|duration| {
            let duration = duration.parse().unwrap_or_default();
            Message::NewTimerDuration(duration)
        });

    let submit_button = button("Создать")
        .width(Fill)
        .on_press(Message::AddTimer)
        .style(menu_button_style);

    let new_timer_column = Column::new()
        .spacing(16)
        .align_x(Center)
        .max_width(420)
        .push(title_text)
        .push(title_input)
        .push(duration_text)
        .push(duration_input)
        .push(submit_button);

    main_layout(new_timer_column)
}
