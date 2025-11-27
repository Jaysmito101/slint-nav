#![recursion_limit = "2048"]

pub mod slint_bridge;

mod common;
pub use common::*;

pub mod services;
pub mod viewmodels;

use slint::ComponentHandle;

pub fn run(tokio_handle: tokio::runtime::Handle) -> Result<(), crate::Error> {
    let app = slint_bridge::AppWindow::new()?;

    let app_services = crate::services::initialize(app.as_weak(), tokio_handle)?;
    let _app_viewmodels = crate::viewmodels::initialize(&app, app_services.api().clone())?;

    app.run()?;

    Ok(())
}
