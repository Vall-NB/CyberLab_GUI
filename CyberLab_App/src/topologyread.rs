use std::fs;

// Gets devices a list of string for simplified display
pub fn get_list() -> Vec<String> {
    let devices_string =
        fs::read_to_string("./resources/topology_sample/topology.txt").expect("DefaultMessage");

    let device_vec = devices_string.split("\n");

    let mut device_vec2: Vec<String> = device_vec.map(str::to_string).collect();

    device_vec2.pop();

    device_vec2
}
