import { useState } from 'react';
import { onRovingKey } from '../utils/rovingKeys';
import { useStats } from '../hooks/useStats';
import { DailyBars, HBar } from '../components/ui/ProgressRing';
import { Disclosure } from '../components/ui/Disclosure';
import { IconInfo, IconTarget, IconShield, IconClock, IconLeaf, IconTrending } from '../components/ui/Icons';
import { formatDuration, formatPercent, formatSeconds } from '../utils/format';

type Tab = 'overview' | 'performance' | 'evolution';

/**
 * Statistiche — prestazioni e qualità della memoria: accuratezza, tempi,
 * ritenzione, distribuzioni e andamento della Learning Capacity.
 * L'evoluzione dei contenuti e la costanza vivono in Progressi.
 */
export function Stats() {
  const { stats, error } = useStats();
  const [tab, setTab] = useState<Tab>('overview');

  const s = stats?.summary;
  const hasData = !!s && s.total_reviews > 0;
  const ratings = stats?.ratings;
  const ratingTotal = ratings ? Math.max(1, ratings.again + ratings.hard + ratings.good + ratings.easy) : 1;
  const diffs = stats?.difficulty_distribution ?? [];
  const maxDiff = Math.max(1, ...diffs.map((d) => d.count));
  const metrics = stats?.adaptive_metrics ?? [];
  const capacitySeries = metrics.map((m) => ({ date: m.date, reviews: Math.round(m.capacity) }));
  const trendSeries = metrics.map((m) => ({
    date: m.date,
    reviews: Math.round(m.accuracy * 100),
    secondary: Math.round(m.retention * 100),
  }));

  return (
    <div className="page page-narrow">
      <header className="masthead">
        <div className="masthead-left">
          <span className="kicker">統計 · Statistiche</span>
          <h1>Statistiche</h1>
        </div>
        <span className="seal rotate" aria-hidden="true">統</span>
      </header>

      {error && (
        <div className="info-banner warn" style={{ marginBottom: 12 }}>
          <IconInfo size={18} />
          <span>Statistiche complete disponibili online; offline restano i dati essenziali salvati.</span>
        </div>
      )}

      <div className="seg-tabs" role="tablist" onKeyDown={onRovingKey} aria-label="Sezioni delle statistiche">
        {(
          [
            ['overview', 'Panoramica'],
            ['performance', 'Prestazioni'],
            ['evolution', 'Evoluzione'],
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
                <IconTarget size={19} />
              </span>
              <span className="grow">
                <span className="num">{hasData ? formatPercent(s!.accuracy) : '—'}</span>
                <span className="lbl">Accuratezza{s ? ` · ${s.total_reviews} ripetizioni` : ''}</span>
              </span>
            </div>
            <div className="stat-row">
              <span className="icon-disc green" aria-hidden="true">
                <IconShield size={19} />
              </span>
              <span className="grow">
                <span className="num">{hasData ? formatPercent(s!.retention) : '—'}</span>
                <span className="lbl">Ritenzione: quanto ricordi al ripasso</span>
              </span>
            </div>
            <div className="stat-row">
              <span className="icon-disc gold" aria-hidden="true">
                <IconClock size={19} />
              </span>
              <span className="grow">
                <span className="num">{s ? formatSeconds(s.avg_response_ms) : '—'}</span>
                <span className="lbl">Tempo medio di risposta</span>
              </span>
            </div>
            <div className="stat-row">
              <span className="icon-disc" aria-hidden="true">
                <IconLeaf size={19} />
              </span>
              <span className="grow">
                <span className="num">{hasData ? `${s!.avg_stability.toFixed(1).replace('.', ',')} giorni` : '—'}</span>
                <span className="lbl">Stabilità: quanto dura in media un ricordo</span>
              </span>
            </div>
          </div>

          {s && (
            <div style={{ marginTop: 12 }}>
              <Disclosure title="Altri dati" subtitle="Stabilità mediana, errori, attività di oggi">
                <div className="kv-grid">
                  <div className="kv">
                    <div className="k">Stabilità mediana</div>
                    <div className="v">{s.median_stability.toFixed(1).replace('.', ',')} g</div>
                  </div>
                  <div className="kv">
                    <div className="k">Errori totali («Ancora»)</div>
                    <div className="v">{ratings?.again ?? 0}</div>
                  </div>
                  <div className="kv">
                    <div className="k">Ripetizioni oggi</div>
                    <div className="v">{s.reviews_today}</div>
                  </div>
                  <div className="kv">
                    <div className="k">Tempo oggi</div>
                    <div className="v">{formatDuration(s.time_today_ms)}</div>
                  </div>
                </div>
              </Disclosure>
            </div>
          )}
        </>
      )}

      {tab === 'performance' && (
        <>
          <div className="card" style={{ marginTop: 14 }}>
            <div className="row-between" style={{ marginBottom: 10 }}>
              <strong style={{ fontFamily: 'var(--font-display)', fontSize: '1.05rem' }}>Distribuzione delle valutazioni</strong>
              {ratings && <span className="tiny">{ratings.again + ratings.hard + ratings.good + ratings.easy} risposte</span>}
            </div>
            {ratings ? (
              <div className="hbar-list">
                <HBar label="Ancora" value={ratings.again} max={ratingTotal} suffix={formatPercent(ratings.again / ratingTotal)} tone="linear-gradient(90deg,#e37a6c,#b04136)" />
                <HBar label="Difficile" value={ratings.hard} max={ratingTotal} suffix={formatPercent(ratings.hard / ratingTotal)} tone="linear-gradient(90deg,#e9b06a,#dd8540)" />
                <HBar label="Bene" value={ratings.good} max={ratingTotal} suffix={formatPercent(ratings.good / ratingTotal)} />
                <HBar label="Facile" value={ratings.easy} max={ratingTotal} suffix={formatPercent(ratings.easy / ratingTotal)} tone="linear-gradient(90deg,#b9cc8b,#8a9a55)" />
              </div>
            ) : (
              <p className="muted">Ancora nessuna valutazione registrata.</p>
            )}
            <p className="tiny" style={{ marginTop: 8 }}>
              Un errore ripetuto riduce la stabilità della carta: il motore le dà priorità nella sessione successiva.
            </p>
          </div>

          {diffs.length > 0 && (
            <div style={{ marginTop: 12 }}>
              <Disclosure title="Difficoltà delle carte" subtitle="Distribuzione del parametro di difficoltà (1–5)">
                <div className="hbar-list">
                  {diffs.map((d) => (
                    <HBar key={d.label} label={d.label} value={d.count} max={maxDiff} suffix={String(d.count)} />
                  ))}
                </div>
              </Disclosure>
            </div>
          )}
        </>
      )}

      {tab === 'evolution' && (
        <>
          {metrics.length > 0 ? (
            <>
              <div className="card" style={{ marginTop: 14 }}>
                <div className="row-between" style={{ marginBottom: 8 }}>
                  <strong style={{ fontFamily: 'var(--font-display)', fontSize: '1.05rem' }}>Capacità di apprendimento nel tempo</strong>
                  <span className="tiny">{metrics.length} {metrics.length === 1 ? 'giorno' : 'giorni'}</span>
                </div>
                <DailyBars data={capacitySeries} valueKey="reviews" label="Capacità di apprendimento per giorno" />
              </div>
              <div style={{ marginTop: 12 }}>
                <Disclosure title="Accuratezza e ritenzione" subtitle="Andamento giornaliero negli ultimi giorni registrati">
                  <div className="tiny" style={{ marginBottom: 4 }}>Accuratezza (%)</div>
                  <DailyBars data={trendSeries} valueKey="reviews" label="Accuratezza per giorno" />
                  <div className="tiny" style={{ marginTop: 12, marginBottom: 4 }}>Ritenzione (%)</div>
                  <DailyBars data={trendSeries} valueKey="secondary" label="Ritenzione per giorno" />
                </Disclosure>
              </div>
              <p className="tiny" style={{ marginTop: 12, padding: '0 4px', display: 'flex', gap: 6, alignItems: 'center' }}>
                <IconTrending size={15} style={{ color: 'var(--peach)' }} /> Serie giornaliere registrate dal motore adattivo.
              </p>
            </>
          ) : (
            <div className="card" style={{ marginTop: 14 }}>
              <div className="empty">
                <div className="glyph">潮</div>
                <p>Nessuna serie storica ancora: comparirà dopo qualche giorno di studio.</p>
              </div>
            </div>
          )}
        </>
      )}
    </div>
  );
}
