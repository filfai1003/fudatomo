import { useState } from 'react';
import { onRovingKey } from '../utils/rovingKeys';
import { Link } from 'react-router-dom';
import { useStore } from '../app/store';
import { useStats } from '../hooks/useStats';
import { DailyBars, HBar } from '../components/ui/ProgressRing';
import { ProgressHero, DeckCover, type DeckCoverKind } from '../components/ui/Landscape';
import { IconSparkle, IconFlame, IconInfo, IconBook, IconClock, IconLeaf, IconTarget } from '../components/ui/Icons';
import { deckNames, formatDuration, formatPercent } from '../utils/format';

type Tab = 'overview' | 'decks' | 'consistency';

/**
 * Progressi — l'evoluzione dell'apprendimento: contenuti acquisiti, conoscenze
 * consolidate, avanzamento dei mazzi e costanza. Le metriche di prestazione
 * (accuratezza, tempi, distribuzioni) vivono in Statistiche.
 */
export function Progress() {
  const boot = useStore((s) => s.boot)!;
  const { stats, error } = useStats();
  const [tab, setTab] = useState<Tab>('overview');

  const summary = stats?.summary ?? {
    total_reviews: boot.stats.total_reviews,
    accuracy: boot.stats.accuracy,
    retention: boot.stats.retention,
    avg_response_ms: boot.stats.avg_response_ms,
    avg_stability: boot.stats.avg_stability,
    median_stability: 0,
    matured_ratio: boot.stats.matured_ratio,
    reviews_today: boot.stats.reviews_today,
    time_today_ms: 0,
    total_study_time_ms: 0,
    new_learned: boot.stats.new_learned,
    known_existing: boot.stats.known_existing,
    due_today: boot.stats.due_today,
    overdue: boot.stats.overdue,
    vocabulary_matured: 0,
  };
  const streak = stats?.streak ?? {
    current: 0,
    longest: 0,
    active_days_7: boot.stats.active_days_7,
    active_days_14: boot.stats.active_days_14,
    weekly_frequency: boot.stats.active_days_7 / 7,
    consistency_score: boot.plan.capacity.consistency_score,
    note: '',
  };
  const daily = stats?.daily ?? [];
  const stages = stats?.stages;
  const stageTotal = stages
    ? Math.max(1, stages.new + stages.learning + stages.consolidating + stages.mature + stages.relearning)
    : 1;
  const deckRows = stats ? Object.values(stats.decks) : [];
  const displayedStreak = stats ? streak.current : boot.stats.active_days_7;

  return (
    <div className="page page-narrow">
      <header className="progress-header">
        <ProgressHero />
        <div className="ph-title">
          <span className="kicker">すすみ · Progressi</span>
          <h1>Progressi</h1>
          <span className="subtitle">L'evoluzione del tuo apprendimento.</span>
        </div>
      </header>

      {error && (
        <div className="info-banner warn" style={{ marginBottom: 12 }}>
          <IconInfo size={18} />
          <span>Sei offline: mostro i dati essenziali salvati sul dispositivo.</span>
        </div>
      )}

      <div className="seg-tabs" role="tablist" onKeyDown={onRovingKey} aria-label="Sezioni dei progressi">
        {(
          [
            ['overview', 'Panoramica'],
            ['decks', 'Mazzi'],
            ['consistency', 'Costanza'],
          ] as const
        ).map(([v, label]) => (
          <button key={v} type="button" role="tab" aria-selected={tab === v} tabIndex={tab === v ? 0 : -1} className={`seg-tab ${tab === v ? 'active' : ''}`} onClick={() => setTab(v)}>
            {label}
          </button>
        ))}
      </div>

      {tab === 'overview' && (
        <>
          <div className="stat-rows" style={{ marginTop: 14 }}>
            <div className="stat-row">
              <span className="icon-disc sun" aria-hidden="true">
                <IconBook size={19} />
              </span>
              <span className="grow">
                <span className="num">{summary.new_learned}</span>
                <span className="lbl">Appresi con Fudatomo</span>
              </span>
            </div>
            <div className="stat-row">
              <span className="icon-disc" aria-hidden="true">
                <IconSparkle size={19} />
              </span>
              <span className="grow">
                <span className="num">{summary.known_existing}</span>
                <span className="lbl">Già conosciuti prima dell'app</span>
              </span>
            </div>
            <div className="stat-row">
              <span className="icon-disc green" aria-hidden="true">
                <IconLeaf size={19} />
              </span>
              <span className="grow">
                <span className="num">{formatPercent(summary.matured_ratio)}</span>
                <span className="lbl">
                  Conoscenze mature{stages ? ` · ${stages.mature} carte` : ''}
                </span>
              </span>
            </div>
          </div>

          {stages && (
            <div className="card" style={{ marginTop: 12 }}>
              <div className="row-between" style={{ marginBottom: 10 }}>
                <strong style={{ fontFamily: 'var(--font-display)', fontSize: '1.05rem' }}>Stati delle conoscenze</strong>
              </div>
              <div className="hbar-list">
                <HBar label="Nuove" value={stages.new} max={stageTotal} />
                <HBar label="In apprendimento" value={stages.learning} max={stageTotal} />
                <HBar label="In consolidamento" value={stages.consolidating} max={stageTotal} />
                <HBar label="Mature (≥ 21 g)" value={stages.mature} max={stageTotal} tone="linear-gradient(90deg,#b9cc8b,#8a9a55)" />
                <HBar label="Da recuperare" value={stages.relearning} max={stageTotal} tone="linear-gradient(90deg,#f39268,#e8643f)" />
              </div>
            </div>
          )}

          <div className="card" style={{ marginTop: 12 }}>
            <div className="row-between" style={{ marginBottom: 8 }}>
              <strong style={{ fontFamily: 'var(--font-display)', fontSize: '1.05rem' }}>Attività (ultimi 30 giorni)</strong>
              <span className="tiny">{summary.reviews_today} oggi</span>
            </div>
            {daily.length > 0 ? (
              <>
                <DailyBars data={daily} valueKey="reviews" secondaryKey="new_learned" label="Ripetizioni e nuovi contenuti per giorno" />
                <p className="tiny" style={{ marginTop: 6 }}>Barra chiara: ripetizioni · barra scura: nuovi contenuti.</p>
              </>
            ) : (
              <p className="muted">Studia le prime carte per vedere il grafico dell'attività.</p>
            )}
          </div>
        </>
      )}

      {tab === 'decks' && (
        <div className="deck-banners" style={{ marginTop: 14 }}>
          {boot.decks.map((deck) => {
            const kind = (['hiragana', 'katakana', 'vocabolario', 'grammatica'].includes(deck.slug)
              ? deck.slug
              : 'hiragana') as DeckCoverKind;
            const stat = deckRows.find((d) => d.slug === deck.slug);
            return (
              <Link key={deck.slug} to={`/mazzi/${deck.slug}`} className={`deck-banner ${deck.unlocked ? '' : 'locked'}`}>
                <DeckCover kind={kind} />
                <span className="banner-body">
                  <span className="banner-top">
                    <span className="banner-name">{deckNames[deck.slug] ?? deck.name}</span>
                  </span>
                  <span className="banner-counts">
                    {!deck.unlocked ? 'Bloccato · ' : ''}
                    {stat ? `${stat.learned_new} apprese · ${stat.known_existing + stat.placement} già note · ${stat.mature} mature` : 'Nessun dato ancora'}
                  </span>
                </span>
              </Link>
            );
          })}
        </div>
      )}

      {tab === 'consistency' && (
        <>
          <div className="stat-rows" style={{ marginTop: 14 }}>
            <div className="stat-row">
              <span className="icon-disc sun" aria-hidden="true">
                <IconFlame size={19} />
              </span>
              <span className="grow">
                <span className="num">{displayedStreak} {displayedStreak === 1 ? 'giorno' : 'giorni'}</span>
                <span className="lbl">{stats ? 'di fila' : 'attivi negli ultimi 7'}</span>
              </span>
              <span className="trend">record {streak.longest}</span>
            </div>
            <div className="stat-row">
              <span className="icon-disc" aria-hidden="true">
                <IconTarget size={19} />
              </span>
              <span className="grow">
                <span className="num">{formatPercent(streak.weekly_frequency)}</span>
                <span className="lbl">Frequenza settimanale · {streak.active_days_7}/7 giorni</span>
              </span>
            </div>
            <div className="stat-row">
              <span className="icon-disc green" aria-hidden="true">
                <IconSparkle size={19} />
              </span>
              <span className="grow">
                <span className="num">{Math.round(streak.consistency_score)}/100</span>
                <span className="lbl">Regolarità · {streak.active_days_14}/14 giorni</span>
              </span>
            </div>
            <div className="stat-row">
              <span className="icon-disc gold" aria-hidden="true">
                <IconClock size={19} />
              </span>
              <span className="grow">
                <span className="num">{formatDuration(summary.total_study_time_ms)}</span>
                <span className="lbl">Tempo totale di studio</span>
              </span>
            </div>
          </div>
          <p className="tiny" style={{ marginTop: 12, padding: '0 4px' }}>
            La costanza pesa frequenza, tempo e regolarità: saltare un giorno non azzera nulla, il recupero è graduale.
          </p>
        </>
      )}
    </div>
  );
}
