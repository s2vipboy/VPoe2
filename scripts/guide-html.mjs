// Tạo trang hướng dẫn HTML hai ngôn ngữ từ chính các file Markdown: `node scripts/guide-html.mjs` → docs/index.html.
// Sửa hướng dẫn thì sửa docs/guide*.md, docs/ai-build*.md rồi chạy lại; đừng sửa index.html bằng tay.
import { copyFileSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const docs = join(dirname(fileURLToPath(import.meta.url)), "..", "docs");
const REPO = "https://github.com/s2vipboy/VPoe2";

const esc = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
/** Neo giống GitHub, để link trong Markdown dùng được ở cả hai nơi. */
const slug = (h) => h.replace(/[`*]/g, "").trim().toLowerCase().replace(/[^\p{L}\p{M}\p{N} _-]/gu, "").replace(/ /g, "-");

function link(url, pre) {
  if (url.startsWith("#")) return `#${pre}-${url.slice(1)}`;
  const m = /^(guide|ai-build)(?:\.vi)?\.md(?:#(.+))?$/.exec(url);
  if (m) return `#${pre.split("-")[0]}-${m[1] === "guide" ? "g" : "a"}${m[2] ? `-${m[2]}` : ""}`;
  if (/issues$/.test(url)) return `${REPO}/issues`;
  if (url.startsWith("../")) return `${REPO}/blob/main/${url.slice(3)}`;
  return url;
}
function inline(s, pre) {
  const code = [];
  s = s.replace(/`([^`]+)`/g, (_, c) => `\u0000${code.push(c) - 1}\u0000`);
  s = esc(s)
    .replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (_, t, u) => `<a href="${link(u, pre)}"${u.startsWith("http") ? ' rel="noopener"' : ""}>${t}</a>`)
    .replace(/\*\*(.+?)\*\*/g, "<b>$1</b>").replace(/\*(.+?)\*/g, "<i>$1</i>");
  // Tổ hợp phím hiện như phím bấm, còn lại là mã.
  return s.replace(/\u0000(\d+)\u0000/g, (_, i) => (/^((Ctrl|Alt|Shift)\+)+\S+$|^Esc$/.test(code[i]) ? `<kbd>${esc(code[i])}</kbd>` : `<code>${esc(code[i])}</code>`));
}

/** Phần Markdown mà các file hướng dẫn dùng: tiêu đề, đoạn, danh sách, bảng, mã, ảnh. Trả {html, toc}. */
function md(text, pre) {
  const L = text.replace(/\r\n/g, "\n").split("\n"), out = [], toc = [];
  const cells = (l) => l.trim().replace(/^\||\|$/g, "").split("|").map((c) => c.trim());
  let i = 0;
  const list = (indent) => {
    const re = /^(\s*)(?:(\d+)\.|-) (.*)$/, tag = re.exec(L[i])[2] ? "ol" : "ul", items = [];
    while (i < L.length) {
      const m = re.exec(L[i]);
      if (m && m[1].length === indent) { items.push(inline(m[3], pre)); i++; }
      else if (items.length && /^\s*```/.test(L[i])) items[items.length - 1] += fence();
      else break;
    }
    return `<${tag}>${items.map((x) => `<li>${x}</li>`).join("")}</${tag}>`;
  };
  const fence = () => { const b = []; i++; while (!/^\s*```/.test(L[i])) b.push(L[i++].trim()); i++; return `<pre>${esc(b.join("\n"))}</pre>`; };
  while (i < L.length) {
    const l = L[i], h = /^(#{1,3}) (.+)$/.exec(l);
    if (!l.trim()) i++;
    else if (h) {
      const id = `${pre}-${slug(h[2])}`;
      if (h[1].length === 2) toc.push([id, inline(h[2].replace(/ \(`.*\)$/, ""), pre)]);
      if (h[1].length > 1) out.push(`<h${h[1].length} id="${id}">${inline(h[2], pre)}</h${h[1].length}>`);
      i++;
    } else if (/^\*\*(Mục lục|Contents):\*\*/.test(l) || /^\[(English|Tiếng Việt)\]|^\*\*(English|Tiếng Việt)\*\*/.test(l)) i++; // trang có mục lục và nút đổi ngôn ngữ riêng
    else if (/^<img /.test(l)) { const [, src, alt] = /src="([^"]+)".*alt="([^"]*)"/.exec(l); out.push(`<figure><a href="${src}"><img src="${src}" alt="${alt}" loading="lazy"></a><figcaption>${alt}</figcaption></figure>`); i++; }
    else if (/^\s*```/.test(l)) out.push(fence());
    else if (l.startsWith("|")) {
      const head = cells(l); i += 2; const rows = [];
      while (L[i]?.startsWith("|")) rows.push(cells(L[i++]));
      const th = head.some(Boolean) ? `<thead><tr>${head.map((c) => `<th>${inline(c, pre)}</th>`).join("")}</tr></thead>` : "";
      out.push(`<div class="tw"><table>${th}<tbody>${rows.map((r) => `<tr>${r.map((c) => `<td>${inline(c, pre)}</td>`).join("")}</tr>`).join("")}</tbody></table></div>`);
    } else if (/^(\d+\.|-) /.test(l)) out.push(list(0));
    else { const b = []; while (L[i]?.trim() && !/^(#|\||<img|- |\d+\. |```)/.test(L[i])) b.push(L[i++]); out.push(`<p>${inline(b.join(" "), pre)}</p>`); }
  }
  return { html: out.join("\n"), toc };
}

