use crate::{page_home, shared};
use iced::alignment::Horizontal;
use iced::widget::{Column, Image, button, column, row, space, text};
use iced::widget::{keyed_column, mouse_area};
use iced::{Element, Length, Point, Rectangle, Size};

type MPage = shared::PageMapMessage;

pub struct PageMap {
    id: u32,
    map_url: String,
}

impl PageMap {
    pub fn new(id: u32) -> Self {
        PageMap {
            id: id,
            map_url: "resources/PlaceHolder_Icon.png".to_owned(),
        }
    }
}

impl shared::Page for PageMap {
    fn update(&mut self, message: shared::Message) -> shared::Navigation {
        if let shared::Message::PageMap(msg) = message {
            match msg {
                shared::PageMapMessage::MapMove(0) => return shared::Navigation::Back,
                shared::PageMapMessage::MapMove(1_u32..=u32::MAX) => {
                    return shared::Navigation::Back;
                }

                shared::PageMapMessage::ChangeMap => {
                    self.map_url = "resources/PlaceHolder_Demo_Logo.webp".to_owned();
                    // return shared::Navigation::GoTo(Box::new(PageMap::new(self.id + 1)));
                }
            }
        }
        shared::Navigation::None
    }

    fn view(&self) -> iced::Element<'_, shared::Message> {
        let mut page = Column::new();
        // let sampleArr: [&str; 5] = ["Widget 1", "Widget2", "Widget3", "Widget4", "Widget5"];

        /*
        let mut countVar = 0;
        let page = loop {
            match page {
                Column. => page.push(button("Test")),
            };

            if countVar == 4 {
                break page;
            }
            countVar = countVar + 1;
        };
        */

        let body = row![
            column![
                button("To Map")
                    .on_press(shared::Message::PageMap(MPage::MapMove(0)))
                    .height(30.),
                button("To List")
                    .on_press(shared::Message::PageMap(MPage::MapMove(1)))
                    .height(30.),
            ],
            column![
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
        ];

        page.push(body).into()
    }
}
