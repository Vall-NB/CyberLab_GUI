#[derive(Debug, Clone)]
pub enum Message {
    PageHome(PageHomeMessage),
    PageLoad(PageLoadMessage),
    PageMap(PageMapMessage),
}

pub enum Navigation {
    GoTo(Box<dyn Page>),
    Back,
    None,
}

// Messages concerning the home page of the application
#[derive(Debug, Clone)]
pub enum PageHomeMessage {
    ButtonPressed,
}

// Messages concerning the loading page of the application
#[derive(Debug, Clone)]
pub enum PageLoadMessage {
    BackButtonPressed,
    NextButtonPressed,
}

// Messages concerning the topology page of the application
#[derive(Debug, Clone)]
pub enum PageMapMessage {
    MapMove(u32),
    ChangeMap,
}

pub trait Page {
    fn update(&mut self, message: Message) -> Navigation;
    fn view(&self) -> iced::Element<'_, Message>;
}
