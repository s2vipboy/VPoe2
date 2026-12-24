// Tạo public/wiki/wiki.json cho ô tìm nhanh từ cơ sở dữ liệu của poe2brain (chỉ đọc).
// Nguồn: github.com/lifan-builds/poe2brain (GPL-3.0-only); chữ mô tả © Grinding Gear Games.
// Thư mục poe2brain: POE2BRAIN_DIR, mặc định <home>/tools/poe2brain.
import { mkdirSync, writeFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { join } from 'node:path'
import { DatabaseSync } from 'node:sqlite'
import { fileURLToPath } from 'node:url'

const dir = process.env.POE2BRAIN_DIR || join(homedir(), 'tools', 'poe2brain')
const db = new DatabaseSync(join(dir, 'data', 'poe2.sqlite'), { readOnly: true })
const rows = (sql) => db.prepare(sql).all()

// bỏ markup [a|b] và {…}, chuẩn hoá xuống dòng
const clean = (s) =>
  String(s ?? '')
    .replace(/\r\n?/g, '\n')
    .replace(/>\{[^{}]*\}\n?/g, '')
    .replace(/\[(?:[^\][|]*\|)?([^\][]*)\]/g, '$1')
    .replace(/[{}]/g, '')
    .replace(/[ \t]+\n/g, '\n')
    .replace(/\n{3,}/g, '\n\n')
    .trim()
const junk = (s) => !s || /^test$/i.test(s) || /\bDNT\b/.test(s)
const json = (s, empty) => (s ? JSON.parse(s) : empty)

// gộp mục cùng loại cùng tên: nối nhãn phụ, mô tả và chi tiết khác nhau
const items = new Map()
function add(k, n, t, d, x, off) {
  n = clean(n)
  if (junk(n) || (!d && !x?.length)) return
  const key = `${k}|${n}`
  const old = items.get(key)
  if (!old) {
    items.set(key, { k, n, t: t || '', ...(d && { d }), ...(x?.length && { x }), ...(off && { off: 1 }) })
    return
  }
  if (t && !old.t.split(', ').includes(t)) old.t = old.t ? `${old.t}, ${t}` : t
  if (d && !old.d?.includes(d)) old.d = old.d ? `${old.d}\n${d}` : d
  if (x?.length) old.x = [...new Set([...(old.x ?? []), ...x])]
  if (!off) delete old.off
}

for (const r of rows('select name, category, description, is_active_drop_in_patch a from crafting_levers order by category, name')) {
  const k = r.category === 'omen' ? 'omen' : r.category.endsWith('essence') ? 'essence' : 'currency'
  const d = clean(r.description)
  add(k, r.name, r.category, d, null, !r.a || /no longer usable/i.test(d))
}

// "Vị trí đồ: dòng; dòng"
const slotLines = (s) =>
  Object.entries(json(s, {})).map(([slot, lines]) => `${slot}: ${[lines].flat().map(clean).join('; ')}`)
for (const r of rows('select name, augment_type, slot_effects_json s, bonded_effects_json b from augments where is_live_poe2 = 1 order by augment_type, required_level, name')) {
  add('rune', r.name, r.augment_type, slotLines(r.s).join('\n'), slotLines(r.b).map((l) => `Bonded ${l}`))
}

for (const r of rows('select name, base_type, slot_category, implicits_json i, explicits_json e, drop_source s from uniques where is_live_poe2 = 1 order by name')) {
  const x = [...json(r.i, []), ...json(r.e, [])].map(clean).filter(Boolean)
  const gone = r.s === 'No longer obtainable'
  if (r.s && !gone) x.push(`Nơi rơi: ${clean(r.s)}`)
  add('unique', r.name, r.base_type, '', x, gone)
}

for (const r of rows('select term, definition_clean d, category from keywords order by term, id')) {
  const d = clean(r.d)
  if (junk(d) || /^DNT/.test(d) || d === r.term) continue
  add('keyword', r.term, r.category, d)
}

const out = fileURLToPath(new URL('../public/wiki/', import.meta.url))
mkdirSync(out, { recursive: true })
// 1.0.1 đổi tên ba Forgemark; cơ sở dữ liệu của poe2brain còn tên 1.0.0.
const RENAMED = { 'Crimson Copper': 'Sanguar Resin', 'Crimson Leather': 'Sanguar Thread', 'Crimson Silver': 'Sanguar Oil' }
const list = [...items.values()].map((i) => (RENAMED[i.n] ? { ...i, n: RENAMED[i.n] } : i))
const text = JSON.stringify({
  source: 'poe2brain (GPL-3.0-only, github.com/lifan-builds/poe2brain); chữ mô tả © Grinding Gear Games',
  license: 'GPL-3.0-only',
  patch: '1.0.0',
  items: list,
})
writeFileSync(join(out, 'wiki.json'), text)
const count = {}
for (const i of list) count[i.k] = (count[i.k] ?? 0) + 1
console.log(count, `${list.length} mục, ${(Buffer.byteLength(text) / 1024).toFixed(0)} KB`)
