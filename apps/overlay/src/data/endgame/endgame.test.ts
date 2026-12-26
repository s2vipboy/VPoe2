// @ts-nocheck -- dự án không cài @types/node; file này chỉ chạy bằng `node --test`
import { test } from 'node:test'
import assert from 'node:assert/strict'
import { existsSync, readFileSync } from 'node:fs'

const read = (url) => JSON.parse(readFileSync(url, 'utf8'))
const NAMES = ['sources', 'progress', 'farms', 'tablets', 'waystones', 'maps', 'trials', 'trial-ratings', 'bosses', 'atlas-plans']
const data = Object.fromEntries(NAMES.map((n) => [n, read(new URL(`./${n}.json`, import.meta.url))]))
const atlasUrl = new URL('../../../public/atlas-tree/atlas.json', import.meta.url)
const trialsUrl = new URL('../../../public/atlas/trials.json', import.meta.url)
const CONF = ['high', 'medium', 'low']

function walk(value, path, visit) {
  visit(value, path)
  if (value && typeof value === 'object') {
    for (const [k, v] of Object.entries(value)) walk(v, `${path}.${k}`, visit)
  }
}

// mỗi phần tử phải có đủ các khóa
function has(items, keys, where) {
  assert.ok(Array.isArray(items), `${where} phải là mảng`)
  items.forEach((item, i) => {
    for (const k of keys.split(' ')) assert.ok(item[k] !== undefined, `${where}[${i}] thiếu ${k}`)
    if (keys.includes('conf')) assert.ok(CONF.includes(item.conf), `${where}[${i}] conf sai`)
  })
}

test('cấu trúc', () => {
  const d = data
  has(d.progress, 'id title when steps', 'progress')
  d.progress.forEach((g) => has(g.steps, 'text src conf', g.id))
  has(d.farms, 'id name forWho level invest reward how tablets waystone nodes master biomes drops risks src conf', 'farms')
  for (const f of d.farms) {
    assert.ok(['beginner', 'mid', 'advanced'].includes(f.level), f.id)
    for (const v of [f.invest, f.reward]) assert.ok(v === null || (v >= 1 && v <= 5), f.id)
  }
  has(d.tablets.types, 'name text src conf', 'tablets.types')
  for (const k of ['sources', 'uses', 'mods']) has(d.tablets[k], 'text src conf', `tablets.${k}`)
  has(d.tablets.uniques, 'name uses src conf', 'tablets.uniques')
  has(d.waystones.rolling, 'tiers text src conf', 'rolling')
  has(d.waystones.tiers, 'tier areaLevel src conf', 'tiers')
  has(d.waystones.revives, 'mods revives src conf', 'revives')
  has(d.waystones.dangerous, 'group mods src conf', 'dangerous')
  for (const k of ['want', 'tips']) has(d.waystones[k], 'text src conf', k)
  for (const k of ['oneTry', 'noLeagueDrops', 'good', 'weak']) has(d.maps[k], 'name why src conf', k)
  const { sekhemas: s, chaos: c, order } = d.trials
  for (const k of ['entry', 'floors', 'points', 'honour', 'relics', 'tips']) has(s[k], 'text src conf', `sekhemas.${k}`)
  for (const k of ['entry', 'rounds', 'points', 'objectives', 'tips']) has(c[k], 'text src conf', `chaos.${k}`)
  has(order, 'text src conf', 'order')
  has(c.wagers, 'name text src conf', 'wagers')
  has(s.rooms, 'name verdict why src conf', 'rooms')
  s.rooms.forEach((r) => assert.ok(['safe', 'ok', 'avoid'].includes(r.verdict), r.name))
  for (const b of [...s.bosses, ...c.bosses, c.trialmaster, ...d.bosses]) {
    has([b], 'name moves src conf', b.name)
    has(b.moves, 'name tell do patch', b.name)
  }
  has(c.trialmaster.access, 'text src conf', 'trialmaster.access')
  has(d.bosses, 'id group name area level access attempts atlasPoints ready moves drops src conf', 'bosses')
  has(d['atlas-plans'], 'id name goal steps src conf', 'atlas-plans')
  d['atlas-plans'].forEach((p) => has(p.steps, 'nodes why', p.id))
  const allowed = { boons: ['take', 'good', 'ok'], afflictions: ['avoid', 'bad', 'build', 'ok'], chaos: ['avoid', 'build', 'ok'] }
  for (const [group, values] of Object.entries(allowed)) {
    for (const [name, v] of Object.entries(d['trial-ratings'][group])) {
      assert.ok(values.includes(v.r) && v.why && v.src?.length, name)
    }
  }
})

test('nguồn: src có trong sources, url https hoặc null', () => {
  for (const [id, s] of Object.entries(data.sources)) {
    // chỉ hai nguồn này không phải trang web
    if (s.url === null) assert.ok(['facts', 'effect'].includes(id), id)
    else assert.match(s.url, /^https:\/\//, id)
    assert.ok(s.title && ['official', 'data', 'guide'].includes(s.kind), id)
  }
  walk(data, 'data', (v, path) => {
    if (v && typeof v === 'object' && 'src' in v) {
      assert.ok(Array.isArray(v.src) && v.src.length > 0, `${path} src rỗng`)
      for (const id of v.src) assert.ok(data.sources[id], `${path}: không có nguồn ${id}`)
    }
  })
})

test('chuỗi không rỗng, không quá 160 ký tự', () => {
  walk(data, 'data', (v, path) => {
    if (typeof v !== 'string' || path.endsWith('.url')) return
    assert.ok(v.trim().length > 0, `${path} rỗng`)
    assert.ok(v.length <= 160, `${path} dài ${v.length}`)
  })
})

test('id không trùng', () => {
  for (const n of ['progress', 'farms', 'bosses', 'atlas-plans']) {
    const ids = data[n].map((x) => x.id)
    assert.equal(new Set(ids).size, ids.length, n)
  }
})

test('tên node khớp atlas.json', { skip: !existsSync(atlasUrl) }, () => {
  const names = new Set(Object.values(read(atlasUrl).nodes).map((n) => n.n))
  const used = [
    ...data.farms.flatMap((f) => f.nodes),
    ...data['atlas-plans'].flatMap((p) => p.steps.flatMap((s) => s.nodes)),
  ]
  for (const n of used) assert.ok(names.has(n), `không có node "${n}"`)
})

test('tên boon/affliction/modifier khớp trials.json', { skip: !existsSync(trialsUrl) }, () => {
  const t = read(trialsUrl)
  const set = (list) => new Set(list.map((x) => x.name))
  const r = data['trial-ratings']
  const chaos = set(t.chaos.modifiers)
  for (const [group, names] of [['boons', set(t.sekhemas.boons)], ['afflictions', set(t.sekhemas.afflictions)], ['chaos', chaos]]) {
    for (const n of Object.keys(r[group])) assert.ok(names.has(n), `${group}: không có "${n}"`)
  }
  for (const w of data.trials.chaos.wagers) assert.ok(chaos.has(w.name), `không có "${w.name}"`)
})
