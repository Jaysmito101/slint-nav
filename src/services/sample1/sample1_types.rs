use crate::define_service;

#[derive(Debug, Clone)]
pub struct Sample1FetchParams {
    pub url: String,
    pub label: String,
}

#[derive(Debug, Clone)]
pub struct Sample1FetchResult {
    pub label: String,
    pub content: String,
    pub status_code: u16,
    pub fetch_time_ms: u64,
}

define_service! {
    #[derive(Debug)]
    Sample1Service {
        #[doc = "fails"]
        FetchUrl(params: Sample1FetchParams) -> Sample1FetchResult,
        CancelFetch(id: u32) -> (),
    }
}
