use crate::scoped_struct;

use super::{Sample1FetchParams, Sample1FetchResult};

scoped_struct! {
    pub(super) struct Sample1RequestPayload {
        id: u32,
        params: Sample1FetchParams,
        response_sender: flume::Sender<Sample1FetchResult>,
        start_time: std::time::Instant,
    }
}

impl Sample1RequestPayload {
    pub(super) fn new(
        id: u32,
        params: Sample1FetchParams,
        response_sender: flume::Sender<Sample1FetchResult>,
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
pub(super) struct Sample1ServiceContext {
    tokio_handle: tokio::runtime::Handle,
    request_counter: u32,
    pending_requests: std::collections::HashMap<u32, flume::Sender<()>>,
}

impl Sample1ServiceContext {
    pub(super) fn new(tokio_handle: tokio::runtime::Handle) -> Self {
        Self {
            tokio_handle,
            request_counter: 0,
            pending_requests: std::collections::HashMap::new(),
        }
    }

    pub(super) fn next_request_id(&mut self) -> u32 {
        self.request_counter += 1;
        self.request_counter
    }

    pub(super) async fn handle_fetch_url(
        &mut self,
        params: Sample1FetchParams,
        responder: flume::Sender<Sample1FetchResult>,
    ) -> Result<(), crate::Error> {
        let id = self.next_request_id();
        let (cancel_tx, cancel_rx) = flume::bounded::<()>(1);
        self.pending_requests.insert(id, cancel_tx);

        let payload = Sample1RequestPayload::new(id, params, responder);

        self.tokio_handle.spawn(async move {
            let result = Self::do_fetch(payload.params.clone(), cancel_rx).await;
            
            let fetch_time_ms = payload.start_time.elapsed().as_millis() as u64;
            
            match result {
                Ok((content, status_code)) => {
                    let response = Sample1FetchResult {
                        label: payload.params.label,
                        content,
                        status_code,
                        fetch_time_ms,
                    };
                    let _ = payload.response_sender.send(response);
                }
                Err(e) => {
                    eprintln!("Fetch error: {}", e);
                }
            }
        });

        Ok(())
    }

    async fn do_fetch(
        params: Sample1FetchParams,
        _cancel_rx: flume::Receiver<()>,
    ) -> Result<(String, u16), crate::Error> {
        let client = reqwest::Client::new();
        let response = client.get(&params.url).send().await?;
        let status = response.status().as_u16();
        let body = response.text().await?;
        
        let content = if body.len() > 500 {
            format!("{}... (truncated)", &body[..500])
        } else {
            body
        };

        Ok((content, status))
    }

    pub(super) async fn handle_cancel_fetch(
        &mut self,
        id: u32,
        responder: flume::Sender<()>,
    ) -> Result<(), crate::Error> {
        if let Some(cancel_tx) = self.pending_requests.remove(&id) {
            let _ = cancel_tx.send(());
        }
        let _ = responder.send(());
        Ok(())
    }
}
