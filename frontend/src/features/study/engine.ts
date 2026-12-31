// Motore offline (specchio TypeScript del Memory/Session Engine Rust).
// Usato solo quando il dispositivo è offline o la sessione è locale: le operazioni
// vengono poi inviate al backend tramite la coda di sincronizzazione idempotente,
// che ricalcola e applica autorevolmente le revisioni.

import type {
  Bootstrap,
  Card,
  CardProgress,
  KanaDiagnosis,
  QueueItem,
  ReviewOutcome,
  UserSettings,
  WritingResult,
} from '../../types';

export const DAY_MS = 86_400_000;

export const AGAIN = 1;
export const HARD = 2;
export const GOOD = 3;
export const EASY = 4;

export type CardState = 'new' | 'learning' | 'review' | 'relearning';

export interface MemState {
  state: CardState;
  stability: number;
  difficulty: number;
  reps: number;
  lapses: number;
  last_review_at: number | null;
  scheduled_days: number;
}

export const emptyMem = (): MemState => ({
  state: 'new',
  stability: 0,
  difficulty: 0,
  reps: 0,
  lapses: 0,
  last_review_at: null,
  scheduled_days: 0,
});

// Parametri FSRS-4.5 (identici al backend Rust).
export const FSRS_W = [
  0.4872, 1.4003, 3.7145, 13.8206, 5.1618, 1.2298, 0.8975, 0.031, 1.6474, 0.1367, 1.0461, 2.1072,
  0.0793, 0.3246, 1.587, 0.2272, 2.8755,
];
const DECAY = -0.5;
const DESIRED_RETENTION = 0.9;
const FACTOR = Math.pow(DESIRED_RETENTION, 1 / DECAY) - 1;
const MAX_INTERVAL = 36500;
const LEARNING_STEPS = [1, 10];
const RELEARNING_STEP = 10;

const clamp = (v: number, min: number, max: number) => Math.min(max, Math.max(min, v));

export const initStability = (g: number) => Math.max(0.1, FSRS_W[clamp(g, 1, 4) - 1]);
export const initDifficulty = (g: number) => clamp(FSRS_W[4] - Math.exp(FSRS_W[5] * (clamp(g, 1, 4) - 1)) + 1, 1, 10);
export const retrievability = (elapsedDays: number, stability: number) => {
  if (stability <= 0) return 0;
  return clamp(Math.pow(1 + (FACTOR * Math.max(elapsedDays, 0)) / stability, DECAY), 0, 1);
};
export const intervalForStability = (stability: number) => {
  if (stability <= 0) return 1;
  return clamp((stability / FACTOR) * (Math.pow(DESIRED_RETENTION, 1 / DECAY) - 1), 1, MAX_INTERVAL);
};
export const nextDifficulty = (difficulty: number, rating: number) => {
  const d = clamp(difficulty, 1, 10);
  const delta = -FSRS_W[6] * (clamp(rating, 1, 4) - 3);
  return clamp(FSRS_W[7] * initDifficulty(EASY) + (1 - FSRS_W[7]) * (d + delta), 1, 10);
};
export const nextStabilityReview = (difficulty: number, stability: number, r: number, rating: number) => {
  const hardPenalty = rating === HARD ? FSRS_W[15] : 1;
  const easyBonus = rating === EASY ? FSRS_W[16] : 1;
  const growth =
    Math.exp(FSRS_W[8]) *
    (11 - clamp(difficulty, 1, 10)) *
    Math.pow(clamp(stability, 0.1, MAX_INTERVAL), -FSRS_W[9]) *
    (Math.exp(FSRS_W[10] * (1 - clamp(r, 0, 1))) - 1) *
    hardPenalty *
    easyBonus;
  return clamp(stability * (1 + growth), 0.1, MAX_INTERVAL);
};
export const nextStabilityFail = (difficulty: number, stability: number, r: number) => {
  const s =
    FSRS_W[11] *
    Math.pow(clamp(difficulty, 1, 10), -FSRS_W[12]) *
    (Math.pow(Math.max(stability, 0.1) + 1, FSRS_W[13]) - 1) *
    Math.exp(FSRS_W[14] * (1 - clamp(r, 0, 1)));
  return Math.min(clamp(s, 0.1, MAX_INTERVAL), Math.max(stability, 0.1));
};

export interface LocalSchedule {
  state: CardState;
  state_before: CardState;
  due_at: number;
  stability: number;
  difficulty: number;
  scheduled_days: number;
  reps: number;
  lapses: number;
  interval_days: number;
  retrievability: number | null;
}

