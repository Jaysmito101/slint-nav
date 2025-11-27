use slint::ComponentHandle;

use crate::services::ServicesApi;

pub struct HomePageManager {}

impl HomePageManager {
    pub fn new(ui: &crate::slint_bridge::AppWindow, _api: ServicesApi) -> Result<Self, crate::Error> {
        let store = ui.global::<crate::slint_bridge::HomePageStore>();

        let ui_handle = ui.as_weak();
        store.on_navigate_to_sample1(move || {
            if let Some(ui) = ui_handle.upgrade() {
                ui.global::<crate::slint_bridge::HomePageStore>().set_current_page(1);
            }
        });

        let ui_handle = ui.as_weak();
        store.on_navigate_to_sample2(move || {
            if let Some(ui) = ui_handle.upgrade() {
                ui.global::<crate::slint_bridge::HomePageStore>().set_current_page(2);
            }
        });

        Ok(Self {})
    }
}
