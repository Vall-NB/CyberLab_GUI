use crate::page_home;
use crate::page_load;
use crate::page_map;
use crate::page_terminal;
use crate::shared;
use std::vec;

use iced::Task;

// Application of CyberLabApp
// Handles messages and states
enum CurrentDisplay {
    Home,
    Load,
    Map,
    Terminal,
}

pub struct CyberLabApp {
    // Vector of pages to retain states
    pages: Vec<Box<dyn shared::Page>>,

    // Set of static pages
    home_page: Box<dyn shared::Page>,
    load_page: Box<dyn shared::Page>,
    // list_page: Box<dyn shared::Page>,
    map_page: Box<dyn shared::Page>,

    // toggles which page should be diplayed currently
    current_page: CurrentDisplay,
}

impl CyberLabApp {
    pub fn new() -> (Self, Task<shared::Message>) {
        (
            Self {
                pages: vec![],
                home_page: Box::new(page_home::HomePage::new()),
                load_page: Box::new(page_load::LoadPage::new()),
                // list_page: Box::new(page_home::ListPage::new()),
                map_page: Box::new(page_map::PageMap::new()),
                current_page: CurrentDisplay::Home,
            },
            Task::none(),
        )
    }

    pub fn update(&mut self, message: shared::Message) {
        let navigation;
        match self.current_page {
            CurrentDisplay::Home => navigation = self.home_page.update(message),
            CurrentDisplay::Load => navigation = self.load_page.update(message),
            CurrentDisplay::Map => navigation = self.map_page.update(message),
            CurrentDisplay::Terminal => navigation = self.pages[0].update(message),
        }

        match navigation {
            shared::Navigation::NavTerminals => {
                if self.pages.len() == 0 {
                    self.pages
                        .push(Box::new(page_terminal::TerminalPage::new(0)));
                }

                self.current_page = CurrentDisplay::Terminal;
            }

            shared::Navigation::GoTo(p) => self.pages.push(p),
            shared::Navigation::Back => {
                if self.pages.len() > 1 {
                    self.pages.pop();
                }
            }
            shared::Navigation::GoHome => self.current_page = CurrentDisplay::Home,
            shared::Navigation::GoLoad => self.current_page = CurrentDisplay::Load,
            shared::Navigation::GoMap => self.current_page = CurrentDisplay::Map,
            shared::Navigation::GoList => {}
            shared::Navigation::None => {}
        }
    }

    pub fn view(&self) -> iced::Element<'_, shared::Message> {
        match self.current_page {
            CurrentDisplay::Home => return self.home_page.view(),
            CurrentDisplay::Load => return self.load_page.view(),
            CurrentDisplay::Map => return self.map_page.view(),
            CurrentDisplay::Terminal => return self.pages[0].view(),
        }
    }
}
