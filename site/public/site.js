const REPO = "victorblino/downrust";
const LATEST = `https://github.com/${REPO}/releases/latest`;

const T = {
  es: {
    nav_features: "Funciones", nav_download: "Descarga",
    title: "Descarga videos de forma nativa.",
    lead: "Una app de escritorio en Rust sobre yt-dlp y ffmpeg. Pega un enlace, elige el formato y listo. Sin navegador, sin anuncios.",
    get_any: "Descargar",
    f1: "Más de 1000 sitios", f1d: "YouTube, X, Instagram, TikTok, Reddit, Twitch, SoundCloud y todo lo que abre yt-dlp.",
    f2: "10 formatos", f2d: "MP4, MKV, WEBM, MOV, MP3, M4A, OPUS, FLAC, WAV, OGG. De 144p a 4320p, favoritos arriba.",
    f3: "Una cola de verdad", f3d: "Descargas en paralelo con progreso, velocidad y tiempo restante por elemento.",
    f4: "Las listas preguntan antes", f4d: "Descarga todo, elige elementos o solo el video actual.",
    f5: "Espejos para X, Instagram y TikTok", f5d: "Cuando yt-dlp no consigue una publicación, prueba fxtwitter, kkinstagram o tnktok.",
    f6: "Avanzado cuando lo necesitas", f6d: "Códec, FPS máximo, subtítulos, SponsorBlock, capítulos, proxy, límite de velocidad.",
    f7: "Todo incluido", f7d: "yt-dlp y ffmpeg vienen con la app. yt-dlp y downrust se actualizan solos.",
    f8: "Tres idiomas", f8d: "Inglés, español y portugués, según el idioma del sistema.",
    th_os: "Sistema", th_arch: "Arquitectura", th_file: "Archivo", th_size: "Tamaño", th_inc: "Incluye",
    older: "versiones anteriores",
    mac_note: "Las versiones de macOS no están firmadas: ejecuta <code>xattr -dr com.apple.quarantine downrust-*</code> en la carpeta extraída e instala ffmpeg con <code>brew install ffmpeg</code>.",
    foot: "Licencia MIT · Usa <a href=\"https://github.com/yt-dlp/yt-dlp\">yt-dlp</a> y <a href=\"https://ffmpeg.org\">ffmpeg</a>.",
    get_os: (os) => `Descargar para ${os}`, other: "otros sistemas", desktop: "downrust es una app de escritorio. Elige tu sistema en la lista de abajo.",
    fail: "Descargar desde GitHub", missing: "no está en esta versión", changelog: "cambios",
  },
  pt: {
    nav_features: "Recursos", nav_download: "Download",
    title: "Baixe vídeos nativamente.",
    lead: "Um app desktop em Rust por cima do yt-dlp e do ffmpeg. Cole o link, escolha o formato, pronto. Sem navegador, sem anúncios.",
    get_any: "Baixar",
    f1: "Mais de 1000 sites", f1d: "YouTube, X, Instagram, TikTok, Reddit, Twitch, SoundCloud e tudo que o yt-dlp abre.",
    f2: "10 formatos", f2d: "MP4, MKV, WEBM, MOV, MP3, M4A, OPUS, FLAC, WAV, OGG. De 144p a 4320p, favoritos no topo.",
    f3: "Uma fila de verdade", f3d: "Downloads em paralelo com progresso, velocidade e tempo restante por item.",
    f4: "Playlists perguntam antes", f4d: "Baixe tudo, escolha itens ou só o vídeo atual.",
    f5: "Espelhos para X, Instagram e TikTok", f5d: "Quando o yt-dlp não consegue o post, tenta fxtwitter, kkinstagram ou tnktok.",
    f6: "Avançado quando precisa", f6d: "Codec, FPS máximo, legendas, SponsorBlock, capítulos, proxy, limite de banda.",
    f7: "Tudo incluso", f7d: "yt-dlp e ffmpeg vêm junto. O yt-dlp e o downrust se atualizam sozinhos.",
    f8: "Três idiomas", f8d: "Inglês, espanhol e português, seguindo o idioma do sistema.",
    th_os: "Sistema", th_arch: "Arquitetura", th_file: "Arquivo", th_size: "Tamanho", th_inc: "Inclui",
    older: "versões anteriores",
    mac_note: "As versões de macOS não são assinadas: rode <code>xattr -dr com.apple.quarantine downrust-*</code> na pasta extraída e instale o ffmpeg com <code>brew install ffmpeg</code>.",
    foot: "Licença MIT · Usa <a href=\"https://github.com/yt-dlp/yt-dlp\">yt-dlp</a> e <a href=\"https://ffmpeg.org\">ffmpeg</a>.",
    get_os: (os) => `Baixar para ${os}`, other: "outros sistemas", desktop: "O downrust é um app desktop. Escolha seu sistema na lista abaixo.",
    fail: "Baixar pelo GitHub", missing: "não está nesta versão", changelog: "mudanças",
  },
  en: {
    get_os: (os) => `Download for ${os}`, other: "other systems", desktop: "downrust is a desktop app. Pick your system in the list below.",
    fail: "Download from GitHub", missing: "not in this release", changelog: "changelog",
  },
};

