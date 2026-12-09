"""Builds public/es/ and public/pt/ from public/index.html (English) and i18n.json.

Also rewrites the JSON-LD block of public/index.html, so the structured data always
matches the visible text. Fails on any missing, extra or over-long translation.
"""

import html
import json
import re
import sys
from pathlib import Path

SITE = "https://downrust.vicli.dev"
REPO = "https://github.com/victorblino/downrust"
HERE = Path(__file__).parent
PUBLIC = HERE / "public"
LANGS = {
    "en": {"path": "/", "html": "en", "og": "en_US"},
    "es": {"path": "/es/", "html": "es", "og": "es_LA"},
    "pt": {"path": "/pt/", "html": "pt-BR", "og": "pt_BR"},
}
LIMITS = {"meta_title": 60, "meta_desc": 155}

ELEMENT = re.compile(r'<(\w+)\b([^>]*?\sdata-t="(\w+)"[^>]*)>(.*?)</\1>', re.S)
ATTR_TAG = re.compile(r'<[^>]*\sdata-t-[\w-]+="\w+"[^>]*>')
ATTR_KEY = re.compile(r'\sdata-t-([\w-]+)="(\w+)"')
LD = re.compile(r'(<script type="application/ld\+json">\n).*?(</script>)', re.S)


def fail(msg):
    sys.exit(f"build.py: {msg}")


def sub_once(pattern, repl, text, flags=0):
    out, n = re.subn(pattern, repl, text, flags=flags)
    if n != 1:
        fail(f"expected one match for {pattern!r}, found {n}")
    return out


def english(page):
    strings = {}
    for m in ELEMENT.finditer(page):
        tag, key, inner = m.group(1), m.group(3), m.group(4)
        if re.search(rf"<{tag}[\s>]", inner):
            fail(f'data-t="{key}" holds a nested <{tag}>, which this build cannot parse')
        strings[key] = inner
    for tag in ATTR_TAG.findall(page):
        for attr, key in ATTR_KEY.findall(tag):
            value = re.search(rf'\s{attr}="([^"]*)"', tag)
            if not value:
                fail(f'data-t-{attr}="{key}" sits on a tag without {attr}=')
            strings.setdefault(key, html.unescape(value.group(1)))
    return strings


def text(fragment):
    return html.unescape(re.sub(r"<[^>]+>", "", fragment))


def structured_data(lang, s):
    url = SITE + LANGS[lang]["path"]
    app = {
        "@context": "https://schema.org",
        "@type": ["SoftwareApplication", "SoftwareSourceCode"],
        "name": "downrust",
        "url": url,
        "description": s["meta_desc"],
        "inLanguage": LANGS[lang]["html"],
        "operatingSystem": "Windows, macOS, Linux",
        "applicationCategory": "MultimediaApplication",
        "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"},
        "downloadUrl": REPO + "/releases/latest",
        "softwareHelp": {"@type": "CreativeWork", "url": REPO + "#readme"},
        "codeRepository": REPO,
        "programmingLanguage": "Rust",
        "license": "https://opensource.org/licenses/MIT",
        "image": SITE + "/apple-touch-icon.png",
        "screenshot": SITE + "/app.png",
    }
    faq = {
        "@context": "https://schema.org",
        "@type": "FAQPage",
        "inLanguage": LANGS[lang]["html"],
        "mainEntity": [
            {
                "@type": "Question",
                "name": text(s[f"q{i}"]),
                "acceptedAnswer": {"@type": "Answer", "text": text(s[f"a{i}"])},
            }
            for i in range(1, 7)
        ],
    }
    out = json.dumps([app, faq], ensure_ascii=False, indent=1)
    return out.replace("</", "<\\/") + "\n"


def render(page, lang, s):
    def element(m):
        return f"<{m.group(1)}{m.group(2)}>{s[m.group(3)]}</{m.group(1)}>"

    def attrs(m):
        tag = m.group(0)
        for attr, key in ATTR_KEY.findall(tag):
            value = html.escape(s[key], quote=True).replace("&#x27;", "'")
            tag = re.sub(rf'(\s{attr}=")[^"]*"', lambda a: a.group(1) + value + '"', tag, count=1)
        return tag

    info = LANGS[lang]
    url = SITE + info["path"]
    page = ELEMENT.sub(element, page)
    page = ATTR_TAG.sub(attrs, page)
    page = sub_once(r'<html lang="[^"]*">', f'<html lang="{info["html"]}">', page)
    page = sub_once(r'(<link rel="canonical" href=")[^"]*"', rf'\g<1>{url}"', page)
    page = sub_once(r'(<meta property="og:url" content=")[^"]*"', rf'\g<1>{url}"', page)
    locales = f'<meta property="og:locale" content="{info["og"]}">\n' + "".join(
        f'<meta property="og:locale:alternate" content="{o["og"]}">\n' for o in LANGS.values() if o is not info
    )
    page = sub_once(r'<meta property="og:locale" content="[^"]*">\n(<meta property="og:locale:alternate"[^>]*>\n)*', locales, page)
    page = sub_once(r'(<a class="mark" href=")[^"]*"', rf'\g<1>{info["path"]}"', page)
    page = page.replace(' aria-current="page"', "")
    page = sub_once(rf'(data-lang="{lang}")', r'\1 aria-current="page"', page)
    return sub_once(LD, lambda m: m.group(1) + structured_data(lang, s) + m.group(2), page)


def main():
    source = PUBLIC / "index.html"
    page = source.read_text(encoding="utf-8").replace("\r\n", "\n")
    en = english(page)
    langs = {"en": en, **json.loads((HERE / "i18n.json").read_text(encoding="utf-8"))}
    if set(langs) != set(LANGS):
        fail(f"i18n.json must hold exactly {sorted(set(LANGS) - {'en'})}")
    for lang, s in langs.items():
        missing, extra = set(en) - set(s), set(s) - set(en)
        if missing or extra:
            fail(f"{lang}: missing {sorted(missing)}, unknown {sorted(extra)}")
        for key, limit in LIMITS.items():
            if len(s[key]) > limit:
                fail(f"{lang}: {key} is {len(s[key])} chars, limit {limit}")
    for lang, s in langs.items():
        out = render(page, lang, s)
        target = PUBLIC / LANGS[lang]["path"].strip("/") / "index.html"
        if lang == "en" and out == page:
            continue
        target.parent.mkdir(exist_ok=True)
        target.write_text(out, encoding="utf-8", newline="\n")
        print(f"build.py: wrote {target.relative_to(HERE)}")


if __name__ == "__main__":
    main()
