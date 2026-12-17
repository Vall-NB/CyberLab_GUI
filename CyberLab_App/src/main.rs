use iced::Size;
use iced::window;

mod app;
mod page_home;
mod page_main;
mod shared;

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

    // Initializes Iced application using the cyberlabapp
    iced::application(
        &app::CyberLabApp::new,
        app::CyberLabApp::update,
        app::CyberLabApp::view,
    )
    .window(window::Settings {
        // Currently non-functional
        icon: window::icon::from_file("src/sample.png").ok(),
        size: Size {
            width: 1000.,
            height: 1000.,
        },
        ..window::Settings::default()
    })
    .title("CyberLab")
    .run()
}
