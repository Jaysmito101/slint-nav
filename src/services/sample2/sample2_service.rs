use crate::services::sample2::sample2_context::Sample2ServiceContext;
use crate::services::sample2::Sample2ServiceApi;
use crate::services::ServicesApi;

use super::sample2_types::*;

#[allow(dead_code)]
pub struct Sample2Service {
    api: Sample2ServiceApi,
}

impl Sample2ServiceApi {
    pub fn start_service(
        self,
        _tokio_handle: tokio::runtime::Handle,
        _api: ServicesApi,
    ) -> Result<Sample2Service, crate::Error> {
        let sample2_service = Sample2Service { api: self.clone() };
        let sample2_api = self.clone();

        std::thread::spawn(move || {
            smol::block_on(async move {
                let mut context = Sample2ServiceContext::new();

                loop {
                    match sample2_api.commands.1.recv_async().await {
                        Ok(command) => match command {
                            Sample2ServiceCommand::ComputeTask(params, responder) => {
                                println!("sdfhndfgujikhdf");
                                context.handle_compute_task(params, responder).await
                            }
                            Sample2ServiceCommand::GetStatus(responder) => {
                                context.handle_get_status(responder).await
                            }
                        }
                        .unwrap_or_else(|e| {
                            eprintln!("Error handling Sample2Command: {}", e);
                        }),
                        Err(_) => {
                            eprintln!(
                                "Sample2Service command channel closed, shutting down service."
                            );
                            break;
                        }
                    }
                }
            });
        });

        Ok(sample2_service)
    }
}
