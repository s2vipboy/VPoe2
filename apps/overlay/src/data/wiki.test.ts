// @ts-nocheck -- dự án không cài @types/node; file này chỉ chạy bằng `node --test`
import { test } from 'node:test'
import assert from 'node:assert/strict'
import { existsSync, readFileSync } from 'node:fs'

const text = (url) => readFileSync(url, 'utf8')
const viUrl = new URL('./wiki-vi.json', import.meta.url)
const factsUrl = new URL('./facts-vi.json', import.meta.url)
const wikiUrl = new URL('../../public/wiki/wiki.json', import.meta.url)
const vi = JSON.parse(text(viUrl))
const facts = JSON.parse(text(factsUrl))
const noWiki = existsSync(wikiUrl) ? false : 'chưa sinh public/wiki/wiki.json (npm run gen:wiki)'

// mọi chuỗi trong JSON đều có nội dung
function noEmpty(value, path) {
  if (typeof value === 'string') assert.ok(value.trim(), `chuỗi rỗng ở ${path}`)
  else if (value && typeof value === 'object') for (const [k, v] of Object.entries(value)) noEmpty(v, `${path}.${k}`)
}

test('wiki-vi', () => {
  assert.match(vi.checkedAt, /^\d{4}-\d{2}-\d{2}$/)
  noEmpty(vi, 'wiki-vi')
  for (const [name, item] of Object.entries(vi.items)) {
    assert.ok(item.v, `${name} thiếu v`)
    assert.ok(item.v.length <= 260, `${name}: v dài ${item.v.length}`)
  }
})

test('facts-vi', () => {
  assert.ok(Array.isArray(facts) && facts.length > 0)
  noEmpty(facts, 'facts-vi')
  const ids = new Set()
  for (const f of facts) {
    for (const k of ['id', 'q', 'a', 'tags', 'conf', 'src']) assert.ok(f[k]?.length, `${f.id} thiếu ${k}`)
    assert.ok(!ids.has(f.id), `trùng id ${f.id}`)
    ids.add(f.id)
    assert.ok(f.a.length <= 280, `${f.id}: a dài ${f.a.length}`)
    assert.ok(['high', 'medium', 'low'].includes(f.conf), `${f.id} conf sai`)
  }
})

test('khoá wiki-vi có trong wiki.json', { skip: noWiki }, () => {
  const names = new Set(JSON.parse(text(wikiUrl)).items.map((i) => i.n))
  assert.deepEqual(Object.keys(vi.items).filter((n) => !names.has(n)), [])
})

test('wiki.json', { skip: noWiki }, () => {
  const wiki = JSON.parse(text(wikiUrl))
  noEmpty(wiki.items.map(({ t, ...rest }) => rest), 'wiki')
  const ids = wiki.items.map((i) => `${i.k}|${i.n}`)
  assert.equal(new Set(ids).size, ids.length, 'trùng mục cùng loại')
})

test('chữ Việt không vỡ mã', () => {
  for (const url of [viUrl, factsUrl]) assert.doesNotMatch(text(url), /\uFFFD|\u00C3|\u00E1\u00BA/, String(url))
})
