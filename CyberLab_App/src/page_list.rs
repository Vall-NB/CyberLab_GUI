use crate::page_main;
use crate::shared;
use iced::Length;
use iced::alignment::Horizontal;
use iced::widget::mouse_area;
use iced::widget::{Image, button, column, row, space, text};
type Ma = shared::PageHomeMessage;

pub struct HomePage;

impl ListPage {
    pub fn new() -> Self {
        Self
    }
}

impl shared::Page for ListPage {
    // Event handing states
    fn update(&mut self, message: shared::Message) -> shared::Navigation {
        if let shared::Message::PageA(msg) = message {
            match msg {
                shared::PageHomeMessage::ButtonPressed => {
                    return shared::Navigation::GoTo(Box::new(page_main::BodyPage::new(1)));
                }
            }
        }
        shared::Navigation::None
    }

    // UI design states
    fn view(&self) -> iced::Element<'_, shared::Message> {
        row![
            column![b],
            column![
                space().height(Length::FillPortion(5)),
                // Logo
                text("Work In Process")
                    .width(Length::Fill)
                    .height(Length::Fixed(100.))
                    .align_x(Horizontal::Center),
            ]
        ]
        .into()
    }
}
