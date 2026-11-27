// src-ui/src/i18n.ts
var STRINGS = {
  ar: {
    dashboard: "\u0627\u0644\u0631\u0626\u064A\u0633\u064A\u0629",
    all: "\u0643\u0644 \u0627\u0644\u062A\u062D\u0645\u064A\u0644\u0627\u062A",
    active: "\u0642\u064A\u062F \u0627\u0644\u062A\u062D\u0645\u064A\u0644",
    completed: "\u0627\u0644\u0645\u0643\u062A\u0645\u0644\u0629",
    paused: "\u0627\u0644\u0645\u062A\u0648\u0642\u0641\u0629",
    failed: "\u0627\u0644\u0641\u0627\u0634\u0644\u0629",
    queues: "\u0642\u0648\u0627\u0626\u0645 \u0627\u0644\u0627\u0646\u062A\u0638\u0627\u0631",
    scheduler: "\u0627\u0644\u062C\u062F\u0648\u0644\u0629",
    categories: "\u0627\u0644\u062A\u0635\u0646\u064A\u0641\u0627\u062A",
    browser: "\u062A\u0643\u0627\u0645\u0644 \u0627\u0644\u0645\u062A\u0635\u0641\u062D",
    history: "\u0633\u062C\u0644 \u0627\u0644\u062A\u062D\u0645\u064A\u0644\u0627\u062A",
    stats: "\u0627\u0644\u0625\u062D\u0635\u0627\u0626\u064A\u0627\u062A",
    settings: "\u0627\u0644\u0625\u0639\u062F\u0627\u062F\u0627\u062A",
    total_files: "\u0643\u0644 \u0627\u0644\u0645\u0644\u0641\u0627\u062A",
    active_now: "\u0642\u064A\u062F \u0627\u0644\u062A\u062D\u0645\u064A\u0644",
    done: "\u0645\u0643\u062A\u0645\u0644\u0629",
    waiting: "\u0641\u064A \u0627\u0644\u0627\u0646\u062A\u0638\u0627\u0631",
    add_download: "\u0625\u0636\u0627\u0641\u0629 \u062A\u062D\u0645\u064A\u0644",
    add_batch: "\u0625\u0636\u0627\u0641\u0629 \u0645\u062C\u0645\u0648\u0639\u0629 \u0631\u0648\u0627\u0628\u0637",
    new_queue: "\u0642\u0627\u0626\u0645\u0629 \u062C\u062F\u064A\u062F\u0629",
    start_all: "\u0628\u062F\u0621 \u0643\u0644 \u0627\u0644\u0642\u0648\u0627\u0626\u0645",
    stop_all: "\u0625\u064A\u0642\u0627\u0641 \u0643\u0644 \u0627\u0644\u0642\u0648\u0627\u0626\u0645",
    open_folder: "\u0641\u062A\u062D \u0645\u062C\u0644\u062F \u0627\u0644\u062A\u0646\u0632\u064A\u0644\u0627\u062A",
    start: "\u0628\u062F\u0621",
    pause: "\u0625\u064A\u0642\u0627\u0641 \u0645\u0624\u0642\u062A",
    resume: "\u0627\u0633\u062A\u0643\u0645\u0627\u0644",
    cancel: "\u0625\u0644\u063A\u0627\u0621",
    remove: "\u062D\u0630\u0641 \u0645\u0646 \u0627\u0644\u0642\u0627\u0626\u0645\u0629",
    open_file: "\u0641\u062A\u062D \u0627\u0644\u0645\u0644\u0641",
    retry: "\u0625\u0639\u0627\u062F\u0629 \u0627\u0644\u0645\u062D\u0627\u0648\u0644\u0629",
    filename: "\u0627\u0633\u0645 \u0627\u0644\u0645\u0644\u0641",
    size: "\u0627\u0644\u062D\u062C\u0645",
    downloaded: "\u0627\u0644\u0645\u062D\u0645\u0651\u0644",
    progress: "\u0627\u0644\u0646\u0633\u0628\u0629",
    speed: "\u0627\u0644\u0633\u0631\u0639\u0629",
    eta: "\u0627\u0644\u0648\u0642\u062A \u0627\u0644\u0645\u062A\u0628\u0642\u064A",
    status: "\u0627\u0644\u062D\u0627\u0644\u0629",
    source: "\u0627\u0644\u0645\u0635\u062F\u0631"
  },
  en: {
    dashboard: "Dashboard",
    all: "All Downloads",
    active: "Active",
    completed: "Completed",
    paused: "Paused",
    failed: "Failed",
    queues: "Queues",
    scheduler: "Scheduler",
    categories: "Categories",
    browser: "Browser Integration",
    history: "History",
    stats: "Statistics",
    settings: "Settings",
    total_files: "All files",
    active_now: "Active",
    done: "Completed",
    waiting: "Queued",
    add_download: "Add download",
    add_batch: "Add link batch",
    new_queue: "New queue",
    start_all: "Start all queues",
    stop_all: "Stop all queues",
    open_folder: "Open downloads folder",
    start: "Start",
    pause: "Pause",
    resume: "Resume",
    cancel: "Cancel",
    remove: "Remove",
    open_file: "Open file",
    retry: "Retry",
    filename: "File name",
    size: "Size",
    downloaded: "Downloaded",
    progress: "Progress",
    speed: "Speed",
    eta: "ETA",
    status: "Status",
    source: "Source"
  }
};
function t(lang2, key) {
  return STRINGS[lang2]?.[key] ?? STRINGS.ar[key] ?? key;
}

