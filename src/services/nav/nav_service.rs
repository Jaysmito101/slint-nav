use crate::services::ServicesApi;
use crate::slint_bridge::AppWindow;
use super::nav_types::*;
use super::nav_context::*;

use slint::Weak;

#[allow(dead_code)]
pub struct NavService {
    api: NavServiceApi,
}

impl NavServiceApi {
    pub fn start_service(
        self,
        ui: Weak<crate::slint_bridge::AppWindow>,
        _tokio_handle: tokio::runtime::Handle,
        _api: ServicesApi,
    ) -> Result<NavService, crate::Error> {
        let nav_service = NavService { api: self.clone() };
        let nav_api = self.clone();

        slint::spawn_local(async move {
            let current_uri: NavURI = NavURI::Home;
            let ui: Weak<AppWindow> = ui;
            let mut nav_history: NavHistory = NavHistory::new(current_uri);
            loop {
                match nav_api.commands.rx.recv_async().await {
                    Ok(command) => match command {
                        NavServiceCommand::NavigateTo(helper, uri, responder) => {
                            let result = NavHelper::navigate(ui.clone(), helper, &mut nav_history, uri, NavDirection::Forward);
                            let _ = responder.send(result);
                        }
                        NavServiceCommand::GetCurrentURI(responder) => {
                            let _ = responder.send(nav_history.current_uri.clone());
                        }
                        NavServiceCommand::Back(helper, responder) => {
                            let result = NavHelper::back(ui.clone(), helper, &mut nav_history);
                            let _ = responder.send(result);
                        }
                        NavServiceCommand::Forward(helper, responder) => {
                            let result = NavHelper::forward(ui.clone(), helper, &mut nav_history);
                            let _ = responder.send(result);
                        }
                    },
                    Err(_) => {
                        eprintln!("NavService command channel closed, shutting down service.");
                        break;
                    }
                }
            }
        })?;

        Ok(nav_service)
    }
}
