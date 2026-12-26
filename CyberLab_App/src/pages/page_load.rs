use crate::helpers::shared;
use iced::widget::{button, column, row, text};

type Mb = shared::PageLoadMessage;

pub struct LoadPage {}

impl LoadPage {
    pub fn new() -> Self {
        Self {}
    }
}

impl shared::Page for LoadPage {
    fn update(&mut self, message: shared::Message) -> shared::Navigation {
        if let shared::Message::PageLoad(msg) = message {
            match msg {
                shared::PageLoadMessage::BackButtonPressed => return shared::Navigation::GoHome,

                shared::PageLoadMessage::NextButtonPressed => {
                    return shared::Navigation::GoMap;
                }
            }
        }
        shared::Navigation::None
    }

    fn view(&self) -> iced::Element<'_, shared::Message> {
        column![
            text("WIP Loading Page"),
            row![
                button("Back").on_press(shared::Message::PageLoad(Mb::BackButtonPressed)),
                button("Next").on_press(shared::Message::PageLoad(Mb::NextButtonPressed)),
            ],
        ]
        .into()
    }
}