export function scheduleLocal(mem: MemState, ratingInput: number, now: number): LocalSchedule {
  const rating = clamp(ratingInput, 1, 4);
  const stateBefore = mem.state;
  const elapsed = mem.last_review_at != null ? Math.max(0, (now - mem.last_review_at) / DAY_MS) : 0;
  const r =
    mem.stability > 0 && mem.last_review_at != null ? retrievability(elapsed, mem.stability) : null;
  let reps = mem.reps + 1;
  let lapses = mem.lapses;

  const base = {
    state_before: stateBefore,
    reps,
    lapses,
    retrievability: r,
  };

  const minutes = (m: number) => now + Math.round(m * 60000);

  switch (stateBefore) {
    case 'new': {
      const stability = initStability(rating);
      const difficulty = initDifficulty(rating);
      if (rating === AGAIN) {
        return { ...base, state: 'learning', due_at: minutes(LEARNING_STEPS[0]), stability, difficulty, scheduled_days: LEARNING_STEPS[0] / 1440, interval_days: LEARNING_STEPS[0] / 1440 };
      }
      if (rating === HARD) {
        const step = Math.max(5, LEARNING_STEPS[1]);
        return { ...base, state: 'learning', due_at: minutes(step), stability, difficulty, scheduled_days: step / 1440, interval_days: step / 1440 };
      }
      const interval = intervalForStability(stability);
      return { ...base, state: 'review', due_at: now + Math.round(interval * DAY_MS), stability, difficulty, scheduled_days: interval, interval_days: interval };
    }
    case 'learning': {
      let stability = Math.max(mem.stability, initStability(AGAIN));
      const difficulty = mem.difficulty > 0 ? nextDifficulty(mem.difficulty, rating) : initDifficulty(rating);
      if (rating === AGAIN) {
        stability = Math.max(initStability(AGAIN), stability * 0.5);
        const step = LEARNING_STEPS[0];
        return { ...base, state: 'learning', due_at: minutes(step), stability, difficulty, scheduled_days: step / 1440, interval_days: step / 1440 };
      }
      if (rating === HARD) {
        stability = Math.min(stability * 1.1, MAX_INTERVAL);
        const step = Math.max(5, LEARNING_STEPS[1]);
        return { ...base, state: 'learning', due_at: minutes(step), stability, difficulty, scheduled_days: step / 1440, interval_days: step / 1440 };
      }
      const b = mem.reps <= 1 ? initStability(rating) : stability * (rating === EASY ? 2.0 : 1.4);
      stability = clamp(Math.max(stability, b), 0.1, MAX_INTERVAL);
      const interval = intervalForStability(stability);
      return { ...base, state: 'review', due_at: now + Math.round(interval * DAY_MS), stability, difficulty, scheduled_days: interval, interval_days: interval };
    }
    case 'review': {
      const difficulty = nextDifficulty(mem.difficulty, rating);
      const rv = r ?? retrievability(elapsed, mem.stability);
      if (rating === AGAIN) {
        const stability = nextStabilityFail(mem.difficulty, mem.stability, rv);
        lapses += 1;
        return { ...base, lapses, state: 'relearning', due_at: minutes(RELEARNING_STEP), stability, difficulty, scheduled_days: RELEARNING_STEP / 1440, interval_days: RELEARNING_STEP / 1440 };
      }
      const stability = nextStabilityReview(mem.difficulty, mem.stability, rv, rating);
      const interval = intervalForStability(stability);
      return { ...base, state: 'review', due_at: now + Math.round(interval * DAY_MS), stability, difficulty, scheduled_days: interval, interval_days: interval };
    }
    case 'relearning':
    default: {
      const difficulty = nextDifficulty(mem.difficulty, rating);
      const rv = r ?? 0;
      if (rating === AGAIN) {
        const stability = Math.max(mem.stability, initStability(AGAIN));
        return { ...base, state: 'relearning', due_at: minutes(RELEARNING_STEP), stability, difficulty, scheduled_days: RELEARNING_STEP / 1440, interval_days: RELEARNING_STEP / 1440 };
      }
      const b = Math.max(mem.stability, initStability(AGAIN));
      const stability = b > 0.2 ? nextStabilityReview(mem.difficulty, b, Math.max(rv, 0.5), rating) : initStability(rating);
      const interval = intervalForStability(stability);
      return { ...base, state: 'review', due_at: now + Math.round(interval * DAY_MS), stability, difficulty, scheduled_days: interval, interval_days: interval };
    }
  }
}

export const displayStage = (state: CardState, stability: number): string => {
  if (state === 'review') return stability >= 21 ? 'mature' : 'consolidating';
  return state;
};

// ---------------------------------------------------------------------------
// Romaji → kana (versione offline ridotta, usata per la verifica scrittura offline)
// ---------------------------------------------------------------------------

