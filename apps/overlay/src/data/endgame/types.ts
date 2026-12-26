// Kiểu dữ liệu cho bảng Endgame. Nội dung nằm ở các file JSON cùng thư mục.
export type Conf = 'high' | 'medium' | 'low'
/** id trong sources.json */
export type SrcIds = string[]

export interface Source {
  title: string
  /** null khi nguồn không phải một trang web: giao diện chỉ hiện tên, không hiện link */
  url: string | null
  date: string | null
  patch: string | null
  kind: 'official' | 'data' | 'guide'
}
export type Sources = Record<string, Source>

export interface Note { text: string; note?: string; src: SrcIds; conf: Conf }

export interface ProgressGroup { id: string; title: string; when: string; steps: Note[] }

export interface Farm {
  id: string
  name: string
  forWho: string
  level: 'beginner' | 'mid' | 'advanced'
  /** 1-5; null khi nguồn không nêu */
  invest: number | null
  reward: number | null
  how: string[]
  tablets: string[]
  waystone: string[]
  /** tên node đúng như atlas.json */
  nodes: string[]
  master: string | null
  biomes: string[]
  drops: string[]
  risks: string[]
  src: SrcIds
  conf: Conf
}

export interface Named { name: string; text: string; src: SrcIds; conf: Conf }
export interface Tablets {
  types: Named[]
  sources: Note[]
  uses: Note[]
  mods: Note[]
  uniques: { name: string; uses: number; src: SrcIds; conf: Conf }[]
}

export interface Waystones {
  rolling: { tiers: string; text: string; src: SrcIds; conf: Conf }[]
  tiers: { tier: string; areaLevel: string; src: SrcIds; conf: Conf }[]
  revives: { mods: number; revives: number; src: SrcIds; conf: Conf }[]
  want: Note[]
  dangerous: { group: string; mods: string[]; src: SrcIds; conf: Conf }[]
  tips: Note[]
}

export interface MapNote { name: string; why: string; src: SrcIds; conf: Conf }
export interface Maps { oneTry: MapNote[]; noLeagueDrops: MapNote[]; good: MapNote[]; weak: MapNote[] }

export interface Move {
  name: string
  tell: string
  do: string
  /** bản game của nguồn; "0.x" thì giao diện gắn nhãn; null khi nguồn không ghi bản */
  patch: '1.0' | '0.5' | '0.2' | null
}
export interface TrialBoss { name: string; moves: Move[]; src: SrcIds; conf: Conf }
export interface Room { name: string; verdict: 'safe' | 'ok' | 'avoid'; why: string; src: SrcIds; conf: Conf }
export interface Trials {
  sekhemas: {
    entry: Note[]
    floors: Note[]
    points: Note[]
    honour: Note[]
    rooms: Room[]
    relics: Note[]
    tips: Note[]
    bosses: TrialBoss[]
  }
  chaos: {
    entry: Note[]
    rounds: Note[]
    points: Note[]
    objectives: Note[]
    wagers: Named[]
    tips: Note[]
    bosses: TrialBoss[]
    trialmaster: TrialBoss & { access: Note[] }
  }
  order: Note[]
}

export interface Rating<R extends string> { r: R; why: string; build?: string; src: SrcIds }
/** khóa là tên đúng như trials.json */
export interface TrialRatings {
  boons: Record<string, Rating<'take' | 'good' | 'ok'>>
  afflictions: Record<string, Rating<'avoid' | 'bad' | 'build' | 'ok'>>
  chaos: Record<string, Rating<'avoid' | 'build' | 'ok'>>
}

export interface Boss {
  id: string
  group: 'arbiter' | 'citadel' | 'halls' | 'league' | 'ritual' | 'temple' | 'conquerors'
  name: string
  area: string
  /** mã vùng trong Client.txt, không kèm `_Quest` (PoE2 Wiki, bảng areas) */
  codes: string[]
  level: number | null
  access: string[]
  attempts: string | null
  atlasPoints: number | null
  ready: string[]
  moves: Move[]
  drops: string[]
  src: SrcIds
  conf: Conf
}

export interface AtlasPlan {
  id: string
  name: string
  goal: string
  steps: { nodes: string[]; why: string }[]
  src: SrcIds
  conf: Conf
}
