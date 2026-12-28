use crate::helpers::shared;
use iced::alignment::Horizontal;
use iced::widget::{Column, button, column, row, rule, scrollable, space, text};
use iced::{Element, Length};

type LocalMessage = shared::PageListMessage;

pub struct ListPage {
    device_lists: Vec<(u32, String)>,
    device_recent: Vec<(u32, String)>,
}

impl ListPage {
    pub fn new() -> Self {
        Self {
            device_lists: vec![],
            device_recent: vec![],
        }
    }
}

impl shared::Page for ListPage {
    // Event handing states
    fn update(&mut self, message: shared::Message) -> shared::Navigation {
        if let shared::Message::PageList(msg) = message {
            match msg {
                // Navigates to specific pages
                shared::PageListMessage::ListToMap => return shared::Navigation::GoMap,
                shared::PageListMessage::ListToList => {}
                shared::PageListMessage::ListToTerminal(id) => {
                    return shared::Navigation::NavTerminals(id);
                }

                // Updated navigation data
                shared::PageListMessage::UpdateList(list_vec) => {
                    self.device_lists = list_vec;
                }
                shared::PageListMessage::UpdateRecent(list_vec) => {
                    self.device_recent = list_vec;
                }
            }
        }
        shared::Navigation::None
    }

    // UI design states
    fn view(&self) -> iced::Element<'_, shared::Message> {
        let children: Vec<_> = self
            .device_recent
            .iter()
            .map(|x| {
                Element::new(
                    button(x.1.as_str())
                        .width(Length::Fill)
                        .on_press(shared::Message::PageList(LocalMessage::ListToTerminal(x.0))),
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
                        .on_press(shared::Message::PageList(LocalMessage::ListToTerminal(x.0))),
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
                // Bottom Left Quadrant here
                column![
                    space().width(Length::FillPortion(2)),
                    space().height(Length::FillPortion(5)),
                    // Logo
                    text("This is the List Page")
                        .width(Length::Fill)
                        .height(Length::Fixed(100.))
                        .align_x(Horizontal::Center),
                    rule::horizontal(2),
                ]
            ],
            rule::horizontal(2),
            row![
                space().height(Length::FillPortion(3)),
                // Top Right Quadrant here
                column![
                    button("To Map")
                        .on_press(shared::Message::PageList(LocalMessage::ListToMap))
                        .height(30.)
                        .width(Length::Fill),
                    button("To List")
                        .on_press(shared::Message::PageList(LocalMessage::ListToList))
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
                scrollable(column![
                    space().width(Length::FillPortion(2)),
                    full_list,
                    space().height(Length::FillPortion(5)),
                ])
            ]
        ]
        .into();

        body
    }
}
