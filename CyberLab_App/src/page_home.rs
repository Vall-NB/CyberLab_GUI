use crate::page_main;
use crate::shared;
use iced::Length;
use iced::alignment::Horizontal;
use iced::widget::mouse_area;
use iced::widget::{Image, button, column, row, space, text};
type Ma = shared::PageHomeMessage;

pub struct HomePage;

impl HomePage {
    pub fn new() -> Self {
        Self
    }
}

impl shared::Page for HomePage {
    // Event handing states
    fn update(&mut self, message: shared::Message) -> shared::Navigation {
        if let shared::Message::PageHome(msg) = message {
            match msg {
                shared::PageHomeMessage::ButtonPressed => {
                    return shared::Navigation::GoTo(Box::new(page_main::BodyPage::new(1)));
                }
            }
        }
        shared::Navigation::None
    }

    // UI design states
    fn view(&self) -> iced::Element<'_, shared::Message> {
        column![
            space().height(Length::FillPortion(5)),
            // Logo
            text("CyberLab")
                .width(Length::Fill)
                .height(Length::Fixed(100.))
                .align_x(Horizontal::Center),
            // Row of platforms CyberLab supports running the GUI on
            // One is toggled at a time, arrows to support more than 3.
            row![
                space().width(Length::FillPortion(20)),
                Image::new("resources/PlaceHolder_Demo_Logo.webp")
                    .width(100)
                    .height(100),
                space().width(Length::FillPortion(3)),
                mouse_area(
                    Image::new("resources/Github_Demo_Logo.webp")
                        .width(100)
                        .height(100)
                )
                .on_press(shared::Message::PageHome(Ma::ButtonPressed)),
                space().width(Length::FillPortion(3)),
                Image::new("resources/PlaceHolder_Demo_Logo.webp")
                    .width(100)
                    .height(100),
                space().width(Length::FillPortion(20)),
            ],
            space().height(Length::FillPortion(1)),
            // Button to move on to next page
            button("Start With File")
                .on_press(shared::Message::PageHome(Ma::ButtonPressed))
                .height(30.),
            space().height(Length::FillPortion(10)),
        ]
        .into()
    }
}
