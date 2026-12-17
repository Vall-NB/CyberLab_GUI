use crate::shared;
use iced::widget::{button, column, row, text};

type Mb = shared::PageLoadMessage;

pub struct BodyPage {
    id: u32,
}

impl BodyPage {
    pub fn new(id: u32) -> Self {
        Self { id }
    }
}

impl shared::Page for BodyPage {
    fn update(&mut self, message: shared::Message) -> shared::Navigation {
        if let shared::Message::PageLoad(msg) = message {
            match msg {
                shared::PageLoadMessage::BackButtonPressed => return shared::Navigation::Back,
                shared::PageLoadMessage::NextButtonPressed => return shared::Navigation::Back,
                /*
                shared::PageLoadMessage::NextButtonPressed => {
                    return shared::Navigation::GoTo(Box::new(BodyPage::new(self.id + 1)));
                }
                */
            }
        }
        shared::Navigation::None
    }

    fn view(&self) -> iced::Element<'_, shared::Message> {
        let mut var = self.id;

        if self.id % 2 == 0 {
            var = self.id * 2;
        }

        column![
            text(var),
            row![
                button("Back").on_press(shared::Message::PageLoad(Mb::BackButtonPressed)),
                button("Next").on_press(shared::Message::PageLoad(Mb::NextButtonPressed)),
            ],
        ]
        .into()
    }
}
