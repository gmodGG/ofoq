//! Pure URL and identifier rules, kept free of Tauri types so they can be unit-tested.

use tauri::Url;

/// Tab ids come from the UI (letters, digits, `-`, `_`). They become webview labels,
/// so anything else is rejected before it reaches the window system.
pub fn valid_tab_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Only plain web pages may be loaded in a tab. `javascript:`, `file:`,
/// `data:` and anything else are refused.
pub fn external_url(input: &str) -> Result<Url, String> {
    let url = Url::parse(input.trim()).map_err(|e| format!("invalid url: {e}"))?;
    match url.scheme() {
        "http" | "https" => Ok(url),
        other => Err(format!("unsupported scheme: {other}")),
    }
}

/// Plain http is upgraded to https, so pages load over an encrypted connection when possible.
pub fn upgrade_https(mut url: Url) -> Url {
    if url.scheme() == "http" {
        let _ = url.set_scheme("https");
        if url.port() == Some(80) {
            let _ = url.set_port(None);
        }
    }
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_ids_are_restricted() {
        assert!(valid_tab_id("i1ab-cd_2"));
        assert!(!valid_tab_id(""));
        assert!(!valid_tab_id("tab/../x"));
        assert!(!valid_tab_id("a b"));
        assert!(!valid_tab_id(&"x".repeat(65)));
    }

    #[test]
    fn only_web_schemes_are_allowed() {
        assert!(external_url("https://example.com/article/1").is_ok());
        assert!(external_url("  http://example.com  ").is_ok());
        assert!(external_url("javascript:alert(1)").is_err());
        assert!(external_url("file:///etc/passwd").is_err());
        assert!(external_url("data:text/html,hi").is_err());
        assert!(external_url("not a url").is_err());
    }

    #[test]
    fn http_is_upgraded_to_https() {
        let up = upgrade_https(external_url("http://example.com/a?b=1").unwrap());
        assert_eq!(up.as_str(), "https://example.com/a?b=1");
        let keep = upgrade_https(external_url("https://example.com/").unwrap());
        assert_eq!(keep.as_str(), "https://example.com/");
    }
}
