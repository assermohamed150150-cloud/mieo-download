// mieo Download UI — screens per spec. Talks to the Rust shell via Tauri invoke/events.
import { t } from "./i18n";

declare global { interface Window { __TAURI__?: any; } }
const core = () => window.__TAURI__!.core;
const evt = () => window.__TAURI__!.event;

let lang = "ar";
let currentScreen = "dashboard";
let dashboard: any = null;
const progressLive: Record<string, { downloaded: number; total: number | null; speed: number }> = {};

const SCREENS: [string, string][] = [
  ["dashboard", "🏠"], ["all", "📁"], ["active", "⬇"], ["completed", "✅"],
  ["paused", "⏸"], ["failed", "⚠"], ["queues", "📋"], ["scheduler", "🕒"],
  ["categories", "🗂"], ["browser", "🌐"], ["history", "🧾"], ["stats", "📊"], ["settings", "⚙"],
];

function human(n: number | null | undefined): string {
  if (n == null) return "؟";
  const u = ["B", "KB", "MB", "GB", "TB"];
  let v = n, i = 0;
  while (v >= 1024 && i < u.length - 1) { v /= 1024; i++; }
  return `${v.toFixed(1)} ${u[i]}`;
}
function eta(d: any): string {
  const live = progressLive[d.id];
  if (!live || !live.speed || !live.total) return "—";
  const s = (live.total - live.downloaded) / live.speed;
  if (!isFinite(s) || s < 0) return "—";
  if (s < 60) return `${Math.ceil(s)} ث`;
  if (s < 3600) return `${Math.ceil(s / 60)} د`;
  return `${(s / 3600).toFixed(1)} س`;
}
function esc(s: string): string {
  return String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]!));
}
function toast(html: string, ok = true) {
  const root = document.getElementById("toast-root")!;
  const el = document.createElement("div");
  el.className = "toast";
  el.innerHTML = `<span class="${ok ? "ok" : "err"}">${ok ? "✓" : "✕"}</span><span>${html}</span>`;
  root.appendChild(el);
  setTimeout(() => el.remove(), 6000);
}
async function invoke<T = any>(cmd: string, args?: any): Promise<T> {
  return core().invoke(cmd, args);
}

// ---------- Screens ----------

async function renderNav() {
  const nav = document.getElementById("nav")!;
  nav.innerHTML = SCREENS.map(([id, ico]) =>
    `<button data-screen="${id}" class="${id === currentScreen ? "active" : ""}">
       <span class="ico">${ico}</span>${t(lang, id)}</button>`).join("");
  nav.querySelectorAll("button").forEach(b =>
    b.addEventListener("click", () => { currentScreen = (b as HTMLElement).dataset.screen!; render(); }));
}

function statusBadge(s: string): string {
  const map: Record<string, string> = {
    downloading: "قيد التحميل", completed: "مكتمل", failed: "فشل", paused: "متوقف",
    pending: "منتظر", browser_pending: "من المتصفح", merging: "دمج", probing: "فحص",
    cancelled: "ملغي", needs_refresh: "يحتاج تحديث الرابط",
  };
  return `<span class="badge ${s}">${map[s] ?? s}</span>`;
}

