//! # New Daily Component
//!
//! Provides the UI for creating new daily tasks, including input fields for title, category, and subcategory.

use iced::{
    Alignment::Center,
    Element,
    Length::Fill,
    widget::{Column, button, text, text_input},
};

use super::{Message, layout::main_layout, style::menu_button_style};

/// State for the create daily page, holding the current input values.
#[derive(Default, Debug, Clone)]
pub struct CreateDailyState {
    new_title: Option<String>,
    new_category: Option<String>,
    new_subcategory: Option<String>,
}

impl CreateDailyState {
    /// Returns the current title input value, or empty string if none.
    pub fn new_title(&self) -> &str {
        self.new_title.as_deref().unwrap_or("")
    }

    /// Returns the current category input value, or empty string if none.
    pub fn new_category(&self) -> &str {
        self.new_category.as_deref().unwrap_or("")
    }

    /// Returns the current subcategory input value, if any.
    pub fn new_subcategory(&self) -> Option<&str> {
        self.new_subcategory.as_deref()
    }

    /// Takes ownership of the title input, clearing it from state.
    pub fn take_new_title(&mut self) -> Option<String> {
        self.new_title.take()
    }

    /// Takes ownership of the category input, clearing it from state.
    pub fn take_new_category(&mut self) -> Option<String> {
        self.new_category.take()
    }

    /// Takes ownership of the subcategory input, clearing it from state.
    pub fn take_new_subcategory(&mut self) -> Option<String> {
        self.new_subcategory.take()
    }

    /// Sets the title input value.
    pub fn set_new_title(&mut self, title: String) {
        self.new_title = Some(title);
    }

    /// Sets the category input value.
    pub fn set_new_category(&mut self, category: String) {
        self.new_category = Some(category);
    }

    /// Sets the subcategory input value.
    pub fn set_new_subcategory(&mut self, subcategory: Option<String>) {
        self.new_subcategory = subcategory;
    }
}

/// Renders the create daily page with input fields for title, category, and subcategory, and a submit button.
pub fn create_daily_page<'a>(
    new_title: &str,
    new_category: &str,
    new_subcategory: Option<&str>,
) -> impl Into<Element<'a, Message>> {
    let title_text = text("Введите название:").width(Fill);
    let title_input = text_input("Крутое задание", new_title)
        .width(Fill)
        .on_input(Message::NewDailyTitle);

    let category_text = text("Введите категорию:").width(Fill);
    let category_input = text_input("Разное", new_category)
        .width(Fill)
        .on_input(Message::NewDailyCategory);

    let subcategory_text = text("Введите подкатегорию:").width(Fill);
    let subcategory_input = text_input("", new_subcategory.unwrap_or(""))
        .width(Fill)
        .on_input(Message::NewDailySubcategory);

    let submit_button = button("Создать")
        .width(Fill)
        .on_press(Message::AddDaily)
        .style(menu_button_style);

    let new_daily_column = Column::new()
        .spacing(16)
        .align_x(Center)
        .max_width(420)
        .push(title_text)
        .push(title_input)
        .push(category_text)
        .push(category_input)
        .push(subcategory_text)
        .push(subcategory_input)
        .push(submit_button);

    main_layout(new_daily_column)
}
