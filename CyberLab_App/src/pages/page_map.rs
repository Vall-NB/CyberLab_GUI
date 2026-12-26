use crate::helpers::shared;
use iced::alignment::Horizontal;
use iced::widget::mouse_area;
use iced::widget::{Column, Image, button, column, row, rule, space, text};
use iced::{Element, Length, Point, Rectangle, Size};

type MPage = shared::PageMapMessage;

pub struct PageMap {
    map_url: String,
    device_lists: Vec<(u32, String)>,
    device_recent: Vec<(u32, String)>,
}

impl PageMap {
    pub fn new() -> Self {
        PageMap {
            map_url: "resources/PlaceHolder_Icon.png".to_owned(),
            // List of devices
            device_lists: vec![],
            device_recent: vec![],
        }
    }
}

impl shared::Page for PageMap {
    fn update(&mut self, message: shared::Message) -> shared::Navigation {
        if let shared::Message::PageMap(msg) = message {
            match msg {
                // Navigate to different pages
                shared::PageMapMessage::MapMove(dest_id) => {
                    return shared::Navigation::NavTerminals(dest_id);
                }
                shared::PageMapMessage::MoveMap => {}
                shared::PageMapMessage::MoveList => return shared::Navigation::GoList,

                // Changes the display of the map, To be completed
                shared::PageMapMessage::ChangeMap => {
                    self.map_url = "resources/PlaceHolder_Demo_Logo.webp".to_owned();
                    // return shared::Navigation::GoTo(Box::new(PageMap::new(self.id + 1)));
                }

                // Updates to navigation lists
                shared::PageMapMessage::UpdateList(vect) => {
                    self.device_lists = vect;
                }

                shared::PageMapMessage::UpdateRecent(vect) => {
                    self.device_recent = vect;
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
            .device_recent
            .iter()
            .map(|x| {
                Element::new(
                    button(x.1.as_str())
                        .width(Length::Fill)
                        .on_press(shared::Message::PageMap(MPage::MapMove(x.0))),
                )
            })
            .collect();

        let total_lists: Vec<_> = self
            .device_lists
            .iter()
            .map(|x| {
                Element::new(
                    button(x.1.as_str())
                        .width(Length::Fill)
                        .on_press(shared::Message::PageMap(MPage::MapMove(x.0))),
                )
            })
            .collect();

        // Adds to column
        let recent_list = Column::with_children(children.into_iter());
        let full_list: Column<'_, shared::Message> = Column::with_children(total_lists.into_iter());

        let body = column![
            row![
                space().height(Length::FillPortion(1)),
                // Top Left quadrent here
                column![
                    text("Server status will go here").align_x(Horizontal::Center),
                    text("Server Info will go here").align_x(Horizontal::Center),
                    space().width(Length::FillPortion(1)),
                    space().height(Length::FillPortion(1)),
                ],
                rule::vertical(2),
                // Top Right Quadrant here
                column![
                    space().width(Length::FillPortion(2)),
                    space().height(Length::FillPortion(5)),
                    // Logo
                    text("This is the Map Page")
                        .width(Length::Fill)
                        .height(Length::Fixed(100.))
                        .align_x(Horizontal::Center),
                    rule::horizontal(2),
                ]
            ],
            rule::horizontal(2),
            row![
                space().height(Length::FillPortion(3)),
                // Bottom Left Quadrant here
                column![
                    button("To Map")
                        .on_press(shared::Message::PageMap(MPage::MoveMap))
                        .height(30.)
                        .width(Length::Fill),
                    button("To List")
                        .on_press(shared::Message::PageMap(MPage::MoveList))
                        .height(30.)
                        .width(Length::Fill),
                    space().height(30.),
                    recent_list,
                    // Spacing
                    space().width(Length::FillPortion(1)),
                    space().height(Length::FillPortion(5)),
                ],
                rule::vertical(2),
                // Bottom Right Quadrant here
                column![
                    space().width(Length::FillPortion(2)),
                    full_list,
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
        ]
        .into();

        body
    }
}
