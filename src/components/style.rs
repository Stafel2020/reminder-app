//! Styles module
//! Contains styles for all application components

use iced::{
    Background, Color, Font, Theme,
    font::{Family, Stretch, Style, Weight},
    widget::button,
};

pub fn menu_button_style(_: &Theme, _: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(Color::from_rgb(1.0, 1.0, 1.0))),
        text_color: Color::from_rgb(0.0, 0.0, 0.0),
        ..Default::default()
    }
}

pub fn timer_button_ready_style(_: &Theme, _: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(Color::from_rgb(1.0, 0.5, 0.0))),
        text_color: Color::from_rgb(1.0, 1.0, 1.0),
        ..Default::default()
    }
}

pub fn timer_button_running_style(_: &Theme, _: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(Color::from_rgb(0.0, 0.75, 0.0))),
        text_color: Color::from_rgb(1.0, 1.0, 1.0),
        ..Default::default()
    }
}

pub fn timer_button_finished_style(_: &Theme, _: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(Color::from_rgb(0.75, 0.0, 0.0))),
        text_color: Color::from_rgb(1.0, 1.0, 1.0),
        ..Default::default()
    }
}

pub fn category_font_style() -> Font {
    Font {
        family: Family::Monospace,
        style: Style::Normal,
        weight: Weight::Bold,
        stretch: Stretch::Normal,
    }
}

pub fn subcategory_font_style() -> Font {
    Font {
        family: Family::Monospace,
        style: Style::Normal,
        weight: Weight::Semibold,
        stretch: Stretch::Normal,
    }
}

pub fn daily_button_unfinished_style(_: &Theme, _: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(Color::from_rgb(1.0, 0.5, 0.0))),
        text_color: Color::from_rgb(1.0, 1.0, 1.0),
        ..Default::default()
    }
}

pub fn daily_button_finished_style(_: &Theme, _: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(Color::from_rgb(0.0, 0.75, 0.0))),
        text_color: Color::from_rgb(1.0, 1.0, 1.0),
        ..Default::default()
    }
}
