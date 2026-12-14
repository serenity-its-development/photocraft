//! Preferences stored while hosted by OneOS: the page's storage is the host's, shared by whoever signs in there,
//! so the recent file names (`fileHandling.recentFiles`) are stored empty.

/// `text` (the preferences JSON) with no recent file names; text that is not JSON is stored as it is.
pub fn without_recent_files(text: &str) -> String {
    let Ok(mut v) = serde_json::from_str::<serde_json::Value>(text) else { return text.to_string() };
    if let Some(files) = v.get_mut("fileHandling").and_then(|f| f.get_mut("recentFiles")) {
        *files = serde_json::json!([]);
    }
    v.to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn recent_files_are_not_stored() {
        let kept = super::without_recent_files(r#"{"fileHandling":{"recentFiles":["/secret.psd"],"recentFileCount":10},"theme":"dark"}"#);
        assert!(!kept.contains("secret.psd") && kept.contains("recentFileCount") && kept.contains("dark"), "{kept}");
    }
}
