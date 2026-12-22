#![recursion_limit = "256"]

use std::collections::HashMap;
use std::sync::Arc;
use tauri::Manager;
use tauri_plugin_deep_link::DeepLinkExt;

use tokio_util::sync::CancellationToken;

pub mod commands;
pub mod cookies;
pub mod core;
pub mod extension_storage;
pub mod external_url;
mod handlers;
pub mod hotkey;
pub mod ipc_guard;
pub mod local_bridge;
pub mod models;
pub mod platforms;
pub mod preview;
pub mod secrets;
pub mod storage;
pub mod tray;

struct DesktopCookieProvider;

impl omniget_core::platforms::cookie_provider::CookieProvider for DesktopCookieProvider {
    fn cookie_path_for(&self, domain: &str) -> Option<std::path::PathBuf> {
        let root = crate::cookies::root_domain_of(domain);
        if root.is_empty() {
            return None;
        }

        let slug = omniget_core::core::log_hook::current_cookie_slug();
        let path = crate::cookies::account_path_for_consumer(&root, slug.as_deref())
            .or_else(|| crate::cookies::account_path_for_consumer(&root, None))?;
        crate::cookies::touch_last_used(&root, slug.as_deref().unwrap_or("_default"));
        Some(path)
    }

    fn cookie_path_for_account(&self, domain: &str, slug: &str) -> Option<std::path::PathBuf> {
        let root = crate::cookies::root_domain_of(domain);
        if root.is_empty() {
            return None;
        }
        let path = crate::cookies::account_path_for_consumer(&root, Some(slug))?;
        crate::cookies::touch_last_used(&root, slug);
        Some(path)
    }

    fn manual_cookie_header(&self, domain: &str) -> Option<String> {
        let root = crate::cookies::root_domain_of(domain);
        if root != "x.com" && root != "twitter.com" {
            return None;
        }

        let raw = storage::settings_repository::global()
            .settings()
            .advanced
            .twitter_manual_cookie;
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }

        let parsed = core::cookie_parser::parse_cookie_input(trimmed, "");
        if !parsed.cookie_string.trim().is_empty() {
            Some(parsed.cookie_string)
        } else {
            Some(trimmed.to_string())
        }
    }
}

struct DesktopBilibiliRuntimeProvider;

impl omniget_core::platforms::bilibili::BilibiliRuntimeProvider for DesktopBilibiliRuntimeProvider {
    fn active_account_slug(&self) -> Option<String> {
        let registry = crate::cookies::load_registry();
        let bucket = registry.buckets.get("bilibili.com")?;

        if let Some(selected) = omniget_core::core::log_hook::current_cookie_slug() {
            if bucket
                .accounts
                .iter()
                .any(|a| a.slug == selected && a.slug != "_anonymous" && a.cookie_count > 0)
            {
                return Some(selected);
            }
        }

        let native = bucket
            .accounts
            .iter()
            .filter(|a| a.slug != "_anonymous" && a.slug != "_default" && a.cookie_count > 0)
            .max_by_key(|a| a.last_used_at_ms.unwrap_or(a.captured_at_ms))
            .map(|a| a.slug.clone());
        if native.is_some() {
            return native;
        }

        bucket
            .accounts
            .iter()
            .filter(|a| a.slug == "_default" && a.cookie_count > 0)
            .find(|a| desktop_bilibili_slug_has_session_cookie(&a.slug))
            .map(|a| a.slug.clone())
    }

    fn settings(&self) -> omniget_core::models::settings::AppSettings {
        storage::settings_repository::global().settings()
    }

