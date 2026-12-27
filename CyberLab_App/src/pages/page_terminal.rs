use crate::helpers::shared;
use crate::helpers::shared::Navigation::None;
use iced::Element;
use iced::Length;
use iced::alignment::Horizontal;
use iced::wgpu::wgc::command;
use iced::widget::column;
use iced::widget::mouse_area;
use iced::widget::text;
use iced::widget::text_input;
use iced::widget::{Column, button, row, rule, space};
use pseudoterminal::CommandExt;
use pseudoterminal::sync::Terminal;
use std::io::Error;
use std::io::Result;
use std::io::Write;
use std::process::Command;

pub struct TerminalPage {
    id: u64,
    times_accesed: u64,
    device_recent: Vec<(u32, String)>,
    terminal: Result<Terminal>,
    terminal_input: String,
}

impl TerminalPage {
    pub fn new(new_id: u64) -> Self {
        Self {
            terminal_input: "".to_owned(),
            id: new_id,
            times_accesed: 0,
            device_recent: vec![],
            terminal: Command::new("bash").spawn_terminal(),
        }
    }
}

impl shared::Page for TerminalPage {
    // Event handing states
    fn update(&mut self, message: shared::Message) -> shared::Navigation {
        if let shared::Message::PageTerminal(msg) = message {
            match msg {
                shared::PageTerminalMessage::TerminalToMap => {
                    self.times_accesed = self.times_accesed + 1;
                    return shared::Navigation::GoMap;
                }
                shared::PageTerminalMessage::TerminalToList => {
                    self.times_accesed = self.times_accesed + 1;
                    return shared::Navigation::GoList;
                }
                shared::PageTerminalMessage::TerminalToTerminal(a) => {
                    self.times_accesed = self.times_accesed + 1;
                    return shared::Navigation::NavTerminals(a);
                }
                shared::PageTerminalMessage::UpdateRecent(list_arr) => {
                    self.device_recent = list_arr;
                }
                shared::PageTerminalMessage::UpdateString(str) => {
                    self.terminal_input = str;
                }
                shared::PageTerminalMessage::SubmitTerminal => {
                    let mut tempt_term = std::mem::replace(
                        &mut self.terminal,
                        Command::new("bash").spawn_terminal(),
                    );
                    tempt_term = match tempt_term {
                        Ok(mut term) => {
                            term.terminal_in
                                .as_mut()
                                .unwrap()
                                .write_all(self.terminal_input.clone().as_bytes());
                            Ok(term)
                        }

                        Err(e) => Err(e),
                    };

                    self.terminal = tempt_term;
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
                Element::new(button(x.1.as_str()).width(Length::Fill).on_press(
                    shared::Message::PageTerminal(shared::PageTerminalMessage::TerminalToTerminal(
                        x.0,
                    )),
                ))
            })
            .collect();
        let recent_list = Column::with_children(children.into_iter());

        let num = self.times_accesed;
        let num2 = self.id;

        let body = column![
            row![
                space().height(Length::FillPortion(1)),
                // Top Left quadrent here
                column![column![space().width(Length::FillPortion(1))]],
                rule::vertical(2),
                // Top Right quadrent here
                column![space().width(Length::FillPortion(2))],
                text("This is a terminal page"),
            ],
            rule::horizontal(2),
            row![
                space().height(Length::FillPortion(3)),
                // Top Right quadrent here
                column![
                    button("To Map")
                        .on_press(shared::Message::PageTerminal(
                            shared::PageTerminalMessage::TerminalToMap
                        ))
                        .height(30.)
                        .width(Length::Fill),
                    button("To List")
                        .on_press(shared::Message::PageTerminal(
                            shared::PageTerminalMessage::TerminalToList
                        ))
                        .height(30.)
                        .width(Length::Fill),
                    space().height(30.),
                    recent_list,
                    // Spacing
                    space().width(Length::FillPortion(1)),
                    space().height(Length::FillPortion(5)),
                ],
                rule::vertical(2),
                // Bottom Right quadrent here
                column![
                    space().width(Length::FillPortion(2)),
                    text(format!("{num2}")),
                    // Sample Text
                    mouse_area(
                        text(format!("{num}"))
                            .width(Length::Fill)
                            .height(Length::Fixed(100.))
                            .align_x(Horizontal::Center),
                    ),
                    // .on_press(shared::Message::PageTerminal(shared::PageTerminalMessage,)),
                    space().height(Length::FillPortion(1)),
                    row![
                        /*
                        text_input("terminal input", self.terminal_input)
                            .on_input(shared::PageTerminalMessage::UpdateString)
                            .width(Length::Fill),
                        */
                        button("->")
                            .on_press(shared::Message::PageTerminal(
                                shared::PageTerminalMessage::SubmitTerminal
                            ))
                            .width(200)
                    ]
                ]
            ]
        ]
        .into();

        body
    }
}
