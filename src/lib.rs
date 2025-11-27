#![recursion_limit = "2048"]

slint::include_modules!();

mod common;
pub use common::*;

pub mod services;
pub mod viewmodels;

pub fn run(tokio_handle: tokio::runtime::Handle) -> Result<(), crate::Error> {
    let app = AppWindow::new()?;

    let app_services = crate::services::initialize(app.as_weak(), tokio_handle)?;
    let _app_viewmodels = crate::viewmodels::initialize(&app, app_services.api().clone())?;

    app.run()?;

    Ok(())
}
