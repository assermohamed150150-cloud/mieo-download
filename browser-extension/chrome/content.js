// mieo Download — floating capture button over playing video/audio (IDM-style).
// Direct media files and plain HLS playlists only. No YouTube, no DRM: those never get a button.

(() => {
  if (window.__mieoInjected) return;
  window.__mieoInjected = true;

  const BLOCKED = /(^|\.)youtube\.com$|(^|\.)youtu\.be$|(^|\.)netflix\.com$|(^|\.)disneyplus\.com$/i;
  if (BLOCKED.test(location.hostname)) return;

  let btn = null;
  let currentUrl = null;

  function ensureBtn() {
    if (btn) return btn;
    btn = document.createElement("div");
    btn.id = "mieo-capture-btn";
    btn.textContent = "⬇ mieo Download";
    btn.style.cssText = [
      "position:absolute", "z-index:2147483647", "background:#1f8a5c", "color:#fff",
      "padding:6px 12px", "border-radius:8px", "font:600 13px Tahoma,sans-serif",
      "cursor:pointer", "box-shadow:0 2px 10px #0008", "direction:rtl", "display:none",
    ].join(";");
    btn.addEventListener("click", (e) => {
      e.stopPropagation(); e.preventDefault();
      if (currentUrl) {
        chrome.runtime.sendMessage({ type: "mieo-capture", url: currentUrl });
        btn.textContent = "✓ أُرسل للبرنامج";
        setTimeout(() => { btn.textContent = "⬇ mieo Download"; }, 2000);
      }
    });
    document.documentElement.appendChild(btn);
    return btn;
  }

  function mediaUrlOf(el) {
    const src = el.currentSrc || el.src || "";
    if (!src || src.startsWith("blob:")) return null; // blob = protected/adaptive, skip
    return src;
  }

  function watchMedia() {
    document.querySelectorAll("video, audio").forEach(el => {
      if (el.__mieoWatched) return;
      el.__mieoWatched = true;
      el.addEventListener("play", () => {
        const url = mediaUrlOf(el);
        if (!url) return;
        currentUrl = url;
        const b = ensureBtn();
        const r = el.getBoundingClientRect();
        b.style.top = (window.scrollY + r.top + 10) + "px";
        b.style.left = (window.scrollX + r.left + r.width - 140) + "px";
        b.style.display = "block";
      });
      el.addEventListener("pause", () => { if (btn) btn.style.display = "none"; });
      el.addEventListener("ended", () => { if (btn) btn.style.display = "none"; });
    });
  }

  new MutationObserver(watchMedia).observe(document.documentElement, { childList: true, subtree: true });
  watchMedia();

  // Page-scan from the context menu: grab direct media URLs + plain m3u8 links.
  chrome.runtime.onMessage.addListener((msg) => {
    if (msg?.type !== "mieo-scan-media") return;
    const found = new Set();
    document.querySelectorAll("video, audio, source, a").forEach(el => {
      const u = el.currentSrc || el.src || el.href || "";
      if (u && !u.startsWith("blob:") && /\.(mp4|webm|mkv|mp3|m4a|ogg|wav|m3u8)(\?|#|$)/i.test(u)) found.add(u);
    });
    found.forEach(u => chrome.runtime.sendMessage({ type: "mieo-capture", url: u }));
  });
})();
