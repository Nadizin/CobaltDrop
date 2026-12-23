#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn check_portable_mode() {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if cobaltdrop_lib::core::portable::is_portable_exe_name(&exe)
                || dir.join("portable.txt").exists()
                || dir.join(".portable").exists()
            {
                let data_dir = dir.join("data");
                let _ = std::fs::create_dir_all(&data_dir);
                std::env::set_var("COBALTDROP_PORTABLE", "1");
                std::env::set_var("COBALTDROP_DATA_DIR", data_dir.to_string_lossy().to_string());
                std::env::set_var("OMNIGET_PORTABLE", "1");
                std::env::set_var("OMNIGET_DATA_DIR", data_dir.to_string_lossy().to_string());

                #[cfg(windows)]
                if std::env::var("WEBVIEW2_USER_DATA_FOLDER").is_err() {
                    let webview_dir = data_dir.join("webview");
                    let _ = std::fs::create_dir_all(&webview_dir);
                    std::env::set_var(
                        "WEBVIEW2_USER_DATA_FOLDER",
                        webview_dir.to_string_lossy().to_string(),
                    );
                }

                let portable_settings = data_dir.join("settings.json");
                if !portable_settings.exists() {
                    if let Some(os_settings) = dirs::data_dir()
                        .map(|d| d.join("cobaltdrop").join("settings.json"))
                        .filter(|p| p.exists())
                    {
                        let _ = std::fs::copy(&os_settings, &portable_settings);
                    }
                }
            }
        }
    }
}

#[cfg(debug_assertions)]
fn use_dev_profile() {
    use cobaltdrop_lib::core::paths;
    let Some(dir) = paths::dev_profile_dir(
        std::env::var_os("COBALTDROP_DATA_DIR").is_some()
            || std::env::var_os("OMNIGET_DATA_DIR").is_some(),
        std::env::var("COBALTDROP_PORTABLE").ok().as_deref() == Some("1"),
        std::env::var(paths::DEV_REAL_PROFILE_ENV).ok().as_deref(),
        dirs::data_dir().as_deref(),
    ) else {
        return;
    };
    let _ = std::fs::create_dir_all(&dir);
    std::env::set_var("COBALTDROP_DATA_DIR", &dir);
    std::env::set_var("OMNIGET_DATA_DIR", &dir);
    std::env::set_var("COBALTDROP_DEV_PROFILE", "1");
    if std::env::var_os("COBALTDROP_KEYRING").is_none() {
        std::env::set_var("COBALTDROP_KEYRING", "0");
    }
}

fn setup_environment() {
    std::env::remove_var("PYTHONHOME");
    std::env::remove_var("PYTHONPATH");

    if let Some(bin_dir) = cobaltdrop_lib::core::paths::app_data_dir().map(|d| d.join("bin")) {
        let sep = if cfg!(windows) { ";" } else { ":" };
        let current = std::env::var("PATH").unwrap_or_default();
        std::env::set_var("PATH", format!("{}{}{}", bin_dir.display(), sep, current));
    }

    std::env::set_var("PYTHONIOENCODING", "utf-8");
    std::env::set_var("PYTHONUTF8", "1");
    std::env::set_var("PYTHONLEGACYWINDOWSSTDIO", "0");

    #[cfg(target_os = "linux")]
    if std::env::var("WEBKIT_DISABLE_DMABUF_RENDERER").is_err() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }

    #[cfg(target_os = "linux")]
    if cobaltdrop_lib::core::portable::should_use_appimage_x11(
        std::env::var_os("APPIMAGE").as_deref(),
        std::env::var_os("GDK_BACKEND").as_deref(),
        std::env::var_os("XDG_SESSION_TYPE").as_deref(),
        std::env::var_os("DISPLAY").as_deref(),
    ) {
        std::env::set_var("GDK_BACKEND", "x11");
    }
}

#[cfg(windows)]
fn check_fixed_webview_runtime() {
    if std::env::var_os("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER").is_some() {
        return;
    }
    let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|p| p.to_path_buf()))
    else {
        return;
    };
    if let Some(runtime) = cobaltdrop_lib::core::portable::find_fixed_runtime(&dir) {
        std::env::set_var("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER", &runtime);
    }
}

fn main() {
    check_portable_mode();
    #[cfg(debug_assertions)]
    use_dev_profile();
    #[cfg(windows)]
    check_fixed_webview_runtime();
    setup_environment();
    cobaltdrop_lib::run()
}
