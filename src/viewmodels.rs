use std::sync::Arc;

mod homepage;
pub use homepage::*;

mod sample_page1;
pub use sample_page1::*;

mod sample_page2;
pub use sample_page2::*;

use crate::services::ServicesApi;

#[allow(dead_code)]
pub struct ViewModels {
    home_page: HomePageManager,
    sample_page1: SamplePage1Manager,
    sample_page2: SamplePage2Manager,
}

pub fn initialize(
    ui: &crate::slint_bridge::AppWindow,
    api: ServicesApi,
) -> Result<Arc<ViewModels>, crate::Error> {
    let home_page = HomePageManager::new(ui, api.clone())?;
    let sample_page1 = SamplePage1Manager::new(ui, api.clone())?;
    let sample_page2 = SamplePage2Manager::new(ui, api.clone())?;

    let view_models = ViewModels {
        home_page,
        sample_page1,
        sample_page2,
    };

    Ok(Arc::new(view_models))
}
