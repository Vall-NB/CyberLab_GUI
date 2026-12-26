use crate::helpers::shared;

pub struct TopologyConfig {
    current_select: u32,
    range_list: Vec<Box<dyn shared::RangeInterface>>,
}

// Manages the external topology
impl TopologyConfig {
    // Creates new topology
    pub fn new(topologies: Vec<Box<dyn shared::RangeInterface>>) -> Self {
        return TopologyConfig {
            current_select: 0,
            range_list: topologies,
        };
    }

    // Lists three potential options for destination
    pub fn get_options(&mut self) -> Vec<(String, String)> {
        vec![
            (
                self.range_list[(self.current_select - 1) as usize].get_name(),
                self.range_list[(self.current_select - 1) as usize].get_icon(),
            ),
            (
                self.range_list[self.current_select as usize].get_name(),
                self.range_list[self.current_select as usize].get_icon(),
            ),
            (
                self.range_list[(self.current_select + 1) as usize].get_name(),
                self.range_list[(self.current_select + 1) as usize].get_icon(),
            ),
        ]
    }

    // Cycles the listed options
    pub fn cycle_left(&mut self) {
        self.current_select = self.current_select - 1;
        if self.current_select < 0 {
            self.current_select = self.range_list.len() as u32;
        }
    }

    // Cycles listed options
    pub fn cycle_right(&mut self) {
        self.current_select = self.current_select + 1;
        if self.current_select >= self.range_list.len() as u32 {
            self.current_select = 0;
        }
    }
}
