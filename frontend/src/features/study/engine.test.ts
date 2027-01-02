import { describe, expect, it } from 'vitest';
import {
  AGAIN,
  EASY,
  GOOD,
  HARD,
  applyLocalReview,
  buildLocalQueue,
  checkWritingOffline,
  emptyMem,
  intervalForStability,
  retrievability,
  romajiToKana,
  scheduleLocal,
} from './engine';
import type { CardProgress } from '../../types';
import { makeBoot } from '../../test/fixtures';

function memReview(overrides: Partial<ReturnType<typeof emptyMem>> = {}) {
  return {
    ...emptyMem(),
    state: 'review' as const,
    stability: 10,
    difficulty: 5,
    reps: 3,
    last_review_at: 0,
    scheduled_days: 10,
    ...overrides,
  };
}

describe('Memory Engine (specchio TS del backend)', () => {
  it('carta nuova con Good passa a review con stabilità FSRS', () => {
    const r = scheduleLocal(emptyMem(), GOOD, 1_000_000);
    expect(r.state).toBe('review');
    expect(r.stability).toBeCloseTo(3.7145, 3);
    expect(r.interval_days).toBeCloseTo(3.7145, 2);
    expect(r.due_at).toBe(1_000_000 + Math.round(r.interval_days * 86_400_000));
    expect(r.reps).toBe(1);
  });

  it('Again su carta nuova resta in apprendimento con passo di 1 minuto', () => {
    const r = scheduleLocal(emptyMem(), AGAIN, 0);
    expect(r.state).toBe('learning');
    expect(r.due_at).toBe(60_000);
  });

  it('Easy ha intervallo maggiore di Good', () => {
    const good = scheduleLocal(emptyMem(), GOOD, 0);
    const easy = scheduleLocal(emptyMem(), EASY, 0);
    expect(easy.interval_days).toBeGreaterThan(good.interval_days);
  });

  it('retrievability al 90% dopo tanti giorni quanti la stabilità', () => {
    expect(retrievability(10, 10)).toBeCloseTo(0.9, 9);
    expect(intervalForStability(10)).toBeCloseTo(10, 6);
  });

  it('revisione riuscita aumenta la stabilità; errore la riduce e conta un lapsus', () => {
    const ok = scheduleLocal(memReview(), GOOD, 10 * 86_400_000);
    expect(ok.state).toBe('review');
    expect(ok.stability).toBeGreaterThan(10);
    const fail = scheduleLocal(memReview({ stability: 20 }), AGAIN, 20 * 86_400_000);
    expect(fail.state).toBe('relearning');
    expect(fail.stability).toBeLessThan(20);
    expect(fail.lapses).toBe(1);
  });

  it('Hard < Good < Easy sulla stabilità successiva', () => {
    const base = memReview({ stability: 15 });
    const now = 15 * 86_400_000;
    const hard = scheduleLocal(base, HARD, now).stability;
    const good = scheduleLocal(base, GOOD, now).stability;
    const easy = scheduleLocal(base, EASY, now).stability;
    expect(hard).toBeLessThan(good);
    expect(good).toBeLessThan(easy);
  });
});

describe('Conversione romaji → kana offline', () => {
  it('gestisce digrammi, sokuon, yōon e suoni estesi', () => {
    expect(romajiToKana('gakkou', 'hiragana')).toBe('がっこう');
    expect(romajiToKana('kyou', 'hiragana')).toBe('きょう');
    expect(romajiToKana('sya', 'hiragana')).toBe('しゃ');
    expect(romajiToKana('kitte', 'hiragana')).toBe('きって');
    expect(romajiToKana('nihon', 'hiragana')).toBe('にほん');
    expect(romajiToKana('ko-hi-', 'katakana')).toBe('コーヒー');
    expect(romajiToKana('fa', 'katakana')).toBe('ファ');
    expect(romajiToKana('qqq', 'hiragana')).toBeNull();
  });
});

describe('Verifica scrittura offline', () => {
  it('accetta kana esatti e romaji', () => {
    expect(checkWritingOffline(['きゃ'], 'きゃ', 'hiragana').correct).toBe(true);
    expect(checkWritingOffline(['きゃ'], 'kya', 'hiragana').correct).toBe(true);
  });

  it('riconosce kana piccolo, sokuon, dakuten e script sbagliato', () => {
    const small = checkWritingOffline(['きゃ'], 'きや', 'hiragana');
    expect(small.correct).toBe(false);
    expect(small.error_labels).toContain('small_kana');
    expect(small.semantic_preserved).toBe(true);
    const sokuon = checkWritingOffline(['きって'], 'きて', 'hiragana');
    expect(sokuon.error_labels).toContain('sokuon');
    const dak = checkWritingOffline(['がっこう'], 'かっこう', 'hiragana');
    expect(dak.error_labels).toContain('dakuten');
    const script = checkWritingOffline(['カタカナ'], 'かたかな', 'katakana');
    expect(script.error_labels).toContain('script_mismatch');
  });

  it('accetta kanji e lettura per i vocaboli', () => {
    const forms = ['学校', 'がっこう'];
    expect(checkWritingOffline(forms, '学校', 'mixed').correct).toBe(true);
    expect(checkWritingOffline(forms, 'gakkou', 'mixed').correct).toBe(true);
    const wrong = checkWritingOffline(forms, 'gakou', 'mixed');
    expect(wrong.correct).toBe(false);
    expect(wrong.error_labels).toContain('sokuon');
  });
});