    fn persist_account(
        &self,
        cookies: &[omniget_core::platforms::bilibili::BilibiliAuthCookie],
        uname: &str,
        source_label: &str,
    ) -> Result<String, String> {
        let slug = omniget_core::platforms::bilibili::auth::slug_from_uname(uname);
        let entries: Vec<crate::extension_storage::ExtensionCookie> = cookies
            .iter()
            .map(|cookie| crate::extension_storage::ExtensionCookie {
                domain: cookie.domain.clone(),
                http_only: cookie.http_only,
                path: cookie.path.clone(),
                secure: cookie.secure,
                expires: cookie.expires,
                name: cookie.name.clone(),
                value: cookie.value.clone(),
                host_only: cookie.host_only,
                same_site: cookie.same_site.clone(),
            })
            .collect();

        crate::cookies::storage::write_account_file("bilibili.com", &slug, &entries)
            .map_err(|e| e.to_string())?;

        let _registry_guard = crate::cookies::storage::lock_registry();
        let mut registry = crate::cookies::storage::load_registry();
        let now_ms = crate::cookies::storage::current_unix_ms();
        let bucket = registry
            .buckets
            .entry("bilibili.com".to_string())
            .or_insert_with(|| crate::cookies::storage::BucketEntry {
                platform_kind: "bilibili".to_string(),
                accounts: Vec::new(),
            });
        bucket.platform_kind = "bilibili".to_string();

        let alias = format!("{} · {}", uname, source_label);
        if let Some(existing) = bucket.accounts.iter_mut().find(|a| a.slug == slug) {
            existing.captured_at_ms = now_ms;
            existing.cookie_count = entries.len();
            existing.source_label = Some(source_label.to_string());
            existing.alias = alias;
        } else {
            bucket.accounts.push(crate::cookies::storage::AccountEntry {
                slug: slug.clone(),
                alias,
                source_url: Some("https://www.bilibili.com".to_string()),
                source_label: Some(source_label.to_string()),
                captured_at_ms: now_ms,
                cookie_count: entries.len(),
                last_used_at_ms: Some(now_ms),
            });
        }

        crate::cookies::storage::save_registry(&registry).map_err(|e| e.to_string())?;
        Ok(slug)
    }
}

fn desktop_bilibili_slug_has_session_cookie(slug: &str) -> bool {
    let path = match crate::cookies::account_path_for_consumer("bilibili.com", Some(slug)) {
        Some(p) => p,
        None => return false,
    };
    let content = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(_) => return false,
    };
    content.lines().any(|line| {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            return false;
        }
        line.split('\t').nth(5) == Some("SESSDATA")
    })
}

pub struct AppState {
    pub active_downloads: Arc<tokio::sync::Mutex<HashMap<u64, CancellationToken>>>,
    pub active_generic_downloads:
        Arc<tokio::sync::Mutex<HashMap<u64, (String, CancellationToken)>>>,
    pub registry: core::registry::PlatformRegistry,
    pub download_queue: Arc<tokio::sync::Mutex<core::queue::DownloadQueue>>,
    pub frontend_ready: Arc<tokio::sync::Mutex<bool>>,
    pub pending_external_events: Arc<tokio::sync::Mutex<Vec<external_url::ExternalUrlEvent>>>,
}

fn launched_hidden(app: &tauri::AppHandle) -> bool {
    let s = storage::config::load_settings(app);
    let args: Vec<String> = std::env::args().collect();
    omniget_core::core::app_launch::starts_hidden(&args, s.start_minimized)
}

