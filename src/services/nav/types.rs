use super::traits::NavEventHandler;
use crate::slint_bridge::{self};

#[derive(convert_enum::From, Clone, Debug)]
pub enum NavURI {
    #[convert_enum(optout)]
    Home, // no payload
    Sample1(crate::viewmodels::Sample1Payload), // payload defined in rust
    Sample2(slint_bridge::Sample2Payload),      // payload defined in slint
}

pub enum NavServiceCommand {
    NavigateTo(Box<dyn NavEventHandler>, NavURI, flume::Sender<bool>),
    GetCurrentURI(flume::Sender<NavURI>),
    Back(Box<dyn NavEventHandler>, flume::Sender<bool>),
    Forward(Box<dyn NavEventHandler>, flume::Sender<bool>),
}

pub enum NavDirection {
    Forward,
    Back,
    GoForward,
}

pub struct NavHistory {
    pub current_uri: NavURI,
    pub history_back: Vec<NavURI>,
    pub history_forward: Vec<NavURI>,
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
