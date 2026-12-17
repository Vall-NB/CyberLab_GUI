use crate::page_main;
use crate::shared;
use iced::Length;
use iced::alignment::Horizontal;
use iced::widget::{button, column, row, space, text};
type Ma = shared::PageHomeMessage;

pub struct HomePage;

impl HomePage {
    pub fn new() -> Self {
        Self
    }
}

impl shared::Page for HomePage {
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
        column![
            space().height(Length::FillPortion(1)),
            text("CyberLab")
                .width(Length::Fill)
                .height(Length::Fixed(100.))
                .align_x(Horizontal::Center),
            button("Next")
                .on_press(shared::Message::PageA(Ma::ButtonPressed))
                .height(30.),
            space().height(Length::FillPortion(2)),
        ]
        .into()
    }
}