// src-ui/src/app.ts
var core = () => window.__TAURI__.core;
var evt = () => window.__TAURI__.event;
var lang = "ar";
var currentScreen = "dashboard";
var dashboard = null;
var progressLive = {};
var SCREENS = [
  ["dashboard", "\u{1F3E0}"],
  ["all", "\u{1F4C1}"],
  ["active", "\u2B07"],
  ["completed", "\u2705"],
  ["paused", "\u23F8"],
  ["failed", "\u26A0"],
  ["queues", "\u{1F4CB}"],
  ["scheduler", "\u{1F552}"],
  ["categories", "\u{1F5C2}"],
  ["browser", "\u{1F310}"],
  ["history", "\u{1F9FE}"],
  ["stats", "\u{1F4CA}"],
  ["settings", "\u2699"]
];
function human(n) {
  if (n == null) return "\u061F";
  const u = ["B", "KB", "MB", "GB", "TB"];
  let v = n, i = 0;
  while (v >= 1024 && i < u.length - 1) {
    v /= 1024;
    i++;
  }
  return `${v.toFixed(1)} ${u[i]}`;
}
function eta(d) {
  const live = progressLive[d.id];
  if (!live || !live.speed || !live.total) return "\u2014";
  const s = (live.total - live.downloaded) / live.speed;
  if (!isFinite(s) || s < 0) return "\u2014";
  if (s < 60) return `${Math.ceil(s)} \u062B`;
  if (s < 3600) return `${Math.ceil(s / 60)} \u062F`;
  return `${(s / 3600).toFixed(1)} \u0633`;
}
function esc(s) {
  return String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
}
function toast(html, ok = true) {
  const root = document.getElementById("toast-root");
  const el = document.createElement("div");
  el.className = "toast";
  el.innerHTML = `<span class="${ok ? "ok" : "err"}">${ok ? "\u2713" : "\u2715"}</span><span>${html}</span>`;
  root.appendChild(el);
  setTimeout(() => el.remove(), 6e3);
}
async function invoke(cmd, args) {
  return core().invoke(cmd, args);
}
async function renderNav() {
  const nav = document.getElementById("nav");
  nav.innerHTML = SCREENS.map(([id, ico]) => `<button data-screen="${id}" class="${id === currentScreen ? "active" : ""}">
       <span class="ico">${ico}</span>${t(lang, id)}</button>`).join("");
  nav.querySelectorAll("button").forEach((b) => b.addEventListener("click", () => {
    currentScreen = b.dataset.screen;
    render();
  }));
}
function statusBadge(s) {
  const map = {
    downloading: "\u0642\u064A\u062F \u0627\u0644\u062A\u062D\u0645\u064A\u0644",
    completed: "\u0645\u0643\u062A\u0645\u0644",
    failed: "\u0641\u0634\u0644",
    paused: "\u0645\u062A\u0648\u0642\u0641",
    pending: "\u0645\u0646\u062A\u0638\u0631",
    browser_pending: "\u0645\u0646 \u0627\u0644\u0645\u062A\u0635\u0641\u062D",
    merging: "\u062F\u0645\u062C",
    probing: "\u0641\u062D\u0635",
    cancelled: "\u0645\u0644\u063A\u064A",
    needs_refresh: "\u064A\u062D\u062A\u0627\u062C \u062A\u062D\u062F\u064A\u062B \u0627\u0644\u0631\u0627\u0628\u0637"
  };
  return `<span class="badge ${s}">${map[s] ?? s}</span>`;
}
function downloadRow(d) {
  const live = progressLive[d.id];
  const downloaded = live?.downloaded ?? d.downloaded;
  const total = live?.total ?? d.total_size;
  const pct = total ? Math.min(100, downloaded / total * 100) : 0;
  const speed = live?.speed ? `${human(live.speed)}/\u062B` : "\u2014";
  return `<div class="dl-row" data-id="${esc(d.id)}">
    <div class="top">
      <span class="name" title="${esc(d.url)}">${esc(d.filename || d.url)}</span>
      ${statusBadge(d.status)}
      <span class="actions">${rowActions(d)}</span>
    </div>
    <div class="meta">
      <span>${t(lang, "size")}: ${human(total)}</span>
      <span>${t(lang, "downloaded")}: ${human(downloaded)}</span>
      <span>${t(lang, "speed")}: ${speed}</span>
      <span>${t(lang, "eta")}: ${eta(d)}</span>
      ${d.error ? `<span style="color:var(--danger)">${esc(d.error)}</span>` : ""}
    </div>
    <div class="bar"><div style="width:${pct.toFixed(1)}%"></div></div>
  </div>`;
}
function rowActions(d) {
  const b = [];
  if (["pending", "paused", "failed", "browser_pending", "needs_refresh"].includes(d.status))
    b.push(`<button class="ghost small" data-act="resume">${t(lang, d.status === "failed" ? "retry" : "resume")}</button>`);
  if (d.status === "needs_refresh")
    b.push(`<button class="ghost small" data-act="newurl">\u062A\u062D\u062F\u064A\u062B \u0627\u0644\u0631\u0627\u0628\u0637</button>`);
  if (d.status === "downloading")
    b.push(`<button class="ghost small" data-act="pause">${t(lang, "pause")}</button>`);
  if (d.status === "completed")
    b.push(`<button class="ghost small" data-act="open">${t(lang, "open_file")}</button>`);
  if (!["completed", "cancelled"].includes(d.status))
    b.push(`<button class="ghost small" data-act="cancel">${t(lang, "cancel")}</button>`);
  b.push(`<button class="ghost small danger" data-act="remove">${t(lang, "remove")}</button>`);
  return b.join("");
}
function bindRowActions(root) {
  root.querySelectorAll(".dl-row").forEach((row) => {
    const id = row.dataset.id;
    row.querySelectorAll("button[data-act]").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const act = btn.dataset.act;
        try {
          if (act === "pause") await invoke("pause_download", { id });
          if (act === "resume") await invoke("resume_download", { id });
          if (act === "cancel") await invoke("cancel_download", { id });
          if (act === "remove") await invoke("remove_download", { id, deleteFile: false });
          if (act === "newurl") {
            const nu = prompt("\u0627\u0644\u0635\u0642 \u0627\u0644\u0631\u0627\u0628\u0637 \u0627\u0644\u062C\u062F\u064A\u062F (\u0633\u064A\u0633\u062A\u0643\u0645\u0644 \u0645\u0646 \u0646\u0641\u0633 \u0627\u0644\u0646\u0642\u0637\u0629 \u0625\u0646 \u0623\u0645\u0643\u0646):");
            if (nu) await invoke("update_url", { id, newUrl: nu.trim() });
          }
          if (act === "open") {
            const d = (dashboard?.downloads ?? []).find((x) => x.id === id);
            if (d) await invoke("open_path", { path: `${d.save_dir}/${d.filename}` });
          }
          await refresh();
        } catch (e) {
          toast(String(e), false);
        }
      });
    });
  });
}
async function screenDashboard(root) {
  const d = dashboard;
  root.innerHTML = `
    <div class="cards">
      <div class="card"><div class="num">${d.total}</div><div class="lbl">${t(lang, "total_files")}</div></div>
      <div class="card accent"><div class="num">${d.active}</div><div class="lbl">${t(lang, "active_now")}</div></div>
      <div class="card"><div class="num">${d.completed}</div><div class="lbl">${t(lang, "done")}</div></div>
      <div class="card"><div class="num">${d.queued}</div><div class="lbl">${t(lang, "waiting")}</div></div>
    </div>
    <div class="toolbar">
      <button class="primary" id="btn-add">${t(lang, "add_download")}</button>
      <button class="ghost" id="btn-batch">${t(lang, "add_batch")}</button>
      <button class="ghost" id="btn-queue">${t(lang, "new_queue")}</button>
      <button class="ghost" id="btn-startall">${t(lang, "start_all")}</button>
      <button class="ghost" id="btn-stopall">${t(lang, "stop_all")}</button>
    </div>
    <h3>${t(lang, "active")}</h3>
    <div id="active-list">${d.downloads.filter((x) => x.status === "downloading").map(downloadRow).join("") || `<div class="empty">\u2014</div>`}</div>`;
  document.getElementById("btn-add").onclick = () => addModal();
  document.getElementById("btn-batch").onclick = () => batchModal();
  document.getElementById("btn-queue").onclick = () => queueModal();
  document.getElementById("btn-startall").onclick = async () => {
    for (const q of d.queues) await invoke("start_queue", { id: q.id });
    refresh();
  };
  document.getElementById("btn-stopall").onclick = async () => {
    for (const q of d.queues) await invoke("stop_queue", { id: q.id });
    refresh();
  };
  bindRowActions(root);
}
async function screenList(root, filter) {
  const items = filter ? dashboard.downloads.filter((x) => x.status === filter) : dashboard.downloads;
  root.innerHTML = items.length ? items.map(downloadRow).join("") : `<div class="empty">\u0644\u0627 \u062A\u0648\u062C\u062F \u062A\u062D\u0645\u064A\u0644\u0627\u062A \u0647\u0646\u0627 \u0628\u0639\u062F</div>`;
  bindRowActions(root);
}
async function screenQueues(root) {
  const qs = dashboard.queues;
  root.innerHTML = `
    <div class="toolbar">
      <button class="primary" id="btn-queue">${t(lang, "new_queue")}</button>
      <button class="ghost" id="btn-batch">${t(lang, "add_batch")}</button>
    </div>
    ${qs.map((q) => {
    const items = dashboard.downloads.filter((x) => x.queue_id === q.id);
    const doneN = items.filter((x) => x.status === "completed").length;
    return `<div class="queue-card" data-qid="${esc(q.id)}">
        <h3>${esc(q.name)} ${statusBadge(q.state)}</h3>
        <div class="qmeta">\u0627\u0644\u0645\u062A\u0632\u0627\u0645\u0646\u0629: ${q.concurrency} \u2022 \u0627\u0644\u0645\u062D\u0627\u0648\u0644\u0627\u062A: ${q.max_retries} \u2022 ${doneN}/${items.length} \u0645\u0643\u062A\u0645\u0644
          ${q.on_finish !== "notify" ? " \u2022 \u0628\u0639\u062F \u0627\u0644\u0627\u0646\u062A\u0647\u0627\u0621: " + esc(q.on_finish) : ""}</div>
        <div class="toolbar">
          <button class="primary small" data-qact="start">\u062A\u0634\u063A\u064A\u0644</button>
          <button class="ghost small" data-qact="pause">\u0625\u064A\u0642\u0627\u0641 \u0645\u0624\u0642\u062A</button>
          <button class="ghost small" data-qact="stop">\u0625\u064A\u0642\u0627\u0641</button>
          <button class="ghost small" data-qact="settings">\u0625\u0639\u062F\u0627\u062F\u0627\u062A \u0627\u0644\u0642\u0627\u0626\u0645\u0629</button>
          <button class="ghost small" data-qact="addlinks">\u0625\u0636\u0627\u0641\u0629 \u0631\u0648\u0627\u0628\u0637</button>
        </div>
        ${items.map(downloadRow).join("") || `<div class="empty">\u0627\u0644\u0642\u0627\u0626\u0645\u0629 \u0641\u0627\u0631\u063A\u0629</div>`}
      </div>`;
  }).join("") || `<div class="empty">\u0623\u0646\u0634\u0626 \u0623\u0648\u0644 \u0642\u0627\u0626\u0645\u0629 \u062A\u062D\u0645\u064A\u0644</div>`}`;
  document.getElementById("btn-queue").onclick = () => queueModal();
  document.getElementById("btn-batch").onclick = () => batchModal();
  root.querySelectorAll(".queue-card").forEach((card) => {
    const qid = card.dataset.qid;
    card.querySelectorAll("button[data-qact]").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const act = btn.dataset.qact;
        if (act === "start") await invoke("start_queue", { id: qid });
        if (act === "pause") await invoke("pause_queue", { id: qid });
        if (act === "stop") await invoke("stop_queue", { id: qid });
        if (act === "settings") queueSettingsModal(qid);
        if (act === "addlinks") batchModal(qid);
        refresh();
      });
    });
  });
  bindRowActions(root);
}
async function screenCategories(root) {
  const cats = await invoke("get_categories");
  root.innerHTML = `
    <div class="mini-banner">\u0627\u0644\u062A\u0635\u0646\u064A\u0641 \u0627\u0644\u062A\u0644\u0642\u0627\u0626\u064A \u064A\u0648\u062C\u0651\u0647 \u0643\u0644 \u0645\u0644\u0641 \u0644\u0645\u062C\u0644\u062F\u0647 \u062D\u0633\u0628 \u0627\u0644\u0627\u0645\u062A\u062F\u0627\u062F. \u064A\u0645\u0643\u0646\u0643 \u062A\u0639\u062F\u064A\u0644 \u0627\u0644\u0645\u062C\u0644\u062F\u0627\u062A \u0648\u0625\u0636\u0627\u0641\u0629 \u0627\u0645\u062A\u062F\u0627\u062F\u0627\u062A.</div>
    <table class="list"><thead><tr><th>\u0627\u0644\u062A\u0635\u0646\u064A\u0641</th><th>\u0627\u0644\u0627\u0645\u062A\u062F\u0627\u062F\u0627\u062A</th><th>\u0627\u0644\u0645\u062C\u0644\u062F</th><th></th></tr></thead>
    <tbody>${cats.map((c) => `<tr data-name="${esc(c.name)}">
      <td>${esc(c.name)}</td><td><input value="${esc(c.extensions)}" data-f="ext" style="width:100%"></td>
      <td><input value="${esc(c.folder)}" data-f="folder"></td>
      <td><button class="ghost small" data-save>\u062D\u0641\u0638</button></td></tr>`).join("")}
    </tbody></table>`;
  root.querySelectorAll("tr[data-name]").forEach((tr) => {
    tr.querySelector("[data-save]").addEventListener("click", async () => {
      const name = tr.dataset.name;
      const ext = tr.querySelector('[data-f="ext"]').value;
      const folder = tr.querySelector('[data-f="folder"]').value;
      await invoke("save_category", { name, extensions: ext, folder });
      toast("\u062A\u0645 \u062D\u0641\u0638 \u0627\u0644\u062A\u0635\u0646\u064A\u0641");
    });
  });
}
async function screenBrowser(root) {
  root.innerHTML = `
    <div class="mini-banner">
      <b>\u062E\u0637\u0648\u0627\u062A \u0627\u0644\u062A\u062B\u0628\u064A\u062A (Chrome / Edge):</b><br>
      1. \u062B\u0628\u0651\u062A \u0627\u0644\u0628\u0631\u0646\u0627\u0645\u062C \u2014 \u064A\u0633\u062C\u0651\u0644 \u0645\u0636\u064A\u0641 Native Messaging \u062A\u0644\u0642\u0627\u0626\u064A\u064B\u0627.<br>
      2. \u0627\u0641\u062A\u062D chrome://extensions \u0648\u0641\u0639\u0651\u0644 "\u0648\u0636\u0639 \u0627\u0644\u0645\u0637\u0648\u0651\u0631".<br>
      3. \u0627\u0636\u063A\u0637 "\u062A\u062D\u0645\u064A\u0644 \u0625\u0636\u0627\u0641\u0629 \u063A\u064A\u0631 \u0645\u0636\u063A\u0648\u0637\u0629" \u0648\u0627\u062E\u062A\u0631 \u0645\u062C\u0644\u062F browser-extension/chrome \u0645\u0646 \u0645\u062C\u0644\u062F \u0627\u0644\u0628\u0631\u0646\u0627\u0645\u062C.<br>
      4. \u0632\u0631 "mieo Download" \u0633\u064A\u0638\u0647\u0631 \u0641\u064A \u0642\u0627\u0626\u0645\u0629 \u0627\u0644\u0632\u0631 \u0627\u0644\u0623\u064A\u0645\u0646\u060C \u0648\u0639\u0646\u062F \u062A\u0634\u063A\u064A\u0644 \u0641\u064A\u062F\u064A\u0648/\u0635\u0648\u062A \u0645\u0628\u0627\u0634\u0631 \u064A\u0638\u0647\u0631 \u0632\u0631 \u0627\u0644\u0627\u0644\u062A\u0642\u0627\u0637.<br>
      5. \u0643\u0644 \u0631\u0627\u0628\u0637 \u0645\u0644\u062A\u0642\u0637 \u064A\u0638\u0647\u0631 \u0647\u0646\u0627 \u0643\u0625\u0634\u0639\u0627\u0631 \u0628\u0627\u0646\u062A\u0638\u0627\u0631 \u0645\u0648\u0627\u0641\u0642\u062A\u0643 \u2014 \u0644\u0627 \u064A\u0628\u062F\u0623 \u0623\u064A \u062A\u062D\u0645\u064A\u0644 \u062A\u0644\u0642\u0627\u0626\u064A\u064B\u0627.
    </div>
    <div id="browser-pending"></div>`;
  const pending = dashboard.downloads.filter((x) => x.status === "browser_pending");
  document.getElementById("browser-pending").innerHTML = pending.length ? `<h3>\u0631\u0648\u0627\u0628\u0637 \u0628\u0627\u0646\u062A\u0638\u0627\u0631 \u0627\u0644\u0645\u0648\u0627\u0641\u0642\u0629</h3>` + pending.map(downloadRow).join("") : `<div class="empty">\u0644\u0627 \u062A\u0648\u062C\u062F \u0631\u0648\u0627\u0628\u0637 \u0645\u0644\u062A\u0642\u0637\u0629 \u062D\u0627\u0644\u064A\u064B\u0627</div>`;
  bindRowActions(root);
}
async function screenHistory(root) {
  const rows = await invoke("get_history", { limit: 300 });
  root.innerHTML = `<table class="list"><thead><tr><th>\u0627\u0644\u0648\u0642\u062A</th><th>\u0627\u0644\u062D\u062F\u062B</th><th>\u0627\u0644\u0645\u0644\u0641</th><th>\u0627\u0644\u0631\u0627\u0628\u0637</th></tr></thead>
    <tbody>${rows.map((r) => `<tr><td>${esc(r[0])}</td><td>${esc(r[1])}</td><td>${esc(r[2])}</td>
    <td style="direction:ltr;text-align:left;color:var(--muted)">${esc(r[3])}</td></tr>`).join("")}
    </tbody></table>`;
}
async function screenStats(root) {
  const s = await invoke("get_stats");
  root.innerHTML = `<div class="cards">
    <div class="card accent"><div class="num">${s.completed_files}</div><div class="lbl">\u0645\u0644\u0641\u0627\u062A \u0645\u0643\u062A\u0645\u0644\u0629</div></div>
    <div class="card"><div class="num">${human(s.completed_bytes)}</div><div class="lbl">\u0625\u062C\u0645\u0627\u0644\u064A \u0627\u0644\u0628\u064A\u0627\u0646\u0627\u062A</div></div>
    <div class="card"><div class="num">${s.failed}</div><div class="lbl">\u062A\u062D\u0645\u064A\u0644\u0627\u062A \u0641\u0627\u0634\u0644\u0629</div></div>
  </div>`;
}
async function screenScheduler(root) {
  root.innerHTML = `<div class="mini-banner">
    \u0627\u0644\u062C\u062F\u0648\u0644\u0629 \u062A\u064F\u062F\u0627\u0631 \u0645\u0646 \u0625\u0639\u062F\u0627\u062F\u0627\u062A \u0643\u0644 \u0642\u0627\u0626\u0645\u0629 (\u062D\u062F\u062F \u0648\u0642\u062A \u0628\u062F\u0621 \u0627\u0644\u0642\u0627\u0626\u0645\u0629). \u0627\u0644\u0628\u0631\u0646\u0627\u0645\u062C \u064A\u0641\u062D\u0635 \u0627\u0644\u0645\u0648\u0627\u0639\u064A\u062F \u0643\u0644 \u062B\u0648\u0627\u0646\u064D
    \u0648\u064A\u0634\u063A\u0651\u0644 \u0627\u0644\u0642\u0648\u0627\u0626\u0645 \u062A\u0644\u0642\u0627\u0626\u064A\u064B\u0627 \u0641\u064A \u0648\u0642\u062A\u0647\u0627\u060C \u062D\u062A\u0649 \u0644\u0648 \u0643\u0627\u0646\u062A \u0627\u0644\u0646\u0627\u0641\u0630\u0629 \u0645\u063A\u0644\u0642\u0629 \u0648\u0627\u0644\u0628\u0631\u0646\u0627\u0645\u062C \u064A\u0639\u0645\u0644 \u0641\u064A \u0627\u0644\u062E\u0644\u0641\u064A\u0629.
  </div>` + dashboard.queues.map((q) => `
    <div class="queue-card"><h3>${esc(q.name)}</h3>
    <div class="qmeta">${q.scheduled_at ? "\u0645\u062C\u062F\u0648\u0644\u0629: " + new Date(q.scheduled_at * 1e3).toLocaleString("ar-EG") : "\u0628\u062F\u0648\u0646 \u0645\u0648\u0639\u062F \u2014 \u062A\u0639\u0645\u0644 \u064A\u062F\u0648\u064A\u064B\u0627"}</div>
    <button class="ghost small" onclick="return false" data-sched="${esc(q.id)}">\u062A\u062D\u062F\u064A\u062F \u0645\u0648\u0639\u062F</button></div>`).join("");
  root.querySelectorAll("[data-sched]").forEach((b) => b.addEventListener("click", () => scheduleModal(b.dataset.sched)));
}
var SETTING_TABS = [
  ["\u0639\u0627\u0645", [["language", "\u0627\u0644\u0644\u063A\u0629 (ar/en)", "text"], ["clipboard_watch", "\u0645\u0631\u0627\u0642\u0628\u0629 \u0627\u0644\u062D\u0627\u0641\u0638\u0629 (true/false)", "text"]]],
  ["\u0627\u0644\u0645\u0638\u0647\u0631", [["theme", "\u0627\u0644\u0645\u0638\u0647\u0631 (dark/light)", "text"]]],
  ["\u0627\u0644\u062A\u062D\u0645\u064A\u0644", [["segments", "\u0639\u062F\u062F \u0627\u0644\u0623\u062C\u0632\u0627\u0621", "number"], ["max_concurrent", "\u0627\u0644\u0645\u0647\u0627\u0645 \u0627\u0644\u0645\u062A\u0632\u0627\u0645\u0646\u0629", "number"]]],
  ["\u0627\u0644\u0633\u0631\u0639\u0629", [["global_speed_limit", "\u062D\u062F \u0627\u0644\u0633\u0631\u0639\u0629 \u0627\u0644\u0643\u0644\u064A (KB/s\u060C \u0641\u0627\u0631\u063A = \u0628\u0644\u0627 \u062D\u062F)", "number"]]],
  ["\u0627\u0644\u062E\u0635\u0648\u0635\u064A\u0629", [["history_keep_days", "\u0623\u064A\u0627\u0645 \u0627\u0644\u0627\u062D\u062A\u0641\u0627\u0638 \u0628\u0627\u0644\u0633\u062C\u0644", "number"]]],
  ["\u0627\u0644\u0646\u0633\u062E \u0627\u0644\u0627\u062D\u062A\u064A\u0627\u0637\u064A", []]
];
async function screenSettings(root) {
  const settings = await invoke("get_settings");
  root.innerHTML = `
    <div class="settings-tabs">${SETTING_TABS.map(([name], i) => `<button data-tab="${i}" class="${i === 0 ? "active" : ""}">${name}</button>`).join("")}</div>
    <div id="tab-body"></div>`;
  const body = document.getElementById("tab-body");
  const showTab = (i) => {
    root.querySelectorAll(".settings-tabs button").forEach((b, j) => b.classList.toggle("active", i === j));
    const [name, fields] = SETTING_TABS[i];
    if (name === "\u0627\u0644\u0646\u0633\u062E \u0627\u0644\u0627\u062D\u062A\u064A\u0627\u0637\u064A") {
      body.innerHTML = `<div class="mini-banner">\u0627\u0646\u0633\u062E \u0642\u0627\u0639\u062F\u0629 \u0627\u0644\u0628\u064A\u0627\u0646\u0627\u062A (\u0627\u0644\u0633\u062C\u0644 + \u0627\u0644\u0625\u0639\u062F\u0627\u062F\u0627\u062A + \u0627\u0644\u0642\u0648\u0627\u0626\u0645) \u0625\u0644\u0649 \u0645\u0644\u0641 \u0627\u062D\u062A\u064A\u0627\u0637\u064A.</div>
        <div class="field"><label>\u0645\u0633\u0627\u0631 \u0645\u0644\u0641 \u0627\u0644\u0646\u0633\u062E\u0629</label><input id="bk-path" value="mieo-backup.db" style="direction:ltr"></div>
        <button class="primary" id="bk-run">\u0646\u0633\u062E \u0627\u062D\u062A\u064A\u0627\u0637\u064A \u0627\u0644\u0622\u0646</button>`;
      document.getElementById("bk-run").onclick = async () => {
        await invoke("backup_state", { dest: document.getElementById("bk-path").value });
        toast("\u062A\u0645 \u0627\u0644\u0646\u0633\u062E \u0627\u0644\u0627\u062D\u062A\u064A\u0627\u0637\u064A");
      };
      return;
    }
    body.innerHTML = fields.map(([key, label, type]) => `
      <div class="field"><label>${label}</label>
      <input data-key="${key}" type="${type}" value="${esc(settings[key] ?? "")}"></div>`).join("") + `<button class="primary" id="save-settings">\u062D\u0641\u0638</button>`;
    document.getElementById("save-settings").onclick = async () => {
      const map = {};
      body.querySelectorAll("input[data-key]").forEach((inp) => map[inp.dataset.key] = inp.value);
      await invoke("save_settings", { settings: map });
      if (map.theme) document.body.classList.toggle("light", map.theme === "light");
      if (map.language && map.language !== lang) {
        lang = map.language;
        document.documentElement.lang = lang;
        document.documentElement.dir = lang === "ar" ? "rtl" : "ltr";
      }
      toast("\u062A\u0645 \u062D\u0641\u0638 \u0627\u0644\u0625\u0639\u062F\u0627\u062F\u0627\u062A");
    };
  };
  root.querySelectorAll(".settings-tabs button").forEach((b) => b.addEventListener("click", () => showTab(+b.dataset.tab)));
  showTab(0);
}
function modal(html) {
  const root = document.getElementById("modal-root");
  root.innerHTML = `<div class="overlay"><div class="modal">${html}</div></div>`;
  root.querySelector(".overlay").addEventListener("click", (e) => {
    if (e.target === root.querySelector(".overlay")) root.innerHTML = "";
  });
  return root.querySelector(".modal");
}
function closeModal() {
  document.getElementById("modal-root").innerHTML = "";
}
function addModal(defaultUrl = "") {
  const m = modal(`<h2>${t(lang, "add_download")}</h2>
    <div class="field"><label>\u0631\u0627\u0628\u0637 \u0627\u0644\u062A\u062D\u0645\u064A\u0644</label><input id="m-url" style="direction:ltr" value="${esc(defaultUrl)}"></div>
    <div class="row">
      <div class="field"><label>\u0627\u0633\u0645 \u0627\u0644\u0645\u0644\u0641 (\u0627\u062E\u062A\u064A\u0627\u0631\u064A)</label><input id="m-name"></div>
      <div class="field"><label>\u0627\u0644\u0623\u0648\u0644\u0648\u064A\u0629</label><select id="m-pri"><option value="0">\u0639\u0627\u062F\u064A</option><option value="10">\u0645\u0631\u062A\u0641\u0639</option></select></div>
    </div>
    <div class="row">
      <div class="field"><label>Referer (\u0644\u0644\u0631\u0648\u0627\u0628\u0637 \u0627\u0644\u0645\u062D\u0645\u064A\u0629\u060C \u0627\u062E\u062A\u064A\u0627\u0631\u064A)</label><input id="m-ref" style="direction:ltr"></div>
      <div class="field"><label>Cookies (\u0627\u062E\u062A\u064A\u0627\u0631\u064A)</label><input id="m-cookie" style="direction:ltr"></div>
    </div>
    <div class="row">
      <div class="field"><label>\u0627\u0644\u0642\u0627\u0626\u0645\u0629</label><select id="m-queue"><option value="">\u0628\u062F\u0648\u0646 \u0642\u0627\u0626\u0645\u0629</option>
        ${dashboard.queues.map((q) => `<option value="${esc(q.id)}">${esc(q.name)}</option>`).join("")}</select></div>
      <div class="field"><label>\u0627\u0644\u0628\u062F\u0621</label><select id="m-start"><option value="now">\u0627\u0644\u0622\u0646</option><option value="queue">\u0641\u064A \u0627\u0644\u0627\u0646\u062A\u0638\u0627\u0631</option></select></div>
    </div>
    <div class="foot"><button class="ghost" id="m-cancel">${t(lang, "cancel")}</button>
    <button class="primary" id="m-ok">\u062A\u0646\u0632\u064A\u0644</button></div>`);
  m.querySelector("#m-cancel").addEventListener("click", closeModal);
  m.querySelector("#m-ok").addEventListener("click", async () => {
    const url = m.querySelector("#m-url").value.trim();
    if (!url) return;
    try {
      await invoke("add_download", {
        url,
        opts: {
          filename: m.querySelector("#m-name").value || null,
          priority: +m.querySelector("#m-pri").value,
          queue_id: m.querySelector("#m-queue").value || null,
          start_now: m.querySelector("#m-start").value === "now",
          referer: m.querySelector("#m-ref").value || null,
          cookies: m.querySelector("#m-cookie").value || null
        }
      });
      closeModal();
      toast("\u0623\u064F\u0636\u064A\u0641 \u0627\u0644\u062A\u062D\u0645\u064A\u0644");
      refresh();
    } catch (e) {
      toast(String(e), false);
    }
  });
}
function batchModal(queueId = null) {
  const m = modal(`<h2>${t(lang, "add_batch")}</h2>
    <div class="field"><label>\u0627\u0644\u0635\u0642 \u0627\u0644\u0631\u0648\u0627\u0628\u0637 (\u0631\u0627\u0628\u0637 \u0641\u064A \u0643\u0644 \u0633\u0637\u0631) \u2014 \u064A\u062A\u0645 \u062A\u062C\u0627\u0647\u0644 \u0627\u0644\u0645\u0643\u0631\u0631 \u062A\u0644\u0642\u0627\u0626\u064A\u064B\u0627</label>
    <textarea id="m-urls" placeholder="https://example.com/file1.zip&#10;https://example.com/file2.pdf"></textarea></div>
    <div class="field"><label>\u0627\u0644\u0642\u0627\u0626\u0645\u0629</label><select id="m-queue"><option value="">\u0628\u062F\u0648\u0646 \u0642\u0627\u0626\u0645\u0629</option>
      ${dashboard.queues.map((q) => `<option value="${esc(q.id)}" ${q.id === queueId ? "selected" : ""}>${esc(q.name)}</option>`).join("")}</select></div>
    <div class="foot"><button class="ghost" id="m-cancel">${t(lang, "cancel")}</button>
    <button class="primary" id="m-ok">\u0625\u0636\u0627\u0641\u0629 \u0627\u0644\u0643\u0644</button></div>`);
  m.querySelector("#m-cancel").addEventListener("click", closeModal);
  m.querySelector("#m-ok").addEventListener("click", async () => {
    const urls = m.querySelector("#m-urls").value.split("\n").map((s) => s.trim()).filter(Boolean);
    const r = await invoke("add_batch", {
      urls,
      queueId: m.querySelector("#m-queue").value || null,
      dir: null
    });
    closeModal();
    toast(`\u0623\u064F\u0636\u064A\u0641 ${r.added} \u0631\u0627\u0628\u0637${r.skipped_duplicates ? `\u060C \u062A\u062C\u0627\u0647\u0644 ${r.skipped_duplicates} \u0645\u0643\u0631\u0631` : ""}${r.invalid ? `\u060C ${r.invalid} \u063A\u064A\u0631 \u0635\u0627\u0644\u062D` : ""}`);
    refresh();
  });
}
function queueModal() {
  const m = modal(`<h2>${t(lang, "new_queue")}</h2>
    <div class="field"><label>\u0627\u0633\u0645 \u0627\u0644\u0642\u0627\u0626\u0645\u0629</label><input id="m-name" placeholder="\u0643\u062A\u0628 \u0648\u0645\u0646\u0627\u0647\u062C"></div>
    <div class="foot"><button class="ghost" id="m-cancel">${t(lang, "cancel")}</button>
    <button class="primary" id="m-ok">\u0625\u0646\u0634\u0627\u0621</button></div>`);
  m.querySelector("#m-cancel").addEventListener("click", closeModal);
  m.querySelector("#m-ok").addEventListener("click", async () => {
    const name = m.querySelector("#m-name").value.trim();
    if (!name) return;
    await invoke("create_queue", { name });
    closeModal();
    toast("\u0623\u064F\u0646\u0634\u0626\u062A \u0627\u0644\u0642\u0627\u0626\u0645\u0629");
    refresh();
  });
}
function queueSettingsModal(qid) {
  const q = dashboard.queues.find((x) => x.id === qid);
  if (!q) return;
  const m = modal(`<h2>\u0625\u0639\u062F\u0627\u062F\u0627\u062A: ${esc(q.name)}</h2>
    <div class="row">
      <div class="field"><label>\u062A\u062D\u0645\u064A\u0644\u0627\u062A \u0645\u062A\u0632\u0627\u0645\u0646\u0629</label><input id="m-conc" type="number" value="${q.concurrency}"></div>
      <div class="field"><label>\u0645\u062D\u0627\u0648\u0644\u0627\u062A \u0625\u0639\u0627\u062F\u0629 \u0627\u0644\u062A\u062D\u0645\u064A\u0644</label><input id="m-retries" type="number" value="${q.max_retries}"></div>
    </div>
    <div class="row">
      <div class="field"><label>\u0627\u0646\u062A\u0638\u0627\u0631 \u0628\u064A\u0646 \u0627\u0644\u0645\u062D\u0627\u0648\u0644\u0627\u062A (\u062B)</label><input id="m-wait" type="number" value="${q.retry_wait_secs}"></div>
      <div class="field"><label>\u062D\u062F \u0633\u0631\u0639\u0629 \u0627\u0644\u0642\u0627\u0626\u0645\u0629 (KB/s\u060C \u0641\u0627\u0631\u063A = \u0628\u0644\u0627 \u062D\u062F)</label><input id="m-speed" type="number" value="${q.speed_limit ? q.speed_limit / 1024 : ""}"></div>
    </div>
    <div class="field"><label>\u0628\u0639\u062F \u0627\u0646\u062A\u0647\u0627\u0621 \u0627\u0644\u0642\u0627\u0626\u0645\u0629</label><select id="m-finish">
      <option value="notify" ${q.on_finish === "notify" ? "selected" : ""}>\u0625\u0634\u0639\u0627\u0631 \u0641\u0642\u0637</option>
      <option value="exit_app" ${q.on_finish === "exit_app" ? "selected" : ""}>\u0625\u063A\u0644\u0627\u0642 \u0627\u0644\u0628\u0631\u0646\u0627\u0645\u062C</option>
      <option value="shutdown_pc" ${q.on_finish === "shutdown_pc" ? "selected" : ""}>\u0625\u064A\u0642\u0627\u0641 \u0627\u0644\u0643\u0645\u0628\u064A\u0648\u062A\u0631 (\u0628\u0639\u062F \u062A\u0623\u0643\u064A\u062F\u0643)</option>
    </select></div>
    <div class="field"><label>\u062A\u0634\u063A\u064A\u0644 \u0642\u0627\u0626\u0645\u0629 \u0623\u062E\u0631\u0649 \u0628\u0639\u062F\u0647\u0627 \u062A\u0644\u0642\u0627\u0626\u064A\u064B\u0627</label><select id="m-next">
      <option value="">\u0644\u0627 \u0634\u064A\u0621</option>
      ${dashboard.queues.filter((x) => x.id !== qid).map((x) => `<option value="${esc(x.id)}" ${q.next_queue_id === x.id ? "selected" : ""}>${esc(x.name)}</option>`).join("")}
    </select></div>
    <div class="foot"><button class="ghost" id="m-cancel">${t(lang, "cancel")}</button>
    <button class="primary" id="m-ok">\u062D\u0641\u0638</button></div>`);
  m.querySelector("#m-cancel").addEventListener("click", closeModal);
  m.querySelector("#m-ok").addEventListener("click", async () => {
    const speedVal = m.querySelector("#m-speed").value;
    const nextVal = m.querySelector("#m-next").value;
    await invoke("update_queue", {
      id: qid,
      concurrency: +m.querySelector("#m-conc").value,
      maxRetries: +m.querySelector("#m-retries").value,
      retryWaitSecs: +m.querySelector("#m-wait").value,
      speedLimit: speedVal ? +speedVal * 1024 : null,
      saveDir: null,
      scheduledAt: q.scheduled_at,
      nextQueueId: nextVal || null,
      onFinish: m.querySelector("#m-finish").value
    });
    closeModal();
    toast("\u062D\u064F\u0641\u0638\u062A \u0625\u0639\u062F\u0627\u062F\u0627\u062A \u0627\u0644\u0642\u0627\u0626\u0645\u0629");
    refresh();
  });
}
function scheduleModal(qid) {
  const m = modal(`<h2>\u062C\u062F\u0648\u0644\u0629 \u0627\u0644\u0642\u0627\u0626\u0645\u0629</h2>
    <div class="field"><label>\u062A\u0627\u0631\u064A\u062E \u0648\u0648\u0642\u062A \u0627\u0644\u0628\u062F\u0621</label><input id="m-when" type="datetime-local"></div>
    <div class="foot"><button class="ghost" id="m-cancel">${t(lang, "cancel")}</button>
    <button class="primary" id="m-ok">\u062C\u062F\u0648\u0644\u0629</button></div>`);
  m.querySelector("#m-cancel").addEventListener("click", closeModal);
  m.querySelector("#m-ok").addEventListener("click", async () => {
    const v = m.querySelector("#m-when").value;
    if (!v) return;
    const ts = Math.floor(new Date(v).getTime() / 1e3);
    const q = dashboard.queues.find((x) => x.id === qid);
    await invoke("update_queue", {
      id: qid,
      concurrency: null,
      speedLimit: q.speed_limit,
      maxRetries: null,
      retryWaitSecs: null,
      saveDir: null,
      scheduledAt: ts,
      nextQueueId: q.next_queue_id,
      onFinish: null
    });
    closeModal();
    toast("\u062A\u0645\u062A \u0627\u0644\u062C\u062F\u0648\u0644\u0629");
    refresh();
  });
}
async function refresh() {
  try {
    dashboard = await invoke("get_dashboard");
  } catch {
    return;
  }
  await renderNav();
  const root = document.getElementById("screen");
  if (currentScreen === "dashboard") await screenDashboard(root);
  else if (currentScreen === "all") await screenList(root, null);
  else if (["active", "completed", "paused", "failed"].includes(currentScreen))
    await screenList(root, currentScreen === "active" ? "downloading" : currentScreen);
  else if (currentScreen === "queues") await screenQueues(root);
  else if (currentScreen === "categories") await screenCategories(root);
  else if (currentScreen === "browser") await screenBrowser(root);
  else if (currentScreen === "history") await screenHistory(root);
  else if (currentScreen === "stats") await screenStats(root);
  else if (currentScreen === "scheduler") await screenScheduler(root);
  else if (currentScreen === "settings") await screenSettings(root);
}
async function main() {
  const settings = await invoke("get_settings").catch(() => ({}));
  lang = settings.language || "ar";
  document.documentElement.lang = lang;
  document.documentElement.dir = lang === "ar" ? "rtl" : "ltr";
  document.body.classList.toggle("light", settings.theme === "light");
  document.getElementById("quick-add").addEventListener("submit", async (e) => {
    e.preventDefault();
    const inp = document.getElementById("quick-url");
    const url = inp.value.trim();
    if (!url) return;
    try {
      await invoke("add_download", { url, opts: { start_now: true } });
      inp.value = "";
      toast("\u0628\u062F\u0623 \u0627\u0644\u062A\u062D\u0645\u064A\u0644");
      refresh();
    } catch (err) {
      toast(String(err), false);
    }
  });
  document.getElementById("mini-mode-btn").addEventListener("click", () => {
    document.getElementById("sidebar").style.display = "none";
    document.getElementById("topbar").style.display = "none";
    currentScreen = "dashboard";
    refresh().then(() => toast("\u0627\u0644\u0648\u0636\u0639 \u0627\u0644\u0645\u0635\u063A\u0651\u0631 \u2014 \u0623\u0639\u062F \u0641\u062A\u062D \u0627\u0644\u0628\u0631\u0646\u0627\u0645\u062C \u0644\u0627\u0633\u062A\u0639\u0627\u062F\u0629 \u0627\u0644\u0648\u0627\u062C\u0647\u0629 \u0627\u0644\u0643\u0627\u0645\u0644\u0629"));
  });
  await evt().listen("download-progress", (e) => {
    const p = e.payload;
    progressLive[p.id] = { downloaded: p.downloaded, total: p.total, speed: p.speed_bps };
    if (["dashboard", "active", "queues", "all"].includes(currentScreen)) {
      refresh();
    }
  });
  await evt().listen("download-state-changed", () => refresh());
  await evt().listen("queue-finished", (e) => {
    const q = dashboard?.queues?.find((x) => x.id === e.payload);
    toast(`\u0627\u0646\u062A\u0647\u062A \u0627\u0644\u0642\u0627\u0626\u0645\u0629${q ? `: ${esc(q.name)}` : ""}`);
    refresh();
  });
  await evt().listen("confirm-shutdown", () => {
    if (confirm("\u0627\u0646\u062A\u0647\u062A \u0627\u0644\u0642\u0627\u0626\u0645\u0629. \u0625\u064A\u0642\u0627\u0641 \u062A\u0634\u063A\u064A\u0644 \u0627\u0644\u0643\u0645\u0628\u064A\u0648\u062A\u0631 \u0628\u0639\u062F 60 \u062B\u0627\u0646\u064A\u0629\u061F (\u0644\u0644\u0625\u0644\u063A\u0627\u0621 \u0644\u0627\u062D\u0642\u064B\u0627: shutdown /a)")) {
      invoke("confirm_shutdown");
    }
  });
  await evt().listen("clipboard-url", (e) => {
    const u = String(e.payload);
    const root = document.getElementById("toast-root");
    const el = document.createElement("div");
    el.className = "toast";
    el.innerHTML = `<span>\u{1F4CB}</span><span>\u0646\u0633\u062E\u062A \u0631\u0627\u0628\u0637\u064B\u0627 \u2014 \u062A\u062D\u0645\u064A\u0644\u0647\u061F<br><small style="direction:ltr">${esc(u.slice(0, 80))}</small></span>
      <button class="primary small">\u062A\u062D\u0645\u064A\u0644</button><button class="ghost small">\u062A\u062C\u0627\u0647\u0644</button>`;
    const [okBtn, noBtn] = el.querySelectorAll("button");
    okBtn.addEventListener("click", async () => {
      await invoke("add_download", { url: u, opts: { start_now: true } });
      el.remove();
      refresh();
    });
    noBtn.addEventListener("click", () => el.remove());
    root.appendChild(el);
    setTimeout(() => el.remove(), 2e4);
  });
  await evt().listen("browser-capture", (e) => {
    const p = e.payload;
    const root = document.getElementById("toast-root");
    const el = document.createElement("div");
    el.className = "toast";
    el.innerHTML = `<span>\u{1F310}</span><span>\u0627\u0644\u062A\u0642\u0637\u062A \u0627\u0644\u0625\u0636\u0627\u0641\u0629: <b>${esc(p.filename || p.url)}</b></span>
      <button class="primary small">\u062A\u062D\u0645\u064A\u0644</button><button class="ghost small">\u062A\u062C\u0627\u0647\u0644</button>`;
    const [okBtn, noBtn] = el.querySelectorAll("button");
    okBtn.addEventListener("click", async () => {
      await invoke("resume_download", { id: p.id });
      el.remove();
      refresh();
    });
    noBtn.addEventListener("click", async () => {
      await invoke("remove_download", { id: p.id, deleteFile: false });
      el.remove();
      refresh();
    });
    root.appendChild(el);
    setTimeout(() => el.remove(), 3e4);
  });
  await refresh();
  setInterval(refresh, 5e3);
}
main();
