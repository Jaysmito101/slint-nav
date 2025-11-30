use slint::ComponentHandle;

use crate::{
    services::{ServicesApi, NavServiceCommand, NavEventHandler, NavURI},
    slint_bridge::{self, Sample2Payload, },
};

pub struct HomePageManager {}

#[derive(Clone, Copy)]
struct NavigablePage;

impl NavEventHandler for NavigablePage {
    fn on_enter(&self, _target_uri: &NavURI, _ui: &slint_bridge::AppWindow) {
        println!("Entered Home Page");
    }

    fn on_navigate(&self, target_uri: &NavURI, _ui: &slint_bridge::AppWindow) {
        println!("Navigating to Home Page: {:?}", target_uri);
    }
}

#[derive(Clone)]
struct HomePageChannels {
    api: ServicesApi,
    navigate: (flume::Sender<bool>, flume::Receiver<bool>),
}

impl HomePageChannels {
    pub fn new(api: ServicesApi) -> Self {
        Self {
            api,
            navigate: flume::unbounded(),
        }
    }
}

impl HomePageManager {
    pub fn new(
        ui: &crate::slint_bridge::AppWindow,
        api: ServicesApi,
    ) -> Result<Self, crate::Error> {

        let nav_handler: NavigablePage = NavigablePage;
        let store = ui.global::<crate::slint_bridge::HomePageStore>();
        let ch = HomePageChannels::new(api.clone());
        {
            let ch = ch.clone();
            let nav_handler: NavigablePage = nav_handler.clone();
            store.on_navigate_to_sample1(move || {
                let _ = ch.api.nav_service.exec_command(
                    NavServiceCommand::NavigateTo(Box::new(nav_handler), crate::services::NavURI::Sample1(super::Sample1Payload {
                        message: "Hello from Home Page".to_string(),
                    }),
                    ch.navigate.0.clone(),)
                );
            });
        }

        {
            let ch = ch.clone();
            let nav_handler: NavigablePage = nav_handler.clone();
            store.on_navigate_to_sample2(move || {
                let _ = ch.api.nav_service.exec_command(
                    NavServiceCommand::NavigateTo(Box::new(nav_handler), crate::services::NavURI::Sample2(Sample2Payload {
                        message: "Hello from Home Page".into(),
                    }),
                    ch.navigate.0.clone(),)
                );
            });
        }

        Ok(Self {})
    }
}
