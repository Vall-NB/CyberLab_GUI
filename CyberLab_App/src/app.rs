use crate::helpers::github_manager;
use crate::helpers::placeholder_manager;
use crate::helpers::shared;
use crate::helpers::topology_configure;
use crate::helpers::topology_read::Topology;
use crate::pages::page_home;
use crate::pages::page_list;
use crate::pages::page_load;
use crate::pages::page_map;
use crate::pages::page_terminal::TerminalPage;
use iced::Task;

// Application of CyberLabApp
// Handles messages and states
enum CurrentDisplay {
    Home,
    Load,
    Map,
    Terminal,
    List,
}

pub struct CyberLabApp {
    // Set of static pages
    home_page: Box<dyn shared::Page>,
    load_page: Box<dyn shared::Page>,
    list_page: Box<dyn shared::Page>,
    map_page: Box<dyn shared::Page>,
    terminal_page: Box<dyn shared::Page>,

    // toggles which page should be diplayed currently
    current_page: CurrentDisplay,

    // Topology List
    topology_manager: Topology,
    topology_configurer: topology_configure::TopologyConfig,
    // topology_setup: bool,
}

impl CyberLabApp {
    pub fn new() -> (Self, Task<shared::Message>) {
        let mut a = Topology::new();
        let mut b = topology_configure::TopologyConfig::new(vec![
            Box::new(placeholder_manager::PlaceholderInterface::new()),
            Box::new(github_manager::GitHubInterface::new()),
            Box::new(placeholder_manager::PlaceholderInterface::new()),
        ]);
        (
            Self {
                home_page: Box::new(page_home::HomePage::new(b.get_options())),
                load_page: Box::new(page_load::LoadPage::new()),
                list_page: Box::new(page_list::ListPage::new()),
                map_page: Box::new(page_map::PageMap::new()),
                current_page: CurrentDisplay::Home,
                terminal_page: a.claim_page(None, 0),
                topology_manager: a,
                topology_configurer: b,
                // topology_setup: false,
            },
            Task::none(),
        )
    }

    pub fn update(&mut self, message: shared::Message) {
        let navigation;

        match self.current_page {
            CurrentDisplay::Home => {
                if let shared::Message::PageHome(msg) = message.clone() {
                    match msg {
                        shared::PageHomeMessage::SelectArchetype(action_selection) => {
                            println!("TEST");
                            self.topology_configurer.select_option(action_selection);
                            let new_disp = self.topology_configurer.get_options();
                            self.home_page.update(shared::Message::PageHome(
                                shared::PageHomeMessage::UpdateDisplay(new_disp),
                            ));
                        }
                        shared::PageHomeMessage::ScrollCarousel => {
                            self.topology_configurer.cycle_left();
                            let new_disp = self.topology_configurer.get_options();
                            self.home_page.update(shared::Message::PageHome(
                                shared::PageHomeMessage::UpdateDisplay(new_disp),
                            ));
                        }
                        _ => {}
                    }
                }
                navigation = self.home_page.update(message)
            }
            CurrentDisplay::Load => navigation = self.load_page.update(message),
            CurrentDisplay::Map => navigation = self.map_page.update(message),
            CurrentDisplay::Terminal => navigation = self.terminal_page.update(message),
            CurrentDisplay::List => navigation = self.list_page.update(message),
        }

        match navigation {
            shared::Navigation::NavTerminals(terminal_id) => {
                // Transfer ownership using dummy page to return old page
                let page =
                    std::mem::replace(&mut self.terminal_page, Box::new(TerminalPage::new(99999)));

                self.terminal_page = self.topology_manager.claim_page(Some(page), terminal_id);

                self.terminal_page.update(shared::Message::PageTerminal(
                    shared::PageTerminalMessage::UpdateRecent(self.topology_manager.get_recent()),
                ));

                // Display the page
                self.current_page = CurrentDisplay::Terminal;
            }

            shared::Navigation::GoHome => self.current_page = CurrentDisplay::Home,
            shared::Navigation::GoLoad => self.current_page = CurrentDisplay::Load,
            shared::Navigation::GoMap => {
                // Sets up topology read on the first display of the
                /*
                if !self.topology_setup {
                    self.topology_manager = TopologyState::TopologyManager(Topology::new());
                    self.topology_setup = true;
                }
                */
                self.map_page.update(shared::Message::PageMap(
                    shared::PageMapMessage::UpdateList(self.topology_manager.get_list()),
                ));

                self.map_page.update(shared::Message::PageMap(
                    shared::PageMapMessage::UpdateRecent(self.topology_manager.get_recent()),
                ));

                self.current_page = CurrentDisplay::Map
            }
            shared::Navigation::GoList => {
                // Updates the lists for display
                self.list_page.update(shared::Message::PageList(
                    shared::PageListMessage::UpdateList(self.topology_manager.get_list()),
                ));

                self.list_page.update(shared::Message::PageList(
                    shared::PageListMessage::UpdateRecent(self.topology_manager.get_recent()),
                ));

                self.current_page = CurrentDisplay::List
            }
            shared::Navigation::None => {}
        }
    }

    pub fn view(&self) -> iced::Element<'_, shared::Message> {
        // Loads view from a sub page
        match self.current_page {
            CurrentDisplay::Home => return self.home_page.view(),
            CurrentDisplay::Load => return self.load_page.view(),
            CurrentDisplay::Map => return self.map_page.view(),
            CurrentDisplay::Terminal => return self.terminal_page.view(),
            CurrentDisplay::List => return self.list_page.view(),
        }
    }
}
