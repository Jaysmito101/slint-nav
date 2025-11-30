use super::helper;
use super::types::*;

#[allow(dead_code)]
pub struct NavService {
    api: NavServiceApi,
}

impl NavServiceApi {
    pub fn start_service(self) -> Result<NavService, crate::Error> {
        let nav_service = NavService { api: self.clone() };
        let nav_api = self.clone();

        slint::spawn_local(async move {
            let current_uri: NavURI = NavURI::Home;
            let mut nav_history: NavHistory = NavHistory::new(current_uri);
            loop {
                match nav_api.commands.rx.recv_async().await {
                    Ok(command) => match command {
                        NavServiceCommand::NavigateTo(helper, uri, responder) => {
                            let result = helper::navigate(
                                helper,
                                &mut nav_history,
                                uri,
                                NavDirection::Forward,
                            );
                            let _ = responder.send(result);
                        }
                        NavServiceCommand::GetCurrentURI(responder) => {
                            let _ = responder.send(nav_history.current_uri.clone());
                        }
                        NavServiceCommand::Back(helper, responder) => {
                            let result = helper::back(helper, &mut nav_history);
                            let _ = responder.send(result);
                        }
                        NavServiceCommand::Forward(helper, responder) => {
                            let result = helper::forward(helper, &mut nav_history);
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
