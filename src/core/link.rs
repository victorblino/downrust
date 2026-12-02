//! What kind of link the user pasted.

/// Trims and checks that `s` looks like an http(s) link with a host.
pub fn normalize(s: &str) -> Result<String, &'static str> {
    let s = s.trim();
    if s.is_empty() {
        return Err("Cole um link primeiro.");
    }
    let with_scheme = if s.starts_with("http://") || s.starts_with("https://") {
        s.to_string()
    } else if !s.contains("://") && host(&format!("https://{s}")).is_some_and(|h| h.contains('.')) {
        format!("https://{s}")
    } else {
        return Err("Isso não parece um link de vídeo.");
    };
    match host(&with_scheme) {
        Some(h) if h.contains('.') && !h.contains(char::is_whitespace) => Ok(with_scheme),
        _ => Err("Isso não parece um link de vídeo."),
    }
}

/// Lowercased host without `www.`, e.g. "x.com".
pub fn host(url: &str) -> Option<String> {
    let rest = url.split_once("://")?.1;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let auth = &rest[..end];
    let host = auth.rsplit('@').next()?.split(':').next()?.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
    (!host.is_empty()).then_some(host)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_links_and_adds_scheme() {
        assert_eq!(normalize("  https://youtu.be/dQw4w9WgXcQ "), Ok("https://youtu.be/dQw4w9WgXcQ".into()));
        assert_eq!(normalize("x.com/nasa/status/1"), Ok("https://x.com/nasa/status/1".into()));
        assert_eq!(normalize("www.youtube.com/watch?v=1"), Ok("https://www.youtube.com/watch?v=1".into()));
        assert_eq!(normalize("http://vimeo.com/1"), Ok("http://vimeo.com/1".into()));
        assert!(normalize("rick astley.mp4").is_err());
    }

    #[test]
    fn rejects_non_links() {
        assert!(normalize("").is_err());
        assert!(normalize("rick astley").is_err());
        assert!(normalize("ftp://a.b/c").is_err());
        assert!(normalize("https://localhost").is_err());
    }

    #[test]
    fn hosts() {
        assert_eq!(host("https://www.YouTube.com/watch?v=1").as_deref(), Some("youtube.com"));
        assert_eq!(host("https://user@x.com:443/a").as_deref(), Some("x.com"));
        assert_eq!(host("nope"), None);
    }
}
