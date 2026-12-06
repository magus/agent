pub(crate) fn local_service_file() -> Option<std::path::PathBuf> {
    std::env::var_os("AGENT_LOCAL_WORKSPACE_SERVICE").map(Into::into)
}
