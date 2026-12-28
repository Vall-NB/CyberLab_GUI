use crate::helpers::shared;

pub struct PlaceholderInterface {
    inactive_icon: String,
    active_icon: String,
    name: String,
}

impl PlaceholderInterface {
    pub fn new() -> Self {
        PlaceholderInterface {
            inactive_icon: "resources/img/display_unselected_aws.png".to_owned(),
            active_icon: "resources/img/display_selected_aws.png".to_owned(),
            name: "Placeholder Action".to_owned(),
        }
    }
}

impl shared::RangeInterface for PlaceholderInterface {
    fn get_name(&self) -> String {
        return self.name.clone();
    }

    fn get_status(&self) -> bool {
        return false;
    }

    fn get_icon(&self) -> String {
        return self.inactive_icon.clone();
    }

    fn get_icon_highlighted(&self) -> String {
        return self.active_icon.clone();
    }

    fn load_topology(&mut self, _topology_ls: String) {
        // Uses external resources to set up the topology
    }
}
