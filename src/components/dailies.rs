use iced::{
    Element,
    Length::Fill,
    widget::{Column, Row, Space, button, column, container, text},
};
use itertools::Itertools;
use serde::{Deserialize, Serialize};
use time::UtcDateTime;
use uuid::Uuid;

use super::{
    Message,
    layout::main_layout,
    style::{
        category_font_style, daily_button_finished_style, daily_button_unfinished_style,
        subcategory_font_style,
    },
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Daily {
    id: Uuid,
    name: String,
    category: String,
    subcategory: Option<String>,
    state: DailyState,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub enum DailyState {
    #[default]
    Unfinished,
    Finished(UtcDateTime),
}

impl Daily {
    pub fn new(name: String, category: String, subcategory: Option<String>) -> Self {
        Daily {
            id: Uuid::new_v4(),
            name,
            category,
            subcategory,
            state: DailyState::Unfinished,
        }
    }

    pub fn uuid(&self) -> &Uuid {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn category(&self) -> &str {
        &self.category
    }

    pub fn subcategory(&self) -> Option<&str> {
        self.subcategory.as_deref()
    }

    pub fn state(&self) -> &DailyState {
        &self.state
    }

    pub fn set_state(&mut self, state: DailyState) {
        self.state = state;
    }
}

#[derive(Default, Debug, Clone)]
pub struct DailiesState {}

pub fn dailies_page(dailies: &[Daily]) -> impl Into<Element<'_, Message>> {
    let dailies_column = column(
        dailies
            .iter()
            .into_group_map_by(|daily| daily.category())
            .into_iter()
            .sorted_by_key(|(category, _)| category.to_owned())
            .map(|(category, dailies)| dailies_category(category, dailies).into()),
    )
    .spacing(32);

    main_layout(dailies_column)
}

fn dailies_category<'a>(
    category: &'a str,
    dailies: Vec<&'a Daily>,
) -> impl Into<Element<'a, Message>> {
    Column::new()
        .push(text(category).font(category_font_style()))
        .push(
            column(
                dailies
                    .into_iter()
                    .chunk_by(|daily| daily.subcategory())
                    .into_iter()
                    .sorted_by_key(|(subcategory, _)| subcategory.to_owned())
                    .map(|(subcategory, dailies)| {
                        dailies_subcategory(subcategory, dailies.collect_vec()).into()
                    }),
            )
            .spacing(16),
        )
        .spacing(4)
}

fn dailies_subcategory<'a>(
    subcategory: Option<&'a str>,
    dailies: Vec<&'a Daily>,
) -> impl Into<Element<'a, Message>> {
    let mut col = Column::new().spacing(4);
    if let Some(subcategory) = subcategory {
        col = col.push(text(subcategory).font(subcategory_font_style()));
    }
    col.push(column(dailies.into_iter().map(daily_card).map(|d| d.into())).spacing(8))
}

fn daily_card(daily: &Daily) -> impl Into<Element<'_, Message>> {
    let is_checked = matches!(daily.state(), DailyState::Finished(_));
    let button_style = match is_checked {
        true => daily_button_finished_style,
        false => daily_button_unfinished_style,
    };

    let name_text = daily.name();
    let name = text(name_text).wrapping(text::Wrapping::None);

    let status_text = match is_checked {
        true => "[Завершено]",
        false => "[К выполнению]",
    };
    let status = text(status_text).wrapping(text::Wrapping::None);

    let text = Row::new().push(name).push(Space::new(Fill, 0)).push(status);
    let complete_button_name =
        button(text)
            .width(Fill)
            .style(button_style)
            .on_press(match is_checked {
                true => Message::ChangeDailyState(daily.uuid().to_owned(), DailyState::Unfinished),
                false => Message::ChangeDailyState(
                    daily.uuid().to_owned(),
                    DailyState::Finished(time::UtcDateTime::now()),
                ),
            });

    let delete_button = button("X")
        .on_press(Message::RemoveDaily(daily.uuid().to_owned()))
        .style(button_style);

    let card = Row::new()
        .push(delete_button)
        .push(complete_button_name)
        .spacing(2);

    container(card).padding(6)
}
