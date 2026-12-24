use crate::shared;
use iced::Length;
use iced::alignment::Horizontal;
use iced::widget::column;
use iced::widget::mouse_area;
use iced::widget::text;
use iced::widget::{row, rule, space};

pub struct TerminalPage {
    id: u64,
    times_accesed: u64,
}

impl TerminalPage {
    pub fn new(new_id: u64) -> Self {
        Self {
            id: new_id,
            times_accesed: 0,
        }
    }
}

impl shared::Page for TerminalPage {
    // Event handing states
    fn update(&mut self, message: shared::Message) -> shared::Navigation {
        if let shared::Message::PageTerminal(msg) = message {
            match msg {
                shared::PageTerminalMessage::ButtonPRessed => {
                    self.times_accesed = self.times_accesed + 1;
                    return shared::Navigation::GoMap;
                }
            }
        }
        shared::Navigation::None
    }

    // UI design states
    fn view(&self) -> iced::Element<'_, shared::Message> {
        let num = self.times_accesed;
        let num2 = self.id;

        let body = column![
            row![
                space().height(Length::FillPortion(1)),
                column![column![space().width(Length::FillPortion(1))]],
                rule::vertical(2),
                column![space().width(Length::FillPortion(2))]
            ],
            rule::horizontal(2),
            row![
                space().height(Length::FillPortion(3)),
                column![space().width(Length::FillPortion(1))],
                rule::vertical(2),
                column![
                    space().width(Length::FillPortion(2)),
                    text(format!("{num2}")),
                    // Sample Text
                    mouse_area(
                        text(format!("{num}"))
                            .width(Length::Fill)
                            .height(Length::Fixed(100.))
                            .align_x(Horizontal::Center),
                    )
                    .on_press(shared::Message::PageTerminal(
                        shared::PageTerminalMessage::ButtonPRessed,
                    )),
                ]
            ]
        ]
        .into();

        body
    }
}