fn init_tracing() {
    use tracing_subscriber::{fmt, EnvFilter};
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = fmt().with_env_filter(filter).try_init();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    init_tracing();

    tracing::info!(
        "{}",
        core::portable::startup_banner(
            env!("CARGO_PKG_VERSION"),
            std::process::id(),
            std::env::var("COBALTDROP_PORTABLE").ok().as_deref() == Some("1"),
            core::paths::app_data_dir().as_deref(),
        )
    );

    let mut registry = core::registry::PlatformRegistry::new();
    registry.register(Arc::new(platforms::gallerydl::GalleryDlDownloader::new()));
    registry.register(Arc::new(omniget_core::platforms::InstagramDownloader::new()));
    registry.register(Arc::new(omniget_core::platforms::ThreadsDownloader::new()));
    registry.register(Arc::new(omniget_core::platforms::PinterestDownloader::new()));
    registry.register(Arc::new(omniget_core::platforms::TikTokDownloader::new()));
    registry.register(Arc::new(omniget_core::platforms::TwitterDownloader::new()));
    registry.register(Arc::new(
        omniget_core::platforms::TwitchClipsDownloader::new(),
    ));
    registry.register(Arc::new(omniget_core::platforms::BlueskyDownloader::new()));
    registry.register(Arc::new(omniget_core::platforms::RedditDownloader::new()));
    registry.register(Arc::new(omniget_core::platforms::YouTubeDownloader::new()));
    registry.register(Arc::new(omniget_core::platforms::VimeoDownloader::new()));
    registry.register(Arc::new(omniget_core::platforms::BilibiliDownloader::new()));
    registry.register(Arc::new(omniget_core::platforms::DouyinDownloader::new()));
    registry.register(Arc::new(omniget_core::platforms::ArxivDownloader::new()));
    registry.register(Arc::new(
        omniget_core::platforms::HuggingFaceDownloader::new(),
    ));
    registry.register(Arc::new(
        omniget_core::platforms::GitHubReleaseDownloader::new(),
    ));
    registry.register(Arc::new(omniget_core::platforms::FtpDownloader::new()));
    registry.register(Arc::new(
        omniget_core::platforms::DirectFileDownloader::new(),
    ));
    registry.register(Arc::new(
        omniget_core::platforms::generic_ytdlp::GenericYtdlpDownloader::new(),
    ));

    let state = AppState {
        active_downloads: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
        active_generic_downloads: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
        registry,
        download_queue: Arc::new(tokio::sync::Mutex::new(core::queue::DownloadQueue::new(2))),
        frontend_ready: Arc::new(tokio::sync::Mutex::new(false)),
        pending_external_events: Arc::new(tokio::sync::Mutex::new(Vec::new())),
    };

    let second_profile = std::env::var_os("COBALTDROP_DATA_DIR").is_some()
        && std::env::var("COBALTDROP_PORTABLE").ok().as_deref() != Some("1");
    let builder = tauri::Builder::default();
    let builder = if second_profile {
        builder
    } else {
        builder.plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            if argv.iter().any(|a| external_url::is_wake_link(a)) {
                return;
            }
            if let Some(url) =
                external_url::find_external_url_arg(argv.iter().skip(1).map(|arg| arg.as_str()))
            {
                let app_handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(error) =
                        external_url::handle_external_url(&app_handle, url, "command-line").await
                    {
                        tracing::warn!(
                            "Failed to handle external URL from second instance: {}",
                            error
                        );
                    }
                });
            } else if !argv
                .iter()
                .any(|a| a == omniget_core::core::app_launch::BACKGROUND_FLAG)
            {
                tray::show_window(app);
            }
        }))
    };
    let builder = builder
        .manage(state)
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_process::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    let pressed =
                        event.state == tauri_plugin_global_shortcut::ShortcutState::Pressed;
                    if pressed {
                        hotkey::on_hotkey_pressed(app, shortcut);
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![omniget_core::core::app_launch::AUTOSTART_FLAG]),
        ))
        .setup(setup_app)
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::CloseRequested { api, .. } if window.label() == "main" => {
                api.prevent_close();
                let s = storage::config::load_settings(window.app_handle());
                if s.exit_on_close && !s.run_in_background {
                    tray::request_quit(window.app_handle());
                } else if cfg!(windows) && window.app_handle().tray_by_id("main-tray").is_none() {
                    let _ = window.minimize();
                } else {
                    let _ = window.hide();
                }
            }
            _ => {}
        })
        .invoke_handler(handlers::invoke_handler())
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(on_run_event);
}

