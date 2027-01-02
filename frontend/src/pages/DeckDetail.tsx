import { useMemo, useState } from 'react';
import { onRovingKey } from '../utils/rovingKeys';
import { Link, useParams, useNavigate } from 'react-router-dom';
import { useStore } from '../app/store';
import { cardExtra } from '../features/study/engine';
import { deckIcons, deckJp, stageLabels } from '../utils/format';
import { NumberStepper } from '../components/ui/NumberStepper';
import { DeckCover, type DeckCoverKind } from '../components/ui/Landscape';
import { IconArrowLeft, IconLock, IconPlay, IconPen } from '../components/ui/Icons';
import type { Card, CardProgress } from '../types';

export function DeckDetail() {
  const { slug = '' } = useParams();
  const navigate = useNavigate();
  const boot = useStore((s) => s.boot)!;
  const updateSettings = useStore((s) => s.updateSettings);
  const toast = useStore((s) => s.toast);
  const [query, setQuery] = useState('');
  const [limit, setLimit] = useState(60);

  const deck = boot.decks.find((d) => d.slug === slug);
  const progressMap = useMemo(() => {
    const m = new Map<string, CardProgress>();
    for (const p of boot.progress) {
      const key = `${p.card_id}|${p.direction}`;
      m.set(key, p);
    }
    return m;
  }, [boot.progress]);

  const cards = useMemo(
    () => boot.cards.filter((c) => c.deck_id === deck?.id).sort((a, b) => a.sort_order - b.sort_order || a.id.localeCompare(b.id)),
    [boot.cards, deck?.id],
  );

  if (!deck) {
    return (
      <div className="page page-narrow">
        <div className="empty">
          <div className="glyph">?</div>
          <p>Mazzo non trovato.</p>
          <Link to="/mazzi" className="btn btn-outline">Torna ai mazzi</Link>
        </div>
      </div>
    );
  }

  const filtered = cards.filter((c) => {
    if (!query.trim()) return true;
    const q = query.toLowerCase();
    const extra = cardExtra(c);
    return (
      c.front.toLowerCase().includes(q) ||
      c.back.toLowerCase().includes(q) ||
      c.reading.toLowerCase().includes(q) ||
      String(extra.category ?? '').toLowerCase().includes(q) ||
      String(extra.pos ?? '').toLowerCase().includes(q)
    );
  });
  const visible = filtered.slice(0, limit);
  const combos = cards.filter((c) => c.kind === 'kana_combination');

  const stageOf = (card: Card): string => {
    const dirs = card.kind === 'vocab' ? ['jp_it', 'it_jp'] : ['default'];
    const states = dirs.map((d) => progressMap.get(`${card.id}|${d}`)).filter(Boolean) as CardProgress[];
    if (!states.length) return 'new';
    const main = states[0];
    if (main.state === 'review') return main.stability >= 21 ? 'mature' : 'consolidating';
    return main.state;
  };

  const writingDeck = boot.settings.writing_enabled && boot.settings.writing_decks.includes(slug);

  return (
    <div className="page page-narrow">
      <div className="page-header">
        <button className="icon-btn" onClick={() => (window.history.state?.idx > 0 ? navigate(-1) : navigate('/mazzi'))} aria-label="Indietro">
          <IconArrowLeft size={20} />
        </button>
        <div className="grow">
          <h1>
            {deck.name} <span className="jp" style={{ fontSize: '1rem', color: 'var(--text-2)', fontWeight: 500 }}>{deckJp[slug]}</span>
          </h1>
        </div>
      </div>

      <div className={`deck-cover-hero ${deck.unlocked ? '' : 'locked'}`}>
        <DeckCover kind={(['hiragana', 'katakana', 'vocabolario', 'grammatica'].includes(slug) ? slug : 'hiragana') as DeckCoverKind} />
        <span className="glyph jp" aria-hidden="true">{deckIcons[slug]}</span>
        <span className="desc">{deck.description}</span>
      </div>

      {deck.unlocked && (
        <div style={{ margin: '14px 0' }}>
          <button
            className="btn btn-primary btn-lg btn-block"
            onClick={() => {
              if (cards.length === 0) {
                toast('Questo mazzo non ha carte.', 'info');
                return;
              }
              navigate('/studio', { state: { decks: [deck.slug] } });
            }}
          >
            <IconPlay size={20} /> Studia {deck.name}
          </button>
        </div>
      )}
      <div className="kv-grid">
        <div className="kv">
          <div className="k">Apprese con Fudatomo</div>
          <div className="v">{deck.counts.learned_new}</div>
        </div>
        <div className="kv">
          <div className="k">Già conosciute</div>
          <div className="v">{deck.counts.known_existing + deck.counts.placement}</div>
        </div>
        <div className="kv">
          <div className="k">Da ripetere</div>
          <div className="v">{deck.counts.due}</div>
        </div>
        <div className="kv">
          <div className="k">Mature (≥ 21 giorni)</div>
          <div className="v">{deck.counts.matured}</div>
        </div>
      </div>

      {!deck.unlocked && (
        <div className="info-banner warn" style={{ marginTop: 14 }}>
          <IconLock size={18} />
          <div className="grow">
            <span>{deck.unlock_reason}</span>
            <div>
              <button className="btn btn-outline btn-sm" style={{ marginTop: 8 }} onClick={() => updateSettings({ skip_prerequisites: true })}>
                Salta i prerequisiti
              </button>
            </div>
          </div>
        </div>
      )}

      <div className="section">
        <div className="section-title">Configurazione del mazzo</div>
        <div className="card stack">
          <div className="field" style={{ marginBottom: 0 }}>
            <label>Nuove carte al giorno per {deck.name}</label>
            <NumberStepper
              label={`Nuove carte al giorno per ${deck.name}`}
              value={(boot.settings.new_cards_per_day as unknown as Record<string, number>)[slug] ?? 0}
              min={0}
              max={deck.kind === 'vocab' ? 200 : 100}
              presets={deck.kind === 'vocab' ? [5, 10, 20, 30] : [1, 3, 5, 10]}
              onChange={(v) =>
                void updateSettings({ new_cards_per_day: { ...boot.settings.new_cards_per_day, [slug]: v } })
              }
            />
            <span className="hint">Il motore adattivo può ridurle o aumentarle gradualmente (max +1 al giorno per mazzo).</span>
          </div>

          {deck.kind === 'vocab' && (
            <>
              <div className="field" style={{ marginBottom: 0 }}>
                <label>Direzioni di studio del vocabolario</label>
                <div className="segmented" role="radiogroup" onKeyDown={onRovingKey} aria-label="Direzioni del vocabolario">
                  {(
                    [
                      ['jp_it', 'Giapponese → Italiano'],
                      ['it_jp', 'Italiano → Giapponese'],
                      ['both', 'Entrambe'],
                    ] as const
                  ).map(([v, label]) => (
                    <button
                      key={v}
                      type="button"
                      className={boot.settings.vocab_direction_mode === v ? 'active' : ''}
                      role="radio"
                      aria-checked={boot.settings.vocab_direction_mode === v} tabIndex={boot.settings.vocab_direction_mode === v ? 0 : -1}
                      onClick={() => updateSettings({ vocab_direction_mode: v })}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>
              {boot.settings.vocab_direction_mode === 'both' && (
                <div>
                  <label htmlFor="deck-share" className="label">
                    Distribuzione: {boot.settings.vocab_jp_it_share}% giapponese → italiano
                  </label>
                  <input
                    id="deck-share"
                    type="range"
                    min={10}
                    max={90}
                    step={5}
                    value={boot.settings.vocab_jp_it_share}
                    onChange={(e) => updateSettings({ vocab_jp_it_share: Number(e.target.value) })}
                  />
                  <p className="tiny">
                    Conoscere una parola in una direzione non significa conoscerla nell'altra: ogni direzione ha progressi,
                    difficoltà e pianificazione indipendenti.
                  </p>
                </div>
              )}
              <div className="toggle-row" style={{ paddingBottom: 0 }}>
                <div className="toggle-text">
                  <strong>
                    <IconPen size={15} style={{ verticalAlign: '-2px', marginRight: 4 }} />
                    Scrittura per questo mazzo
                  </strong>
                  <span>Richiedi la risposta scritta (italiano → giapponese), con tastiera giapponese o romaji.</span>
                  {writingDeck && boot.settings.vocab_direction_mode === 'jp_it' && (
                    <span>Per esercitarti scegli la direzione «Italiano → Giapponese» o «Entrambe».</span>
                  )}
                </div>
                <button
                  type="button"
                  role="switch"
                  aria-checked={writingDeck}
                  aria-label="Scrittura per questo mazzo"
                  className={`switch ${writingDeck ? 'on' : ''}`}
                  onClick={() => {
                    const next = writingDeck
                      ? boot.settings.writing_decks.filter((s) => s !== slug)
                      : [...new Set([...boot.settings.writing_decks, slug])];
                    void updateSettings(writingDeck ? { writing_decks: next } : { writing_decks: next, writing_enabled: true });
                  }}
                />
              </div>
            </>
          )}
        </div>
      </div>

      {deck.kind === 'kana' && (
        <div className="section">
          <div className="section-title">Combinazioni dinamiche</div>
          <div className="card stack">
            <p className="muted" style={{ fontSize: '0.9rem' }}>
              Le combinazioni non vengono create tutte a priori: una combinazione come みゃ diventa disponibile solo quando
              conosci entrambi i componenti (み e ゃ). Sbloccate: {deck.counts.combinations_unlocked} su{' '}
              {deck.counts.combinations_total}.
            </p>
            <p className="tiny">Bordo pieno: già in studio. Bordo tratteggiato: non ancora iniziata.</p>
            {combos.length > 0 && (
              <div className="chip-list" aria-label="Combinazioni kana">
                {combos.slice(0, 80).map((c) => {
                  const st = stageOf(c);
                  return (
                    <span
                      key={c.id}
                      className={`chip combo ${st === 'new' ? 'locked' : 'active'}`}
                      title={`${c.front} · ${c.back} · ${stageLabels[st] ?? st}`}
                    >
                      <span className="jp">{c.front}</span>
                      <span className="tiny">{c.back}</span>
                    </span>
                  );
                })}
              </div>
            )}
          </div>
        </div>
      )}

      <div className="section">
        <div className="section-title">
          <span>Carte ({cards.length})</span>
        </div>
        <input
          className="input"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder={`Cerca in ${deck.name.toLowerCase()}…`}
          aria-label="Cerca carte"
        />
        <div className="list card-list" style={{ marginTop: 10 }}>
          {visible.map((card) => {
            const extra = cardExtra(card);
            const st = stageOf(card);
            return (
              <div key={card.id} className="list-item">
                <div className="grow" style={{ minWidth: 0 }}>
                  <div className="title jp" style={{ fontSize: card.kind === 'kana' ? '1.35rem' : '1.02rem' }}>
                    {card.front}
                    {card.kind === 'vocab' && card.reading && card.reading !== card.front && (
                      <span className="tiny jp" style={{ marginLeft: 8, fontSize: '0.85rem' }}>
                        {card.reading}
                      </span>
                    )}
                  </div>
                  <div className="sub">
                    {card.kind === 'vocab'
                      ? `${card.back}${extra.pos ? ` · ${String(extra.pos)}` : ''}`
                      : card.kind === 'grammar'
                        ? card.back
                        : card.back}
                  </div>
                </div>
                <span className={`badge ${st === 'mature' ? 'badge-sage' : st === 'new' ? '' : st === 'learning' || st === 'relearning' ? 'badge-amber' : 'badge-lavender'}`}>
                  {stageLabels[st] ?? st}
                </span>
              </div>
            );
          })}
        </div>
        {filtered.length > limit && (
          <button className="btn btn-outline btn-block" style={{ marginTop: 10 }} onClick={() => setLimit((l) => l + 100)}>
            Mostra altre ({filtered.length - limit})
          </button>
        )}
        {filtered.length === 0 && <p className="tiny" style={{ marginTop: 10 }}>Nessuna carta trovata.</p>}
      </div>

    </div>
  );
}
