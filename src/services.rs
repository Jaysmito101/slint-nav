use slint::Weak;
use std::sync::Arc;

mod sample1;
pub use sample1::*;

mod sample2;
pub use sample2::*;

mod nav;
pub use nav::*;

#[derive(Debug, Clone)]
pub struct ServicesApi {
    pub sample1_service: Sample1ServiceApi,
    pub sample2_service: Sample2ServiceApi,
    pub nav_service: NavServiceApi,
}

impl ServicesApi {
    fn new() -> Self {
        Self {
            sample1_service: Sample1ServiceApi::new(),
            sample2_service: Sample2ServiceApi::new(),
            nav_service: NavServiceApi::new(),
        }
    }
}

#[allow(dead_code)]
pub struct Services {
    sample1: Sample1Service,
    sample2: Sample2Service,
    nav: NavService,
    api: ServicesApi,
}

impl Services {
    pub fn api(&self) -> &ServicesApi {
        &self.api
    }
}

pub fn initialize(
    ui: Weak<crate::slint_bridge::AppWindow>,
    tokio_handle: tokio::runtime::Handle,
) -> Result<Arc<Services>, crate::Error> {
    let api = ServicesApi::new();

    let sample1 = api.sample1_service.clone().start_service(
        tokio_handle.clone(),
        api.clone(),
    )?;

    let sample2 = api.sample2_service.clone().start_service(
        tokio_handle.clone(),
        api.clone(),
    )?;

    let nav = api.nav_service.clone().start_service(
        ui,
        tokio_handle,
        api.clone(),
    )?;

    let services = Services {
        sample1,
        sample2,
        nav,
        api,
    };

    Ok(Arc::new(services))
}