function downloadRow(d: any): string {
  const live = progressLive[d.id];
  const downloaded = live?.downloaded ?? d.downloaded;
  const total = live?.total ?? d.total_size;
  const pct = total ? Math.min(100, downloaded / total * 100) : 0;
  const speed = live?.speed ? `${human(live.speed)}/ث` : "—";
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

function rowActions(d: any): string {
  const b: string[] = [];
  if (["pending", "paused", "failed", "browser_pending", "needs_refresh"].includes(d.status))
    b.push(`<button class="ghost small" data-act="resume">${t(lang, d.status === "failed" ? "retry" : "resume")}</button>`);
  if (d.status === "needs_refresh")
    b.push(`<button class="ghost small" data-act="newurl">تحديث الرابط</button>`);
  if (d.status === "downloading")
    b.push(`<button class="ghost small" data-act="pause">${t(lang, "pause")}</button>`);
  if (d.status === "completed")
    b.push(`<button class="ghost small" data-act="open">${t(lang, "open_file")}</button>`);
  if (!["completed", "cancelled"].includes(d.status))
    b.push(`<button class="ghost small" data-act="cancel">${t(lang, "cancel")}</button>`);
  b.push(`<button class="ghost small danger" data-act="remove">${t(lang, "remove")}</button>`);
  return b.join("");
}

function bindRowActions(root: HTMLElement) {
  root.querySelectorAll(".dl-row").forEach(row => {
    const id = (row as HTMLElement).dataset.id!;
    row.querySelectorAll("button[data-act]").forEach(btn => {
      btn.addEventListener("click", async () => {
        const act = (btn as HTMLElement).dataset.act!;
        try {
          if (act === "pause") await invoke("pause_download", { id });
          if (act === "resume") await invoke("resume_download", { id });
          if (act === "cancel") await invoke("cancel_download", { id });
          if (act === "remove") await invoke("remove_download", { id, deleteFile: false });
          if (act === "newurl") {
            const nu = prompt("الصق الرابط الجديد (سيستكمل من نفس النقطة إن أمكن):");
            if (nu) await invoke("update_url", { id, newUrl: nu.trim() });
          }
          if (act === "open") {
            const d = (dashboard?.downloads ?? []).find((x: any) => x.id === id);
            if (d) await invoke("open_path", { path: `${d.save_dir}/${d.filename}` });
          }
          await refresh();
        } catch (e) { toast(String(e), false); }
      });
    });
  });
}

async function screenDashboard(root: HTMLElement) {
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
    <div id="active-list">${d.downloads.filter((x: any) => x.status === "downloading").map(downloadRow).join("") || `<div class="empty">—</div>`}</div>`;
  document.getElementById("btn-add")!.onclick = () => addModal();
  document.getElementById("btn-batch")!.onclick = () => batchModal();
  document.getElementById("btn-queue")!.onclick = () => queueModal();
  document.getElementById("btn-startall")!.onclick = async () => {
    for (const q of d.queues) await invoke("start_queue", { id: q.id }); refresh();
  };
  document.getElementById("btn-stopall")!.onclick = async () => {
    for (const q of d.queues) await invoke("stop_queue", { id: q.id }); refresh();
  };
  bindRowActions(root);
}

async function screenList(root: HTMLElement, filter: string | null) {
  const items = filter
    ? dashboard.downloads.filter((x: any) => x.status === filter)
    : dashboard.downloads;
  root.innerHTML = items.length
    ? items.map(downloadRow).join("")
    : `<div class="empty">لا توجد تحميلات هنا بعد</div>`;
  bindRowActions(root);
}

async function screenQueues(root: HTMLElement) {
  const qs = dashboard.queues;
  root.innerHTML = `
    <div class="toolbar">
      <button class="primary" id="btn-queue">${t(lang, "new_queue")}</button>
      <button class="ghost" id="btn-batch">${t(lang, "add_batch")}</button>
    </div>
    ${qs.map((q: any) => {
      const items = dashboard.downloads.filter((x: any) => x.queue_id === q.id);
      const doneN = items.filter((x: any) => x.status === "completed").length;
      return `<div class="queue-card" data-qid="${esc(q.id)}">
        <h3>${esc(q.name)} ${statusBadge(q.state)}</h3>
        <div class="qmeta">المتزامنة: ${q.concurrency} • المحاولات: ${q.max_retries} • ${doneN}/${items.length} مكتمل
          ${q.on_finish !== "notify" ? " • بعد الانتهاء: " + esc(q.on_finish) : ""}</div>
        <div class="toolbar">
          <button class="primary small" data-qact="start">تشغيل</button>
          <button class="ghost small" data-qact="pause">إيقاف مؤقت</button>
          <button class="ghost small" data-qact="stop">إيقاف</button>
          <button class="ghost small" data-qact="settings">إعدادات القائمة</button>
          <button class="ghost small" data-qact="addlinks">إضافة روابط</button>
        </div>
        ${items.map(downloadRow).join("") || `<div class="empty">القائمة فارغة</div>`}
      </div>`;
    }).join("") || `<div class="empty">أنشئ أول قائمة تحميل</div>`}`;
  document.getElementById("btn-queue")!.onclick = () => queueModal();
  document.getElementById("btn-batch")!.onclick = () => batchModal();
  root.querySelectorAll(".queue-card").forEach(card => {
    const qid = (card as HTMLElement).dataset.qid!;
    card.querySelectorAll("button[data-qact]").forEach(btn => {
      btn.addEventListener("click", async () => {
        const act = (btn as HTMLElement).dataset.qact!;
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

async function screenCategories(root: HTMLElement) {
  const cats: any[] = await invoke("get_categories");
  root.innerHTML = `
    <div class="mini-banner">التصنيف التلقائي يوجّه كل ملف لمجلده حسب الامتداد. يمكنك تعديل المجلدات وإضافة امتدادات.</div>
    <table class="list"><thead><tr><th>التصنيف</th><th>الامتدادات</th><th>المجلد</th><th></th></tr></thead>
    <tbody>${cats.map(c => `<tr data-name="${esc(c.name)}">
      <td>${esc(c.name)}</td><td><input value="${esc(c.extensions)}" data-f="ext" style="width:100%"></td>
      <td><input value="${esc(c.folder)}" data-f="folder"></td>
      <td><button class="ghost small" data-save>حفظ</button></td></tr>`).join("")}
    </tbody></table>`;
  root.querySelectorAll("tr[data-name]").forEach(tr => {
    tr.querySelector("[data-save]")!.addEventListener("click", async () => {
      const name = (tr as HTMLElement).dataset.name!;
      const ext = (tr.querySelector('[data-f="ext"]') as HTMLInputElement).value;
      const folder = (tr.querySelector('[data-f="folder"]') as HTMLInputElement).value;
      await invoke("save_category", { name, extensions: ext, folder });
      toast("تم حفظ التصنيف");
    });
  });
}

async function screenBrowser(root: HTMLElement) {
  root.innerHTML = `
    <div class="mini-banner">
      <b>خطوات التثبيت (Chrome / Edge):</b><br>
      1. ثبّت البرنامج — يسجّل مضيف Native Messaging تلقائيًا.<br>
      2. افتح chrome://extensions وفعّل "وضع المطوّر".<br>
      3. اضغط "تحميل إضافة غير مضغوطة" واختر مجلد browser-extension/chrome من مجلد البرنامج.<br>
      4. زر "mieo Download" سيظهر في قائمة الزر الأيمن، وعند تشغيل فيديو/صوت مباشر يظهر زر الالتقاط.<br>
      5. كل رابط ملتقط يظهر هنا كإشعار بانتظار موافقتك — لا يبدأ أي تحميل تلقائيًا.
    </div>
    <div id="browser-pending"></div>`;
  const pending = dashboard.downloads.filter((x: any) => x.status === "browser_pending");
  document.getElementById("browser-pending")!.innerHTML =
    pending.length ? `<h3>روابط بانتظار الموافقة</h3>` + pending.map(downloadRow).join("")
    : `<div class="empty">لا توجد روابط ملتقطة حاليًا</div>`;
  bindRowActions(root);
}

async function screenHistory(root: HTMLElement) {
  const rows: any[] = await invoke("get_history", { limit: 300 });
  root.innerHTML = `<table class="list"><thead><tr><th>الوقت</th><th>الحدث</th><th>الملف</th><th>الرابط</th></tr></thead>
    <tbody>${rows.map(r => `<tr><td>${esc(r[0])}</td><td>${esc(r[1])}</td><td>${esc(r[2])}</td>
    <td style="direction:ltr;text-align:left;color:var(--muted)">${esc(r[3])}</td></tr>`).join("")}
    </tbody></table>`;
}

async function screenStats(root: HTMLElement) {
  const s: any = await invoke("get_stats");
  root.innerHTML = `<div class="cards">
    <div class="card accent"><div class="num">${s.completed_files}</div><div class="lbl">ملفات مكتملة</div></div>
    <div class="card"><div class="num">${human(s.completed_bytes)}</div><div class="lbl">إجمالي البيانات</div></div>
    <div class="card"><div class="num">${s.failed}</div><div class="lbl">تحميلات فاشلة</div></div>
  </div>`;
}

async function screenScheduler(root: HTMLElement) {
  root.innerHTML = `<div class="mini-banner">
    الجدولة تُدار من إعدادات كل قائمة (حدد وقت بدء القائمة). البرنامج يفحص المواعيد كل ثوانٍ
    ويشغّل القوائم تلقائيًا في وقتها، حتى لو كانت النافذة مغلقة والبرنامج يعمل في الخلفية.
  </div>` + dashboard.queues.map((q: any) => `
    <div class="queue-card"><h3>${esc(q.name)}</h3>
    <div class="qmeta">${q.scheduled_at
      ? "مجدولة: " + new Date(q.scheduled_at * 1000).toLocaleString("ar-EG")
      : "بدون موعد — تعمل يدويًا"}</div>
    <button class="ghost small" onclick="return false" data-sched="${esc(q.id)}">تحديد موعد</button></div>`).join("");
  root.querySelectorAll("[data-sched]").forEach(b =>
    b.addEventListener("click", () => scheduleModal((b as HTMLElement).dataset.sched!)));
}

const SETTING_TABS: [string, [string, string, string][]][] = [
  ["عام", [["language", "اللغة (ar/en)", "text"], ["clipboard_watch", "مراقبة الحافظة (true/false)", "text"]]],
  ["المظهر", [["theme", "المظهر (dark/light)", "text"]]],
  ["التحميل", [["segments", "عدد الأجزاء", "number"], ["max_concurrent", "المهام المتزامنة", "number"]]],
  ["السرعة", [["global_speed_limit", "حد السرعة الكلي (KB/s، فارغ = بلا حد)", "number"]]],
  ["الخصوصية", [["history_keep_days", "أيام الاحتفاظ بالسجل", "number"]]],
  ["النسخ الاحتياطي", []],
];
async function screenSettings(root: HTMLElement) {
  const settings: any = await invoke("get_settings");
  root.innerHTML = `
    <div class="settings-tabs">${SETTING_TABS.map(([name], i) =>
      `<button data-tab="${i}" class="${i === 0 ? "active" : ""}">${name}</button>`).join("")}</div>
    <div id="tab-body"></div>`;
  const body = document.getElementById("tab-body")!;
  const showTab = (i: number) => {
    root.querySelectorAll(".settings-tabs button").forEach((b, j) =>
      b.classList.toggle("active", i === j));
    const [name, fields] = SETTING_TABS[i];
    if (name === "النسخ الاحتياطي") {
      body.innerHTML = `<div class="mini-banner">انسخ قاعدة البيانات (السجل + الإعدادات + القوائم) إلى ملف احتياطي.</div>
        <div class="field"><label>مسار ملف النسخة</label><input id="bk-path" value="mieo-backup.db" style="direction:ltr"></div>
        <button class="primary" id="bk-run">نسخ احتياطي الآن</button>`;
      document.getElementById("bk-run")!.onclick = async () => {
        await invoke("backup_state", { dest: (document.getElementById("bk-path") as HTMLInputElement).value });
        toast("تم النسخ الاحتياطي");
      };
      return;
    }
    body.innerHTML = fields.map(([key, label, type]) => `
      <div class="field"><label>${label}</label>
      <input data-key="${key}" type="${type}" value="${esc(settings[key] ?? "")}"></div>`).join("") +
      `<button class="primary" id="save-settings">حفظ</button>`;
    document.getElementById("save-settings")!.onclick = async () => {
      const map: Record<string, string> = {};
      body.querySelectorAll("input[data-key]").forEach(inp =>
        map[(inp as HTMLElement).dataset.key!] = (inp as HTMLInputElement).value);
      await invoke("save_settings", { settings: map });
      if (map.theme) document.body.classList.toggle("light", map.theme === "light");
      if (map.language && map.language !== lang) { lang = map.language; document.documentElement.lang = lang; document.documentElement.dir = lang === "ar" ? "rtl" : "ltr"; }
      toast("تم حفظ الإعدادات");
    };
  };
  root.querySelectorAll(".settings-tabs button").forEach(b =>
    b.addEventListener("click", () => showTab(+(b as HTMLElement).dataset.tab!)));
  showTab(0);
}

// ---------- Modals ----------

function modal(html: string): HTMLElement {
  const root = document.getElementById("modal-root")!;
  root.innerHTML = `<div class="overlay"><div class="modal">${html}</div></div>`;
  root.querySelector(".overlay")!.addEventListener("click", e => {
    if (e.target === root.querySelector(".overlay")) root.innerHTML = "";
  });
  return root.querySelector(".modal")!;
}
function closeModal() { document.getElementById("modal-root")!.innerHTML = ""; }

function addModal(defaultUrl = "") {
  const m = modal(`<h2>${t(lang, "add_download")}</h2>
    <div class="field"><label>رابط التحميل</label><input id="m-url" style="direction:ltr" value="${esc(defaultUrl)}"></div>
    <div class="row">
      <div class="field"><label>اسم الملف (اختياري)</label><input id="m-name"></div>
      <div class="field"><label>الأولوية</label><select id="m-pri"><option value="0">عادي</option><option value="10">مرتفع</option></select></div>
    </div>
    <div class="row">
      <div class="field"><label>Referer (للروابط المحمية، اختياري)</label><input id="m-ref" style="direction:ltr"></div>
      <div class="field"><label>Cookies (اختياري)</label><input id="m-cookie" style="direction:ltr"></div>
    </div>
    <div class="row">
      <div class="field"><label>القائمة</label><select id="m-queue"><option value="">بدون قائمة</option>
        ${dashboard.queues.map((q: any) => `<option value="${esc(q.id)}">${esc(q.name)}</option>`).join("")}</select></div>
      <div class="field"><label>البدء</label><select id="m-start"><option value="now">الآن</option><option value="queue">في الانتظار</option></select></div>
    </div>
    <div class="foot"><button class="ghost" id="m-cancel">${t(lang, "cancel")}</button>
    <button class="primary" id="m-ok">تنزيل</button></div>`);
  m.querySelector("#m-cancel")!.addEventListener("click", closeModal);
  m.querySelector("#m-ok")!.addEventListener("click", async () => {
    const url = (m.querySelector("#m-url") as HTMLInputElement).value.trim();
    if (!url) return;
    try {
      await invoke("add_download", {
        url,
        opts: {
          filename: (m.querySelector("#m-name") as HTMLInputElement).value || null,
          priority: +(m.querySelector("#m-pri") as HTMLSelectElement).value,
          queue_id: (m.querySelector("#m-queue") as HTMLSelectElement).value || null,
          start_now: (m.querySelector("#m-start") as HTMLSelectElement).value === "now",
          referer: (m.querySelector("#m-ref") as HTMLInputElement).value || null,
          cookies: (m.querySelector("#m-cookie") as HTMLInputElement).value || null,
        },
      });
      closeModal(); toast("أُضيف التحميل"); refresh();
    } catch (e) { toast(String(e), false); }
  });
}

function batchModal(queueId: string | null = null) {
  const m = modal(`<h2>${t(lang, "add_batch")}</h2>
    <div class="field"><label>الصق الروابط (رابط في كل سطر) — يتم تجاهل المكرر تلقائيًا</label>
    <textarea id="m-urls" placeholder="https://example.com/file1.zip&#10;https://example.com/file2.pdf"></textarea></div>
    <div class="field"><label>القائمة</label><select id="m-queue"><option value="">بدون قائمة</option>
      ${dashboard.queues.map((q: any) => `<option value="${esc(q.id)}" ${q.id === queueId ? "selected" : ""}>${esc(q.name)}</option>`).join("")}</select></div>
    <div class="foot"><button class="ghost" id="m-cancel">${t(lang, "cancel")}</button>
    <button class="primary" id="m-ok">إضافة الكل</button></div>`);
  m.querySelector("#m-cancel")!.addEventListener("click", closeModal);
  m.querySelector("#m-ok")!.addEventListener("click", async () => {
    const urls = (m.querySelector("#m-urls") as HTMLTextAreaElement).value.split("\n").map(s => s.trim()).filter(Boolean);
    const r: any = await invoke("add_batch", {
      urls, queueId: (m.querySelector("#m-queue") as HTMLSelectElement).value || null, dir: null,
    });
    closeModal();
    toast(`أُضيف ${r.added} رابط${r.skipped_duplicates ? `، تجاهل ${r.skipped_duplicates} مكرر` : ""}${r.invalid ? `، ${r.invalid} غير صالح` : ""}`);
    refresh();
  });
}

function queueModal() {
  const m = modal(`<h2>${t(lang, "new_queue")}</h2>
    <div class="field"><label>اسم القائمة</label><input id="m-name" placeholder="كتب ومناهج"></div>
    <div class="foot"><button class="ghost" id="m-cancel">${t(lang, "cancel")}</button>
    <button class="primary" id="m-ok">إنشاء</button></div>`);
  m.querySelector("#m-cancel")!.addEventListener("click", closeModal);
  m.querySelector("#m-ok")!.addEventListener("click", async () => {
    const name = (m.querySelector("#m-name") as HTMLInputElement).value.trim();
    if (!name) return;
    await invoke("create_queue", { name });
    closeModal(); toast("أُنشئت القائمة"); refresh();
  });
}

function queueSettingsModal(qid: string) {
  const q = dashboard.queues.find((x: any) => x.id === qid);
  if (!q) return;
  const m = modal(`<h2>إعدادات: ${esc(q.name)}</h2>
    <div class="row">
      <div class="field"><label>تحميلات متزامنة</label><input id="m-conc" type="number" value="${q.concurrency}"></div>
      <div class="field"><label>محاولات إعادة التحميل</label><input id="m-retries" type="number" value="${q.max_retries}"></div>
    </div>
    <div class="row">
      <div class="field"><label>انتظار بين المحاولات (ث)</label><input id="m-wait" type="number" value="${q.retry_wait_secs}"></div>
      <div class="field"><label>حد سرعة القائمة (KB/s، فارغ = بلا حد)</label><input id="m-speed" type="number" value="${q.speed_limit ? q.speed_limit / 1024 : ""}"></div>
    </div>
    <div class="field"><label>بعد انتهاء القائمة</label><select id="m-finish">
      <option value="notify" ${q.on_finish === "notify" ? "selected" : ""}>إشعار فقط</option>
      <option value="exit_app" ${q.on_finish === "exit_app" ? "selected" : ""}>إغلاق البرنامج</option>
      <option value="shutdown_pc" ${q.on_finish === "shutdown_pc" ? "selected" : ""}>إيقاف الكمبيوتر (بعد تأكيدك)</option>
    </select></div>
    <div class="field"><label>تشغيل قائمة أخرى بعدها تلقائيًا</label><select id="m-next">
      <option value="">لا شيء</option>
      ${dashboard.queues.filter((x: any) => x.id !== qid).map((x: any) =>
        `<option value="${esc(x.id)}" ${q.next_queue_id === x.id ? "selected" : ""}>${esc(x.name)}</option>`).join("")}
    </select></div>
    <div class="foot"><button class="ghost" id="m-cancel">${t(lang, "cancel")}</button>
    <button class="primary" id="m-ok">حفظ</button></div>`);
  m.querySelector("#m-cancel")!.addEventListener("click", closeModal);
  m.querySelector("#m-ok")!.addEventListener("click", async () => {
    const speedVal = (m.querySelector("#m-speed") as HTMLInputElement).value;
    const nextVal = (m.querySelector("#m-next") as HTMLSelectElement).value;
    await invoke("update_queue", {
      id: qid,
      concurrency: +(m.querySelector("#m-conc") as HTMLInputElement).value,
      maxRetries: +(m.querySelector("#m-retries") as HTMLInputElement).value,
      retryWaitSecs: +(m.querySelector("#m-wait") as HTMLInputElement).value,
      speedLimit: speedVal ? +speedVal * 1024 : null,
      saveDir: null, scheduledAt: q.scheduled_at,
      nextQueueId: nextVal || null,
      onFinish: (m.querySelector("#m-finish") as HTMLSelectElement).value,
    });
    closeModal(); toast("حُفظت إعدادات القائمة"); refresh();
  });
}

function scheduleModal(qid: string) {
  const m = modal(`<h2>جدولة القائمة</h2>
    <div class="field"><label>تاريخ ووقت البدء</label><input id="m-when" type="datetime-local"></div>
    <div class="foot"><button class="ghost" id="m-cancel">${t(lang, "cancel")}</button>
    <button class="primary" id="m-ok">جدولة</button></div>`);
  m.querySelector("#m-cancel")!.addEventListener("click", closeModal);
  m.querySelector("#m-ok")!.addEventListener("click", async () => {
    const v = (m.querySelector("#m-when") as HTMLInputElement).value;
    if (!v) return;
    const ts = Math.floor(new Date(v).getTime() / 1000);
    const q = dashboard.queues.find((x: any) => x.id === qid);
    await invoke("update_queue", {
      id: qid, concurrency: null, speedLimit: q.speed_limit, maxRetries: null, retryWaitSecs: null,
      saveDir: null, scheduledAt: ts, nextQueueId: q.next_queue_id, onFinish: null,
    });
    closeModal(); toast("تمت الجدولة"); refresh();
  });
}

// ---------- Refresh loop ----------

async function refresh() {
  try { dashboard = await invoke("get_dashboard"); } catch { return; }
  await renderNav();
  const root = document.getElementById("screen")!;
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
  const settings: any = await invoke("get_settings").catch(() => ({}));
  lang = settings.language || "ar";
  document.documentElement.lang = lang;
  document.documentElement.dir = lang === "ar" ? "rtl" : "ltr";
  document.body.classList.toggle("light", settings.theme === "light");

  document.getElementById("quick-add")!.addEventListener("submit", async e => {
    e.preventDefault();
    const inp = document.getElementById("quick-url") as HTMLInputElement;
    const url = inp.value.trim();
    if (!url) return;
    try {
      await invoke("add_download", { url, opts: { start_now: true } });
      inp.value = ""; toast("بدأ التحميل"); refresh();
    } catch (err) { toast(String(err), false); }
  });

  document.getElementById("mini-mode-btn")!.addEventListener("click", () => {
    // Mini mode: collapse the window to a floating strip with live speeds.
    document.getElementById("sidebar")!.style.display = "none";
    document.getElementById("topbar")!.style.display = "none";
    currentScreen = "dashboard";
    refresh().then(() => toast("الوضع المصغّر — أعد فتح البرنامج لاستعادة الواجهة الكاملة"));
  });

  await evt().listen("download-progress", (e: any) => {
    const p = e.payload;
    progressLive[p.id] = { downloaded: p.downloaded, total: p.total, speed: p.speed_bps };
    if (["dashboard", "active", "queues", "all"].includes(currentScreen)) {
      // Soft update: only repaint rows (cheap) instead of full screen rebuild.
      refresh();
    }
  });
  await evt().listen("download-state-changed", () => refresh());
  await evt().listen("queue-finished", (e: any) => {
    const q = dashboard?.queues?.find((x: any) => x.id === e.payload);
    toast(`انتهت القائمة${q ? `: ${esc(q.name)}` : ""}`);
    refresh();
  });
  await evt().listen("confirm-shutdown", () => {
    if (confirm("انتهت القائمة. إيقاف تشغيل الكمبيوتر بعد 60 ثانية؟ (للإلغاء لاحقًا: shutdown /a)")) {
      invoke("confirm_shutdown");
    }
  });
  await evt().listen("clipboard-url", (e: any) => {
    const u = String(e.payload);
    const root = document.getElementById("toast-root")!;
    const el = document.createElement("div");
    el.className = "toast";
    el.innerHTML = `<span>📋</span><span>نسخت رابطًا — تحميله؟<br><small style="direction:ltr">${esc(u.slice(0, 80))}</small></span>
      <button class="primary small">تحميل</button><button class="ghost small">تجاهل</button>`;
    const [okBtn, noBtn] = el.querySelectorAll("button");
    okBtn.addEventListener("click", async () => {
      await invoke("add_download", { url: u, opts: { start_now: true } });
      el.remove(); refresh();
    });
    noBtn.addEventListener("click", () => el.remove());
    root.appendChild(el);
    setTimeout(() => el.remove(), 20000);
  });
  await evt().listen("browser-capture", (e: any) => {
    const p = e.payload;
    const root = document.getElementById("toast-root")!;
    const el = document.createElement("div");
    el.className = "toast";
    el.innerHTML = `<span>🌐</span><span>التقطت الإضافة: <b>${esc(p.filename || p.url)}</b></span>
      <button class="primary small">تحميل</button><button class="ghost small">تجاهل</button>`;
    const [okBtn, noBtn] = el.querySelectorAll("button");
    okBtn.addEventListener("click", async () => {
      await invoke("resume_download", { id: p.id }); el.remove(); refresh();
    });
    noBtn.addEventListener("click", async () => {
      await invoke("remove_download", { id: p.id, deleteFile: false }); el.remove(); refresh();
    });
    root.appendChild(el);
    setTimeout(() => el.remove(), 30000);
  });

  await refresh();
  setInterval(refresh, 5000); // dashboard tick (queues, statuses)
}

main();
