use crate::define_service;

#[derive(Debug, Clone)]
pub struct Sample2ComputeParams {
    pub task_name: String,
    pub iterations: u32,
}

#[derive(Debug, Clone)]
pub struct Sample2ComputeResult {
    pub task_name: String,
    pub result_value: u64,
    pub compute_time_ms: u64,
    pub message: String,
}

define_service! {
    #[derive(Debug)]
    Sample2Service {
        #[doc = "fails"]
        ComputeTask(params: Sample2ComputeParams) -> Sample2ComputeResult,
        GetStatus() -> String,
    }
}