const T = {
  vi: {
    title: "Hướng dẫn VPoe2", tag: "Overlay cho Path of Exile 2 biết build của bạn", dl: "Tải VPoe2", src: "Mã nguồn", g: "Dùng app", a: "Nhờ AI dựng build", other: "English", to: "en", lang: "Ngôn ngữ",
    lead: "Soi một món là biết giá và nó giúp gì cho build. Trade bằng vài lần bấm. Nhờ AI chỉnh build ngay trên máy bạn, đo bằng số thật.",
    keys: [["Alt+E", "Soi món đồ"], ["Alt+M", "Chợ"], ["Alt+T", "Trade"], ["Alt+F", "Tìm nhanh"], ["Alt+1", "Nhiệm vụ"], ["Alt+2", "Skill & Passive"], ["Alt+3", "Endgame"], ["Alt+4", "Atlas"]],
    foot: "Dự án của người chơi, miễn phí, không thuộc và không được Grinding Gear Games xác nhận. Tên, hình ảnh và dữ liệu Path of Exile 2 thuộc về Grinding Gear Games.",
  },
  en: {
    title: "VPoe2 guide", tag: "A Path of Exile 2 overlay that knows your build", dl: "Download VPoe2", src: "Source code", g: "Using the app", a: "Build with an AI", other: "Tiếng Việt", to: "vi", lang: "Language",
    lead: "Check an item and see what it sells for and what it does for your build. Trade in a few clicks. Let an AI tune your build on your own PC, measured with real numbers.",
    keys: [["Alt+E", "Check an item"], ["Alt+M", "Market"], ["Alt+T", "Trade"], ["Alt+F", "Quick search"], ["Alt+1", "Quests"], ["Alt+2", "Skill & Passive"], ["Alt+3", "Endgame"], ["Alt+4", "Atlas"]],
    foot: "A free fan project, not affiliated with or endorsed by Grinding Gear Games. Path of Exile 2 names, art and data belong to Grinding Gear Games.",
  },
};

