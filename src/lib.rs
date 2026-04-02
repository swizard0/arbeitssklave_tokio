
pub fn callback<F, E, O>(
    future: F,
    echo: E,
    tokio: &tokio::runtime::Handle,
)
where F: Future + Send + 'static,
      E: arbeitssklave::komm::Echo<O> + Send + 'static,
      O: From<F::Output>,
{
    tokio.spawn(async move {
        let stamp_data = future.await;
        if let Err(error) = echo.commit_echo(stamp_data.into()) {
            log::error!("callback reply error: {error:?}");
        }
    });
}
