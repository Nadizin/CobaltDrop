use serde::Serialize;
use tauri::utils::config::BundleType;
use tauri::AppHandle;

#[tauri::command]
pub fn force_exit_app(app: AppHandle) {
    app.exit(0);
}

#[derive(Debug, Serialize)]
pub struct DebugInfo {
    pub os: String,
    pub arch: String,
    pub os_family: String,
    pub proxy_enabled: bool,
}

#[tauri::command]
pub fn get_debug_info(app: AppHandle) -> DebugInfo {
    let settings = crate::storage::config::load_settings(&app);
    DebugInfo {
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        os_family: std::env::consts::FAMILY.to_string(),
        proxy_enabled: settings.proxy.enabled,
    }
}

#[derive(Debug, Serialize)]
pub struct PortableInfo {
    pub is_portable: bool,
    pub data_dir: Option<String>,
    // WHY: wry ignores data_directory on WKWebView, so on macOS session data stays under ~/Library.
    pub macos_webview_notice: bool,
}

#[tauri::command]
pub fn get_portable_info() -> PortableInfo {
    let is_portable = std::env::var("OMNIGET_PORTABLE").ok().as_deref() == Some("1");

    PortableInfo {
        is_portable,
        data_dir: std::env::var("OMNIGET_DATA_DIR").ok(),
        macos_webview_notice: cfg!(target_os = "macos") && is_portable,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InstallInfo {
    pub kind: String,
    pub self_update: bool,
    pub download_url: String,
}

fn detect_install_info(
    os: &str,
    portable: bool,
    bundle: Option<BundleType>,
    flatpak: bool,
    appimage: bool,
    has_deb_marker: bool,
    has_rpm_marker: bool,
) -> InstallInfo {
    if portable || (os == "windows" && !matches!(bundle, Some(BundleType::Nsis | BundleType::Msi)))
    {
        return InstallInfo {
            kind: "portable".into(),
            self_update: false,
            download_url: String::new(),
        };
    }

    match os {
        "linux" => {
            if flatpak {
                InstallInfo {
                    kind: "flatpak".into(),
                    self_update: false,
                    download_url: String::new(),
                }
            } else if appimage {
                InstallInfo {
                    kind: "appimage".into(),
                    self_update: false,
                    download_url: String::new(),
                }
            } else if has_deb_marker {
                InstallInfo {
                    kind: "deb".into(),
                    self_update: false,
                    download_url: String::new(),
                }
            } else if has_rpm_marker {
                InstallInfo {
                    kind: "rpm".into(),
                    self_update: false,
                    download_url: String::new(),
                }
            } else {
                InstallInfo {
                    kind: "package".into(),
                    self_update: false,
                    download_url: String::new(),
                }
            }
        }
        "macos" => InstallInfo {
            kind: "app".into(),
            self_update: false,
            download_url: String::new(),
        },
        "windows" => InstallInfo {
            kind: if bundle == Some(BundleType::Msi) {
                "msi"
            } else {
                "installer"
            }
            .into(),
            self_update: false,
            download_url: String::new(),
        },
        _ => InstallInfo {
            kind: "unknown".into(),
            self_update: false,
            download_url: String::new(),
        },
    }
}

#[cfg(target_os = "linux")]
fn linux_package_markers() -> (bool, bool) {
    use std::path::Path;
    if Path::new("/var/lib/dpkg/info/cobaltdrop.list").exists() {
        return (true, false);
    }
    if let Ok(exe) = std::env::current_exe() {
        let exe_s = exe.to_string_lossy().to_string();
        if std::process::Command::new("dpkg")
            .args(["-S", &exe_s])
            .output()
            .is_ok_and(|o| o.status.success())
        {
            return (true, false);
        }
        if std::process::Command::new("rpm")
            .args(["-qf", &exe_s])
            .output()
            .is_ok_and(|o| o.status.success())
        {
            return (false, true);
        }
    }
    let has_deb = Path::new("/etc/debian_version").exists();
    let has_rpm = Path::new("/etc/redhat-release").exists()
        || Path::new("/etc/fedora-release").exists()
        || Path::new("/etc/SuSE-release").exists();
    (has_deb && !has_rpm, has_rpm)
}

#[cfg(not(target_os = "linux"))]
fn linux_package_markers() -> (bool, bool) {
    (false, false)
}

#[tauri::command]
pub fn get_install_info() -> InstallInfo {
    let portable = std::env::var("OMNIGET_PORTABLE").ok().as_deref() == Some("1");
    let flatpak =
        std::env::var_os("FLATPAK_ID").is_some() || std::path::Path::new("/.flatpak-info").exists();
    let appimage = std::env::var_os("APPIMAGE").is_some_and(|v| !v.is_empty());
    let (has_deb, has_rpm) = if cfg!(target_os = "linux") && !flatpak && !appimage && !portable {
        linux_package_markers()
    } else {
        (false, false)
    };
    detect_install_info(
        std::env::consts::OS,
        portable,
        tauri::utils::platform::bundle_type(),
        flatpak,
        appimage,
        has_deb,
        has_rpm,
    )
}

#[cfg(test)]
mod tests {
    use super::{detect_install_info, BundleType};

    #[test]
    fn linux_install_kinds_disable_self_update() {
        let deb = detect_install_info("linux", false, None, false, false, true, false);
        assert_eq!(deb.kind, "deb");
        assert!(!deb.self_update);
        assert_eq!(deb.download_url, "");

        let rpm = detect_install_info("linux", false, None, false, false, false, true);
        assert_eq!(rpm.kind, "rpm");
        assert!(!rpm.self_update);

        let appimage = detect_install_info("linux", false, None, false, true, true, false);
        assert_eq!(appimage.kind, "appimage");
        assert!(!appimage.self_update);

        let flatpak = detect_install_info("linux", false, None, true, false, false, false);
        assert_eq!(flatpak.kind, "flatpak");
        assert!(!flatpak.self_update);
    }

    #[test]
    fn windows_install_kinds_disable_self_update() {
        let portable = detect_install_info(
            "windows",
            true,
            Some(BundleType::Nsis),
            false,
            false,
            false,
            false,
        );
        assert_eq!(portable.kind, "portable");
        assert!(!portable.self_update);

        let installer = detect_install_info(
            "windows",
            false,
            Some(BundleType::Nsis),
            false,
            false,
            false,
            false,
        );
        assert_eq!(installer.kind, "installer");
        assert!(!installer.self_update);

        let msi = detect_install_info(
            "windows",
            false,
            Some(BundleType::Msi),
            false,
            false,
            false,
            false,
        );
        assert_eq!(msi.kind, "msi");
        assert!(!msi.self_update);
    }

    #[test]
    fn windows_standalone_exe_without_portable_marker_does_not_self_update() {
        let standalone = detect_install_info("windows", false, None, false, false, false, false);
        assert_eq!(standalone.kind, "portable");
        assert!(!standalone.self_update);
        assert_eq!(standalone.download_url, "");
    }
}
