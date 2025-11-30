use super::types::{NavHistory, NavServiceApi, NavServiceCommand, NavURI, ServiceChannel};
use crate::slint_bridge;

impl NavHistory {
    pub fn new(current_uri: NavURI) -> Self {
        Self {
            current_uri,
            history_back: Vec::new(),
            history_forward: Vec::new(),
        }
    }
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

impl NavServiceApi {
    pub fn new() -> Self {
        let (tx, rx) = flume::unbounded();
        Self {
            commands: ServiceChannel { tx, rx },
        }
    }

    pub fn exec_command(&self, command: NavServiceCommand) -> Result<(), crate::Error> {
        self.commands.tx.send(command)?;
        Ok(())
    }
}
