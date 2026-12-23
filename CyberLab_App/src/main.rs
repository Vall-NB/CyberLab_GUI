use std::path::Path;

/*
use iced::Application;
use iced::Size;
use iced::futures::io::Window;
use std::any::Any;
use image::buffer;

*/

use iced::window;

use image;
use image::ImageReader;

mod app;
mod page_home;
mod page_list;
mod page_load;
mod page_map;
mod page_terminal;
mod shared;
mod topology_read;

fn main() -> iced::Result {
    // Icon presence check
    /*
    let test = window::icon::from_file("src/sample.png").ok();
    if test.is_none() {
        println!("Wrong Icon");
    } else {
        println!("Right Icon");
    }
    */

    let icon2 = ImageReader::open(Path::new("resources/PlaceHolder_Icon.png"))
        .unwrap()
        .decode()
        .unwrap()
        .to_rgba8();

    let win = window::Settings {
        // Currently non-functional
        icon: Some(window::icon::from_rgba(icon2.to_vec(), icon2.width(), icon2.height()).unwrap()),
        ..window::Settings::default()
    };

    // Initializes Iced application using the cyberlabapp
    iced::application(
        &app::CyberLabApp::new,
        app::CyberLabApp::update,
        app::CyberLabApp::view,
    )
    .window(win)
    .title("CyberLab")
    .run()
}
