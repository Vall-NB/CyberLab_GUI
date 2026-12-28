#[derive(Debug, Clone)]
pub enum Message {
    PageHome(PageHomeMessage),
    PageLoad(PageLoadMessage),
    PageMap(PageMapMessage),
    PageTerminal(PageTerminalMessage),
    PageList(PageListMessage),
}

pub enum Navigation {
    None,
    GoHome,
    GoLoad,
    GoMap,
    GoList,
    NavTerminals(u32),
}

// Messages concerning the home page of the application
#[derive(Debug, Clone)]
pub enum PageHomeMessage {
    ButtonPressed,
    SelectArchetype(SelectOpt),
    UpdateDisplay(Vec<(String, String)>),
    ScrollCarousel,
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
    MoveList,
    MoveMap,
    ChangeMap,
    UpdateList(Vec<(u32, String)>),
    UpdateRecent(Vec<(u32, String)>),
}

// Messages concerning the terminal page of the application
#[derive(Debug, Clone)]
pub enum PageTerminalMessage {
    TerminalToTerminal(u32),
    TerminalToList,
    TerminalToMap,
    UpdateRecent(Vec<(u32, String)>),
    SubmitTerminal,
    UpdateString(String),
}

// Messages concerning the list page of the application
#[derive(Debug, Clone)]
pub enum PageListMessage {
    ListToTerminal(u32),
    ListToList,
    ListToMap,
    UpdateList(Vec<(u32, String)>),
    UpdateRecent(Vec<(u32, String)>),
}

#[derive(Debug, Clone)]
pub enum SelectOpt {
    LEFT,
    MIDDLE,
    RIGHT,
}

pub trait Page {
    fn update(&mut self, message: Message) -> Navigation;
    fn view(&self) -> iced::Element<'_, Message>;
}

pub trait RangeInterface {
    fn load_topology(&mut self, topology_ls: String);
    fn get_status(&self) -> bool;
    fn get_name(&self) -> String;
    fn get_icon(&self) -> String;
    fn get_icon_highlighted(&self) -> String;
}