#[inline(never)]
fn setup_app(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    omniget_core::core::secrets::install(std::sync::Arc::new(secrets::AppSecretStore));

    {
        #[cfg_attr(not(any(windows, target_os = "linux")), allow(unused_mut))]
        let mut builder =
            tauri::WebviewWindowBuilder::from_config(app.handle(), &app.config().app.windows[0])?;

        #[cfg(any(windows, target_os = "linux"))]
        let webview_dir = core::portable::portable_webview_dir_from_env();
        #[cfg(all(debug_assertions, any(windows, target_os = "linux")))]
        let webview_dir = webview_dir.or_else(core::portable::dev_webview_dir_from_env);
        #[cfg(any(windows, target_os = "linux"))]
        if let Some(webview_dir) = webview_dir {
            if let Err(e) = std::fs::create_dir_all(&webview_dir) {
                tracing::warn!(
                    "[portable] could not create {}: {}; WebView2 will use the default folder",
                    webview_dir.display(),
                    e
                );
            } else {
                tracing::info!("[portable] WebView2 pointed at {}", webview_dir.display());
                builder = builder.data_directory(webview_dir);
            }
        }

        #[cfg(target_os = "macos")]
        if core::portable::portable_webview_dir_from_env().is_some() {
            tracing::warn!(
                "[portable] on macOS the WebView keeps its data in ~/Library even in portable mode."
            );
        }

        let builder = builder.visible(!launched_hidden(app.handle()));
        builder.build()?;

        tracing::info!("[startup] main window created");
    }

    {
        let handle = app.handle().clone();
        omniget_core::platforms::bilibili::notify::set_emitter(Box::new(
            move |event: &str, payload: serde_json::Value| {
                use tauri::Emitter;
                let _ = handle.emit(event, payload);
            },
        ));
    }

    let settings = storage::settings_repository::global().settings();
    core::http_client::init_proxy(settings.proxy.clone());
    omniget_core::core::bandwidth_limiter::set_global_limit_str(&settings.download.speed_limit);
    core::http_fetcher::set_global_max_concurrent_segments(
        settings.advanced.max_concurrent_segments as usize,
    );
    omniget_core::platforms::cookie_provider::set_cookie_provider(Arc::new(DesktopCookieProvider));
    omniget_core::platforms::bilibili::set_runtime_provider(Arc::new(
        DesktopBilibiliRuntimeProvider,
    ));

    core::ytdlp::set_per_domain_cookie_fn(|url| {
        let parsed = url::Url::parse(url).ok()?;
        let host = parsed.host_str()?;
        let root = crate::cookies::root_domain_of(host);
        if root.is_empty() {
            return None;
        }
        let slug = omniget_core::core::log_hook::current_cookie_slug();
        let path = crate::cookies::account_path_for_consumer(&root, slug.as_deref())?;
        crate::cookies::touch_last_used(&root, slug.as_deref().unwrap_or("_default"));
        Some(path)
    });
    core::ytdlp::set_managed_cookies_only_fn(|| {
        storage::settings_repository::global()
            .settings()
            .download
            .always_use_managed_cookies
    });
    core::ytdlp::set_global_cookie_file_fn(|| {
        let s = storage::settings_repository::global().settings();
        let cf = s.download.cookie_file.clone();
        if !cf.is_empty() && std::path::Path::new(&cf).exists() {
            Some(cf)
        } else {
            None
        }
    });
    core::ytdlp::set_cookies_from_browser_fn(|| {
        storage::settings_repository::global()
            .settings()
            .advanced
            .cookies_from_browser
    });
    core::ytdlp::set_manual_cookie_header_fn(|| {
        storage::settings_repository::global()
            .settings()
            .advanced
            .twitter_manual_cookie
    });
    core::ytdlp::set_ext_referer_fn(|url| {
        extension_storage::read_extension_metadata(url).and_then(|m| m.referer)
    });
    core::ytdlp::set_include_auto_subs_fn(|| {
        storage::settings_repository::global()
            .settings()
            .download
            .include_auto_subtitles
    });
    core::ytdlp::set_caption_locale_fn(|| {
        let s = storage::settings_repository::global().settings();
        let locale = s.download.caption_locale.trim().to_string();
        if locale.is_empty() || locale.eq_ignore_ascii_case("auto") {
            let lang = s.appearance.language.trim().to_string();
            if lang.is_empty() {
                "en".to_string()
            } else {
                lang
            }
        } else {
            locale
        }
    });
    core::ytdlp::set_keep_vtt_fn(|| {
        storage::settings_repository::global()
            .settings()
            .download
            .keep_vtt
    });
    core::ytdlp::set_translate_metadata_fn(|| {
        let s = storage::settings_repository::global().settings();
        if s.download.translate_metadata {
            let lang = s.appearance.language.trim();
            if lang.is_empty() {
                None
            } else {
                Some(lang.to_string())
            }
        } else {
            None
        }
    });
    core::ytdlp::set_sponsorblock_fn(|| {
        storage::settings_repository::global()
            .settings()
            .download
            .youtube_sponsorblock
    });
    core::ytdlp::set_sponsorblock_mode_fn(|| {
        storage::settings_repository::global()
            .settings()
            .download
            .sponsorblock_mode
    });
    core::ytdlp::set_sponsorblock_categories_fn(|| {
        storage::settings_repository::global()
            .settings()
            .download
            .sponsorblock_categories
    });
    core::ytdlp::set_split_chapters_fn(|| {
        storage::settings_repository::global()
            .settings()
            .download
            .split_by_chapters
    });
    core::ytdlp::set_embed_metadata_fn(|| {
        storage::settings_repository::global()
            .settings()
            .download
            .embed_metadata
    });
    core::ytdlp::set_embed_thumbnail_fn(|| {
        storage::settings_repository::global()
            .settings()
            .download
            .embed_thumbnail
    });
    core::ytdlp::set_compatible_video_fn(|| {
        storage::settings_repository::global()
            .settings()
            .download
            .video_compatibility
            == "compatible"
    });
    core::ytdlp::set_speed_limit_fn(|| {
        let v = storage::settings_repository::global()
            .settings()
            .download
            .speed_limit;
        let t = v.trim();
        if t.is_empty() {
            None
        } else {
            Some(t.to_string())
        }
    });
    core::ytdlp::set_live_from_start_fn(|| {
        storage::settings_repository::global()
            .settings()
            .download
            .live_from_start
    });
    core::ytdlp::set_insecure_tls_fn(|| {
        storage::settings_repository::global()
            .settings()
            .advanced
            .insecure_tls
    });
    core::ytdlp::set_concurrent_fragments_fn(|| {
        storage::settings_repository::global()
            .settings()
            .advanced
            .concurrent_fragments
    });
    core::ytdlp::set_user_agent_fn(|| {
        let v = storage::settings_repository::global()
            .settings()
            .advanced
            .user_agent;
        let t = v.trim();
        if t.is_empty() {
            None
        } else {
            Some(t.to_string())
        }
    });
    {
        let cookie_app = app.handle().clone();
        core::ytdlp::set_cookie_error_sink(move || {
            let _ = tauri::Emitter::emit(&cookie_app, "cookie-error", true);
        });
    }
    {
        if core::download_journal::init().is_err() {
            tracing::warn!("download journal unavailable; evidence persistence is incomplete");
        }
        let app_handle = app.handle().clone();
        omniget_core::core::log_hook::set_log_sink(std::sync::Arc::new(move |id, line| {
            let line = core::flight_recorder::redact(line);
            let should_emit = core::download_log::push_line(id, &line);
            if should_emit {
                let _ = tauri::Emitter::emit(
                    &app_handle,
                    "download-log-update",
                    serde_json::json!({ "id": id, "line": line }),
                );
            }
        }));
    }
    core::recovery::init_from_disk();
    core::queue_history::init_from_disk();
    core::channels::init_from_disk();
    core::channel_poller::start(app.handle().clone());
    core::queue::start_scheduler(app.handle().clone());
    commands::global_dl::start_background(app.handle().clone());
    {
        let app_handle = app.handle().clone();
        tauri::async_runtime::spawn(async move {
            let state = app_handle.state::<AppState>();
            let snapshot = {
                let mut q = state.download_queue.lock().await;
                q.hydrate_from_history();
                q.get_state()
            };
            if !snapshot.is_empty() {
                core::queue::emit_queue_state_from_state(&app_handle, snapshot);
            }
        });
    }
    {
        let pending = core::recovery::list();
        if !pending.is_empty() {
            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(800)).await;
                let _ = tauri::Emitter::emit(
                    &app_handle,
                    "recovery-available",
                    serde_json::json!({ "count": pending.len() }),
                );
            });
        }
    }
    {
        let app_handle = app.handle().clone();
        app.deep_link().on_open_url(move |event| {
            for url in event.urls() {
                let raw = url.to_string();
                let handle = app_handle.clone();
                if external_url::is_wake_link(&raw) {
                    continue;
                }
                tauri::async_runtime::spawn(async move {
                    if let Err(error) =
                        external_url::handle_external_url(&handle, raw, "deep-link").await
                    {
                        tracing::warn!("Failed to handle deep-link URL: {}", error);
                    }
                });
            }
        });
    }
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    {
        if let Err(error) = app.deep_link().register_all() {
            tracing::warn!("Failed to register cobaltdrop:// scheme: {}", error);
        }
    }
    tray::setup(app.handle())?;
    hotkey::register_from_settings(app.handle());
    storage::settings_effects::install(app.handle().clone());

    extension_storage::cleanup_legacy_native_messaging();

    if !cookies::storage::has_been_migrated() {
        match cookies::migrate_legacy_if_needed() {
            Ok(_) => {
                let legacy = extension_storage::extension_cookie_file_path();
                if legacy.exists() {
                    if let Err(err) = std::fs::remove_file(&legacy) {
                        tracing::warn!(
                            "cookies: failed to remove legacy file {}: {}",
                            legacy.display(),
                            err
                        );
                    }
                }
            }
            Err(err) => tracing::warn!("cookies: legacy migration skipped: {err}"),
        }
    }

    {
        let app_handle = app.handle().clone();
        let aria2_enabled = settings.bridge.aria2_rpc_enabled;
        let aria2_port = settings.bridge.aria2_rpc_port;
        let mut aria2_secret = settings.bridge.aria2_rpc_secret.clone();
        if aria2_enabled && aria2_secret.trim().is_empty() {
            let generated = local_bridge::generate_token();
            match storage::config::update_settings(&app_handle, |s| {
                if s.bridge.aria2_rpc_secret.trim().is_empty() {
                    s.bridge.aria2_rpc_secret = generated.clone();
                }
            }) {
                Ok(updated) => aria2_secret = updated.bridge.aria2_rpc_secret,
                Err(err) => {
                    tracing::warn!("[aria2-rpc] failed to persist auto-generated secret: {err}");
                    aria2_secret = generated;
                }
            }
        }
        tauri::async_runtime::spawn(async move {
            local_bridge::spawn(app_handle.clone()).await;
            if aria2_enabled {
                local_bridge::aria2_rpc::sync(&app_handle, aria2_enabled, aria2_port, aria2_secret)
                    .await;
            }
        });
    }
    tauri::async_runtime::spawn(async {
        if let Err(e) = core::ytdlp::ensure_ytdlp().await {
            tracing::warn!("yt-dlp not available at startup: {}", e);
        }
        core::dependencies::ensure_js_runtime().await;
        let _ = omniget_core::core::blocking::spawn_blocking(
            core::ytdlp::cleanup_stale_pyinstaller_dirs,
        )
        .await;
        tokio::time::sleep(std::time::Duration::from_secs(45)).await;
        for _ in 0..12 {
            let Some(ytdlp) = core::ytdlp::find_ytdlp_cached().await else {
                break;
            };
            match core::ytdlp::check_ytdlp_update_detailed(&ytdlp).await {
                Ok(core::ytdlp::UpdateCheck::Updated) => {
                    tracing::info!("yt-dlp updated successfully");
                    break;
                }
                Ok(core::ytdlp::UpdateCheck::UpToDate)
                | Ok(core::ytdlp::UpdateCheck::AlreadyChecked) => {
                    tracing::debug!("yt-dlp already up to date");
                    break;
                }
                Ok(core::ytdlp::UpdateCheck::Busy) => {
                    tracing::debug!("yt-dlp update check deferred: downloads running");
                    tokio::time::sleep(std::time::Duration::from_secs(300)).await;
                }
                Err(e) => {
                    tracing::warn!("yt-dlp update check failed: {}", e);
                    break;
                }
            }
        }
    });

    if let Some(url) = external_url::find_external_url_arg(std::env::args().skip(1)) {
        let app_handle = app.handle().clone();
        tauri::async_runtime::spawn(async move {
            if let Err(error) =
                external_url::handle_external_url(&app_handle, url, "command-line").await
            {
                tracing::warn!("Failed to handle startup external URL: {}", error);
            }
        });
    }

    crate::commands::autostart::sync_at_startup(
        app.handle(),
        crate::commands::settings::autostart_wanted(&storage::config::load_settings(app.handle())),
    );

    use omniget_core::core::app_launch::{startup_visibility, StartupVisibility};
    let args: Vec<String> = std::env::args().collect();
    let tray_available = !cfg!(windows) || app.tray_by_id("main-tray").is_some();
    let visibility = startup_visibility(&args, settings.start_minimized, tray_available);
    let hidden = visibility == StartupVisibility::Hidden;
    if visibility == StartupVisibility::Minimized {
        if let Some(window) = app.get_webview_window("main") {
            if let Err(error) = window.show().and_then(|_| window.minimize()) {
                tracing::warn!("[startup] could not minimize to the taskbar: {error}");
            }
        }
    }
    if hidden {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.hide();
        }
    }
    if let Some(dir) = omniget_core::core::paths::app_data_dir() {
        if let Some(launch) = omniget_core::core::app_launch::current(hidden) {
            if let Err(e) = omniget_core::core::app_launch::record_in(&dir, &launch) {
                tracing::warn!("[startup] app-launch.json: {e}");
            }
        }
    }

    Ok(())
}

#[inline(never)]
fn on_run_event(_app_handle: &tauri::AppHandle, event: tauri::RunEvent) {
    if let tauri::RunEvent::ExitRequested { .. } = &event {
        crate::core::queue::flush_on_exit(std::time::Duration::from_secs(2));
        crate::core::download_journal::flush_on_exit(std::time::Duration::from_secs(2));
    }
}
