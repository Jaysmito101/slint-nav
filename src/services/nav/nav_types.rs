use crate::{callback_struct, define_service, slint_bridge};

#[derive(convert_enum::From, Clone, Debug)]
pub enum NavURI {
    #[convert_enum(optout)]
    Home, // no payload
    Sample1(crate::viewmodels::Sample1Payload), // payload defined in rust
    Sample2(slint_bridge::Sample2Payload),      // payload defined in slint
}

impl NavURI {
    pub fn id(&self) -> slint_bridge::NavPage {
        match self {
            NavURI::Home => slint_bridge::NavPage::HomePage,
            NavURI::Sample1(_) => slint_bridge::NavPage::SamplePage1,
            NavURI::Sample2(_) => slint_bridge::NavPage::SamplePage2,
        }
    }
}

pub trait NavEventHandler {
        fn on_navigate(&NavURI, &slint_bridge::AppWindow);
        fn on_leave(&NavURI, &slint_bridge::AppWindow);
        fn on_enter(&NavURI, &slint_bridge::AppWindow);
        fn on_self_change(&NavURI, &slint_bridge::AppWindow);
        fn allow_navigate(&NavURI, &slint_bridge::AppWindow) -> bool;
}

pub enum NavServiceCommand{
    NavigateTo(NavURI, flume::Sender<bool>),
    GetCurrentURI(flume::Sender<NavURI>),
    Back(flume::Sender<bool>),
    Forward(flume::Sender<bool>),
    Register(slint_bridge::NavPage, NavEventHandlers, flume::Sender<()>),
}

#[derive(Clone)]
pub struct ServiceChannel {
    pub tx: flume::Sender<NavServiceCommand>,
    pub rx: flume::Receiver<NavServiceCommand>,
}

#[derive(Clone)]
pub struct NavServiceApi {
    pub commands: ServiceChannel,
}

impl NavServiceApi {
    pub fn new() -> Self {
        let (tx, rx) = flume::unbounded();
        Self {
            commands: ServiceChannel{tx, rx},
        }
    }

    pub fn exec_command(&self, command: NavServiceCommand) -> Result<(), crate::Error> {
        self.commands.tx.send(command)?;
        Ok(())
    }
}
