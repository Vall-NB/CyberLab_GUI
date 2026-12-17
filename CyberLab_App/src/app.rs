use crate::page_home;
use crate::shared;
use std::vec;

use iced::Task;

// Application of CyberLabApp
// Handles messages and states

pub struct CyberLabApp {
    // Vector of pages to retain states
    pages: Vec<Box<dyn shared::Page>>,
}

impl CyberLabApp {
    pub fn new() -> (Self, Task<shared::Message>) {
        (
            Self {
                pages: vec![Box::new(page_home::HomePage::new())],
            },
            Task::none(),
        )
    }

    pub fn update(&mut self, message: shared::Message) {
        let navigation = self.pages.last_mut().unwrap().update(message);
        match navigation {
            shared::Navigation::GoTo(p) => self.pages.push(p),
            shared::Navigation::Back => {
                if self.pages.len() > 1 {
                    self.pages.pop();
                }
            }
            shared::Navigation::None => {}
        }
    }

    pub fn view(&self) -> iced::Element<'_, shared::Message> {
        self.pages.last().unwrap().view()
    }
}