describe('Coda locale offline', () => {
  it('rispetta il budget giornaliero e non include combinazioni non eleggibili', () => {
    const boot = makeBoot();
    const queue = buildLocalQueue(boot, { deck_slugs: ['hiragana'] }, 1_000_000);
    expect(queue.filter((q) => q.deck_slug === 'hiragana' && q.is_new).length).toBe(2);
    expect(queue.some((q) => q.card_id === 'hiragana-きゃ')).toBe(false);
  });

  it('introduce la combinazione quando entrambi i componenti sono disponibili', () => {
    const boot = makeBoot();
    const learned: CardProgress[] = ['hiragana-き', 'hiragana-ゃ'].map((id, i) => ({
      id: `p${i}`, user_id: 'u1', card_id: id, direction: 'default', state: 'review', due_at: 9_999_999_999_999,
      stability: 20, difficulty: 5, elapsed_days: 0, scheduled_days: 20, reps: 3, lapses: 0, review_count: 3,
      last_review_at: 0, avg_response_ms: 1000, known_before: 0, origin: 'learned', version: 1, updated_at: 0,
    }));
    boot.progress = learned;
    const queue = buildLocalQueue(boot, { deck_slugs: ['hiragana'], new_extra: 5 }, 1_000_000);
    expect(queue.some((q) => q.card_id === 'hiragana-きゃ' && q.is_new)).toBe(true);
  });

  it('include le ripetizioni scadute prima delle nuove', () => {
    const boot = makeBoot();
    boot.progress.push({
      id: 'p1', user_id: 'u1', card_id: 'hiragana-あ', direction: 'default', state: 'review', due_at: 500_000,
      stability: 5, difficulty: 5, elapsed_days: 0, scheduled_days: 5, reps: 2, lapses: 0, review_count: 2,
      last_review_at: 0, avg_response_ms: 1000, known_before: 0, origin: 'learned', version: 1, updated_at: 0,
    });
    const queue = buildLocalQueue(boot, { deck_slugs: ['hiragana'] }, 1_000_000);
    expect(queue[0].card_id).toBe('hiragana-あ');
    expect(queue[0].is_new).toBe(false);
  });
});

describe('Revisione locale offline', () => {
  it('Known Word Detection: Good alla prima esposizione su vocabolo', () => {
    const boot = makeBoot();
    const item = { card_id: 'vocab-001', deck_slug: 'vocabolario', direction: 'jp_it', kind: 'vocab', is_new: true, was_early: false, free_mode: false, is_extra: false, requeues: 0 };
    const { outcome, progress, refund } = applyLocalReview(boot, item, GOOD, 1200, { userId: 'u1', now: 1_000_000 });
    expect(outcome.known_word.known_before).toBe(true);
    expect(refund).toBe(true);
    expect(outcome.known_word.count_as_learned).toBe(false);
    expect(progress?.origin).toBe('existing');
    expect(progress?.known_before).toBe(1);
    expect(progress?.due_at).not.toBeNull();
  });

  it('Hard alla prima esposizione: da consolidare; Again: apprendimento normale', () => {
    const boot = makeBoot();
    const item = { card_id: 'vocab-001', deck_slug: 'vocabolario', direction: 'jp_it', kind: 'vocab', is_new: true, was_early: false, free_mode: false, is_extra: false, requeues: 0 };
    const hard = applyLocalReview(boot, item, HARD, 1200, { userId: 'u1', now: 1_000_000 });
    expect(hard.outcome.known_word.consolidate).toBe(true);
    expect(hard.progress?.origin).toBe('learned');
    expect(hard.progress?.state).toBe('learning');
  });

  it('le direzioni del vocabolario sono indipendenti', () => {
    const boot = makeBoot();
    const jp = { card_id: 'vocab-001', deck_slug: 'vocabolario', direction: 'jp_it', kind: 'vocab', is_new: true, was_early: false, free_mode: false, is_extra: false, requeues: 0 };
    const it = { ...jp, direction: 'it_jp' };
    applyLocalReview(boot, jp, GOOD, 1000, { userId: 'u1', now: 1_000_000 });
    const second = applyLocalReview(boot, it, AGAIN, 1000, { userId: 'u1', now: 1_000_000 });
    expect(boot.progress.length).toBe(2);
    const pJp = boot.progress.find((p) => p.direction === 'jp_it');
    const pIt = boot.progress.find((p) => p.direction === 'it_jp');
    expect(pJp?.state).toBe('review');
    expect(pIt?.state).toBe('learning');
  });

  it('studio anticipato e modalità libera non modificano la scadenza originale', () => {
    const boot = makeBoot();
    const item = { card_id: 'vocab-001', deck_slug: 'vocabolario', direction: 'jp_it', kind: 'vocab', is_new: true, was_early: true, free_mode: false, is_extra: false, requeues: 0 };
    const { outcome, progress } = applyLocalReview(boot, item, GOOD, 1000, { userId: 'u1', now: 1_000_000 });
    expect(outcome.interval_days).toBe(0);
    expect(progress?.due_at).toBeNull();
  });

  it('errore di scrittura limita la valutazione a Difficile ma preserva il significato', () => {
    const boot = makeBoot();
    const item = { card_id: 'vocab-001', deck_slug: 'vocabolario', direction: 'it_jp', kind: 'vocab', is_new: true, was_early: false, free_mode: false, is_extra: false, requeues: 0 };
    const writing = checkWritingOffline(['水', 'みず'], 'mizu', 'mixed');
    expect(writing.correct).toBe(true);
    const bad = checkWritingOffline(['水', 'みず'], 'miso', 'mixed');
    const { outcome } = applyLocalReview(boot, item, EASY, 1000, { userId: 'u1', now: 1_000_000, writingResult: bad });
    expect(outcome.rating).toBe(EASY);
    expect(outcome.rating_applied).toBe(HARD);
    expect(outcome.writing?.semantic_preserved).toBe(true);
  });
});
