// Tooltip của `title`: Windows vẽ chữ rất nhỏ và không theo Cỡ chữ. Bắt chung một chỗ, vẽ lại bằng chữ của app.
import { pageZoom } from "./fitHeight";

const DELAY = 350;

export function installTitleTips(doc: Document = document): void {
  let on: HTMLElement | null = null;
  let text = "";
  let box: HTMLElement | null = null;
  let timer = 0;

  function hide() {
    window.clearTimeout(timer);
    box?.remove();
    box = null;
    // Trả lại `title` cho trình đọc màn hình, trừ khi Vue đã đặt câu mới trong lúc đó.
    if (on && !on.hasAttribute("title")) on.setAttribute("title", text);
    on = null;
  }
  function show() {
    if (!on?.isConnected) return hide();
    box = doc.createElement("div");
    box.className = "tip-box title-tip";
    box.textContent = text;
    doc.body.append(box);
    const z = pageZoom();
    const r = on.getBoundingClientRect();
    const [w, h, vw, vh] = [box.offsetWidth, box.offsetHeight, window.innerWidth / z, window.innerHeight / z];
    const below = r.bottom / z + 6;
    box.style.left = `${Math.max(4, Math.min(r.left / z + r.width / z / 2 - w / 2, vw - w - 4))}px`;
    box.style.top = `${below + h > vh - 4 ? Math.max(4, r.top / z - h - 6) : below}px`;
  }

  doc.addEventListener("mouseover", (e) => {
    const el = (e.target as Element).closest?.<HTMLElement>("[title]");
    if (!el) {
      if (on && !on.contains(e.target as Node)) hide();
      return;
    }
    hide();
    text = el.getAttribute("title") ?? "";
    if (!text.trim()) return;
    on = el;
    el.removeAttribute("title"); // để Windows không vẽ thêm cái của nó
    timer = window.setTimeout(show, DELAY);
  });
  doc.documentElement.addEventListener("mouseleave", hide);
  for (const ev of ["mousedown", "wheel", "keydown", "blur"]) window.addEventListener(ev, hide, { capture: true, passive: true });
}
