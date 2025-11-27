use tokio::runtime;

fn main() -> std::result::Result<(), slint_nav::Error> {
    let multi_threaded_rt = runtime::Runtime::new()?;
    let tokio_handle = multi_threaded_rt.handle();
    slint_nav::run(tokio_handle.clone())?;
    Ok(())
}
