use crate::helpers::shared;

pub struct TopologyConfig {
    current_select: u32,
    current_highlight: u32,
    range_list: Vec<Box<dyn shared::RangeInterface>>,
}

// Manages the external topology
impl TopologyConfig {
    // Creates new topology
    pub fn new(topologies: Vec<Box<dyn shared::RangeInterface>>) -> Self {
        return TopologyConfig {
            current_select: 0,
            current_highlight: u32::MAX,
            range_list: topologies,
        };
    }

    // Lists three potential options for destination
    pub fn get_options(&mut self) -> Vec<(String, String)> {
        if self.current_select == 0 {
            vec![
                (self.choose_display(self.range_list.len() as u32 - 1)),
                (self.choose_display(self.current_select)),
                (self.choose_display((self.current_select + 1) % (self.range_list.len() as u32))),
            ]
        } else {
            println!("Test");
            vec![
                (self.choose_display((self.current_select - 1) % (self.range_list.len() as u32))),
                (self.choose_display(self.current_select)),
                (self.choose_display((self.current_select + 1) % (self.range_list.len() as u32))),
            ]
        }
    }

    // Cycles the listed options
    pub fn cycle_left(&mut self) {
        if self.current_select == 0 {
            self.current_select = self.range_list.len() as u32 - 1;
        } else {
            self.current_select = self.current_select - 1;
        }
    }

    // Cycles listed options
    pub fn cycle_right(&mut self) {
        self.current_select = self.current_select + 1;
        if self.current_select >= self.range_list.len() as u32 {
            self.current_select = 0;
        }
    }

    // Changes which option is highlight
    pub fn select_option(&mut self, selection: shared::SelectOpt) {
        match selection {
            shared::SelectOpt::LEFT => {
                if self.current_select == 0 {
                    self.current_highlight = self.range_list.len() as u32 - 1;
                } else {
                    self.current_highlight = self.current_select - 1;
                }
            }
            shared::SelectOpt::MIDDLE => {
                self.current_highlight = self.current_select;
            }
            shared::SelectOpt::RIGHT => {
                if self.current_select + 1 >= self.range_list.len() as u32 {
                    self.current_highlight = 0;
                } else {
                    self.current_highlight = self.current_select + 1;
                }
            }
        }
    }

    fn choose_display(&mut self, eval: u32) -> (String, String) {
        println!(
            "{}, {}",
            self.range_list[eval as usize].get_name(),
            self.current_highlight
        );

        if self.current_highlight == eval {
            (
                self.range_list[eval as usize].get_name(),
                self.range_list[eval as usize].get_icon_highlighted(),
            )
        } else {
            (
                self.range_list[eval as usize].get_name(),
                self.range_list[eval as usize].get_icon(),
            )
        }
    }
}
