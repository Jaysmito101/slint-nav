use slint::{ComponentHandle, Weak};

use crate::{
    services::{
        NavEventHandler, NavServiceCommand, NavURI, Sample1FetchParams, Sample1FetchResult,
        ServicesApi,
    },
    slint_bridge::{self, AppWindow},
};

#[derive(Debug, Clone)]
pub struct Sample1Payload {
    pub message: String,
}

pub struct SamplePage1Manager {}

#[derive(Clone)]
struct SamplePage1Channels {
    api: ServicesApi,
    navigate: (flume::Sender<bool>, flume::Receiver<bool>),
}

#[derive(Clone)]
struct NavigablePage(Weak<AppWindow>);

impl NavEventHandler for NavigablePage {
    fn on_enter(&self, target_uri: &NavURI, ui: &slint_bridge::AppWindow) {
        if let crate::services::NavURI::Sample1(payload) = target_uri {
            println!("Entered Sample Page 1 with message: {}", payload.message);
            let store = ui.global::<crate::slint_bridge::Sample1Store>();
            store.set_message(payload.message.clone().into());
        }
    }

    fn on_leave(&self, _target_uri: &NavURI, _ui: &slint_bridge::AppWindow) {
        println!("Leaving Sample Page 1");
    }

    fn allow_navigate(&self, _target_uri: &NavURI, ui: &slint_bridge::AppWindow) -> bool {
        let store = ui.global::<slint_bridge::Sample1Store>();
        let is_loading = store.get_loading();
        if is_loading {
            println!("Cannot navigate: Sample Page 1 is loading");
            return false;
        }
        println!("Navigation allowed from Sample Page 1");
        true
    }

    fn ui(&self) -> Weak<AppWindow> {
        self.0.clone()
    }
}

impl SamplePage1Channels {
    pub fn new(api: ServicesApi) -> Self {
        Self {
            api,
            navigate: flume::unbounded(),
        }
    }
}

impl SamplePage1Manager {
    pub fn new(
        ui: &crate::slint_bridge::AppWindow,
        api: ServicesApi,
    ) -> Result<Self, crate::Error> {
        let (fetch_sender, fetch_receiver) = flume::unbounded::<Sample1FetchResult>();

        let nav_handler: NavigablePage = NavigablePage(ui.as_weak());
        let store = ui.global::<crate::slint_bridge::Sample1Store>();
        let ch = SamplePage1Channels::new(api.clone());

        {
            let ch_clone = ch.clone();
            let nav_handler: NavigablePage = nav_handler.clone();
            store.on_go_back(move || {
                let _ = ch_clone
                    .api
                    .nav_service
                    .exec_command(NavServiceCommand::Back(
                        Box::new(nav_handler.clone()),
                        ch_clone.navigate.0.clone(),
                    ));
            });
        }

        {
            let ch_clone = ch.clone();
            let nav_handler: NavigablePage = nav_handler.clone();
            store.on_go_next(move || {
                let _ = ch_clone
                    .api
                    .nav_service
                    .exec_command(NavServiceCommand::Forward(
                        Box::new(nav_handler.clone()),
                        ch_clone.navigate.0.clone(),
                    ));
            });
        }

        {
            let ch_clone = ch.clone();
            let nav_handler: NavigablePage = nav_handler.clone();
            store.on_navigate_to_sample2(move || {
                let _ = ch_clone
                    .api
                    .nav_service
                    .exec_command(NavServiceCommand::NavigateTo(
                        Box::new(nav_handler.clone()),
                        crate::services::NavURI::Sample2(slint_bridge::Sample2Payload {
                            message: "Hello from Sample Page 1".into(),
                        }),
                        ch_clone.navigate.0.clone(),
                    ));
            });
        }

        let api_clone = api.clone();
        store.on_fetch_data(move || {
            let params = Sample1FetchParams {
                url: "https://httpbin.org/get".to_string(),
                label: "Sample1 Fetch".to_string(),
            };
            let _ = api_clone
                .sample1_service
                .fetch_url(params, fetch_sender.clone());
        });

        Self::start_response_handler(fetch_receiver, ui.as_weak(), api)?;

        Ok(Self {})
    }

    fn start_response_handler(
        receiver: flume::Receiver<Sample1FetchResult>,
        ui: Weak<crate::slint_bridge::AppWindow>,
        _api: ServicesApi,
    ) -> Result<(), crate::Error> {
        let _ = slint::spawn_local(async move {
            loop {
                match receiver.recv_async().await {
                    Ok(fetch_result) => {
                        if let Some(handle) = ui.upgrade() {
                            let store = handle.global::<crate::slint_bridge::Sample1Store>();
                            store.set_result(slint::format!(
                                "Status: {}\nTime: {}ms\nContent:\n{}",
                                fetch_result.status_code,
                                fetch_result.fetch_time_ms,
                                fetch_result.content
                            ));
                            store.set_loading(false);
                        }
                    }
                    Err(_) => {
                        eprintln!("SamplePage1Manager response channel closed");
                        break;
                    }
                }
            }
        })
        .inspect_err(|e| {
            eprintln!(
                "Failed to spawn SamplePage1Manager response handler task: {}",
                e
            );
        });

        Ok(())
    }
}
