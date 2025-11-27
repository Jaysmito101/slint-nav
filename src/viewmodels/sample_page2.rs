use slint::{ComponentHandle, Weak};

use crate::services::{Sample2ComputeParams, Sample2ComputeResult, ServicesApi};

pub struct SamplePage2Manager {}

impl SamplePage2Manager {
    pub fn new(ui: &crate::slint_bridge::AppWindow, api: ServicesApi) -> Result<Self, crate::Error> {
        let (compute_sender, compute_receiver) = flume::unbounded::<Sample2ComputeResult>();

        let store = ui.global::<crate::slint_bridge::Sample2Store>();

        let ui_handle = ui.as_weak();
        store.on_go_back(move || {
            if let Some(ui) = ui_handle.upgrade() {
                ui.global::<crate::slint_bridge::HomePageStore>().set_current_page(0);
            }
        });

        let api_clone = api.clone();
        store.on_compute(move || {
            let params = Sample2ComputeParams {
                task_name: "Fibonacci Sum".to_string(),
                iterations: 1000,
            };
            let _ = api_clone.sample2_service.compute_task(params, compute_sender.clone());
        });

        Self::start_response_handler(compute_receiver, ui.as_weak(), api)?;

        Ok(Self {})
    }

    fn start_response_handler(
        receiver: flume::Receiver<Sample2ComputeResult>,
        ui: Weak<crate::slint_bridge::AppWindow>,
        _api: ServicesApi,
    ) -> Result<(), crate::Error> {
        let _ = slint::spawn_local(async move {
            loop {
                match receiver.recv_async().await {
                    Ok(compute_result) => {
                        if let Some(handle) = ui.upgrade() {
                            let store = handle.global::<crate::slint_bridge::Sample2Store>();
                            store.set_result(slint::format!(
                                "Task: {}\nResult: {}\nTime: {}ms\n{}",
                                compute_result.task_name,
                                compute_result.result_value,
                                compute_result.compute_time_ms,
                                compute_result.message
                            ));
                            store.set_loading(false);
                        }
                    }
                    Err(_) => {
                        eprintln!("SamplePage2Manager response channel closed");
                        break;
                    }
                }
            }
        })
        .inspect_err(|e| {
            eprintln!("Failed to spawn SamplePage2Manager response handler task: {}", e);
        });

        Ok(())
    }
}
