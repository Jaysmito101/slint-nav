use crate::services::nav::nav_context::NavServiceContext;
use crate::services::ServicesApi;

use super::nav_types::*;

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
            let mut context = NavServiceContext::new(ui);

            loop {
                match nav_api.commands.rx.recv_async().await {
                    Ok(command) => match command {
                        NavServiceCommand::NavigateTo(uri, responder) => {
                            let result = context.navigate_to(uri);
                            let _ = responder.send(result);
                        }
                        NavServiceCommand::GetCurrentURI(responder) => {
                            let uri = context.current_uri();
                            let _ = responder.send(uri);
                        }
                        NavServiceCommand::Back(responder) => {
                            let result = context.back();
                            let _ = responder.send(result);
                        }
                        NavServiceCommand::Forward(responder) => {
                            let result = context.forward();
                            let _ = responder.send(result);
                        }
                        NavServiceCommand::Register(page, handlers, responder) => {
                            context.register_handlers(page, handlers);
                            let _ = responder.send(());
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
