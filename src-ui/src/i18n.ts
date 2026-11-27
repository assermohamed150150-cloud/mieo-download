export const STRINGS: Record<string, Record<string, string>> = {
  ar: {
    dashboard: "الرئيسية", all: "كل التحميلات", active: "قيد التحميل", completed: "المكتملة",
    paused: "المتوقفة", failed: "الفاشلة", queues: "قوائم الانتظار", scheduler: "الجدولة",
    categories: "التصنيفات", browser: "تكامل المتصفح", history: "سجل التحميلات",
    stats: "الإحصائيات", settings: "الإعدادات",
    total_files: "كل الملفات", active_now: "قيد التحميل", done: "مكتملة", waiting: "في الانتظار",
    add_download: "إضافة تحميل", add_batch: "إضافة مجموعة روابط", new_queue: "قائمة جديدة",
    start_all: "بدء كل القوائم", stop_all: "إيقاف كل القوائم", open_folder: "فتح مجلد التنزيلات",
    start: "بدء", pause: "إيقاف مؤقت", resume: "استكمال", cancel: "إلغاء", remove: "حذف من القائمة",
    open_file: "فتح الملف", retry: "إعادة المحاولة",
    filename: "اسم الملف", size: "الحجم", downloaded: "المحمّل", progress: "النسبة",
    speed: "السرعة", eta: "الوقت المتبقي", status: "الحالة", source: "المصدر",
  },
  en: {
    dashboard: "Dashboard", all: "All Downloads", active: "Active", completed: "Completed",
    paused: "Paused", failed: "Failed", queues: "Queues", scheduler: "Scheduler",
    categories: "Categories", browser: "Browser Integration", history: "History",
    stats: "Statistics", settings: "Settings",
    total_files: "All files", active_now: "Active", done: "Completed", waiting: "Queued",
    add_download: "Add download", add_batch: "Add link batch", new_queue: "New queue",
    start_all: "Start all queues", stop_all: "Stop all queues", open_folder: "Open downloads folder",
    start: "Start", pause: "Pause", resume: "Resume", cancel: "Cancel", remove: "Remove",
    open_file: "Open file", retry: "Retry",
    filename: "File name", size: "Size", downloaded: "Downloaded", progress: "Progress",
    speed: "Speed", eta: "ETA", status: "Status", source: "Source",
  },
};
export function t(lang: string, key: string): string {
  return STRINGS[lang]?.[key] ?? STRINGS.ar[key] ?? key;
}
