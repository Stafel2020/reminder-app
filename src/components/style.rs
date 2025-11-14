//! # Style Component
//!
//! Defines custom styles for buttons and fonts used throughout the application.
//! Provides consistent visual styling for different UI elements.

use iced::{
    Background, Color, Font, Theme,
    font::{Family, Stretch, Style, Weight},
    widget::button,
};

/// Style for navigation menu buttons - white background with black text.
pub fn menu_button_style(_: &Theme, _: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(Color::from_rgb(1.0, 1.0, 1.0))),
        text_color: Color::from_rgb(0.0, 0.0, 0.0),
        ..Default::default()
    }
}

/// Style for timer buttons in ready state - orange background.
pub fn timer_button_ready_style(_: &Theme, _: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(Color::from_rgb(1.0, 0.5, 0.0))),
        text_color: Color::from_rgb(1.0, 1.0, 1.0),
        ..Default::default()
    }
}

/// Style for timer buttons in running state - green background.
pub fn timer_button_running_style(_: &Theme, _: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(Color::from_rgb(0.0, 0.75, 0.0))),
        text_color: Color::from_rgb(1.0, 1.0, 1.0),
        ..Default::default()
    }
}

/// Style for timer buttons in finished state - red background.
pub fn timer_button_finished_style(_: &Theme, _: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(Color::from_rgb(0.75, 0.0, 0.0))),
        text_color: Color::from_rgb(1.0, 1.0, 1.0),
        ..Default::default()
    }
}

/// Font style for category headers - bold monospace.
pub fn category_font_style() -> Font {
    Font {
        family: Family::Monospace,
        style: Style::Normal,
        weight: Weight::Bold,
        stretch: Stretch::Normal,
    }
}

/// Font style for subcategory headers - semibold monospace.
pub fn subcategory_font_style() -> Font {
    Font {
        family: Family::Monospace,
        style: Style::Normal,
        weight: Weight::Semibold,
        stretch: Stretch::Normal,
    }
}

/// Style for daily task buttons in unfinished state - orange background.
pub fn daily_button_unfinished_style(_: &Theme, _: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(Color::from_rgb(1.0, 0.5, 0.0))),
        text_color: Color::from_rgb(1.0, 1.0, 1.0),
        ..Default::default()
    }
}

/// Style for daily task buttons in finished state - green background.
pub fn daily_button_finished_style(_: &Theme, _: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(Color::from_rgb(0.0, 0.75, 0.0))),
        text_color: Color::from_rgb(1.0, 1.0, 1.0),
        ..Default::default()
    }
}
