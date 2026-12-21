use std::vec;

use crate::{page_home, shared, topologyread};
use iced::alignment::Horizontal;
use iced::widget::{Button, Column, Image, button, column, row, space, text};
use iced::widget::{keyed_column, mouse_area};
use iced::{Element, Length, Point, Rectangle, Size};

type MPage = shared::PageMapMessage;

pub struct PageMap {
    map_url: String,
    device_lists: Vec<String>,
}

impl PageMap {
    pub fn new() -> Self {
        PageMap {
            map_url: "resources/PlaceHolder_Icon.png".to_owned(),
            device_lists: topologyread::get_list(),
        }
    }
}

impl shared::Page for PageMap {
    fn update(&mut self, message: shared::Message) -> shared::Navigation {
        if let shared::Message::PageMap(msg) = message {
            match msg {
                shared::PageMapMessage::MapMove(0_u32..=u32::MAX) => {
                    return shared::Navigation::NavTerminals;
                }
                shared::PageMapMessage::MoveMap => {}
                shared::PageMapMessage::MoveList => {}
                shared::PageMapMessage::ChangeMap => {
                    self.map_url = "resources/PlaceHolder_Demo_Logo.webp".to_owned();
                    // return shared::Navigation::GoTo(Box::new(PageMap::new(self.id + 1)));
                }
            }
        }
        shared::Navigation::None
    }

    fn view(&self) -> iced::Element<'_, shared::Message> {
        // github.com/iced-rs/iced/discussions/2022
        // Converts list of button names to a series of buttons
        // github.com/iced-rs/iced/discussions/2022
        let children: Vec<_> = self
            .device_lists
            .iter()
            .map(|x| {
                Element::new(
                    button(x.as_str()).on_press(shared::Message::PageMap((MPage::MapMove(0)))),
                )
            })
            .collect();

        // Adds to column
        let page = Column::with_children(children.into_iter());

        let body = row![
            column![
                space().width(Length::FillPortion(1)),
                button("To Map")
                    .on_press(shared::Message::PageMap(MPage::MoveMap))
                    .height(30.),
                button("To List")
                    .on_press(shared::Message::PageMap(MPage::MoveList))
                    .height(30.),
                space().height(Length::FillPortion(1)),
                page,
                space().height(Length::FillPortion(5)),
            ],
            column![
                space().width(Length::FillPortion(2)),
                space().height(Length::FillPortion(5)),
                // Logo
                text("This is the Map Page")
                    .width(Length::Fill)
                    .height(Length::Fixed(100.))
                    .align_x(Horizontal::Center),
                mouse_area(
                    Image::new(&self.map_url)
                        .crop(
                            Rectangle::new(Point::new(20., 20.), Size::new(20., 20.))
                                .snap()
                                .unwrap()
                        )
                        .width(100)
                        .height(100)
                )
                .on_press(shared::Message::PageMap(MPage::ChangeMap)),
                space().height(Length::FillPortion(5)),
            ]
        ]
        .into();

        body
    }
}
