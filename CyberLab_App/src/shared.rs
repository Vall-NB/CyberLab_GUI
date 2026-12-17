#[derive(Debug, Clone)]
pub enum Message {
    PageA(PageHomeMessage),
    PageB(PageLoadMessage),
}

pub enum Navigation {
    GoTo(Box<dyn Page>),
    Back,
    None,
}

#[derive(Debug, Clone)]
pub enum PageHomeMessage {
    ButtonPressed,
}

#[derive(Debug, Clone)]
pub enum PageLoadMessage {
    BackButtonPressed,
    NextButtonPressed,
}

pub trait Page {
    fn update(&mut self, message: Message) -> Navigation;
    fn view(&self) -> iced::Element<'_, Message>;
}
