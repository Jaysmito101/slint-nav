use crate::{
    services::{
        NavEventHandler, NavServiceCommand, NavURI, Sample2ComputeParams, Sample2ComputeResult,
        ServicesApi,
    },
    slint_bridge::{self, AppWindow},
};
use slint::{ComponentHandle, Weak};

pub struct SamplePage2Manager {}

#[derive(Clone)]
struct SamplePage2Channels {
    api: ServicesApi,
    navigate: (flume::Sender<bool>, flume::Receiver<bool>),
}

#[derive(Clone)]
struct NavigablePage(Weak<AppWindow>);

impl NavEventHandler for NavigablePage {
    fn on_enter(&self, target_uri: &NavURI, ui: &slint_bridge::AppWindow) {
        if let crate::services::NavURI::Sample2(payload) = target_uri {
            println!("Entered Sample Page 2 with message: {}", payload.message);
            let store = ui.global::<crate::slint_bridge::Sample2Store>();
            store.set_nav_payload(payload.clone());
        }
    }

    fn on_leave(&self, _target_uri: &NavURI, _ui: &slint_bridge::AppWindow) {
        println!("Leaving Sample Page 2");
    }

    fn allow_navigate(&self, _target_uri: &NavURI, ui: &slint_bridge::AppWindow) -> bool {
        let store = ui.global::<slint_bridge::Sample2Store>();
        let is_loading = store.get_loading();
        if is_loading {
            println!("Cannot navigate: Sample Page 2 is loading");
            return false;
        }
        println!("Navigation allowed from Sample Page 2");
        true
    }

    fn ui(&self) -> Weak<AppWindow> {
        self.0.clone()
    }
}

impl SamplePage2Channels {
    pub fn new(api: ServicesApi) -> Self {
        Self {
            api,
            navigate: flume::unbounded(),
        }
    }
}

impl SamplePage2Manager {
    pub fn new(
        ui: &crate::slint_bridge::AppWindow,
        api: ServicesApi,
    ) -> Result<Self, crate::Error> {
        let (compute_sender, compute_receiver) = flume::unbounded::<Sample2ComputeResult>();

        let nav_handler: NavigablePage = NavigablePage(ui.as_weak());
        let store = ui.global::<crate::slint_bridge::Sample2Store>();
        let ch = SamplePage2Channels::new(api.clone());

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
            store.on_navigate_to_sample1(move || {
                let _ = ch_clone
                    .api
                    .nav_service
                    .exec_command(NavServiceCommand::NavigateTo(
                        Box::new(nav_handler.clone()),
                        crate::services::NavURI::Sample1(crate::viewmodels::Sample1Payload {
                            message: "Hello from Sample Page 2".to_string(),
                        }),
                        ch_clone.navigate.0.clone(),
                    ));
            });
        }

        let api_clone = api.clone();
        store.on_compute(move || {
            let params = Sample2ComputeParams {
                task_name: "Fibonacci Sum".to_string(),
                iterations: 1000,
            };
            let _ = api_clone
                .sample2_service
                .compute_task(params, compute_sender.clone());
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
            eprintln!(
                "Failed to spawn SamplePage2Manager response handler task: {}",
                e
            );
        });

        Ok(())
    }
}
