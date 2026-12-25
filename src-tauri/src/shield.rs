//! Ad and tracker protection for the native page layer.
//!
//! Two layers work together:
//! 1. Top-level navigations to known ad or tracker hosts are refused (see `allow_navigation`).
//! 2. An initialization script runs before each page: it hides common ad containers and
//!    stops pop-up windows (see `init_script`).

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use tauri::Url;

static ENABLED: AtomicBool = AtomicBool::new(true);
static BLOCKED: AtomicU64 = AtomicU64::new(0);

/// Well-known advertising and tracking domains. A host matches when it equals one of these
/// or is a subdomain of one of them.
const BLOCKED_HOSTS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "adservice.google.com",
    "googletagservices.com",
    "googletagmanager.com",
    "taboola.com",
    "outbrain.com",
    "criteo.com",
    "criteo.net",
    "scorecardresearch.com",
    "adnxs.com",
    "pubmatic.com",
    "rubiconproject.com",
    "openx.net",
    "moatads.com",
    "amazon-adsystem.com",
    "popads.net",
    "popcash.net",
    "propellerads.com",
    "adsterra.com",
    "exoclick.com",
    "juicyads.com",
    "hotjar.com",
    "mixpanel.com",
];

/// Hides common ad containers. Runs inside each page, so it only affects page content.
const COSMETIC_JS: &str = r#"
function ofoqHideAds(){
  var s=document.createElement('style');
  s.textContent='[id^="google_ads"],[id^="div-gpt-ad"],[class*="adsbygoogle"],ins.adsbygoogle,[data-ad-slot],[class*="taboola"],[class*="outbrain"]{display:none!important}';
  (document.head||document.documentElement).appendChild(s);
}
if(document.documentElement){ofoqHideAds()}else{document.addEventListener('DOMContentLoaded',ofoqHideAds)}
window.open=function(){return null};
"#;

pub fn is_blocked_host(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    BLOCKED_HOSTS
        .iter()
        .any(|domain| host == *domain || host.ends_with(&format!(".{domain}")))
}

/// Called for every top-level navigation. Returns `false` to refuse it.
pub fn allow_navigation(url: &Url) -> bool {
    if !ENABLED.load(Ordering::Relaxed) {
        return true;
    }
    match url.host_str() {
        Some(host) if is_blocked_host(host) => {
            BLOCKED.fetch_add(1, Ordering::Relaxed);
            false
        }
        _ => true,
    }
}

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

pub fn blocked_count() -> u64 {
    BLOCKED.load(Ordering::Relaxed)
}

/// Script injected into each new page. It carries the current on/off state, so the
/// cosmetic layer follows the setting when a page is opened.
pub fn init_script() -> String {
    let on = ENABLED.load(Ordering::Relaxed);
    format!(
        "window.__ofoqShield={on};(function(){{if(!window.__ofoqShield)return;{}}})();",
        COSMETIC_JS
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_domains_and_subdomains_only() {
        assert!(is_blocked_host("doubleclick.net"));
        assert!(is_blocked_host("ad.doubleclick.net"));
        assert!(is_blocked_host("AD.DoubleClick.NET."));
        assert!(!is_blocked_host("notdoubleclick.net"));
        assert!(!is_blocked_host("example.com"));
        assert!(!is_blocked_host("google.com"));
    }
}
