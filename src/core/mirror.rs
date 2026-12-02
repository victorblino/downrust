//! Embed-fixer mirrors (fxtwitter, kkinstagram, tnktok…) as a fallback when yt-dlp can't fetch a post.
//! They expose the media for chat embeds; we read that direct link and let yt-dlp download it.

use super::link;
use super::settings::Mirrors;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Site {
    Twitter,
    Instagram,
    TikTok,
}

pub fn site(url: &str) -> Option<Site> {
    match link::host(url)?.as_str() {
        "x.com" | "twitter.com" | "mobile.twitter.com" | "mobile.x.com" => Some(Site::Twitter),
        "instagram.com" => Some(Site::Instagram),
        "tiktok.com" | "vm.tiktok.com" | "m.tiktok.com" => Some(Site::TikTok),
        _ => None,
    }
}

pub fn domain(m: &Mirrors, s: Site) -> &str {
    let d = match s {
        Site::Twitter => &m.twitter,
        Site::Instagram => &m.instagram,
        Site::TikTok => &m.tiktok,
    };
    d.trim().trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/')
}

/// Same link on the mirror's host, keeping a `www.` the original had.
pub fn rewrite(url: &str, mirror: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let www = if rest[..end].starts_with("www.") { "www." } else { "" };
    let _ = scheme;
    Some(format!("https://{www}{mirror}{}", &rest[end..]))
}

pub fn tweet_id(url: &str) -> Option<&str> {
    let after = url.split("/status/").nth(1)?;
    let id = &after[..after.find(|c: char| !c.is_ascii_digit()).unwrap_or(after.len())];
    (!id.is_empty()).then_some(id)
}

/// Mirrors that run the FxTwitter JSON API at `api.<domain>`.
fn has_fx_api(mirror: &str) -> bool {
    matches!(mirror, "fxtwitter.com" | "fixupx.com")
}

#[derive(Debug, Clone, PartialEq)]
pub struct Media {
    pub url: String,
    pub title: Option<String>,
}

/// Best mp4 from an FxTwitter API response.
pub fn parse_fx_json(body: &str) -> Option<Media> {
    let v: serde_json::Value = serde_json::from_str(body).ok()?;
    let tweet = v.get("tweet")?;
    let video = tweet.pointer("/media/videos/0")?;
    let best = video
        .get("formats")
        .and_then(|f| f.as_array())
        .into_iter()
        .flatten()
        .filter(|f| f.get("container").and_then(|c| c.as_str()) == Some("mp4"))
        .max_by_key(|f| f.get("bitrate").and_then(|b| b.as_u64()).unwrap_or(0))
        .and_then(|f| f.get("url"))
        .or_else(|| video.get("url"))?
        .as_str()?
        .to_string();
    let author = tweet.pointer("/author/screen_name").and_then(|a| a.as_str());
    let id = tweet.get("id").and_then(|a| a.as_str());
    let title = match (author, id) {
        (Some(a), Some(i)) => Some(format!("@{a} · {i}")),
        _ => None,
    };
    Some(Media { url: best, title })
}

/// `og:video` (or `twitter:player:stream`) from an embed page.
pub fn parse_og_video(html: &str) -> Option<String> {
    const KEYS: [&str; 4] = ["og:video:secure_url", "og:video:url", "og:video", "twitter:player:stream"];
    let metas: Vec<&str> = html.split("<meta").skip(1).map(|m| &m[..m.find('>').unwrap_or(m.len())]).collect();
    KEYS.iter().find_map(|key| {
        metas.iter().find_map(|m| {
            let prop = attr(m, "property").or_else(|| attr(m, "name"))?;
            if prop != *key {
                return None;
            }
            attr(m, "content").filter(|c| c.starts_with("http")).map(|c| c.replace("&amp;", "&"))
        })
    })
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let i = tag.find(&format!("{name}="))? + name.len() + 1;
    let q = tag[i..].chars().next()?;
    if q != '"' && q != '\'' {
        return None;
    }
    let rest = &tag[i + 1..];
    Some(&rest[..rest.find(q)?])
}

const BOT_UA: &str = "Mozilla/5.0 (compatible; Discordbot/2.0; +https://discordapp.com)";

