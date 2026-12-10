//! OmniLink Tauri v2 shell: main window, system tray, and strict navigation guards.

#![forbid(unsafe_code)]

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    webview::{NewWindowResponse, WebviewWindowBuilder},
    Manager, Url, WebviewUrl,
};

/// Returns `true` only when `url` targets the local OmniLink frontend origin.
///
/// In debug builds, the local Vite dev server on port 1420 is also permitted.
/// All external origins, file URLs, custom schemes, and userinfo URLs fail closed.
pub fn is_allowed_navigation_url(url: &Url, is_debug: bool) -> bool {
    if !url.username().is_empty() || url.password().is_some() {
        return false;
    }

    let is_tauri_origin =
        (url.scheme() == "tauri" && url.host_str() == Some("localhost") && url.port().is_none())
            || ((url.scheme() == "http" || url.scheme() == "https")
                && url.host_str() == Some("tauri.localhost")
                && url.port().is_none());

    if is_tauri_origin {
        return true;
    }

    if is_debug
        && url.scheme() == "http"
        && matches!(url.host_str(), Some("localhost" | "127.0.0.1"))
        && url.port() == Some(1420)
    {
        return true;
    }

    false
}

/// Initializes and runs the OmniLink Tauri desktop shell.
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&quit_item])?;

            let tray_icon = app
                .default_window_icon()
                .cloned()
                .ok_or("missing default window icon")?;

            let _tray = TrayIconBuilder::with_id("main-tray")
                .icon(tray_icon)
                .tooltip("OmniLink")
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app_handle, event| {
                    if event.id.as_ref() == "quit" {
                        app_handle.exit(0);
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app_handle = tray.app_handle();
                        if let Some(window) = app_handle.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                })
                .build(app)?;

            let _main_window =
                WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                    .title("OmniLink")
                    .inner_size(1000.0, 700.0)
                    .resizable(true)
                    .on_navigation(|url| is_allowed_navigation_url(url, cfg!(debug_assertions)))
                    .on_new_window(|_url, _features| NewWindowResponse::Deny)
                    .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to run OmniLink desktop shell");
}

#[cfg(test)]
mod tests {
    use super::is_allowed_navigation_url;
    use tauri::Url;

    fn parse(raw: &str) -> Url {
        Url::parse(raw).expect("valid test URL")
    }

    #[test]
    fn allows_local_tauri_origins_in_release_and_debug() {
        for raw in [
            "tauri://localhost/index.html",
            "http://tauri.localhost/index.html",
            "https://tauri.localhost/index.html",
        ] {
            let url = parse(raw);
            assert!(is_allowed_navigation_url(&url, false), "release: {raw}");
            assert!(is_allowed_navigation_url(&url, true), "debug: {raw}");
        }
    }

    #[test]
    fn allows_dev_server_only_in_debug() {
        for raw in ["http://localhost:1420/", "http://127.0.0.1:1420/index.html"] {
            let url = parse(raw);
            assert!(is_allowed_navigation_url(&url, true), "debug: {raw}");
            assert!(!is_allowed_navigation_url(&url, false), "release: {raw}");
        }
    }

    #[test]
    fn rejects_external_and_unexpected_urls() {
        for raw in [
            "https://example.com/",
            "http://localhost:3000/",
            "https://tauri.localhost:8443/",
            "http://tauri.localhost.evil.com/",
            "http://user@tauri.localhost/",
            "file:///C:/Windows/System32/calc.exe",
            "javascript:alert(1)",
            "data:text/html,<h1>x</h1>",
        ] {
            let url = parse(raw);
            assert!(!is_allowed_navigation_url(&url, false), "release: {raw}");
            assert!(!is_allowed_navigation_url(&url, true), "debug: {raw}");
        }
    }
}