const HIRA_BASE: [string, string][] = [
  ['あ', 'a'], ['い', 'i'], ['う', 'u'], ['え', 'e'], ['お', 'o'],
  ['か', 'ka'], ['き', 'ki'], ['く', 'ku'], ['け', 'ke'], ['こ', 'ko'],
  ['さ', 'sa'], ['し', 'shi'], ['す', 'su'], ['せ', 'se'], ['そ', 'so'],
  ['た', 'ta'], ['ち', 'chi'], ['つ', 'tsu'], ['て', 'te'], ['と', 'to'],
  ['な', 'na'], ['に', 'ni'], ['ぬ', 'nu'], ['ね', 'ne'], ['の', 'no'],
  ['は', 'ha'], ['ひ', 'hi'], ['ふ', 'fu'], ['へ', 'he'], ['ほ', 'ho'],
  ['ま', 'ma'], ['み', 'mi'], ['む', 'mu'], ['め', 'me'], ['も', 'mo'],
  ['や', 'ya'], ['ゆ', 'yu'], ['よ', 'yo'],
  ['ら', 'ra'], ['り', 'ri'], ['る', 'ru'], ['れ', 're'], ['ろ', 'ro'],
  ['わ', 'wa'], ['を', 'wo'], ['ん', 'n'],
  ['が', 'ga'], ['ぎ', 'gi'], ['ぐ', 'gu'], ['げ', 'ge'], ['ご', 'go'],
  ['ざ', 'za'], ['じ', 'ji'], ['ず', 'zu'], ['ぜ', 'ze'], ['ぞ', 'zo'],
  ['だ', 'da'], ['ぢ', 'ji'], ['づ', 'zu'], ['で', 'de'], ['ど', 'do'],
  ['ば', 'ba'], ['び', 'bi'], ['ぶ', 'bu'], ['べ', 'be'], ['ぼ', 'bo'],
  ['ぱ', 'pa'], ['ぴ', 'pi'], ['ぷ', 'pu'], ['ぺ', 'pe'], ['ぽ', 'po'],
  ['きゃ', 'kya'], ['きゅ', 'kyu'], ['きょ', 'kyo'],
  ['しゃ', 'sha'], ['しゅ', 'shu'], ['しょ', 'sho'],
  ['ちゃ', 'cha'], ['ちゅ', 'chu'], ['ちょ', 'cho'],
  ['にゃ', 'nya'], ['にゅ', 'nyu'], ['にょ', 'nyo'],
  ['ひゃ', 'hya'], ['ひゅ', 'hyu'], ['ひょ', 'hyo'],
  ['みゃ', 'mya'], ['みゅ', 'myu'], ['みょ', 'myo'],
  ['りゃ', 'rya'], ['りゅ', 'ryu'], ['りょ', 'ryo'],
  ['ぎゃ', 'gya'], ['ぎゅ', 'gyu'], ['ぎょ', 'gyo'],
  ['じゃ', 'ja'], ['じゅ', 'ju'], ['じょ', 'jo'],
  ['びゃ', 'bya'], ['びゅ', 'byu'], ['びょ', 'byo'],
  ['ぴゃ', 'pya'], ['ぴゅ', 'pyu'], ['ぴょ', 'pyo'],
];

const KATA_BASE: [string, string][] = [
  ['ア', 'a'], ['イ', 'i'], ['ウ', 'u'], ['エ', 'e'], ['オ', 'o'],
  ['カ', 'ka'], ['キ', 'ki'], ['ク', 'ku'], ['ケ', 'ke'], ['コ', 'ko'],
  ['サ', 'sa'], ['シ', 'shi'], ['ス', 'su'], ['セ', 'se'], ['ソ', 'so'],
  ['タ', 'ta'], ['チ', 'chi'], ['ツ', 'tsu'], ['テ', 'te'], ['ト', 'to'],
  ['ナ', 'na'], ['ニ', 'ni'], ['ヌ', 'nu'], ['ネ', 'ne'], ['ノ', 'no'],
  ['ハ', 'ha'], ['ヒ', 'hi'], ['フ', 'fu'], ['ヘ', 'he'], ['ホ', 'ho'],
  ['マ', 'ma'], ['ミ', 'mi'], ['ム', 'mu'], ['メ', 'me'], ['モ', 'mo'],
  ['ヤ', 'ya'], ['ユ', 'yu'], ['ヨ', 'yo'],
  ['ラ', 'ra'], ['リ', 'ri'], ['ル', 'ru'], ['レ', 're'], ['ロ', 'ro'],
  ['ワ', 'wa'], ['ヲ', 'wo'], ['ン', 'n'],
  ['ガ', 'ga'], ['ギ', 'gi'], ['グ', 'gu'], ['ゲ', 'ge'], ['ゴ', 'go'],
  ['ザ', 'za'], ['ジ', 'ji'], ['ズ', 'zu'], ['ゼ', 'ze'], ['ゾ', 'zo'],
  ['ダ', 'da'], ['ヂ', 'ji'], ['ヅ', 'zu'], ['デ', 'de'], ['ド', 'do'],
  ['バ', 'ba'], ['ビ', 'bi'], ['ブ', 'bu'], ['ベ', 'be'], ['ボ', 'bo'],
  ['パ', 'pa'], ['ピ', 'pi'], ['プ', 'pu'], ['ペ', 'pe'], ['ポ', 'po'],
  ['キャ', 'kya'], ['キュ', 'kyu'], ['キョ', 'kyo'],
  ['シャ', 'sha'], ['シュ', 'shu'], ['ショ', 'sho'],
  ['チャ', 'cha'], ['チュ', 'chu'], ['チョ', 'cho'],
  ['ニャ', 'nya'], ['ニュ', 'nyu'], ['ニョ', 'nyo'],
  ['ヒャ', 'hya'], ['ヒュ', 'hyu'], ['ヒョ', 'hyo'],
  ['ミャ', 'mya'], ['ミュ', 'myu'], ['ミョ', 'myo'],
  ['リャ', 'rya'], ['リュ', 'ryu'], ['リョ', 'ryo'],
  ['ギャ', 'gya'], ['ギュ', 'gyu'], ['ギョ', 'gyo'],
  ['ジャ', 'ja'], ['ジュ', 'ju'], ['ジョ', 'jo'],
  ['ビャ', 'bya'], ['ビュ', 'byu'], ['ビョ', 'byo'],
  ['ピャ', 'pya'], ['ピュ', 'pyu'], ['ピョ', 'pyo'],
  ['ファ', 'fa'], ['フィ', 'fi'], ['フェ', 'fe'], ['フォ', 'fo'],
  ['ウィ', 'wi'], ['ウェ', 'we'], ['ウォ', 'wo'],
  ['ヴァ', 'va'], ['ヴィ', 'vi'], ['ヴェ', 've'], ['ヴォ', 'vo'], ['ヴ', 'vu'],
  ['ティ', 'ti'], ['ディ', 'di'], ['トゥ', 'tu'], ['ドゥ', 'du'],
  ['シェ', 'she'], ['ジェ', 'je'], ['チェ', 'che'],
];

