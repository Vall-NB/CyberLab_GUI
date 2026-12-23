use crate::shared::PageMapMessage;
use crate::{shared, topology_read};
use iced::alignment::Horizontal;
use iced::widget::mouse_area;
use iced::widget::{Column, Image, button, column, row, space, text};
use iced::{Element, Length, Point, Rectangle, Size};

type MPage = shared::PageMapMessage;

pub struct PageMap {
    map_url: String,
    device_lists: Vec<(u32, String)>,
}

impl PageMap {
    pub fn new() -> Self {
        PageMap {
            map_url: "resources/PlaceHolder_Icon.png".to_owned(),
            device_lists: vec![
                (0, "Button A".to_owned()),
                (1, "Button B".to_owned()),
                (2, "Button C".to_owned()),
            ],
        }
    }
}

impl shared::Page for PageMap {
    fn update(&mut self, message: shared::Message) -> shared::Navigation {
        if let shared::Message::PageMap(msg) = message {
            match msg {
                shared::PageMapMessage::MapMove(dest_id) => {
                    return shared::Navigation::NavTerminals(dest_id);
                }
                shared::PageMapMessage::MoveMap => {}
                shared::PageMapMessage::MoveList => return shared::Navigation::GoList,
                shared::PageMapMessage::ChangeMap => {
                    self.map_url = "resources/PlaceHolder_Demo_Logo.webp".to_owned();
                    // return shared::Navigation::GoTo(Box::new(PageMap::new(self.id + 1)));
                }
                shared::PageMapMessage::UpdateList(vect) => {
                    self.device_lists = vect;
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
                    button(x.1.as_str()).on_press(shared::Message::PageMap(MPage::MapMove(x.0))),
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
