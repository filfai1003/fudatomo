import type { Bootstrap, Card } from '../types';

export function makeCard(id: string, deck: string, kind: Card['kind'], extra: Record<string, unknown> = {}, sort = 0): Card {
  return {
    id,
    deck_id: `deck-${deck}`,
    kind,
    front: id,
    back: extra.romaji ? String(extra.romaji) : 'significato',
    reading: 'よみ',
    extra: JSON.stringify(extra),
    difficulty: 1,
    tags: '',
    sort_order: sort,
    version: 1,
    created_at: 0,
  };
}

export function makeBoot(): Bootstrap {
  const decks = [
    { id: 'deck-hiragana', slug: 'hiragana', name: 'Hiragana', unlocked: true },
    { id: 'deck-vocabolario', slug: 'vocabolario', name: 'Vocabolario', unlocked: true },
  ].map((d) => ({
    ...d,
    description: '',
    kind: d.slug === 'vocabolario' ? 'vocab' : 'kana',
    sort_order: 0,
    unlock_rule: {},
    unlock_reason: '',
    counts: {
      total_cards: 0, base_cards: 0, learned_new: 0, known_existing: 0, placement: 0,
      new_learned_total: 0, due: 0, matured: 0, combinations_unlocked: 0, combinations_total: 0,
    },
  }));
  const cards: Card[] = [
    makeCard('hiragana-あ', 'hiragana', 'kana', { script: 'hiragana', category: 'base' }, 0),
    makeCard('hiragana-い', 'hiragana', 'kana', { script: 'hiragana', category: 'base' }, 1),
    makeCard('hiragana-き', 'hiragana', 'kana', { script: 'hiragana', category: 'base' }, 2),
    makeCard('hiragana-ゃ', 'hiragana', 'kana', { script: 'hiragana', category: 'small' }, 100),
    makeCard('hiragana-きゃ', 'hiragana', 'kana_combination', { script: 'hiragana', category: 'yoon', base_card_id: 'hiragana-き' }, 1000),
    makeCard('vocab-001', 'vocabolario', 'vocab', { kanji: '水' }, 0),
  ];
  cards[4].front = 'きゃ';
  cards[4].back = 'kya';
  cards[5].front = '水';
  cards[5].reading = 'みず';
  cards[5].back = 'acqua';
  return {
    server_time: Date.now(),
    user: { id: 'u1', email: null, display_name: 'Test', is_guest: 1, onboarding_level: 'absolute_beginner', mother_tongue: 'it', created_at: 0 },
    settings: {
      mother_tongue: 'it', vocab_direction_mode: 'jp_it', vocab_jp_it_share: 70, writing_enabled: false, writing_decks: [],
      daily_minutes: 15, new_cards_per_day: { hiragana: 2, katakana: 0, vocabolario: 1, grammatica: 0 }, notifications_enabled: false,
      sync_enabled: true, offline_mode: true, theme: 'fudatomo', reduce_motion: false, large_text: false, show_furigana: true,
      skip_prerequisites: false, adaptive_enabled: true, session_mode: 'standard',
    },
    decks,
    cards,
    progress: [],
    active_session: null,
    plan: {
      date: '2026-01-01',
      capacity: { capacity: 80, band: 'optimal', accuracy_score: 80, speed_score: 80, retention_score: 80, workload_score: 80, consistency_score: 80, review_capacity: 100, overdue_recovery_cap: 0, pressure: 0.2, explanations: [] },
      band: 'optimal',
      band_label: 'Zona ottimale',
      budget: { decks: [{ slug: 'hiragana', base: 2, budget: 2, multiplier: 1, reason: '' }, { slug: 'vocabolario', base: 1, budget: 1, multiplier: 1, reason: '' }], decisions: [], day_mode: 'standard', reviews_first: false, multiplier: 1 },
      day_mode: 'standard',
      new_used_today: {},
      explanations: [],
      decisions: [],
    },
    stats: { total_reviews: 0, accuracy: 0, retention: 0, avg_response_ms: 0, avg_stability: 0, matured_ratio: 0, reviews_today: 0, due_today: 0, overdue: 0, new_learned: 0, known_existing: 0, active_days_7: 0, active_days_14: 0 },
    kana_combinations: [
      { id: 'combo-hiragana-きゃ', script: 'hiragana', base_component_id: 'comp-hiragana-き', small_component_id: 'comp-hiragana-ゃ', result: 'きゃ', romaji: 'kya', card_id: 'hiragana-きゃ', sort_order: 0 },
    ],
    kana_components: [
      { id: 'comp-hiragana-き', script: 'hiragana', char: 'き', romaji: 'ki', kind: 'base', card_id: 'hiragana-き', unlocked_by_default: 0 },
      { id: 'comp-hiragana-ゃ', script: 'hiragana', char: 'ゃ', romaji: 'ya', kind: 'small', card_id: 'hiragana-ゃ', unlocked_by_default: 0 },
    ],
    breaks: [],
  };
}
