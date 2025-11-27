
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
        _ui: Weak<crate::slint_bridge::AppWindow>,
        _tokio_handle: tokio::runtime::Handle,
        _api: ServicesApi,
    ) -> Result<NavService, crate::Error> {
        let nav_service = NavService { api: self.clone() };

        Ok(nav_service)
    }
}