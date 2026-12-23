use crate::shared;
use iced::alignment::Horizontal;
use iced::widget::{Column, button, column, row, space, text};
use iced::{Element, Length};

type LocalMessage = shared::PageListMessage;

pub struct ListPage;

impl ListPage {
    pub fn new() -> Self {
        Self
    }
}

impl shared::Page for ListPage {
    // Event handing states
    fn update(&mut self, message: shared::Message) -> shared::Navigation {
        if let shared::Message::PageList(msg) = message {
            match msg {
                shared::PageListMessage::ButtonPressed => {
                    return shared::Navigation::GoMap;
                }
            }
        }
        shared::Navigation::None
    }

    // UI design states
    fn view(&self) -> iced::Element<'_, shared::Message> {
        let temp = vec!["abc", "def", "hij"];
        // github.com/iced-rs/iced/discussions/2022
        // Converts list of button names to a series of buttons
        // github.com/iced-rs/iced/discussions/2022
        let children: Vec<_> = temp
            .iter()
            .map(|x| {
                Element::new(
                    button(*x).on_press(shared::Message::PageList(LocalMessage::ButtonPressed)),
                )
            })
            .collect();

        // Adds to column
        let page = Column::with_children(children.into_iter());

        let body = row![
            column![
                space().width(Length::FillPortion(1)),
                button("To Map")
                    .on_press(shared::Message::PageList(LocalMessage::ButtonPressed))
                    .height(30.),
                button("To List")
                    .on_press(shared::Message::PageList(LocalMessage::ButtonPressed))
                    .height(30.),
                space().height(Length::FillPortion(1)),
                page,
                space().height(Length::FillPortion(5)),
            ],
            column![
                space().width(Length::FillPortion(2)),
                space().height(Length::FillPortion(5)),
                // Logo
                text("This is the List Page")
                    .width(Length::Fill)
                    .height(Length::Fixed(100.))
                    .align_x(Horizontal::Center),
                space().height(Length::FillPortion(5)),
            ]
        ]
        .into();

        body
    }
}
