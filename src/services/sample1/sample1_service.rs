use crate::services::sample1::sample1_context::Sample1ServiceContext;
use crate::services::sample1::Sample1ServiceApi;
use crate::services::ServicesApi;

use super::sample1_types::*;

#[allow(dead_code)]
pub struct Sample1Service {
    api: Sample1ServiceApi,
}

impl Sample1ServiceApi {
    pub fn start_service(
        self,
        tokio_handle: tokio::runtime::Handle,
        _api: ServicesApi,
    ) -> Result<Sample1Service, crate::Error> {
        let sample1_service = Sample1Service { api: self.clone() };
        let sample1_api = self.clone();

        std::thread::spawn(move || {
            smol::block_on(async move {
                let mut context = Sample1ServiceContext::new(tokio_handle);

                loop {
                    match sample1_api.commands.1.recv_async().await {
                        Ok(command) => match command {
                            Sample1ServiceCommand::FetchUrl(params, responder) => {
                                context.handle_fetch_url(params, responder).await
                            }
                            Sample1ServiceCommand::CancelFetch(id, responder) => {
                                context.handle_cancel_fetch(id, responder).await
                            }
                        }
                        .unwrap_or_else(|e| {
                            eprintln!("Error handling Sample1Command: {}", e);
                        }),
                        Err(_) => {
                            eprintln!(
                                "Sample1Service command channel closed, shutting down service."
                            );
                            break;
                        }
                    }
                }
            });
        });

        Ok(sample1_service)
    }
}
