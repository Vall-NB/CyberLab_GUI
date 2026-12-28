use std::{collections::VecDeque, fs, panic};

use crate::helpers::shared;
use crate::pages::page_terminal;
pub struct Topology {
    device_lists: Vec<Device>,
    recent_lists: VecDeque<u32>,
    cur_claimed: u32,
    initialized: bool,
}

impl Topology {
    pub fn new() -> Self {
        // Will be redone to be based on YAML documents at a later point

        // Read devices from string
        let devices_string =
            fs::read_to_string("./resources/topology_sample/topology.txt").expect("DefaultMessage");

        // Split by newline to get list of devices
        let device_vec = devices_string.split("\n");
        let mut device_vec2: Vec<String> = device_vec.map(str::to_string).collect();
        device_vec2.pop();

        // Create Device IDs
        let id_vec: Vec<u32> = (0..(device_vec2.len() as u32)).collect();

        // Merge 2 vectors into a vector of devices
        let comb = device_vec2.iter().zip(id_vec);
        let processed_comb = comb
            .map(|x| Device {
                id: x.1,
                page: DevicePage::Page(Box::new(page_terminal::TerminalPage::new(x.1 as u64))),
                device_name: x.0.to_owned(),
            })
            .collect();

        // Save list to self
        Topology {
            device_lists: processed_comb,
            recent_lists: VecDeque::new(),
            cur_claimed: 0,
            initialized: false,
        }
    }

    pub fn claim_page(
        &mut self,
        prev_page: Option<Box<dyn shared::Page>>,
        newpage_id: u32,
    ) -> Box<dyn shared::Page> {
        // Error handling - if out of bounds decline return
        if newpage_id >= self.device_lists.len() as u32 {
            match prev_page {
                Some(page) => return page,
                None => panic!("Out of Range & Invalid Page"),
            }
        }

        let ret = std::mem::replace(
            &mut self.device_lists[newpage_id as usize].page,
            DevicePage::None,
        );

        match ret {
            // Returns current page if trying to navigate to currently borrowed page.
            DevicePage::None =>
            match prev_page {
                Some(page) => return page,
                None => panic!("Not returning page & page borrowed"),
            }
,
            // Proceeds to switch out values if found a page
            DevicePage::Page(new_page) => {
                match prev_page {
                    Some(page) =>
                    {
                        let return_page = std::mem::replace(
                            &mut self.device_lists[self.cur_claimed as usize].page,
                            DevicePage::Page(page),
                        );

                        match return_page {
                            DevicePage::Page(_overwritten_page) => {
                                // The page switching has resulted in a loose page, should never happen
                                panic!("Page management logic has failed!");
                            }
                            DevicePage::None => {
                                self.cur_claimed = newpage_id;
                                self.update_recent(newpage_id);

                                // Sucessful exchange
                                return new_page;
                            }
                        }
                    },

                    // If return page not provided
                    None => {
                        // If no returned page, error unless first time
                        if self.initialized == true {
                            panic!("Previously borrowed page has not been returned.")
                        }

                        // Sucessful exchange
                        self.cur_claimed = newpage_id;
                        self.update_recent(newpage_id);
                        return new_page;
                    },
                }

            }
        }
    }

    // Gets devices a list of string for simplified display
    pub fn get_list(&mut self) -> Vec<(u32, String)> {
        let names_test = self.device_lists.iter().clone();
        let names = names_test
            .into_iter()
            .map(|d| (d.id, d.device_name.clone()))
            .collect();

        names
    }

    pub fn get_recent(&mut self) -> Vec<(u32, String)> {
        // Maps recent lists to string and ID to reference
        self.recent_lists
            .iter()
            .map(|x| (*x, self.device_lists[*x as usize].device_name.clone()))
            .collect()
    }

    fn update_recent(&mut self, new_id: u32) {
        if self.recent_lists.len() < 10 {
            // Pushes if vec has not yet reached max size
            self.recent_lists.push_front(new_id);
        } else {
            // TBC: Dealing with cases where the new page is already in queue.

            // Else removes LRU entry
            self.recent_lists.pop_back();
        }

        let mut updated_vec: VecDeque<u32> = VecDeque::new();
        loop {
            match self.recent_lists.pop_back() {
                Some(id) => {
                    if id != new_id {
                        updated_vec.push_front(id);
                    }
                }
                None => break,
            }
        }

        updated_vec.push_front(new_id);
        self.recent_lists = updated_vec;
    }
}

struct Device {
    id: u32,
    page: DevicePage,
    device_name: String,
}

// Enum to allow empty page references when borrowing
enum DevicePage {
    None,
    Page(Box<dyn shared::Page>),
}
