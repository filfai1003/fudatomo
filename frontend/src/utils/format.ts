export const stageLabels: Record<string, string> = {
  new: 'Nuova',
  learning: 'In apprendimento',
  consolidating: 'In consolidamento',
  mature: 'Matura',
  relearning: 'Da recuperare',
  review: 'In consolidamento',
};

export const bandLabels: Record<string, string> = {
  overload: 'Possibile sovraccarico',
  moderate: 'Carico moderato',
  optimal: 'Zona ottimale',
  high_headroom: 'Margine disponibile',
};

export const deckNames: Record<string, string> = {
  hiragana: 'Hiragana',
  katakana: 'Katakana',
  vocabolario: 'Vocabolario',
  grammatica: 'Grammatica',
};

export const deckIcons: Record<string, string> = {
  hiragana: 'あ',
  katakana: 'ア',
  vocabolario: '語',
  grammatica: '文',
};

export const directionLabels: Record<string, string> = {
  default: '',
  jp_it: 'Giapponese → Italiano',
  it_jp: 'Italiano → Giapponese',
};

export const dayModeLabels: Record<string, string> = {
  standard: 'Standard',
  light: 'Giornata leggera',
  pause: 'Pausa programmata',
  intensive: 'Modalità intensiva',
  limited: 'Tempo limitato',
};

export const breakKindLabels: Record<string, string> = {
  light_day: 'Giornata leggera',
  pause: 'Pausa programmata',
  intensive: 'Modalità intensiva',
  recovery: 'Recupero graduale',
  limited_time: 'Tempo limitato',
};

export const ratingLabels: Record<number, { label: string; hint: string; key: string }> = {
  1: { label: 'Ancora', hint: 'Non lo ricordavo', key: 'again' },
  2: { label: 'Difficile', hint: 'Ricordato a fatica', key: 'hard' },
  3: { label: 'Bene', hint: 'Ricordato', key: 'good' },
  4: { label: 'Facile', hint: 'Immediato', key: 'easy' },
};

export const posLabels: Record<string, string> = {
  'aggettivo い': 'Aggettivo い',
  'aggettivo な': 'Aggettivo な',
  'verbo (gruppo 1)': 'Verbo (gruppo 1)',
  'verbo (gruppo 2)': 'Verbo (gruppo 2)',
  'verbo (irregolare)': 'Verbo (irregolare)',
};

export function greeting(date = new Date()): string {
  const h = date.getHours();
  if (h < 6) return 'Buonanotte';
  if (h < 13) return 'Buongiorno';
  if (h < 18) return 'Buon pomeriggio';
  return 'Buonasera';
}

export function formatDuration(ms: number): string {
  if (!Number.isFinite(ms) || ms <= 0) return '0 s';
  const totalSec = Math.round(ms / 1000);
  if (totalSec < 60) return `${totalSec} s`;
  const min = Math.floor(totalSec / 60);
  const sec = totalSec % 60;
  if (min < 60) return sec > 0 ? `${min} min ${sec} s` : `${min} min`;
  const h = Math.floor(min / 60);
  const m = min % 60;
  return `${h} h ${m} min`;
}

export function formatMinutes(min: number): string {
  if (min < 60) return `${Math.round(min)} min`;
  const h = Math.floor(min / 60);
  const m = Math.round(min % 60);
  return m > 0 ? `${h} h ${m} min` : `${h} h`;
}

export function formatSeconds(ms: number): string {
  if (!Number.isFinite(ms) || ms <= 0) return '—';
  return `${(ms / 1000).toFixed(1).replace('.', ',')} s`;
}

export function formatPercent(v: number, digits = 0): string {
  if (!Number.isFinite(v)) return '—';
  return `${(v * 100).toFixed(digits).replace('.', ',')}%`;
}

export function todayISO(date = new Date()): string {
  const y = date.getFullYear();
  const m = String(date.getMonth() + 1).padStart(2, '0');
  const d = String(date.getDate()).padStart(2, '0');
  return `${y}-${m}-${d}`;
}

export function addDaysISO(iso: string, days: number): string {
  const d = new Date(`${iso}T12:00:00`);
  d.setDate(d.getDate() + days);
  return todayISO(d);
}

const weekdaysIt = ['Domenica', 'Lunedì', 'Martedì', 'Mercoledì', 'Giovedì', 'Venerdì', 'Sabato'];
const monthsIt = ['gen', 'feb', 'mar', 'apr', 'mag', 'giu', 'lug', 'ago', 'set', 'ott', 'nov', 'dic'];

export function formatDateIt(iso: string, withWeekday = false): string {
  const d = new Date(`${iso}T12:00:00`);
  if (Number.isNaN(d.getTime())) return iso;
  const base = `${d.getDate()} ${monthsIt[d.getMonth()]}`;
  return withWeekday ? `${weekdaysIt[d.getDay()]} ${base}` : base;
}

export function weekdayIt(iso: string): string {
  const d = new Date(`${iso}T12:00:00`);
  if (Number.isNaN(d.getTime())) return '';
  return weekdaysIt[d.getDay()];
}

export function relativeDue(iso: string | null, today = todayISO()): string {
  if (!iso) return '';
  if (iso === today) return 'Oggi';
  const t = new Date(`${today}T12:00:00`).getTime();
  const d = new Date(`${iso}T12:00:00`).getTime();
  const diff = Math.round((d - t) / 86_400_000);
  if (diff === 1) return 'Domani';
  if (diff === -1) return 'Ieri';
  if (diff < 0) return `${Math.abs(diff)} giorni fa`;
  return `Tra ${diff} giorni`;
}

export function nextIntervalPreview(progress: { stability: number; state: string } | undefined, rating: number): string {
  if (!progress || progress.state === 'new' || progress.stability <= 0) {
    if (rating === 1) return '1 min';
    if (rating === 2) return '10 min';
    if (rating === 3) return '~4 g';
    return '~14 g';
  }
  const st = progress.stability;
  const mult: Record<number, number> = { 1: 0.35, 2: 1.2, 3: 2.2, 4: 3.2 };
  const days = st * mult[rating];
  if (rating === 1) return progress.state === 'relearning' ? '10 min' : '10 min';
  if (days < 1) return `${Math.round(days * 24)} h`;
  if (days < 30) return `${Math.round(days)} g`;
  if (days < 365) return `${Math.round(days / 30)} mesi`;
  return `${(days / 365).toFixed(1).replace('.', ',')} anni`;
}

/** Nome giapponese del mazzo: etichetta decorativa di margine. */
export const deckJp: Record<string, string> = {
  hiragana: 'ひらがな',
  katakana: 'カタカナ',
  vocabolario: 'たんご',
  grammatica: 'ぶんぽう',
};

/** Valutazioni SRS in giapponese, mostrate sui timbri di risposta. */
export const ratingJp: Record<number, string> = {
  1: 'また',
  2: 'むずかしい',
  3: 'いい',
  4: 'かんたん',
};
