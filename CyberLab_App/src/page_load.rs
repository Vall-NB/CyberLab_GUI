use crate::page_map;
use crate::shared;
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
        /*
        let mut var = self.id;

        if self.id % 2 == 0 {
            var = self.id * 2;
        }
        */
        column![
            // text(var),
            row![
                button("Back").on_press(shared::Message::PageLoad(Mb::BackButtonPressed)),
                button("Next").on_press(shared::Message::PageLoad(Mb::NextButtonPressed)),
            ],
        ]
        .into()
    }
}
