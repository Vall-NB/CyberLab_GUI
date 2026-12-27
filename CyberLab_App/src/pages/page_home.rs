use crate::helpers::shared;
use iced::Length;
use iced::alignment::Horizontal;
use iced::widget::{Button, mouse_area};
use iced::widget::{Column, Image, column, row, space, text};

type Ma = shared::PageHomeMessage;

pub struct HomePage {
    selected_mechanism: bool,
    github_path: String,
    carousel_display: Vec<(String, String)>,
}

impl HomePage {
    pub fn new(range_disp_options: Vec<(String, String)>) -> Self {
        Self {
            selected_mechanism: false,
            github_path: "resources/Github_Demo_Logo.webp".to_owned(),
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
        /*
        let children: Vec<_> = self
            .carousel_display
            .iter()
            .map(|x| {
                Image::new(x.1)
                    .content_fit(iced::ContentFit::Fill)
                    .width(100)
                    .height(100)
                /*
                mouse_area(
                    Image::new(x.1)
                        .content_fit(iced::ContentFit::Fill)
                        .width(100)
                        .height(100),
                )
                .on_press(shared::Message::PageHome(Ma::SelectArchetype))
                */
            })
            .collect();
        let range_opts = Column::with_children(children.into_iter());
        */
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
            /*
            text("CyberLab")
                .width(Length::Fill)
                .height(Length::Fixed(100.))
                .align_x(Horizontal::Center),
                */
            // Row of platforms CyberLab supports running the GUI on
            // One is toggled at a time, arrows to support more than 3.
            row![
                space().width(Length::FillPortion(20)),
                // range_opts,
                Button::new("tempButton")
                    .height(30)
                    .on_press(shared::Message::PageHome(Ma::SelectArchetype)),
                space().width(Length::FillPortion(20)),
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
