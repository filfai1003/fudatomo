import { useCallback, useEffect, useMemo, useState } from 'react';
import { onRovingKey } from '../utils/rovingKeys';
import { useStore } from '../app/store';
import { usePlan } from '../hooks/usePlan';
import * as api from '../api';
import { Disclosure } from '../components/ui/Disclosure';
import {
  IconCalendar,
  IconInfo,
  IconPlus,
  IconTrash,
  IconBrain,
  IconClock,
} from '../components/ui/Icons';
import {
  breakKindLabels,
  dayModeLabels,
  deckNames,
  formatDateIt,
  formatMinutes,
  todayISO,
  weekdayIt,
} from '../utils/format';

const DECK_ORDER = ['hiragana', 'katakana', 'vocabolario', 'grammatica'] as const;
const orderedBudget = (b: Record<string, number>) =>
  DECK_ORDER.map((k) => [k, b[k] ?? 0] as const).filter(([, n]) => n > 0);

const MODE_BADGE: Record<string, string> = {
  standard: 'badge-lavender',
  light: 'badge-amber',
  pause: 'badge-danger',
  intensive: 'badge-pink',
};

/** Piano di studio — panoramica settimanale visuale; configurazione ed engine in pannelli espandibili. */
export function Plan() {
  const boot = useStore((s) => s.boot)!;
  const online = useStore((s) => s.online);
  const toast = useStore((s) => s.toast);
  const refreshBootstrap = useStore((s) => s.refreshBootstrap);
  const { plan, loading, reload } = usePlan();
  const [selected, setSelected] = useState<string | null>(null);
  const [kind, setKind] = useState('light_day');
  const [startsOn, setStartsOn] = useState(todayISO());
  const [endsOn, setEndsOn] = useState(todayISO());
  const [note, setNote] = useState('');

  useEffect(() => {
    void reload();
  }, [reload, boot.breaks.length]);

  const today = todayISO();
  const days = plan?.days ?? [];
  const selectedDate = useMemo(() => {
    if (selected && days.some((d) => d.date === selected)) return selected;
    if (days.some((d) => d.date === today)) return today;
    return days[0]?.date ?? null;
  }, [selected, days, today]);
  const day = days.find((d) => d.date === selectedDate) ?? null;
  const maxLoad = Math.max(1, ...days.map((d) => d.load_minutes));
  const todayDay = days.find((d) => d.date === today) ?? null;

  const week = useMemo(() => {
    const newTotal = days.reduce((sum, d) => sum + Object.values(d.new_budget).reduce((a, b) => a + b, 0), 0);
    const reviews = days.reduce((sum, d) => sum + d.reviews_estimated, 0);
    const minutes = days.reduce((sum, d) => sum + d.load_minutes, 0);
    return { newTotal, reviews, minutes };
  }, [days]);

  const load = useCallback(async () => {
    await reload();
  }, [reload]);

  async function addBreak(starts: string, ends: string, k: string, n = '') {
    if (!online) {
      toast('Le pause programmate si gestiscono online: riprova quando sei connesso.', 'info');
      return;
    }
    try {
      await api.createBreak({ starts_on: starts, ends_on: ends, kind: k, note: n });
      toast('Giornata speciale salvata nel piano.', 'success');
      setNote('');
      await refreshBootstrap();
      await load();
    } catch (e) {
      toast(e instanceof Error ? e.message : 'Errore nel salvataggio', 'error');
    }
  }

  async function removeBreak(id: string) {
    const removed = boot.breaks.find((b) => b.id === id);
    try {
      await api.deleteBreak(id);
      if (removed) {
        toast('Giornata speciale eliminata.', 'success', {
          action: { label: 'Annulla', run: () => void addBreak(removed.starts_on, removed.ends_on, removed.kind, removed.note ?? '') },
        });
      }
      await refreshBootstrap();
      await load();
    } catch (e) {
      toast(e instanceof Error ? e.message : 'Errore', 'error');
    }
  }

  const decisions = plan?.decisions ?? boot.plan.decisions;
  const explanations = plan?.explanations ?? boot.plan.explanations;

  return (
    <div className="page page-narrow">
      <header className="masthead">
        <div className="masthead-left">
          <span className="kicker">けいかく · Piano di studio</span>
          <h1>Piano di studio</h1>
        </div>
        <span className="seal rotate" aria-hidden="true">計</span>
      </header>

      {online && !plan ? (
        <div className="card" style={{ marginTop: 4 }}>
          <div className="empty">
            <IconCalendar size={28} />
            <p>{loading ? 'Caricamento del piano…' : 'Piano non disponibile al momento.'}</p>
          </div>
        </div>
      ) : !online ? (
        <div className="card" style={{ marginTop: 4 }}>
          <div className="row-between" style={{ marginBottom: 10 }}>
            <strong style={{ fontFamily: 'var(--font-display)', fontSize: '1.05rem' }}>Oggi</strong>
            <span className="badge">{boot.plan.band_label}</span>
          </div>
          <p className="muted" style={{ fontSize: '0.9rem' }}>
            Offline: il calendario dettagliato è disponibile online. Nuove carte di oggi:{' '}
            {boot.plan.budget.decks.map((d) => `${deckNames[d.slug] ?? d.slug} ${d.budget}`).join(' · ')}.
          </p>
        </div>
      ) : (
        <>
          {/* Riepilogo sintetico di oggi e della settimana */}
          <div className="card" style={{ marginTop: 4 }}>
            <div className="row-between" style={{ marginBottom: 10 }}>
              <strong style={{ fontFamily: 'var(--font-display)', fontSize: '1.05rem' }}>Oggi</strong>
              {todayDay && todayDay.day_mode !== 'standard' && (
                <span className={`badge ${MODE_BADGE[todayDay.day_mode] ?? 'badge-lavender'}`}>{dayModeLabels[todayDay.day_mode] ?? todayDay.day_mode}</span>
              )}
            </div>
            <div className="summary-facts">
              <div className="summary-fact">
                <span className="v">{todayDay ? Object.values(todayDay.new_budget).reduce((a, b) => a + b, 0) : 0}</span>
                <span className="l">Nuove carte</span>
              </div>
              <div className="summary-fact">
                <span className="v">{todayDay?.reviews_estimated ?? 0}</span>
                <span className="l">Ripetizioni</span>
              </div>
              <div className="summary-fact">
                <span className="v">{formatMinutes(todayDay?.load_minutes ?? 0)}</span>
                <span className="l">Carico stimato</span>
              </div>
            </div>
            <p className="tiny" style={{ textAlign: 'center', marginTop: 10 }}>
              Settimana: {week.newTotal} nuove · {week.reviews} ripetizioni · {formatMinutes(week.minutes)} di carico
            </p>
          </div>

          {/* Settimana visuale: 7 giorni selezionabili */}
          <div className="card" style={{ marginTop: 12 }}>
            <div className="row-between" style={{ marginBottom: 10 }}>
              <strong style={{ fontFamily: 'var(--font-display)', fontSize: '1.05rem' }}>Prossimi 7 giorni</strong>
              <span className="tiny">tocca un giorno</span>
            </div>
            <div className="week-strip" role="tablist" onKeyDown={onRovingKey} aria-label="Seleziona un giorno">
              {days.map((d) => {
                const newTotal = Object.values(d.new_budget).reduce((a, b) => a + b, 0);
                const h = Math.max(8, Math.round((d.load_minutes / maxLoad) * 100));
                return (
                  <button
                    key={d.date}
                    type="button"
                    role="tab"
                    aria-selected={d.date === selectedDate} tabIndex={d.date === selectedDate ? 0 : -1}
                    data-mode={d.day_mode}
                    className={`week-day ${d.date === selectedDate ? 'active' : ''} ${d.date === today ? 'today' : ''}`}
                    onClick={() => setSelected(d.date)}
                    aria-label={`${formatDateIt(d.date, true)}: ${newTotal} nuove, ${d.reviews_estimated} ripetizioni, ${formatMinutes(d.load_minutes)}${d.day_mode !== 'standard' ? `, ${dayModeLabels[d.day_mode] ?? d.day_mode}` : ''}`}
                  >
                    <span className="wd">{d.date === today ? 'Oggi' : weekdayIt(d.date).slice(0, 3)}</span>
                    <span className="dd">{d.date.slice(8)}</span>
                    <span className="load-track" aria-hidden="true">
                      <i style={{ height: `${h}%` }} />
                    </span>
                    <span className="mode-dot" aria-hidden="true" />
                  </button>
                );
              })}
            </div>

            <p className="tiny" style={{ marginTop: 8 }}>
              Altezza della barra: carico del giorno. Un pallino segnala una giornata speciale, descritta qui sotto quando la selezioni.
            </p>

            {day && (
              <div style={{ marginTop: 14, paddingTop: 12, borderTop: '1px solid var(--line)' }}>
                <div className="row-between wrap" style={{ marginBottom: 8 }}>
                  <strong style={{ fontFamily: 'var(--font-display)', fontSize: '1.02rem' }}>{formatDateIt(day.date, true)}</strong>
                  <span className="row" style={{ gap: 6 }}>
                    {day.day_mode !== 'standard' && (
                      <span className={`badge ${MODE_BADGE[day.day_mode] ?? 'badge-lavender'}`}>{dayModeLabels[day.day_mode] ?? day.day_mode}</span>
                    )}
                    {day.suggested_light_day && <span className="badge badge-sage">Giorno leggero suggerito</span>}
                  </span>
                </div>
                <div className="compact-list">
                  <div className="compact-row">
                    <IconPlus size={16} />
                    <span>
                      <strong>Nuove carte:</strong>{' '}
                      {orderedBudget(day.new_budget)
                        .map(([s, n]) => `${deckNames[s] ?? s} ${n}`)
                        .join(' · ') || 'nessuna'}
                    </span>
                  </div>
                  <div className="compact-row">
                    <IconClock size={16} />
                    <span><strong>Ripetizioni previste:</strong> {day.reviews_estimated} · <strong>carico:</strong> {formatMinutes(day.load_minutes)}</span>
                  </div>
                </div>
                {day.suggested_light_day && day.date !== today && (
                  <button className="btn btn-outline btn-sm" style={{ marginTop: 10 }} onClick={() => addBreak(day.date, day.date, 'light_day', 'Suggerito dal motore')}>
                    Rendi giornata leggera
                  </button>
                )}
              </div>
            )}
          </div>

          {/* Configurazione avanzata ed engine in pannelli dedicati */}
          <div className="section">
            <div className="section-title">Impostazioni del piano</div>

            <Disclosure title="Giornate speciali, pause e modalità" subtitle={`${boot.breaks.length} giornate programmate`}>
              <div className="stack">
                <div className="field" style={{ marginBottom: 0 }}>
                  <label htmlFor="break-kind">Tipo di giornata</label>
                  <select id="break-kind" className="input" value={kind} onChange={(e) => setKind(e.target.value)}>
                    <option value="light_day">Giornata leggera</option>
                    <option value="pause">Pausa programmata</option>
                    <option value="intensive">Modalità intensiva</option>
                    <option value="recovery">Recupero graduale</option>
                    <option value="limited_time">Tempo limitato</option>
                  </select>
                  <span className="hint">
                    Leggera: nuove carte dimezzate · Pausa: nessuna nuova carta · Intensiva: +30% · Recupero: arretrati distribuiti.
                  </span>
                </div>
                <div className="row" style={{ alignItems: 'flex-end', gap: 10 }}>
                  <div className="field grow" style={{ marginBottom: 0 }}>
                    <label htmlFor="break-start">Dal</label>
                    <input id="break-start" type="date" className="input" value={startsOn} min={today} onChange={(e) => {
                      setStartsOn(e.target.value);
                      if (endsOn < e.target.value) setEndsOn(e.target.value);
                    }} />
                  </div>
                  <div className="field grow" style={{ marginBottom: 0 }}>
                    <label htmlFor="break-end">Al</label>
                    <input id="break-end" type="date" className="input" value={endsOn} min={startsOn} onChange={(e) => setEndsOn(e.target.value)} />
                  </div>
                </div>
                <div className="field" style={{ marginBottom: 0 }}>
                  <label htmlFor="break-note">Nota (facoltativa)</label>
                  <input id="break-note" className="input" value={note} onChange={(e) => setNote(e.target.value)} placeholder="Es. viaggio, esami, riposo…" maxLength={160} />
                </div>
                <button className="btn btn-primary" disabled={!startsOn || !endsOn} onClick={() => addBreak(startsOn, endsOn < startsOn ? startsOn : endsOn, kind, note)}>
                  <IconPlus size={18} /> Aggiungi al piano
                </button>
                <p className="tiny">
                  Saltare giorni non azzera i progressi: le arretrate vengono distribuite gradualmente nei giorni successivi.
                </p>
                {boot.breaks.length > 0 && (
                  <div className="list">
                    {boot.breaks.map((b) => (
                      <div key={b.id} className="list-item">
                        <div className="grow">
                          <div className="title">{breakKindLabels[b.kind] ?? b.kind}</div>
                          <div className="sub">
                            {formatDateIt(b.starts_on)} → {formatDateIt(b.ends_on)}
                            {b.note ? ` · ${b.note}` : ''}
                          </div>
                        </div>
                        <button className="icon-btn" style={{ width: 40, height: 40 }} onClick={() => removeBreak(b.id)} aria-label="Elimina giornata speciale">
                          <IconTrash size={16} />
                        </button>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            </Disclosure>

            <Disclosure title="Motore adattivo" subtitle="Perché il piano è così, oggi">
              <div className="compact-list">
                {decisions.map((d, i) => (
                  <div key={i} className="compact-row">
                    <IconBrain size={16} />
                    <span><strong>{d.title}</strong> — {d.detail} <em style={{ fontStyle: 'normal', color: 'var(--peach)' }}>→ {d.impact}</em></span>
                  </div>
                ))}
                {explanations.map((e, i) => (
                  <div key={`e${i}`} className="compact-row">
                    <IconInfo size={16} />
                    <span><strong>{e.title}</strong> — {e.detail}</span>
                  </div>
                ))}
              </div>
            </Disclosure>

            <Disclosure title="Elenco dei prossimi 7 giorni" subtitle="Vista testuale completa">
              <div className="list">
                {days.map((d) => {
                  const newTotal = Object.values(d.new_budget).reduce((a, b) => a + b, 0);
                  return (
                    <div key={d.date} className="list-item">
                      <div className="grow">
                        <div className="title">{formatDateIt(d.date, true)}{d.date === today ? ' · Oggi' : ''}</div>
                        <div className="sub">
                          {newTotal} nuove · {d.reviews_estimated} ripetizioni · {formatMinutes(d.load_minutes)}
                          {d.day_mode !== 'standard' ? ` · ${dayModeLabels[d.day_mode] ?? d.day_mode}` : ''}
                        </div>
                      </div>
                    </div>
                  );
                })}
              </div>
            </Disclosure>
          </div>
        </>
      )}
    </div>
  );
}
