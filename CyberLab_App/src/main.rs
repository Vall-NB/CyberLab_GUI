/*
use iced::Application;
use iced::Size;
use iced::futures::io::Window;
use std::any::Any;
use image::buffer;

*/

use iced::Theme;
use iced::window;

use image;
// use image::ImageReader;
// use std::path::Path;

mod app;
mod pages;
/*
mod pages/page_list;
mod pages/page_load;
mod pages/page_map;
mod pages/page_terminal;
*/
mod helpers;
// mod topology_read;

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

    // https://github.com/iced-rs/iced/issues/3082 ?
    // //https://docs.iced.rs/iced_winit/index.html ?
    let icon = iced::window::icon::from_file_data(
        include_bytes!("../resources/PlaceHolder_Icon.png"),
        Some(image::ImageFormat::Png),
    )
    .unwrap();
    /*
    let icon2 = ImageReader::open(Path::new("resources/PlaceHolder_Icon.png"))
        .unwrap()
        .decode()
        .unwrap()
        .to_rgba8();
    */

    let win = window::Settings {
        // Currently non-functional
        // icon: Some(window::icon::from_rgba(icon2.to_vec(), icon2.width(), icon2.height()).unwrap()),
        icon: Some(icon),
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
    .theme(Theme::CatppuccinLatte)
    .run()
}