const tableCache: Record<string, [string, string][]> = {};

function kanaTable(script: string): [string, string][] {
  if (tableCache[script]) return tableCache[script];
  const base = script === 'katakana' ? KATA_BASE : HIRA_BASE;
  const out: [string, string][] = [];
  for (const [kana, romaji] of base) {
    out.push([romaji, kana]);
    if (romaji === 'shi') out.push(['si', kana]);
    if (romaji === 'chi') out.push(['ti', kana]);
    if (romaji === 'tsu') out.push(['tu', kana]);
    if (romaji === 'fu') out.push(['hu', kana]);
    if (romaji === 'wo') out.push(['o', kana]);
    if (romaji === 'sha') out.push(['sya', kana]);
    if (romaji === 'shu') out.push(['syu', kana]);
    if (romaji === 'sho') out.push(['syo', kana]);
    if (romaji === 'cha') out.push(['tya', kana]);
    if (romaji === 'chu') out.push(['tyu', kana]);
    if (romaji === 'cho') out.push(['tyo', kana]);
    if (romaji === 'ja') out.push(['zya', kana]);
    if (romaji === 'ju') out.push(['zyu', kana]);
    if (romaji === 'jo') out.push(['zyo', kana]);
    if (romaji === 'ji') out.push(['zi', kana]);
    if (romaji === 'zu') out.push(['du', kana]);
    if (romaji === 'she') out.push(['sye', kana]);
  }
  out.push(['xtsu', script === 'katakana' ? 'ッ' : 'っ']);
  out.push(['ltsu', script === 'katakana' ? 'ッ' : 'っ']);
  out.sort((a, b) => b[0].length - a[0].length || a[0].localeCompare(b[0]));
  tableCache[script] = out;
  return out;
}

