use tauri::ipc::Invoke;
use tauri::Wry;

const PREVIEW_COMMANDS: &[&str] = &["debug_report"];

pub fn allowed(label: &str, command: &str) -> bool {
    match label {
        "main" => true,
        l if l.starts_with("preview-") => PREVIEW_COMMANDS.contains(&command),
        l if l.starts_with("auth-") => command == "debug_report",
        _ => false,
    }
}

pub fn guard<F>(handler: F) -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static
where
    F: Fn(Invoke<Wry>) -> bool + Send + Sync + 'static,
{
    move |invoke: Invoke<Wry>| {
        let label = invoke.message.webview_ref().label().to_string();
        if !allowed(&label, invoke.message.command()) {
            tracing::warn!(
                "[ipc_guard] blocked `{}` from webview `{}`",
                invoke.message.command(),
                label
            );
            invoke.resolver.reject(format!(
                "ERR_IPC_FORBIDDEN: command not allowed from `{label}`"
            ));
            return true;
        }
        handler(invoke)
    }
}

#[cfg(test)]
mod tests {
    use super::allowed;

    #[test]
    fn main_window_allowed_remote_pages_restricted() {
        assert!(allowed("main", "download_from_url"));
        assert!(!allowed("preview-1", "open_auth_webview"));
        assert!(!allowed("auth-123", "open_auth_webview"));
        assert!(!allowed("somewhere-else", "download_from_url"));
    }
}