const page = (l) => {
  const t = T[l], f = (n) => readFileSync(join(docs, `${n}${l === "vi" ? ".vi" : ""}.md`), "utf8");
  const g = md(f("guide"), `${l}-g`), a = md(f("ai-build"), `${l}-a`);
  const nav = (id, name, toc) => `<a class="top" href="#${id}">${name}</a>${toc.map(([i, h]) => `<a href="#${i}">${h}</a>`).join("")}`;
  return `<div class="page" id="${l}" lang="${l}" data-title="${t.title}">
<header><div class="brand"><img src="images/logo.png" alt="" width="44" height="44"><div><b>VPoe2</b><span>${t.tag}</span></div></div>
<div class="act"><a class="btn main" href="${REPO}/releases/latest">${t.dl}</a><a class="btn" href="${REPO}">${t.src}</a><button class="btn" type="button" data-to="${t.to}" lang="${t.to}">${t.other}</button></div></header>
<section class="hero"><h1>${t.title}</h1><p>${t.lead}</p><div class="keys">${t.keys.map(([k, n]) => `<span><kbd>${k}</kbd>${esc(n)}</span>`).join("")}</div></section>
<div class="cols"><nav aria-label="${t.title}">${nav(`${l}-g`, t.g, g.toc)}${nav(`${l}-a`, t.a, a.toc)}</nav>
<main><article id="${l}-g"><h1>${t.g}</h1>${g.html}</article><article id="${l}-a"><h1>${t.a}</h1>${a.html}</article></main></div>
<footer>${t.foot}</footer></div>`;
};

const css = `:root{--bg:#141312;--raise:#1d1b19;--line:#34312c;--gold:#e0a63d;--text:#e8e6e1;--dim:#a8a399;--link:#e8b45a}
*{box-sizing:border-box}html{scroll-behavior:smooth;scroll-padding-top:16px}body{margin:0;background:var(--bg);color:var(--text);font:17px/1.65 "Segoe UI Variable Text","Segoe UI",system-ui,sans-serif}
.page{display:none;max-width:1180px;margin:0 auto;padding:0 20px}.page.on{display:block}
header{display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:12px;padding:18px 0;border-bottom:1px solid var(--line)}
.brand{display:flex;align-items:center;gap:12px}.brand b{font-size:20px;display:block;line-height:1.2}.brand span{color:var(--dim);font-size:15px}
.act{display:flex;flex-wrap:wrap;gap:8px}.btn{font:inherit;font-size:16px;color:var(--text);background:var(--raise);border:1px solid var(--line);border-radius:6px;padding:7px 14px;cursor:pointer;text-decoration:none}
.btn:hover{border-color:var(--gold)}.btn.main{background:var(--gold);border-color:var(--gold);color:#1a1408;font-weight:600}
.hero{padding:40px 0 28px}.hero h1{font-size:clamp(30px,5vw,44px);line-height:1.15;margin:0 0 12px}.hero p{max-width:46em;margin:0;color:var(--dim);font-size:19px}
.keys{display:flex;flex-wrap:wrap;gap:10px 22px;margin-top:22px}.keys span{display:inline-flex;align-items:center;gap:8px}
kbd{font:600 14px/1 "Cascadia Mono",Consolas,monospace;color:var(--gold);background:#0d0c0b;border:1px solid var(--line);border-bottom-width:3px;border-radius:5px;padding:5px 7px;white-space:nowrap}
.cols{display:grid;grid-template-columns:250px minmax(0,1fr);gap:44px;align-items:start}
nav{position:sticky;top:0;max-height:100vh;overflow:auto;padding:16px 0;font-size:15.5px}nav a{display:block;color:var(--dim);text-decoration:none;padding:4px 10px;border-radius:5px}
nav a:hover,nav a.here{color:var(--text);background:var(--raise)}nav a.top{color:var(--gold);font-weight:600;margin-top:12px}
main{min-width:0}article+article{margin-top:56px;padding-top:28px;border-top:1px solid var(--line)}article h1{font-size:30px;margin:12px 0;color:var(--gold)}
h2{font-size:25px;line-height:1.25;margin:44px 0 12px}h3{font-size:20px;margin:28px 0 8px}p,ul,ol{margin:0 0 14px;max-width:46em}li{margin:5px 0}a{color:var(--link)}main b{color:#fff}
code{font:15px "Cascadia Mono",Consolas,monospace;background:var(--raise);border-radius:4px;padding:2px 5px;overflow-wrap:anywhere}
pre{font:15px/1.5 "Cascadia Mono",Consolas,monospace;background:#0d0c0b;border:1px solid var(--line);border-radius:6px;padding:12px 14px;margin:8px 0;white-space:pre-wrap;overflow-wrap:anywhere}
.tw{overflow-x:auto;margin:0 0 18px}table{border-collapse:collapse;width:100%}td,th{text-align:left;vertical-align:top;border-bottom:1px solid var(--line);padding:9px 14px 9px 0}th{color:var(--dim);font-weight:600}
figure{margin:0 0 20px}figure img{display:block;max-width:min(100%,560px);max-height:640px;width:auto;height:auto;border:1px solid var(--line);border-radius:8px}figcaption{color:var(--dim);font-size:15px;margin-top:6px}
footer{color:var(--dim);font-size:15px;border-top:1px solid var(--line);margin-top:56px;padding:18px 0 40px}
:focus-visible{outline:2px solid var(--gold);outline-offset:2px}
@media(max-width:860px){.cols{display:block}nav{position:static;max-height:none;border-bottom:1px solid var(--line);margin-bottom:12px;columns:2;column-gap:16px}nav a{break-inside:avoid}body{font-size:16.5px}}
@media(max-width:480px){nav{columns:1}}
@media(prefers-reduced-motion:reduce){html{scroll-behavior:auto}}
@media print{header .act,nav{display:none}.cols{display:block}body{background:#fff;color:#000}main b,article h1{color:#000}}`;

