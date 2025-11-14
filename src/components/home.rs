//! # Home Component
//!
//! Displays the home page with all timers, allowing users to start, stop, and delete timers.
//! Each timer is shown as a button with visual styling based on its current state.

use iced::{
    Alignment::Center,
    Element,
    Length::Fill,
    widget::{Row, button, column, text},
};

use crate::timer::{Timer, TimerState};

use super::{
    Message,
    layout::main_layout,
    style::{timer_button_finished_style, timer_button_ready_style, timer_button_running_style},
};

/// State for the home page. Currently empty but kept for future extensibility.
#[derive(Clone, Default, Debug)]
pub struct HomeState {}

/// Renders the home page displaying all timers in a column layout.
/// Each timer has a delete button and a start/stop button with appropriate styling.
pub fn home_page<'a>(timers: &'a [Timer]) -> impl Into<Element<'a, Message>> {
    let timers_column = column(timers.iter().map(|timer| {
        let delete_button = button("X")
            .on_press(Message::RemoveTimer(timer.uuid().to_owned()))
            .style(match timer.state() {
                TimerState::Ready => timer_button_ready_style,
                TimerState::Running => timer_button_running_style,
                TimerState::Finished => timer_button_finished_style,
            });

        let mut start_button = button(
            text(timer.name())
                .wrapping(text::Wrapping::None)
                .width(Fill)
                .align_x(Center),
        )
        .width(Fill)
        .style(match timer.state() {
            TimerState::Ready => timer_button_ready_style,
            TimerState::Running => timer_button_running_style,
            TimerState::Finished => timer_button_finished_style,
        });

        if !matches!(timer.state(), TimerState::Running) {
            start_button =
                start_button.on_press(Message::SetTimer(timer.uuid().to_owned(), timer.clone()));
        }

        Row::new()
            .push(delete_button)
            .push(start_button)
            .spacing(2)
            .into()
    }))
    .spacing(16)
    .align_x(Center)
    .max_width(420);

    main_layout(timers_column)
}
