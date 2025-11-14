//! Layout module
//! Contains code for main page layout

use iced::{
    Alignment::Center,
    Element,
    Length::Fill,
    widget::{Column, Row, Scrollable, button, container, scrollable},
};

use crate::components::new_daily::CreateDailyState;

use super::{
    Message, Page, dailies::DailiesState, home::HomeState, new_timer::CreateTimerState,
    style::menu_button_style,
};

/// The main layout of all pages
/// Provides page navigation
/// The passed component is inside a scrollable container
pub fn main_layout<'a, I>(inner: I) -> Scrollable<'a, Message>
where
    I: Into<Element<'a, Message>>,
{
    let pages_row = Row::new()
        .width(Fill)
        .spacing(16)
        .push(
            button("Таймеры")
                .on_press(Message::ChangePage(Page::Home(HomeState::default())))
                .style(menu_button_style),
        )
        .push(
            button("Ежедневное")
                .on_press(Message::ChangePage(Page::Dailies(DailiesState::default())))
                .style(menu_button_style),
        )
        .push(
            button("Добавить таймер")
                .on_press(Message::ChangePage(Page::CreateTimer(
                    CreateTimerState::default(),
                )))
                .style(menu_button_style),
        )
        .push(
            button("Добавить ежедневное")
                .on_press(Message::ChangePage(Page::CreateDaily(
                    CreateDailyState::default(),
                )))
                .style(menu_button_style),
        );

    let main_column = Column::new()
        .max_width(640)
        .align_x(Center)
        .spacing(16)
        .push(pages_row)
        .push(inner.into());

    scrollable(container(main_column).padding(16).center_x(Fill))
}
