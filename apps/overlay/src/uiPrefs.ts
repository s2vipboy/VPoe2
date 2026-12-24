// Tuỳ chọn giao diện lưu localStorage (frontend thuần).
import { ref, watch } from "vue";
import { isEn } from "./i18n";

const KEY = "ui.showViInline";
export const showViInline = ref(!isEn() && localStorage.getItem(KEY) === "1");
if (!isEn()) watch(showViInline, (v) => localStorage.setItem(KEY, v ? "1" : "0"));
