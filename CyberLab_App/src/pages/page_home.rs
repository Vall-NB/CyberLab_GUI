use crate::helpers::shared;
use iced::Length;
use iced::alignment::Horizontal;
use iced::widget::{Button, mouse_area};
use iced::widget::{Image, column, row, space, text};
type Ma = shared::PageHomeMessage;

pub struct HomePage {
    selected_mechanism: bool,
    github_path: String,
}

impl HomePage {
    pub fn new() -> Self {
        Self {
            selected_mechanism: false,
            github_path: "resources/Github_Demo_Logo.webp".to_owned(),
        }
    }
}

impl shared::Page for HomePage {
    // Event handing states
    fn update(&mut self, message: shared::Message) -> shared::Navigation {
        if let shared::Message::PageHome(msg) = message {
            match msg {
                shared::PageHomeMessage::ButtonPressed => return shared::Navigation::GoLoad,
                shared::PageHomeMessage::SelectArchetype => {
                    self.selected_mechanism = true;
                    self.github_path = "resources/img/display_opt.png".to_owned();
                }
            }
        }
        shared::Navigation::None
    }

    // UI design states
    fn view(&self) -> iced::Element<'_, shared::Message> {
        let mut proceed_button: Button<'_, shared::Message> =
            Button::new("Start With File").height(30);

        // Only enables Button if a page method is selected
        if self.selected_mechanism {
            proceed_button = proceed_button.on_press(shared::Message::PageHome(Ma::ButtonPressed));
        }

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
                    Image::new(self.github_path.clone())
                        .content_fit(iced::ContentFit::Fill)
                        .width(100)
                        .height(100)
                )
                .on_press(shared::Message::PageHome(Ma::SelectArchetype)),
                space().width(Length::FillPortion(3)),
                Image::new("resources/PlaceHolder_Demo_Logo.webp")
                    .width(100)
                    .height(100),
                space().width(Length::FillPortion(20)),
            ],
            space().height(Length::FillPortion(1)),
            // Button to move on to next page
            row![
                space().width(Length::FillPortion(1)),
                proceed_button,
                space().width(Length::FillPortion(1))
            ],
            space().height(Length::FillPortion(10)),
        ]
        .into()
    }
}
