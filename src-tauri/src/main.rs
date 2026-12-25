#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod navigation;
mod shield;

use serde_json::json;
use tauri::{
    webview::{PageLoadEvent, WebviewBuilder},
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewUrl,
};

/// Every tab that shows a real web page owns one native child webview, labelled `tab-<tabId>`.
/// The browser chrome is the main webview and is never touched here.
const PREFIX: &str = "tab-";

fn label_for(tab: &str) -> Result<String, String> {
    if !navigation::valid_tab_id(tab) {
        return Err(format!("invalid tab id: {tab}"));
    }
    Ok(format!("{PREFIX}{tab}"))
}

fn hide_other_pages(app: &AppHandle, keep: &str) {
    for (name, page) in app.webviews() {
        if name.starts_with(PREFIX) && name != keep {
            let _ = page.hide();
        }
    }
}

/// Show `url` for `tab` inside the rectangle x,y,w,h (CSS pixels of the chrome window).
/// Creates the page the first time, moves and resizes it afterwards, and navigates only
/// when the requested URL differs from what the page is already showing.
#[tauri::command]
fn show_page(
    app: AppHandle,
    tab: String,
    url: String,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
) -> Result<(), String> {
    let target = navigation::upgrade_https(navigation::external_url(&url)?);
    let label = label_for(&tab)?;
    let position = LogicalPosition::new(x.max(0.0), y.max(0.0));
    let size = LogicalSize::new(w.max(1.0), h.max(1.0));

    hide_other_pages(&app, &label);

    if let Some(page) = app.get_webview(&label) {
        page.set_position(position).map_err(|e| e.to_string())?;
        page.set_size(size).map_err(|e| e.to_string())?;
        let current = page.url().map(|u| u.to_string()).unwrap_or_default();
        if current != target.to_string() {
            page.navigate(target).map_err(|e| e.to_string())?;
        }
        page.show().map_err(|e| e.to_string())?;
        return Ok(());
    }

    let window = app.get_window("main").ok_or("main window not found")?;
    let tab_id = tab.clone();
    let builder = WebviewBuilder::new(&label, WebviewUrl::External(target))
        .initialization_script(&shield::init_script())
        .on_navigation(|url| shield::allow_navigation(url))
        .on_page_load(move |page, payload| {
            // Report the real location so the address bar follows links and redirects.
            if payload.event() == PageLoadEvent::Finished {
                let _ = page.app_handle().emit(
                    "page-url",
                    json!({ "tab": tab_id, "url": payload.url().to_string() }),
                );
            }
        });
    window
        .add_child(builder, position, size)
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Hide every page. Used while menus, dialogs or the start page are visible,
/// because native pages always paint above the HTML chrome.
#[tauri::command]
fn hide_pages(app: AppHandle) {
    for (name, page) in app.webviews() {
        if name.starts_with(PREFIX) {
            let _ = page.hide();
        }
    }
}

#[tauri::command]
fn close_page(app: AppHandle, tab: String) -> Result<(), String> {
    let label = label_for(&tab)?;
    if let Some(page) = app.get_webview(&label) {
        page.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn page_action(app: AppHandle, tab: String, action: String) -> Result<(), String> {
    let label = label_for(&tab)?;
    let page = app.get_webview(&label).ok_or("page not open")?;
    let script = match action.as_str() {
        "reload" => "location.reload()",
        "back" => "history.back()",
        "forward" => "history.forward()",
        other => return Err(format!("unknown action: {other}")),
    };
    page.eval(script).map_err(|e| e.to_string())
}

/// Turn ad and tracker blocking on or off. Pages opened afterwards pick up the new state.
#[tauri::command]
fn set_shield(on: bool) {
    shield::set_enabled(on);
}

/// Number of top-level navigations refused by the shield since the app started.
#[tauri::command]
fn shield_stats() -> u64 {
    shield::blocked_count()
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            show_page,
            hide_pages,
            close_page,
            page_action,
            set_shield,
            shield_stats
        ])
        .run(tauri::generate_context!())
        .expect("error while running Ofoq");
}
