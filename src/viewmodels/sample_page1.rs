use slint::{ComponentHandle, Weak};

use crate::services::{Sample1FetchParams, Sample1FetchResult, ServicesApi};

#[derive(Debug, Clone)]
pub struct Sample1Payload {
    pub message: String,
}

pub struct SamplePage1Manager {}

impl SamplePage1Manager {
    pub fn new(ui: &crate::slint_bridge::AppWindow, api: ServicesApi) -> Result<Self, crate::Error> {
        let (fetch_sender, fetch_receiver) = flume::unbounded::<Sample1FetchResult>();

        let store = ui.global::<crate::slint_bridge::Sample1Store>();

        let ui_handle = ui.as_weak();
        store.on_go_back(move || {
            if let Some(ui) = ui_handle.upgrade() {
                ui.global::<crate::slint_bridge::HomePageStore>().set_current_page(0);
            }
        });

        let api_clone = api.clone();
        store.on_fetch_data(move || {
            let params = Sample1FetchParams {
                url: "https://httpbin.org/get".to_string(),
                label: "Sample1 Fetch".to_string(),
            };
            let _ = api_clone.sample1_service.fetch_url(params, fetch_sender.clone());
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
            eprintln!("Failed to spawn SamplePage1Manager response handler task: {}", e);
        });

        Ok(())
    }
}
