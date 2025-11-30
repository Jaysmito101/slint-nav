use crate::slint_bridge::{self};
use super::nav_context::*;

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


pub enum NavServiceCommand{
    NavigateTo(Box<dyn NavEventHandler>, NavURI, flume::Sender<bool>),
    GetCurrentURI(flume::Sender<NavURI>),
    Back(Box<dyn NavEventHandler>, flume::Sender<bool>),
    Forward(Box<dyn NavEventHandler>, flume::Sender<bool>),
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
