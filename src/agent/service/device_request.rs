pub fn device_request(path: &str) -> std::io::Result<()> {
    let directory = crate::platform::runtime_dir()?.join("service");
    crate::devices::run_client_at(path, &directory)
}
