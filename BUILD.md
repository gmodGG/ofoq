# Ofoq Browser (Tauri)

## Build on Windows (recommended)
1. Push this folder to a GitHub repository.
2. Open the Actions tab and run **Build Ofoq for Windows** (or push a commit).
3. Download the `ofoq-windows` artifact: it contains `ofoq-browser.exe` and the NSIS installer.

## Build locally on Windows
Requirements: Rust (stable), Node.js 20+, WebView2 runtime, Visual Studio Build Tools (C++ workload).

    npx @tauri-apps/cli@2 build

Output: `src-tauri/target/release/ofoq-browser.exe` and `src-tauri/target/release/bundle/nsis/`.
Allow roughly 15-25 minutes on the first build; it needs at least 8 GB RAM.

## Structure
- `ui/index.html`: browser chrome (tabs, address bar, settings, bookmarks).
- `src-tauri/src/main.rs`: native webview per tab, page loading, navigation events.
- `src-tauri/src/navigation.rs`: URL and tab-id validation, with unit tests (`cargo test`).

## Known limitations
- Find-in-page (Ctrl+F) does not search inside real web pages yet.
- Downloads are still simulated in the UI; they are not wired to the native layer yet.
- Tab titles show the site host name rather than the page title.
