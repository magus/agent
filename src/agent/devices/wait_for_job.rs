pub(crate) fn wait_for_job(
    mut job: serde_json::Value,
    mut running: impl FnMut(serde_json::Value) -> std::io::Result<()>,
    mut status: impl FnMut() -> std::io::Result<serde_json::Value>,
) -> std::io::Result<serde_json::Value> {
    while job["status"] == "running" {
        running(job)?;
        std::thread::sleep(std::time::Duration::from_millis(250));
        job = status()?;
    }
    Ok(job)
}
