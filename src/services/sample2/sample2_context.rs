use crate::scoped_struct;

use super::{Sample2ComputeParams, Sample2ComputeResult};

scoped_struct! {
    pub(super) struct Sample2RequestPayload {
        id: u32,
        params: Sample2ComputeParams,
        response_sender: flume::Sender<Sample2ComputeResult>,
        start_time: std::time::Instant,
    }
}

impl Sample2RequestPayload {
    pub(super) fn new(
        id: u32,
        params: Sample2ComputeParams,
        response_sender: flume::Sender<Sample2ComputeResult>,
    ) -> Self {
        Self {
            id,
            params,
            response_sender,
            start_time: std::time::Instant::now(),
        }
    }
}

#[allow(dead_code)]
pub(super) struct Sample2ServiceContext {
    tokio_handle: tokio::runtime::Handle,
    request_counter: u32,
    total_tasks_completed: u64,
}

impl Sample2ServiceContext {
    pub(super) fn new(tokio_handle: tokio::runtime::Handle) -> Self {
        Self {
            tokio_handle,
            request_counter: 0,
            total_tasks_completed: 0,
        }
    }

    pub(super) fn next_request_id(&mut self) -> u32 {
        self.request_counter += 1;
        self.request_counter
    }

    pub(super) async fn handle_compute_task(
        &mut self,
        params: Sample2ComputeParams,
        responder: flume::Sender<Sample2ComputeResult>,
    ) -> Result<(), crate::Error> {
        let id = self.next_request_id();
        let payload = Sample2RequestPayload::new(id, params, responder);

        self.tokio_handle.spawn_blocking(async move || {
            let result = Self::do_compute(payload.params.clone()).await;
            
            let compute_time_ms = payload.start_time.elapsed().as_millis() as u64;
            
            match result {
                Ok(result_value) => {
                    let response = Sample2ComputeResult {
                        task_name: payload.params.task_name,
                        result_value,
                        compute_time_ms,
                        message: format!("Completed {} iterations successfully", payload.params.iterations),
                    };
                    let _ = payload.response_sender.send(response);
                }
                Err(e) => {
                    eprintln!("Compute error: {}", e);
                }
            }
        });

        self.total_tasks_completed += 1;
        Ok(())
    }

    async fn do_compute(params: Sample2ComputeParams) -> Result<u64, crate::Error> {
        let mut result: u64 = 0;
        let mut a: u64 = 0;
        let mut b: u64 = 1;

        for _ in 0..params.iterations {
            let temp = a.wrapping_add(b);
            a = b;
            b = temp;
            result = result.wrapping_add(b);
        }

        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        Ok(result)
    }

    pub(super) async fn handle_get_status(
        &self,
        responder: flume::Sender<String>,
    ) -> Result<(), crate::Error> {
        let status = format!(
            "Sample2Service: {} requests processed, {} total tasks completed",
            self.request_counter, self.total_tasks_completed
        );
        let _ = responder.send(status);
        Ok(())
    }
}
