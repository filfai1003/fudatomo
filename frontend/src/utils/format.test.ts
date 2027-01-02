import { describe, expect, it } from 'vitest';
import {
  addDaysISO,
  formatDateIt,
  formatDuration,
  formatMinutes,
  formatPercent,
  formatSeconds,
  greeting,
  nextIntervalPreview,
  relativeDue,
  todayISO,
  weekdayIt,
} from './format';

describe('formattazione', () => {
  it('durate, minuti, secondi e percentuali non producono mai NaN', () => {
    for (const out of [formatDuration(0), formatDuration(3_700_000), formatMinutes(0), formatMinutes(90), formatSeconds(0), formatSeconds(2500), formatPercent(0), formatPercent(0.456, 1)]) {
      expect(out).not.toMatch(/NaN|undefined/);
    }
    expect(formatPercent(0.5)).toContain('50');
  });

  it('date in italiano e aritmetica sui giorni', () => {
    const d = new Date(2027, 0, 2, 9);
    expect(todayISO(d)).toBe('2027-01-02');
    expect(addDaysISO('2027-01-31', 1)).toBe('2027-02-01');
    expect(formatDateIt('2027-01-02')).toMatch(/2/);
    expect(formatDateIt('2027-01-02', true)).toMatch(/Sab/i);
    expect(weekdayIt('2027-01-02')).toMatch(/sab/i);
    const due = (iso: string | null) => relativeDue(iso, '2027-01-02');
    expect([null, '2027-01-02', '2027-01-03', '2027-01-01', '2026-12-30', '2027-01-09'].map(due)).toEqual([
      '',
      'Oggi',
      'Domani',
      'Ieri',
      '3 giorni fa',
      'Tra 7 giorni',
    ]);
  });

  it('il saluto cambia con l’ora', () => {
    const at = (h: number) => greeting(new Date(2027, 0, 2, h));
    expect(new Set([at(8), at(15), at(22)]).size).toBeGreaterThan(1);
  });

  it('anteprima del prossimo ripasso per carta nuova e già studiata', () => {
    expect([1, 2, 3, 4].map((r) => nextIntervalPreview(undefined, r))).toEqual(['1 min', '10 min', '~4 g', '~14 g']);
    const p = { stability: 10, state: 'review' };
    expect(nextIntervalPreview(p, 1)).toBe('10 min');
    expect(nextIntervalPreview(p, 3)).toBe('22 g');
    expect(nextIntervalPreview({ stability: 100, state: 'review' }, 3)).toMatch(/mesi/);
    expect(nextIntervalPreview({ stability: 400, state: 'review' }, 4)).toMatch(/anni/);
    expect(nextIntervalPreview({ stability: 0.1, state: 'review' }, 2)).toMatch(/h$/);
  });
});
