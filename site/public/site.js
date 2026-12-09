const REPO = "victorblino/downrust";
const LATEST = `https://github.com/${REPO}/releases/latest`;

const T = {
  en: {
    get_os: (os) => `Download for ${os}`, other: "other systems", desktop: "downrust is a desktop app. Pick your system in the list below.",
    fail: "Download from GitHub", missing: "not in this release", changelog: "changelog",
  },
  es: {
    get_os: (os) => `Descargar para ${os}`, other: "otros sistemas", desktop: "downrust es una app de escritorio. Elige tu sistema en la lista de abajo.",
    fail: "Descargar desde GitHub", missing: "no está en esta versión", changelog: "cambios",
  },
  pt: {
    get_os: (os) => `Baixar para ${os}`, other: "outros sistemas", desktop: "O downrust é um app desktop. Escolha seu sistema na lista abaixo.",
    fail: "Baixar pelo GitHub", missing: "não está nesta versão", changelog: "mudanças",
  },
};

function detect() {
  const ua = navigator.userAgent;
  if (/Android|iPhone|iPad|iPod|Mobile/i.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1)) return null;
  if (/Windows/.test(ua)) return { os: "windows", name: "Windows", arch: "x64" };
  // Browsers on macOS report Intel even on Apple Silicon, so assume the newer one.
  if (/Mac OS X|Macintosh/.test(ua)) return { os: "macos", name: "macOS", arch: "arm64" };
  if (/Linux|X11|CrOS/.test(ua)) return { os: "linux", name: "Linux", arch: "x64" };
  return null;
}

const lang = document.documentElement.lang.slice(0, 2);
let mine = detect();
let release = undefined;

const tr = (k) => T[lang][k];
const mb = (n) => (n / 1e6).toLocaleString(lang, { minimumFractionDigits: 1, maximumFractionDigits: 1 }) + " MB";

function render() {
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

document.querySelectorAll("[data-lang]").forEach((a) => a.addEventListener("click", () => {
  try { localStorage.setItem("lang", a.dataset.lang); } catch {}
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
