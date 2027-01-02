import { useMemo, useState } from 'react';
import { onRovingKey } from '../utils/rovingKeys';
import { useNavigate } from 'react-router-dom';
import { useStore } from '../app/store';
import { DeckCover, type DeckCoverKind } from '../components/ui/Landscape';
import { IconChevronRight, IconLock, IconSearch, IconX } from '../components/ui/Icons';
import { deckIcons, deckJp } from '../utils/format';

type Filter = 'all' | 'active' | 'locked';

export function Decks() {
  const boot = useStore((s) => s.boot)!;
  const updateSettings = useStore((s) => s.updateSettings);
  const navigate = useNavigate();
  const [filter, setFilter] = useState<Filter>('all');
  const [searchOpen, setSearchOpen] = useState(false);
  const [query, setQuery] = useState('');
  const budgets = new Map(boot.plan.budget.decks.map((d) => [d.slug, d]));
  const anyLocked = boot.decks.some((d) => !d.unlocked);
  const hintKey = `fudatomo:hide-prereq-hint:${boot.user.id}`;
  const [hintHidden, setHintHidden] = useState(() => localStorage.getItem(hintKey) === '1');

  const decks = useMemo(() => {
    return boot.decks.filter((d) => {
      if (filter === 'active' && !d.unlocked) return false;
      if (filter === 'locked' && d.unlocked) return false;
      if (query.trim()) {
        const q = query.toLowerCase();
        return (
          d.name.toLowerCase().includes(q) ||
          d.description.toLowerCase().includes(q) ||
          (deckJp[d.slug] ?? '').includes(query.trim())
        );
      }
      return true;
    });
  }, [boot.decks, filter, query]);

  return (
    <div className="page page-narrow">
      <div className="row-between" style={{ marginBottom: 12 }}>
        <h1 style={{ fontSize: '2.2rem' }}>Mazzi</h1>
        <button
          className="icon-btn"
          onClick={() => {
            setSearchOpen((v) => !v);
            if (searchOpen) setQuery('');
          }}
          aria-label={searchOpen ? 'Chiudi ricerca' : 'Cerca nei mazzi'}
          aria-expanded={searchOpen}
        >
          {searchOpen ? <IconX size={20} /> : <IconSearch size={20} />}
        </button>
      </div>

      {searchOpen && (
        <div className="field" style={{ marginBottom: 10 }}>
          <label htmlFor="deck-search" className="visually-hidden">Cerca nei mazzi</label>
          <input
            id="deck-search"
            className="input"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Cerca un mazzo o ひらがな…"
            autoFocus
            autoComplete="off"
          />
        </div>
      )}

      <div className="seg-tabs" role="tablist" onKeyDown={onRovingKey} aria-label="Filtra i mazzi">
        {(
          [
            ['all', 'Tutti'],
            ['active', 'Attivi'],
            ['locked', 'Bloccati'],
          ] as const
        ).map(([v, label]) => (
          <button key={v} type="button" role="tab" aria-selected={filter === v} tabIndex={filter === v ? 0 : -1} className={`seg-tab ${filter === v ? 'active' : ''}`} onClick={() => setFilter(v)}>
            {label}
          </button>
        ))}
      </div>

      {anyLocked && !hintHidden && !boot.settings.skip_prerequisites && filter !== 'locked' && (
        <div className="info-banner" style={{ marginTop: 12 }}>
          <IconLock size={18} />
          <div className="grow">
            <span>I mazzi si sbloccano con i prerequisiti. Se conosci già i contenuti di base puoi saltarli esplicitamente.</span>
            <div>
              <button className="btn btn-outline btn-sm" style={{ marginTop: 8 }} onClick={() => updateSettings({ skip_prerequisites: true })}>
                Salta i prerequisiti
              </button>
            </div>
          </div>
          <button
            type="button"
            className="banner-close"
            aria-label="Nascondi avviso"
            onClick={() => {
              localStorage.setItem(hintKey, '1');
              setHintHidden(true);
            }}
          >
            <IconX size={18} />
          </button>
        </div>
      )}

      <div className="deck-banners" style={{ marginTop: 14 }}>
        {decks.map((deck) => {
          const total = Math.max(1, deck.counts.base_cards || deck.counts.total_cards);
          // include anche ciò che conoscevi già prima dell'app
          const learned = Math.min(total, deck.counts.learned_new + deck.counts.known_existing + deck.counts.placement);
          const pct = Math.min(100, Math.round((learned / total) * 100));
          const b = budgets.get(deck.slug);
          const remainingNew = b ? Math.max(0, b.budget - (boot.plan.new_used_today[deck.slug] ?? 0)) : 0;
          const kind = (['hiragana', 'katakana', 'vocabolario', 'grammatica'].includes(deck.slug)
            ? deck.slug
            : 'hiragana') as DeckCoverKind;
          return (
            <button
              key={deck.slug}
              type="button"
              className={`deck-banner ${deck.unlocked ? '' : 'locked'}`}
              onClick={() => navigate(`/mazzi/${deck.slug}`)}
              aria-label={`${deck.name}: ${deck.unlocked ? `${learned} apprese su ${total}, ${remainingNew} nuove oggi` : deck.unlock_reason}`}
            >
              <DeckCover kind={kind} />
              <span className="banner-body">
                <span className="banner-top">
                  {deck.unlocked ? (
                    <span className="glyph" aria-hidden="true">{deckIcons[deck.slug]}</span>
                  ) : (
                    <span className="glyph lock" aria-hidden="true"><IconLock size={15} /></span>
                  )}
                  <span className="banner-name">
                    {deck.name}
                    <span className="jp" aria-hidden="true">{deckJp[deck.slug]}</span>
                  </span>
                </span>
                {deck.unlocked ? (
                  <>
                    <span className="banner-counts">
                      {learned} / {total}
                      <small>· {deck.counts.due} da ripetere · {remainingNew} {remainingNew === 1 ? 'nuova' : 'nuove'} oggi</small>
                    </span>
                    <span className="progress-bar" aria-hidden="true">
                      <span style={{ width: `${pct}%` }} />
                    </span>
                  </>
                ) : (
                  <span className="banner-reason">{deck.unlock_reason}</span>
                )}
              </span>
              <IconChevronRight size={18} className="chev" aria-hidden="true" />
            </button>
          );
        })}
        {decks.length === 0 && (
          <div className="card">
            <div className="empty">
              <div className="glyph">空</div>
              <p>Nessun mazzo corrisponde al filtro.</p>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