const js = `(function(){var P={vi:document.getElementById("vi"),en:document.getElementById("en")};
function show(l){for(var k in P)P[k].classList.toggle("on",k===l);document.documentElement.lang=l;document.title=P[l].dataset.title;try{localStorage.setItem("lang",l)}catch(e){}}
function fromHash(){var h=decodeURIComponent(location.hash.slice(1)),l=h.slice(0,2);if(!P[l])return false;show(l);var e=document.getElementById(h);if(e&&h!==l)e.scrollIntoView({behavior:"instant"});return true}
if(!fromHash()){var s;try{s=localStorage.getItem("lang")}catch(e){}show(P[s]?s:/^vi/i.test(navigator.language)?"vi":"en")}
addEventListener("hashchange",fromHash);
document.querySelectorAll("[data-to]").forEach(function(b){b.onclick=function(){var l=b.dataset.to;show(l);history.replaceState(null,"","#"+l);scrollTo(0,0)}});
if("IntersectionObserver" in window){var io=new IntersectionObserver(function(es){es.forEach(function(e){if(!e.isIntersecting)return;var n=e.target.closest(".page").querySelector("nav");n.querySelectorAll(".here").forEach(function(a){a.classList.remove("here")});n.querySelectorAll("a").forEach(function(a){if(a.getAttribute("href")==="#"+e.target.id)a.classList.add("here")})})},{rootMargin:"0px 0px -75% 0px"});document.querySelectorAll("main h2").forEach(function(h){io.observe(h)})}})();`;

copyFileSync(join(docs, "../apps/overlay/src-tauri/icons/128x128.png"), join(docs, "images/logo.png"));
writeFileSync(join(docs, "index.html"), `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>VPoe2 guide</title>
<meta name="description" content="${T.en.lead}">
<meta property="og:title" content="VPoe2: ${T.en.tag}"><meta property="og:description" content="${T.en.lead}"><meta property="og:type" content="website"><meta property="og:image" content="https://s2vipboy.github.io/VPoe2/images/price-en.webp">
<link rel="icon" href="images/logo.png">
<style>${css}</style>
<noscript><style>.page{display:block}</style></noscript>
</head>
<body>
${page("vi")}
${page("en")}
<script>${js}</script>
</body>
</html>
`);
