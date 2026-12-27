pub fn device_request(path: &std::path::Path) -> std::io::Result<()> {
    crate::devices::run_client_at(path, &super::service_paths::service_socket()?)
}
