use std::vec;

use crate::helpers::shared;
use iced::widget::{Button, Column, Row, mouse_area};
use iced::widget::{Image, column, row, space};
use iced::{Element, Length, Rotation};

type Ma = shared::PageHomeMessage;

pub struct HomePage {
    selected_mechanism: bool,
    // github_path: String,
    carousel_display: Vec<(String, String)>,
}

impl HomePage {
    pub fn new(range_disp_options: Vec<(String, String)>) -> Self {
        Self {
            selected_mechanism: false,
            // github_path: "resources/Github_Demo_Logo.webp".to_owned(),
            carousel_display: range_disp_options,
        }
    }
}

impl shared::Page for HomePage {
    // Event handing states
    fn update(&mut self, message: shared::Message) -> shared::Navigation {
        if let shared::Message::PageHome(msg) = message {
            match msg {
                shared::PageHomeMessage::ButtonPressed => return shared::Navigation::GoLoad,
                shared::PageHomeMessage::SelectArchetype(_dummy_val) => {
                    self.selected_mechanism = true;
                }
                shared::PageHomeMessage::UpdateDisplay(updated_carousel) => {
                    self.carousel_display = updated_carousel;
                }
                shared::PageHomeMessage::ScrollCarousel => {}
            }
        }
        shared::Navigation::None
    }

    // UI design states
    fn view(&self) -> iced::Element<'_, shared::Message> {
        let pos = vec![
            shared::SelectOpt::LEFT,
            shared::SelectOpt::MIDDLE,
            shared::SelectOpt::RIGHT,
        ];

        let combined = pos.iter().zip(self.carousel_display.clone());

        let children: Vec<_> = combined
            .map(|x| {
                Element::from(
                    mouse_area(
                        Image::new(x.1.1.clone())
                            .content_fit(iced::ContentFit::Fill)
                            .width(100)
                            .height(100),
                    )
                    .on_press(shared::Message::PageHome(
                        shared::PageHomeMessage::SelectArchetype((*x.0).clone()),
                    )),
                )
            })
            .collect();
        // let range_opts: Column<'_, shared::Message> = Column::with_children(children.into_iter());
        let range_opts: Row<'_, shared::Message> = Row::with_children(children.into_iter());

        let mut proceed_button: Button<'_, shared::Message> =
            Button::new("Start With File").height(30);

        // Only enables Button if a page method is selected
        if self.selected_mechanism {
            proceed_button = proceed_button.on_press(shared::Message::PageHome(Ma::ButtonPressed));
        }

        column![
            space().height(Length::FillPortion(3)),
            // Logo
            row![
                space().width(Length::FillPortion(1)),
                Image::new("resources/img/Icon.png"),
                space().width(Length::FillPortion(1)),
            ],
            space().height(Length::FillPortion(2)),
            // Row of platforms CyberLab supports running the GUI on
            // One is toggled at a time, arrows to support more than 3.
            row![
                space().width(Length::FillPortion(10)),
                mouse_area(
                    Image::new("resources/img/navigation_button.png")
                        .content_fit(iced::ContentFit::Fill)
                        .width(100)
                        .height(100),
                )
                .on_press(shared::Message::PageHome(
                    shared::PageHomeMessage::ScrollCarousel
                )),
                space().width(Length::FillPortion(1)),
                range_opts,
                space().width(Length::FillPortion(1)),
                mouse_area(
                    Image::new("resources/img/navigation_button.png")
                        .rotation(Rotation::Solid(iced::Radians::PI))
                        .content_fit(iced::ContentFit::Fill)
                        .width(100)
                        .height(100),
                )
                .on_press(shared::Message::PageHome(
                    shared::PageHomeMessage::ScrollCarousel
                )),
                space().width(Length::FillPortion(10)),
            ],
            space().height(Length::FillPortion(1)),
            // Button to move on to next page
            row![
                space().width(Length::FillPortion(1)),
                proceed_button,
                space().width(Length::FillPortion(1))
            ],
            space().height(Length::FillPortion(5)),
        ]
        .into()
    }
}
