use std::collections::BTreeMap;

const EN: &str = include_str!("../site/public/index.html");
const ES: &str = include_str!("../site/public/es/index.html");
const PT: &str = include_str!("../site/public/pt/index.html");

const SAME_AS_ENGLISH: &[(&str, &str)] = &[("pt", "nav_download")];

fn texts(page: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (at, _) in page.match_indices(" data-t") {
        let rest = &page[at + " data-t".len()..];
        let (attr, rest) = rest.split_once("=\"").unwrap();
        let key = rest.split('"').next().unwrap().to_string();
        let open = page[..at].rfind('<').unwrap();
        let close = at + page[at..].find('>').unwrap();
        let text = if attr.is_empty() {
            let tag: String = page[open + 1..].chars().take_while(|c| c.is_alphanumeric()).collect();
            let body = &page[close + 1..];
            body[..body.find(&format!("</{tag}>")).unwrap()].to_string()
        } else {
            let tag = &page[open..close];
            let value = &tag[tag.find(&format!(" {}=\"", &attr[1..])).unwrap() + attr.len() + 2..];
            value[..value.find('"').unwrap()].to_string()
        };
        out.entry(format!("{key}{attr}")).or_insert(text);
    }
    out
}

fn chars_between<'a>(page: &'a str, start: &str, end: &str) -> &'a str {
    let from = &page[page.find(start).unwrap() + start.len()..];
    &from[..from.find(end).unwrap()]
}

#[test]
fn every_language_has_every_text() {
    let en = texts(EN);
    assert!(en.len() > 40, "found only {} texts in the English page", en.len());
    for (lang, page) in [("es", ES), ("pt", PT)] {
        let other = texts(page);
        let missing: Vec<_> = en.keys().filter(|k| !other.contains_key(*k)).collect();
        let extra: Vec<_> = other.keys().filter(|k| !en.contains_key(*k)).collect();
        assert!(missing.is_empty() && extra.is_empty(), "{lang}: missing {missing:?}, not in English {extra:?}");
        let untranslated: Vec<_> =
            en.iter().filter(|(k, v)| other[*k] == **v && !SAME_AS_ENGLISH.contains(&(lang, k.as_str()))).map(|(k, _)| k).collect();
        assert!(untranslated.is_empty(), "{lang}: still in English: {untranslated:?}");
    }
}

#[test]
fn pages_declare_their_language_and_fit_search_limits() {
    for (lang, page) in [("en", EN), ("es", ES), ("pt-BR", PT)] {
        assert!(page.contains(&format!("<html lang=\"{lang}\">")), "{lang}: wrong <html lang>");
        let title = chars_between(page, "<title data-t=\"meta_title\">", "</title>");
        let desc = chars_between(page, "<meta name=\"description\" content=\"", "\"");
        assert!(title.chars().count() <= 60, "{lang}: title over 60 chars: {title}");
        assert!(desc.chars().count() <= 155, "{lang}: description over 155 chars: {desc}");
    }
}

#[test]
fn site_tokens_match_the_design_tokens() {
    let norm = |s: &str| s.replace("\r\n", "\n");
    assert_eq!(
        norm(include_str!("../site/public/tokens.css")),
        norm(include_str!("../design/tokens.css")),
        "site/public/tokens.css drifted: copy design/tokens.css over it"
    );
}
