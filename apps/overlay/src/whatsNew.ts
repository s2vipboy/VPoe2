// Bảng "Có gì mới": nhớ bản đã xem trong localStorage. Đổi NEWS_VERSION và các dòng trong ui/WhatsNew.vue mỗi khi ra bản có tính năng.
export const NEWS_VERSION = "1.4.0";
const KEY = "whatsNew.seen";

export const newsSeen = (): boolean => localStorage.getItem(KEY) === NEWS_VERSION;
export const markNews = (): void => localStorage.setItem(KEY, NEWS_VERSION);
