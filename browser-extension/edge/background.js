// mieo Download extension — background service worker.
// Talks to the desktop app ONLY via Chrome Native Messaging (com.mieo.download).
// No servers, no analytics, no remote calls.

const HOST = "com.mieo.download";
const MEDIA_EXT = /\.(mp4|webm|mkv|mov|mp3|m4a|ogg|wav|flv|avi|m3u8)(\?|#|$)/i;

function sendToHost(payload) {
  return new Promise((resolve) => {
    try {
      chrome.runtime.sendNativeMessage(HOST, payload, (resp) => {
        if (chrome.runtime.lastError) {
          console.warn("mieo host:", chrome.runtime.lastError.message);
          resolve({ ok: false, error: chrome.runtime.lastError.message });
        } else resolve(resp || { ok: false });
      });
    } catch (e) { resolve({ ok: false, error: String(e) }); }
  });
}

async function settings() {
  return new Promise(r => chrome.storage.sync.get({
    enabled: true,
    intercept: true,
    fileTypes: "zip,rar,7z,exe,msi,pdf,mp4,mkv,mp3,doc,docx,iso",
    excludedSites: "",
  }, r));
}

chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.create({ id: "mieo-link", title: "تحميل بـ mieo Download", contexts: ["link"] });
  chrome.contextMenus.create({ id: "mieo-media", title: "تحميل الوسائط بـ mieo Download", contexts: ["video", "audio"] });
  chrome.contextMenus.create({ id: "mieo-page-media", title: "mieo: فحص وسائط الصفحة", contexts: ["page"] });
});

chrome.contextMenus.onClicked.addListener(async (info, tab) => {
  const s = await settings();
  if (!s.enabled) return;
  if (info.menuItemId === "mieo-link" && info.linkUrl) {
    sendToHost({ url: info.linkUrl, referrer: tab?.url || "" });
  }
  if (info.menuItemId === "mieo-media" && info.srcUrl) {
    sendToHost({ url: info.srcUrl, referrer: tab?.url || "" });
  }
  if (info.menuItemId === "mieo-page-media" && tab?.id) {
    chrome.tabs.sendMessage(tab.id, { type: "mieo-scan-media" });
  }
});

// Intercept browser downloads of user-selected file types and hand them to the app.
chrome.downloads.onCreated.addListener(async (item) => {
  const s = await settings();
  if (!s.enabled || !s.intercept) return;
  const url = item.finalUrl || item.url || "";
  if (!url.startsWith("http")) return;
  const host = (() => { try { return new URL(url).hostname; } catch { return ""; } })();
  const excluded = s.excludedSites.split(",").map(x => x.trim()).filter(Boolean);
  if (excluded.some(x => host.endsWith(x))) return;
  const exts = s.fileTypes.split(",").map(x => x.trim().toLowerCase()).filter(Boolean);
  const m = url.match(/\.([a-z0-9]{2,5})(\?|#|$)/i);
  const ext = m ? m[1].toLowerCase() : "";
  if (exts.length && !exts.includes(ext)) return;
  const resp = await sendToHost({ url, filename: item.filename || "", referrer: item.referrer || "" });
  if (resp && resp.ok) {
    // Hand-off succeeded: cancel the browser's own copy so the file downloads once.
    try {
      await chrome.downloads.cancel(item.id);
      await chrome.downloads.erase({ id: item.id });
    } catch {}
  }
});

// Media captured by the content script floating button.
chrome.runtime.onMessage.addListener((msg, sender) => {
  if (msg?.type === "mieo-capture" && msg.url) {
    sendToHost({ url: msg.url, filename: msg.filename || "", referrer: sender.tab?.url || "" });
  }
});