export function romajiToKana(input: string, script: string): string | null {
  const s = input.trim().toLowerCase().replace(/\s/g, '');
  const table = kanaTable(script);
  let out = '';
  let i = 0;
  while (i < s.length) {
    const c = s[i];
    if (c === '-' || c === 'ー') {
      out += 'ー';
      i += 1;
      continue;
    }
    if (!/[a-z']/.test(c)) return null;
    if (i + 1 < s.length && s[i] === s[i + 1] && !'aeioun'.includes(c)) {
      out += script === 'katakana' ? 'ッ' : 'っ';
      i += 1;
      continue;
    }
    if (c === 't' && s.slice(i, i + 3) === 'tch') {
      out += script === 'katakana' ? 'ッ' : 'っ';
      i += 1;
      continue;
    }
    if (c === 'n' && (i + 1 >= s.length || !'aiueoyn\''.includes(s[i + 1]))) {
      out += script === 'katakana' ? 'ン' : 'ん';
      i += 1;
      continue;
    }
    if (c === 'n' && s[i + 1] === "'") {
      out += script === 'katakana' ? 'ン' : 'ん';
      i += 2;
      continue;
    }
    let matched = false;
    for (const [rom, kana] of table) {
      if (rom.length === 1 && rom === 'n' && i + 1 < s.length && 'aiueoy'.includes(s[i + 1])) continue;
      if (s.startsWith(rom, i)) {
        out += kana;
        i += rom.length;
        matched = true;
        break;
      }
    }
    if (!matched) return null;
  }
  return out;
}

const toHira = (s: string) =>
  s.replace(/[\u30a1-\u30f6]/g, (c) => String.fromCharCode(c.charCodeAt(0) - 0x60));

const isKanaChar = (c: string) => /[\u3040-\u30ff]/.test(c);

/** Verifica base della scrittura offline (la versione autorevole è sul backend). */
export function checkWritingOffline(expectedForms: string[], input: string, script: string): WritingResult {
  const expected = expectedForms[0] ?? '';
  const raw = input.trim();
  const fail = (labels: string[], explanation: string, extra: Partial<WritingResult> = {}): WritingResult => ({
    correct: false,
    normalized_input: raw,
    converted_kana: '',
    expected,
    error_types: labels as WritingResult['error_types'],
    error_labels: labels,
    diff: { missing: [], extra: [], wrong: [] },
    orthographic_only: true,
    semantic_preserved: true,
    matched_variant: false,
    explanation_it: explanation,
    ...extra,
  });
  if (!raw) return fail(['empty'], `Nessuna risposta scritta. La risposta corretta è «${expected}».`);
  const targetScript = script === 'hiragana' || script === 'katakana' ? script : toHira(expectedForms[1] ?? expected).match(/[\u30a1-\u30f6]/) ? 'katakana' : 'hiragana';
  const hasJapanese = Array.from(raw).some((c) => isKanaChar(c) || /[\u4e00-\u9fff]/.test(c));
  const converted = hasJapanese ? raw.replace(/\s/g, '') : romajiToKana(raw, targetScript);
  if (converted === null) {
    return fail(['invalid_romaji'], `Non riesco a convertire «${raw}» in kana. Controlla la traslitterazione romaji.`);
  }
  for (const form of expectedForms) {
    const f = form.replace(/\s/g, '');
    if (f && (f === raw.replace(/\s/g, '') || f === converted)) {
      return {
        correct: true,
        normalized_input: converted,
        converted_kana: converted,
        expected,
        error_types: [],
        error_labels: [],
        diff: { missing: [], extra: [], wrong: [] },
        orthographic_only: false,
        semantic_preserved: true,
        matched_variant: false,
        explanation_it: `Corretto! «${raw}» corrisponde a «${expected}».`,
      };
    }
    if (toHira(f) === toHira(converted) && f !== converted) {
      return fail(['script_mismatch'], `Il contenuto è giusto ma lo script è sbagliato: «${raw}» non corrisponde a «${expected}».`, {
        normalized_input: converted,
        converted_kana: converted,
      });
    }
  }
  // Forma attesa più vicina tra quelle in kana
  const kanaForms = expectedForms.map((f) => f.replace(/\s/g, '')).filter((f) => Array.from(f).some(isKanaChar));
  const target = toHira(kanaForms[0] ?? expectedForms[0] ?? expected);
  const got = toHira(converted);
  const labels: string[] = [];
  const missing: string[] = [];
  const wrong: { expected: string; got: string }[] = [];
  // diff semplice per indice allineato a destra
  const a = Array.from(target);
  const b = Array.from(got);
  let ai = 0;
  let bi = 0;
  while (ai < a.length && bi < b.length) {
    if (a[ai] === b[bi]) {
      ai += 1;
      bi += 1;
      continue;
    }
    if (ai + 1 < a.length && a[ai + 1] === b[bi]) {
      missing.push(a[ai]);
      ai += 1;
      continue;
    }
    wrong.push({ expected: a[ai], got: b[bi] });
    ai += 1;
    bi += 1;
  }
  while (ai < a.length) {
    missing.push(a[ai]);
    ai += 1;
  }
  for (const ch of missing) {
    if (ch === 'っ' || ch === 'ッ') labels.push('sokuon');
    else if ('ゃゅょぁぃぅぇぉャュョァィゥェォ'.includes(ch)) labels.push('small_kana');
    else if (ch === 'ー') labels.push('long_vowel');
    else labels.push('missing_kana');
  }
  for (const w of wrong) {
    if (w.expected === 'っ' || w.got === 'っ') labels.push('sokuon');
    else if ('ゃゅょャュョ'.includes(w.expected) || 'ゃゅょャュョ'.includes(w.got)) labels.push('small_kana');
    else if (w.expected === 'ー' || w.got === 'ー') labels.push('long_vowel');
    else if (w.expected.codePointAt(0)! - w.got.codePointAt(0)! === 1 || w.got.codePointAt(0)! - w.expected.codePointAt(0)! === 1) labels.push('dakuten');
    else labels.push('wrong_kana');
  }
  const uniqueLabels = Array.from(new Set(labels.length ? labels : ['wrong_kana']));
  return {
    correct: false,
    normalized_input: converted,
    converted_kana: converted,
    expected,
    error_types: uniqueLabels as WritingResult['error_types'],
    error_labels: uniqueLabels,
    diff: { missing, extra: [], wrong },
    orthographic_only: true,
    semantic_preserved: true,
    matched_variant: false,
    explanation_it: `La tua risposta «${raw}» non corrisponde a «${expected}». Riprova controllando kana, kana piccoli, sokuon e vocali lunghe.`,
  };
}

/** Verifica romaji per kana base/combinazioni (offline). */
export function diagnoseKanaOffline(expectedRomaji: string, given: string): KanaDiagnosis {
  const canon = (s: string) =>
    s
      .trim()
      .toLowerCase()
      .replace(/[\s\-']/g, '')
      .replace(/sya/g, 'sha')
      .replace(/syu/g, 'shu')
      .replace(/syo/g, 'sho')
      .replace(/tya/g, 'cha')
      .replace(/tyu/g, 'chu')
      .replace(/tyo/g, 'cho')
      .replace(/zya/g, 'ja')
      .replace(/zyu/g, 'ju')
      .replace(/zyo/g, 'jo')
      .replace(/si/g, 'shi')
      .replace(/ti/g, 'chi')
      .replace(/tu/g, 'tsu')
      .replace(/hu/g, 'fu')
      .replace(/wo/g, 'o');
  const ok = canon(expectedRomaji) === canon(given);
  return {
    correct: ok,
    error_kind: ok ? 'correct' : 'pronunciation',
    responsible_component: ok ? 'combination' : 'base',
    expected_romaji: expectedRomaji,
    given_romaji: given,
    explanation_it: ok ? `Corretto: si legge «${expectedRomaji}».` : `Risposta attesa: «${expectedRomaji}».`,
    review_targets: [],
  };
}

// ---------------------------------------------------------------------------
// Coda locale
// ---------------------------------------------------------------------------

export function isVocab(slug: string): boolean {
  return slug === 'vocabolario' || slug === 'vocab';
}

export function vocabDirections(settings: UserSettings): { direction: string; weight: number }[] {
  switch (settings.vocab_direction_mode) {
    case 'it_jp':
      return [{ direction: 'it_jp', weight: 1 }];
    case 'both':
      return [
        { direction: 'jp_it', weight: settings.vocab_jp_it_share! / 100 },
        { direction: 'it_jp', weight: 1 - settings.vocab_jp_it_share! / 100 },
      ];
    default:
      return [{ direction: 'jp_it', weight: 1 }];
  }
}

export function comboEligibility(boot: Bootstrap): Set<string> {
  const learned = new Set<string>();
  for (const p of boot.progress) {
    if (p.state !== 'new' && p.origin !== 'new') learned.add(p.card_id);
  }
  const compAvailable = new Map<string, boolean>();
  for (const c of boot.kana_components) {
    const cardId = `${c.script}-${c.char}`;
    compAvailable.set(c.id, !!c.unlocked_by_default || learned.has(cardId));
  }
  const eligible = new Set<string>();
  for (const combo of boot.kana_combinations) {
    if (compAvailable.get(combo.base_component_id) && compAvailable.get(combo.small_component_id)) {
      eligible.add(combo.id);
    }
  }
  return eligible;
}

export function cardExtra(card: Card): Record<string, unknown> {
  try {
    return JSON.parse(card.extra || '{}');
  } catch {
    return {};
  }
}

export interface LocalQueueOptions {
  deck_slugs: string[];
  include_early?: boolean;
  free_mode?: boolean;
  new_extra?: number;
  include_new?: boolean;
  time_limit_minutes?: number;
}

export function buildLocalQueue(boot: Bootstrap, opts: LocalQueueOptions, now = Date.now()): QueueItem[] {
  const cards = boot.cards;
  const decksBySlug = new Map(boot.decks.map((d) => [d.slug, d]));
  const deckIdToSlug = new Map(boot.decks.map((d) => [d.id, d.slug]));
  const progressMap = new Map<string, CardProgress>();
  for (const p of boot.progress) progressMap.set(`${p.card_id}|${p.direction}`, p);
  const eligible = comboEligibility(boot);
  const directions = vocabDirections(boot.settings).filter((d) => d.weight > 0 || !boot.settings.vocab_direction_mode.includes('both'));

  const budgetByDeck = new Map<string, number>();
  for (const d of boot.plan.budget.decks) {
    if (opts.free_mode || opts.include_new === false) {
      budgetByDeck.set(d.slug, 0);
    } else {
      const used = boot.plan.new_used_today[d.slug] ?? 0;
      const daily = Math.max(0, d.budget - used);
      budgetByDeck.set(d.slug, daily + (opts.new_extra ?? 0));
    }
  }

  const deckSlugs = opts.deck_slugs.filter((s) => decksBySlug.get(s)?.unlocked);
  const deckOrder = new Map(boot.decks.map((d) => [d.slug, d.sort_order]));
  const cardSort = new Map(cards.map((c) => [c.id, c.sort_order]));

  const sortKey = (c: Card): [number, number] => {
    if (c.kind === 'kana_combination') {
      const ex = cardExtra(c);
      const baseId = ex.base_card_id as string | undefined;
      if (baseId && cardSort.has(baseId)) return [cardSort.get(baseId)!, 1];
    }
    return [c.sort_order, 0];
  };

  const ordered = cards
    .filter((c) => deckSlugs.includes(deckIdToSlug.get(c.deck_id) ?? ''))
    .sort((a, b) => {
      const da = deckOrder.get(deckIdToSlug.get(a.deck_id) ?? '') ?? 0;
      const db = deckOrder.get(deckIdToSlug.get(b.deck_id) ?? '') ?? 0;
      if (da !== db) return da - db;
      const ka = sortKey(a);
      const kb = sortKey(b);
      return ka[0] - kb[0] || ka[1] - kb[1] || a.id.localeCompare(b.id);
    });

  const reviews: { item: QueueItem; due: number; stability: number }[] = [];
  const newPool: { card: Card; slug: string; direction: string; weight: number }[] = [];
  const future: { item: QueueItem; due: number }[] = [];

  for (const card of ordered) {
    const slug = deckIdToSlug.get(card.deck_id)!;
    if (card.kind === 'kana_combination') {
      // Verifica eleggibilità: l'id combinazione è combo-{script}-{result}
      const script = String(cardExtra(card).script ?? 'hiragana');
      if (!eligible.has(`combo-${script}-${card.front}`)) continue;
    }
    const dirs = isVocab(slug) ? directions.map((d) => ({ direction: d.direction, weight: d.weight })) : [{ direction: 'default', weight: 1 }];
    for (const dir of dirs) {
      const p = progressMap.get(`${card.id}|${dir.direction}`);
      const state = p?.state ?? 'new';
      const reps = p?.reps ?? 0;
      const isNew = state === 'new' || reps === 0;
      const baseItem: QueueItem = {
        card_id: card.id,
        deck_slug: slug,
        direction: dir.direction,
        kind: card.kind,
        is_new: isNew,
        was_early: false,
        free_mode: !!(opts.free_mode && false),
        is_extra: false,
        requeues: 0,
      };
      if (!isNew) {
        if (p?.due_at != null && p.due_at <= now) {
          reviews.push({ item: baseItem, due: p.due_at, stability: p.stability });
        } else if (p?.due_at != null && (opts.include_early || opts.free_mode)) {
          future.push({ item: { ...baseItem, was_early: true, free_mode: !!opts.free_mode }, due: p.due_at });
        }
      } else if (!opts.free_mode && opts.include_new !== false) {
        newPool.push({ card, slug, direction: dir.direction, weight: dir.weight });
      }
    }
  }

  reviews.sort((a, b) => a.due - b.due || a.stability - b.stability);
  const maxReviews = opts.time_limit_minutes ? Math.max(5, Math.min(200, Math.floor((opts.time_limit_minutes * 60000) / 5500))) : 200;
  const selectedReviews = reviews.slice(0, maxReviews).map((r) => r.item);

  // Nuove carte: rispetta il budget per mazzo, la quota di direzione e non duplica la carta
  const newSelected: QueueItem[] = [];
  const usedCards = new Set<string>();
  const dirSelected = new Map<string, number>();
  const deckCount = new Map<string, number>();
  while (newSelected.length < 100) {
    const pool = newPool.filter((c) => !usedCards.has(c.card.id) && (budgetByDeck.get(c.slug) ?? 0) > 0);
    if (!pool.length) break;
    let best = pool[0];
    let bestScore = Infinity;
    for (const cand of pool) {
      const weight = cand.weight > 0 ? cand.weight : 1;
      const score = (dirSelected.get(cand.direction) ?? 0) / weight + (deckCount.get(cand.slug) ?? 0) * 0.01;
      if (score < bestScore) {
        bestScore = score;
        best = cand;
      }
    }
    usedCards.add(best.card.id);
    budgetByDeck.set(best.slug, (budgetByDeck.get(best.slug) ?? 0) - 1);
    dirSelected.set(best.direction, (dirSelected.get(best.direction) ?? 0) + 1);
    deckCount.set(best.slug, (deckCount.get(best.slug) ?? 0) + 1);
    newSelected.push({
      card_id: best.card.id,
      deck_slug: best.slug,
      direction: best.direction,
      kind: best.card.kind,
      is_new: true,
      was_early: false,
      free_mode: false,
      is_extra: false,
      requeues: 0,
    });
  }

  // Interleaving: una nuova ogni 3 ripetizioni
  const items: QueueItem[] = [];
  let ri = 0;
  let ni = 0;
  while (ri < selectedReviews.length || ni < newSelected.length) {
    let taken = 0;
    while (taken < 3 && ri < selectedReviews.length) {
      items.push(selectedReviews[ri++]);
      taken += 1;
    }
    if (ni < newSelected.length) items.push(newSelected[ni++]);
  }
  future.sort((a, b) => a.due - b.due);
  items.push(...future.slice(0, 10).map((f) => f.item));
  return items;
}

export interface LocalReviewResult {
  outcome: ReviewOutcome;
  progress: CardProgress | null;
  refund: boolean;
}

/** Applica una revisione localmente (offline) e aggiorna la copia di bootstrap. */
export function applyLocalReview(
  boot: Bootstrap,
  item: QueueItem,
  ratingInput: number,
  elapsedMs: number,
  opts: { writingInput?: string; writingResult?: WritingResult | null; userId?: string; now?: number } = {},
): LocalReviewResult {
  const now = opts.now ?? Date.now();
  const card = boot.cards.find((c) => c.id === item.card_id);
  const rating = clamp(ratingInput, 1, 4);
  if (!card) throw new Error('Carta non trovata nella cache offline');
  const direction = isVocab(item.deck_slug) ? item.direction : 'default';
  const idx = boot.progress.findIndex((p) => p.card_id === card.id && p.direction === direction);
  const existing = idx >= 0 ? boot.progress[idx] : null;
  const firstExposure = !existing || (existing.state === 'new' && existing.reps === 0 && existing.origin === 'new');
  const mem: MemState = existing
    ? {
        state: existing.state as CardState,
        stability: existing.stability,
        difficulty: existing.difficulty,
        reps: existing.reps,
        lapses: existing.lapses,
        last_review_at: existing.last_review_at!,
        scheduled_days: existing.scheduled_days,
      }
    : emptyMem();

  let effectiveRating = rating;
  const writing = opts.writingResult ?? null;
  if (writing && !writing.correct) effectiveRating = Math.min(effectiveRating, HARD);

  const vocab = card.kind === 'vocab';
  const knownBefore = vocab && firstExposure && effectiveRating >= GOOD;
  const consolidate = vocab && firstExposure && effectiveRating === HARD;
  const refund = knownBefore;
  const unchanged = item.free_mode || item.was_early;

  let stateAfter: CardState = mem.state;
  let dueAt: number | null = existing?.due_at ?? null;
  let stability = mem.stability;
  let difficulty = mem.difficulty;
  let scheduledDays = mem.scheduled_days;
  let reps = mem.reps;
  let lapses = mem.lapses;
  let intervalDays = 0;
  if (!unchanged) {
    const res = scheduleLocal(mem, effectiveRating, now);
    stateAfter = res.state;
    dueAt = res.due_at;
    stability = res.stability;
    difficulty = res.difficulty;
    scheduledDays = res.scheduled_days;
    reps = res.reps;
    lapses = res.lapses;
    intervalDays = res.interval_days;
  }
  const origin = existing
    ? firstExposure
      ? knownBefore
        ? 'existing'
        : 'learned'
      : existing.origin === 'new'
        ? 'learned'
        : existing.origin
    : knownBefore
      ? 'existing'
      : 'learned';
  const reviewCount = existing ? (unchanged ? existing.review_count : existing.review_count + 1) : unchanged ? 0 : 1;
  const prevCount = existing?.review_count ?? 0;
  const avg = !unchanged && elapsedMs > 0
    ? Math.round(((existing?.avg_response_ms ?? 0) * prevCount + elapsedMs) / (prevCount + 1))
    : existing?.avg_response_ms ?? 0;
  const progress: CardProgress = {
    id: existing?.id ?? `local-${Math.random().toString(36).slice(2)}`,
    user_id: existing?.user_id ?? opts.userId ?? boot.user.id,
    card_id: card.id,
    direction,
    state: stateAfter,
    due_at: dueAt,
    stability,
    difficulty,
    elapsed_days: (existing?.elapsed_days ?? 0) + 0,
    scheduled_days: scheduledDays,
    reps,
    lapses,
    review_count: reviewCount,
    last_review_at: unchanged ? existing?.last_review_at ?? null : now,
    avg_response_ms: avg,
    known_before: Math.max(existing?.known_before ?? 0, knownBefore ? 1 : 0),
    origin,
    version: (existing?.version ?? 0) + 1,
    updated_at: now,
  };
  if (idx >= 0) boot.progress[idx] = progress;
  else boot.progress.push(progress);

  const knownWord = {
    known_before: knownBefore,
    consolidate,
    consume_new_budget: !knownBefore,
    count_as_learned: !knownBefore,
    schedule_verification: true,
    explanation_it: knownBefore
      ? `Sembra che tu conosca già questa parola nella direzione ${direction === 'it_jp' ? 'italiano → giapponese' : 'giapponese → italiano'}: non consuma il budget delle nuove carte e non viene conteggiata come appresa con Fudatomo, ma sarà verificata più avanti.`
      : consolidate
        ? 'Parola da consolidare: entra nel normale apprendimento con un rinforzo nei prossimi giorni.'
        : '',
  };

  let explanation = unchanged
    ? 'Modalità libera/studio anticipato: la scadenza originale non è stata modificata.'
    : intervalDays >= 1
      ? `Prossima revisione tra ${Math.round(intervalDays)} ${Math.round(intervalDays) === 1 ? 'giorno' : 'giorni'} (stabilità ${stability.toFixed(1)} giorni).`
      : `Carta in ${stateAfter === 'relearning' ? 'recupero' : 'apprendimento'}: ripassala tra ${Math.round(intervalDays * 1440)} minuti.`;
  if (knownWord.explanation_it) explanation += ` ${knownWord.explanation_it}`;
  if (writing) explanation += ` ${writing.explanation_it}`;

  const outcome: ReviewOutcome = {
    history_id: 'local',
    duplicate: false,
    card_id: card.id,
    direction,
    rating,
    rating_applied: effectiveRating,
    state_before: mem.state,
    state_after: stateAfter,
    stage_after: displayStage(stateAfter, stability),
    due_at: dueAt,
    interval_days: intervalDays,
    stability,
    difficulty,
    known_word: knownWord,
    budget_refund: refund,
    writing,
    conflict: false,
    progress_version: progress.version,
    explanation_it: explanation,
  };
  return { outcome, progress, refund };
}

/** Forme accettate per la scrittura, come sul backend. */
export function writingForms(card: Card, direction: string): { forms: string[]; script: string } {
  const extra = cardExtra(card);
  if (card.kind === 'vocab' && direction === 'it_jp') {
    const forms = [card.front, card.reading, typeof extra.kanji === 'string' ? extra.kanji : ''].filter(
      (f, i, arr) => f && arr.indexOf(f) === i,
    );
    return { forms, script: 'mixed' };
  }
  return { forms: [card.front], script: String(extra.script ?? 'hiragana') };
}