/// Asks the configured mirror for a direct media link. Blocking; run off the UI thread.
pub fn resolve(url: &str, mirrors: &Mirrors) -> Result<Media, String> {
    use ureq::ResponseExt;
    let s = site(url).ok_or("Sem espelho para esse site.")?;
    let mirror = domain(mirrors, s).to_string();
    if mirror.is_empty() {
        return Err("Nenhum espelho configurado.".into());
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .user_agent(BOT_UA)
        .http_status_as_error(false)
        .build()
        .into();

    if s == Site::Twitter && has_fx_api(&mirror) {
        if let Some(id) = tweet_id(url) {
            let mut r = agent.get(&format!("https://api.{mirror}/status/{id}")).call().map_err(|e| e.to_string())?;
            let body = r.body_mut().read_to_string().map_err(|e| e.to_string())?;
            return parse_fx_json(&body).ok_or_else(|| format!("{mirror}: nenhum vídeo nesse post"));
        }
    }

    let target = rewrite(url, &mirror).ok_or("Link inválido.")?;
    let mut r = agent.get(&target).call().map_err(|e| format!("{mirror}: {e}"))?;
    if !r.status().is_success() {
        return Err(format!("{mirror}: HTTP {}", r.status().as_u16()));
    }
    let is_video = r.headers().get("content-type").and_then(|v| v.to_str().ok()).is_some_and(|c| c.starts_with("video/"));
    if is_video {
        return Ok(Media { url: r.get_uri().to_string(), title: None });
    }
    let html = r.body_mut().with_config().limit(2 * 1024 * 1024).read_to_string().map_err(|e| e.to_string())?;
    let media = parse_og_video(&html).ok_or_else(|| format!("{mirror}: nenhum vídeo nesse post"))?;
    Ok(Media { url: media, title: None })
}

/// Short label for the row, e.g. "fxtwitter".
pub fn label(mirror: &str) -> String {
    mirror.trim_start_matches("www.").split('.').next().unwrap_or(mirror).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sites_and_rewrites() {
        assert_eq!(site("https://x.com/a/status/1"), Some(Site::Twitter));
        assert_eq!(site("https://www.instagram.com/reel/abc/"), Some(Site::Instagram));
        assert_eq!(site("https://youtube.com/watch?v=1"), None);
        assert_eq!(rewrite("https://www.instagram.com/p/aye83DjauH/?igsh=1", "kkinstagram.com").as_deref(), Some("https://www.kkinstagram.com/p/aye83DjauH/?igsh=1"));
        assert_eq!(rewrite("https://x.com/a/status/1", "fixupx.com").as_deref(), Some("https://fixupx.com/a/status/1"));
        assert_eq!(tweet_id("https://x.com/a/status/1585341984679469056?s=20"), Some("1585341984679469056"));
        assert_eq!(tweet_id("https://x.com/a"), None);
        assert_eq!(label("www.kkinstagram.com"), "kkinstagram");
    }

    #[test]
    fn custom_domain_is_cleaned() {
        let m = Mirrors { twitter: " https://goyimx.com/ ".into(), ..Default::default() };
        assert_eq!(domain(&m, Site::Twitter), "goyimx.com");
    }

    #[test]
    fn fx_json_picks_highest_bitrate_mp4() {
        let body = r#"{"tweet":{"id":"15","author":{"screen_name":"elonmusk"},"media":{"videos":[{"url":"https://v/1080.mp4",
            "formats":[{"url":"https://v/pl.m3u8","container":"m3u8"},{"url":"https://v/360.mp4","bitrate":832000,"container":"mp4"},
            {"url":"https://v/720.mp4","bitrate":2176000,"container":"mp4"}]}]}}}"#;
        assert_eq!(parse_fx_json(body), Some(Media { url: "https://v/720.mp4".into(), title: Some("@elonmusk · 15".into()) }));
        assert_eq!(parse_fx_json(r#"{"tweet":{"media":{}}}"#), None);
    }

    #[test]
    fn og_video_tags() {
        let html = r#"<meta property="og:url" content="https://x"/><meta property="og:video" content="https://www.tnktok.com/generate/video/1.mp4?a=1&amp;b=2"/>"#;
        assert_eq!(parse_og_video(html).as_deref(), Some("https://www.tnktok.com/generate/video/1.mp4?a=1&b=2"));
        assert_eq!(parse_og_video("<meta name='twitter:player:stream' content='https://s/v.mp4'>").as_deref(), Some("https://s/v.mp4"));
        assert_eq!(parse_og_video("<meta property=\"og:image\" content=\"https://i.jpg\">"), None);
    }
}