const store = {
  get: () => { try { return localStorage.getItem("lang"); } catch { return null; } },
  set: (v) => { try { localStorage.setItem("lang", v); } catch {} },
};

function systemLang() {
  for (const l of navigator.languages || [navigator.language]) {
    const p = (l || "").slice(0, 2).toLowerCase();
    if (p === "es" || p === "pt" || p === "en") return p;
  }
  return "en";
}

function detect() {
  const ua = navigator.userAgent;
  if (/Android|iPhone|iPad|iPod|Mobile/i.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1)) return null;
  if (/Windows/.test(ua)) return { os: "windows", name: "Windows", arch: "x64" };
  // Browsers on macOS report Intel even on Apple Silicon, so assume the newer one.
  if (/Mac OS X|Macintosh/.test(ua)) return { os: "macos", name: "macOS", arch: "arm64" };
  if (/Linux|X11|CrOS/.test(ua)) return { os: "linux", name: "Linux", arch: "x64" };
  return null;
}

const en = {};
document.querySelectorAll("[data-t]").forEach((el) => { en[el.dataset.t] ??= el.innerHTML; });
let lang = store.get() || systemLang();
let mine = detect();
let release = undefined;

const tr = (k) => (T[lang] && k in T[lang] ? T[lang][k] : k in en ? en[k] : T.en[k]);
const mb = (n) => (n / 1e6).toLocaleString(lang, { minimumFractionDigits: 1, maximumFractionDigits: 1 }) + " MB";

function render() {
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.querySelectorAll("[data-t]").forEach((el) => { el.innerHTML = tr(el.dataset.t); });
  document.querySelectorAll("[data-lang]").forEach((b) => b.setAttribute("aria-pressed", b.dataset.lang === lang));

  const assets = release?.assets || [];
  const assetFor = (row) => assets.find((a) => a.name.endsWith(`-${row.dataset.key}.${row.dataset.ext}`));
  document.querySelectorAll("#files tr").forEach((row) => {
    const a = assetFor(row);
    const link = row.querySelector(".file");
    const size = row.querySelector(".num");
    row.classList.toggle("mine", !!mine && row.dataset.key === `${mine.os}-${mine.arch}`);
    row.classList.toggle("missing", !!release && !a);
    if (!release) return;
    if (a) {
      link.innerHTML = `<a href="${a.browser_download_url}"></a>`;
      link.firstChild.textContent = a.name;
      size.textContent = mb(a.size);
    } else {
      link.textContent = tr("missing");
      size.textContent = "—";
    }
  });

  const get = document.getElementById("get");
  const meta = document.getElementById("get-meta");
  const rel = document.getElementById("rel");
  get.hidden = !mine;
  if (!mine) {
    meta.textContent = tr("desktop");
  } else if (release === null) {
    get.textContent = tr("fail");
    get.href = LATEST;
    meta.innerHTML = `<a href="#download">${tr("other")}</a>`;
  } else {
    const row = document.querySelector(`#files tr[data-key="${mine.os}-${mine.arch}"]`);
    const a = release && assetFor(row);
    get.textContent = tr("get_os")(mine.name);
    get.href = a ? a.browser_download_url : LATEST;
    const version = release ? release.tag_name : "v…";
    const parts = [version, row.querySelector(".os").dataset.arch];
    if (a) parts.push(mb(a.size));
    meta.innerHTML = `${parts.join(" · ")} · <a href="#download">${tr("other")}</a>`;
  }

  if (release) {
    const date = new Date(release.published_at).toLocaleDateString(lang, { dateStyle: "medium" });
    rel.innerHTML = `${release.tag_name} · ${date} · <a href="${release.html_url}">${tr("changelog")}</a>`;
    const sums = assets.find((a) => a.name === "SHA256SUMS.txt");
    if (sums) document.getElementById("sums").href = sums.browser_download_url;
  } else {
    rel.textContent = "";
  }
}

document.querySelectorAll("[data-lang]").forEach((b) => b.addEventListener("click", () => {
  lang = b.dataset.lang;
  store.set(lang);
  render();
}));

render();

(async () => {
  if (navigator.userAgentData?.getHighEntropyValues && mine) {
    try {
      const { architecture } = await navigator.userAgentData.getHighEntropyValues(["architecture"]);
      if (architecture === "arm") mine.arch = "arm64";
      if (architecture === "x86" && mine.os === "macos") mine.arch = "x64";
    } catch {}
  }
  try {
    const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, { headers: { Accept: "application/vnd.github+json" } });
    if (!res.ok) throw new Error(res.status);
    release = await res.json();
  } catch {
    release = null;
  }
  render();
})();
