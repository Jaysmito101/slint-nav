use slint::{ComponentHandle, Weak};

use crate::{
    services::{Sample1FetchParams, Sample1FetchResult, ServicesApi, NavServiceCommand},
    slint_bridge,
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
    register: (flume::Sender<()>, flume::Receiver<()>),
}

impl SamplePage1Channels {
    pub fn new(api: ServicesApi) -> Self {
        Self {
            api,
            navigate: flume::unbounded(),
            register: flume::unbounded(),
        }
    }
}

impl SamplePage1Manager {
    pub fn new(
        ui: &crate::slint_bridge::AppWindow,
        api: ServicesApi,
    ) -> Result<Self, crate::Error> {
        let (fetch_sender, fetch_receiver) = flume::unbounded::<Sample1FetchResult>();

        let store = ui.global::<crate::slint_bridge::Sample1Store>();
        let ch = SamplePage1Channels::new(api.clone());

        {
            let ch = ch.clone();
            let mut nav_handler = crate::services::NavEventHandlers::new();
            
            nav_handler.on_enter(|uri, ui| {
                if let crate::services::NavURI::Sample1(payload) = uri {
                    println!("Entered Sample Page 1 with message: {}", payload.message);
                    let store = ui.global::<crate::slint_bridge::Sample1Store>();
                    store.set_message(payload.message.clone().into());
                }
            });
            
            nav_handler.on_leave(|_, _| {
                println!("Leaving Sample Page 1");
            });
            
            nav_handler.allow_navigate(move |_, ui| {
                let store = ui.global::<slint_bridge::Sample1Store>();
                let is_loading = store.get_loading();
                if is_loading {
                    println!("Cannot navigate: Sample Page 1 is loading");
                    return false;
                }
                println!("Navigation allowed from Sample Page 1");
                true
            });

            ch.api.nav_service.exec_command(
                NavServiceCommand::Register(slint_bridge::NavPage::SamplePage1,
                nav_handler,
                ch.register.0.clone(),)
            )?;
        }

        let ch_clone = ch.clone();
        store.on_go_back(move || {
            let _ = ch_clone.api.nav_service.exec_command(NavServiceCommand::Back(ch_clone.navigate.0.clone()));
        });

        let ch_clone = ch.clone();
        store.on_go_next(move || {
            let _ = ch_clone.api.nav_service.exec_command(NavServiceCommand::Forward(ch_clone.navigate.0.clone()));
        });

        let ch_clone = ch.clone();
        store.on_navigate_to_sample2(move || {
            let _ = ch_clone.api.nav_service.exec_command(
                    NavServiceCommand::NavigateTo(crate::services::NavURI::Sample2(slint_bridge::Sample2Payload {
                    message: "Hello from Sample Page 1".into(),
                }),
                ch_clone.navigate.0.clone(),)
            );
        });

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
