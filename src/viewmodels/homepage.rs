use slint::ComponentHandle;

use crate::{
    services::{ServicesApi, NavServiceCommand},
    slint_bridge::{self, Sample2Payload},
};

pub struct HomePageManager {}

#[derive(Clone)]
struct HomePageChannels {
    api: ServicesApi,
    navigate: (flume::Sender<bool>, flume::Receiver<bool>),
    register: (flume::Sender<()>, flume::Receiver<()>),
}

impl HomePageChannels {
    pub fn new(api: ServicesApi) -> Self {
        Self {
            api,
            navigate: flume::unbounded(),
            register: flume::unbounded(),
        }
    }
}

impl HomePageManager {
    pub fn new(
        ui: &crate::slint_bridge::AppWindow,
        api: ServicesApi,
    ) -> Result<Self, crate::Error> {
        let store = ui.global::<crate::slint_bridge::HomePageStore>();
        let ch = HomePageChannels::new(api.clone());
        {
            let ch = ch.clone();
            let mut nav_handler = crate::services::NavEventHandlers::new();
            nav_handler.on_enter(|_, _| {
                println!("Entered Home Page");
            });
            nav_handler.on_navigate(|uri, _| {
                println!("Navigating to Home Page: {:?}", uri);
            });

            ch.api.nav_service.exec_command(
                NavServiceCommand::Register(slint_bridge::NavPage::HomePage,
                nav_handler,
                ch.register.0.clone(),)
            )?;
        }

        {
            let ch = ch.clone();
            store.on_navigate_to_sample1(move || {
                let _ = ch.api.nav_service.exec_command(
                    NavServiceCommand::NavigateTo(crate::services::NavURI::Sample1(super::Sample1Payload {
                        message: "Hello from Home Page".to_string(),
                    }),
                    ch.navigate.0.clone(),)
                );
            });
        }

        {
            let ch = ch.clone();
            store.on_navigate_to_sample2(move || {
                let _ = ch.api.nav_service.exec_command(
                    NavServiceCommand::NavigateTo(crate::services::NavURI::Sample2(Sample2Payload {
                        message: "Hello from Home Page".into(),
                    }),
                    ch.navigate.0.clone(),)
                );
            });
        }

        Ok(Self {})
    }
}
