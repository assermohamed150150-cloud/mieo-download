const keys = { enabled: true, intercept: true,
  fileTypes: "zip,rar,7z,exe,msi,pdf,mp4,mkv,mp3,doc,docx,iso", excludedSites: "" };
chrome.storage.sync.get(keys, (s) => {
  document.getElementById("enabled").checked = s.enabled;
  document.getElementById("intercept").checked = s.intercept;
  document.getElementById("fileTypes").value = s.fileTypes;
  document.getElementById("excludedSites").value = s.excludedSites;
});
document.getElementById("save").addEventListener("click", () => {
  chrome.storage.sync.set({
    enabled: document.getElementById("enabled").checked,
    intercept: document.getElementById("intercept").checked,
    fileTypes: document.getElementById("fileTypes").value,
    excludedSites: document.getElementById("excludedSites").value,
  }, () => {
    document.getElementById("saved").textContent = "تم الحفظ ✓";
    setTimeout(() => document.getElementById("saved").textContent = "", 2500);
  });
});
