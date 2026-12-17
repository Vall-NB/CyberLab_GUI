mod app;
mod page_home;
mod page_main;
mod shared;

fn main() -> iced::Result {
    // Initializes Iced application using the cyberlabapp
    iced::application(
        &app::CyberLabApp::new,
        app::CyberLabApp::update,
        app::CyberLabApp::view,
    )
    .title("CyberLab")
    .run()
}
