use crate::helpers::shared;
use iced::Element;
use iced::Length;
use iced::alignment::Horizontal;
use iced::widget::column;
use iced::widget::mouse_area;
use iced::widget::text;
use iced::widget::{Column, button, row, rule, space, text_input};
use pseudoterminal::CommandExt;
use pseudoterminal::sync::Terminal;
use std::io::Read;
use std::io::Result;
use std::io::Write;
use std::process::Command;

pub struct TerminalPage {
    id: u64,
    times_accesed: u64,
    device_recent: Vec<(u32, String)>,
    terminal: Result<Terminal>,
    terminal_input: String,
    terminal_output: String,
}

impl TerminalPage {
    pub fn new(new_id: u64) -> Self {
        Self {
            terminal_input: "".to_owned(),
            id: new_id,
            times_accesed: 0,
            device_recent: vec![],
            terminal: Command::new("bash").spawn_terminal(),
            terminal_output: "".to_owned(),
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
                    // Claim ownership of the terminal temporarily
                    let mut tempt_term = std::mem::replace(
                        &mut self.terminal,
                        Command::new("bash").spawn_terminal(),
                    );

                    // If replace successful
                    tempt_term = match tempt_term {
                        Ok(mut term) => {
                            // Copy the string in the terminal input
                            let mut pushed = self.terminal_input.clone();
                            pushed.push_str("\n");

                            // Push command to terminal
                            let _result = term
                                .terminal_in
                                .as_mut()
                                .unwrap()
                                .write_all(&pushed.as_bytes());

                            let mut buf = [0u8; 1024];

                            // read data
                            let _bytes_read = term.terminal_out.as_mut().unwrap().read(&mut buf);

                            // Reads output
                            match str::from_utf8(&buf) {
                                Ok(a) => self.terminal_output = a.to_owned(),
                                Err(a) => {}
                            }

                            // Returns control of terminal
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
        // Collects list of recently accessed elements for use.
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

        // Default test code
        let num = self.times_accesed;
        let num2 = self.id;

        let term_out = self.terminal_output.clone();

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
                    space().height(Length::FillPortion(1)),
                    // Terminal output is displayed here.
                    text(format!("{term_out}")),
                    space().height(Length::FillPortion(1)),
                    row![
                        // Text input for terminal inputs
                        text_input("terminal input", self.terminal_input.clone().as_str())
                            .on_input(|s| shared::Message::PageTerminal(
                                shared::PageTerminalMessage::UpdateString(s)
                            ))
                            .width(Length::Fill),
                        // Button to suybmit terminal input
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
