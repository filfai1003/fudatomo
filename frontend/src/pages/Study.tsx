import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useLocation, useNavigate } from 'react-router-dom';
import { useStore } from '../app/store';
import * as api from '../api';
import { cardExtra, diagnoseKanaOffline, isVocab } from '../features/study/engine';
import { RatingStamps } from '../features/study/RatingStamps';
import { useSessionTimer } from '../features/study/useSessionTimer';
import { deckIcons, deckNames, directionLabels, formatDuration, nextIntervalPreview, ratingLabels } from '../utils/format';
import { NumberStepper } from '../components/ui/NumberStepper';
import { CardScene } from '../components/ui/Landscape';
import { Modal } from '../components/ui/Modal';
import {
  IconArrowLeft,
  IconCheck,
  IconClock,
  IconPen,
  IconPlay,
  IconX,
  IconRefresh,
  IconSparkle,
  IconInfo,
  IconGear,
} from '../components/ui/Icons';
import type { Card, KanaDiagnosis, QueueItem, SessionView, WritingResult } from '../types';

function isKanaKind(kind: string) {
  return kind === 'kana' || kind === 'kana_combination';
}

export function Study() {
  const navigate = useNavigate();
  const location = useLocation();
  const boot = useStore((s) => s.boot)!;
  const session = useStore((s) => s.session);
  const sessionIsLocal = useStore((s) => s.sessionIsLocal);
  const online = useStore((s) => s.online);
  const startSession = useStore((s) => s.startSession);
  const answer = useStore((s) => s.answer);
  const pauseSession = useStore((s) => s.pauseSession);
  const resumeSession = useStore((s) => s.resumeSession);
  const finishSession = useStore((s) => s.finishSession);
  const abandonSession = useStore((s) => s.abandonSession);
  const checkWriting = useStore((s) => s.checkWriting);
  const toast = useStore((s) => s.toast);
  const canUndo = useStore((s) => s.canUndo);
  const undoAnswer = useStore((s) => s.undoAnswer);

  const unlocked = useMemo(() => boot.decks.filter((d) => d.unlocked), [boot.decks]);
  const initialDecks: string[] = (location.state as { decks?: string[] } | null)?.decks ?? unlocked.map((d) => d.slug);

  // ---- Stato di configurazione sessione ----
  const [selectedDecks, setSelectedDecks] = useState<string[]>(initialDecks.filter((s) => unlocked.some((d) => d.slug === s)));
  const [mode, setMode] = useState<'standard' | 'light' | 'intensive' | 'limited'>(
    (boot.settings.session_mode as 'standard' | 'light' | 'intensive' | 'limited') || 'standard',
  );
  const [timeLimit, setTimeLimit] = useState(boot.settings.daily_minutes);
  const [includeEarly, setIncludeEarly] = useState(false);
  const [freeMode, setFreeMode] = useState(false);
  const [newExtra, setNewExtra] = useState(0);
  const [starting, setStarting] = useState(false);

  // ---- Stato della sessione attiva ----
  const [writingOn, setWritingOn] = useState(
    boot.settings.writing_enabled && boot.settings.writing_decks.includes('vocabolario'),
  );
  const [menuOpen, setMenuOpen] = useState(false);
  const [reveal, setReveal] = useState(false);
  const [input, setInput] = useState('');
  const [inputError, setInputError] = useState<string | null>(null);
  const [writingResult, setWritingResult] = useState<WritingResult | null>(null);
  const [kanaDiag, setKanaDiag] = useState<KanaDiagnosis | null>(null);
  const [busy, setBusy] = useState(false);
  const [confirmEnd, setConfirmEnd] = useState(false);
  const [confirmAbandon, setConfirmAbandon] = useState(false);
  const menuRef = useRef<HTMLDivElement>(null);
  const cardStartRef = useRef<number>(Date.now());
  const inputRef = useRef<HTMLInputElement>(null);
  const reviewKeyRef = useRef<string>('');

  const current: QueueItem | null = session?.current ?? null;
  const card: Card | undefined = useMemo(
    () => (current ? boot.cards.find((c) => c.id === current.card_id) : undefined),
    [current, boot.cards],
  );
  const extra = useMemo(() => (card ? cardExtra(card) : {}), [card]);

  // Reset dello stato carta quando cambia la carta corrente
  const reviewKey = current ? `${current.card_id}|${current.direction}|${session?.answered}` : '';
  useEffect(() => {
    if (reviewKey !== reviewKeyRef.current) {
      reviewKeyRef.current = reviewKey;
      setReveal(false);
      setInput('');
      setInputError(null);
      setWritingResult(null);
      setKanaDiag(null);
      cardStartRef.current = Date.now();
    }
  }, [reviewKey]);

  // Timer per il limite di tempo
  const { remainingMs, timeUp } = useSessionTimer(session);

  const writingEnabledForCard = useMemo(() => {
    if (!card || !current) return false;
    if (isVocab(current.deck_slug) && current.direction === 'it_jp') {
      return writingOn;
    }
    return false;
  }, [card, current, writingOn, boot.settings.writing_decks]);

  // La scrittura esiste solo per il vocabolario italiano → giapponese: altrove il controllo non compare.
  const writingRelevant = !!current && isVocab(current.deck_slug) && current.direction === 'it_jp';

  const progressTotal = session ? Math.max(session.answered + session.remaining, 1) : 1;
  const progressPct = session ? Math.min(100, (session.answered / progressTotal) * 100) : 0;

  const handleStart = async () => {
    if (selectedDecks.length === 0) {
      toast('Seleziona almeno un mazzo.', 'info');
      return;
    }
    setStarting(true);
    try {
      await startSession({
        deck_slugs: selectedDecks,
        mode,
        time_limit_minutes: mode === 'limited' ? timeLimit : undefined,
        include_early: includeEarly,
        new_extra: newExtra,
        free_mode: freeMode,
        resume: false,
      });
    } catch (e) {
      toast(e instanceof Error ? e.message : 'Impossibile avviare la sessione', 'error');
    } finally {
      setStarting(false);
    }
  };

  const handleResumeExisting = async () => {
    if (session?.status === 'paused') await resumeSession();
  };

  const doAnswer = useCallback(
    async (rating: number) => {
      if (!current || !card || busy) return;
      setBusy(true);
      const elapsed = Math.max(300, Date.now() - cardStartRef.current);
      try {
        const outcome = await answer(rating, elapsed, {
          writingInput: writingResult ? input : undefined,
        });
        // nessuna schermata intermedia: si passa subito alla carta successiva
        if (outcome && outcome.rating_applied !== outcome.rating) {
          toast('Valutazione limitata a «Difficile»: il significato è riconosciuto, la scrittura no.', 'info');
        }
      } catch (e) {
        toast(e instanceof Error ? e.message : 'Errore nel salvataggio della risposta', 'error');
      } finally {
        setBusy(false);
      }
    },
    [current, card, busy, answer, writingResult, input, toast],
  );

  const verifyKana = useCallback(async () => {
    if (!card || !input.trim()) {
      setInputError('Scrivi la lettura in romaji (es. «kya»).');
      return;
    }
    setInputError(null);
    if (card.kind === 'kana_combination' && online) {
      try {
        const diag = await api.diagnoseKana(card.front, input, String(extra.script ?? 'hiragana'));
        setKanaDiag(diag);
        setReveal(true);
        return;
      } catch {
        /* fallback locale */
      }
    }
    const diag = diagnoseKanaOffline(card.back, input);
    setKanaDiag({ ...diag, explanation_it: diag.correct ? `Corretto: ${card.front} si legge «${card.back}».` : `Risposta attesa: «${card.back}». ${card.front} si legge «${card.back}».` });
    setReveal(true);
  }, [card, input, online, extra.script]);

  const verifyWriting = useCallback(async () => {
    if (!card || !current) return;
    if (!input.trim()) {
      setInputError('Scrivi la risposta in giapponese (kana) oppure in romaji.');
      return;
    }
    setInputError(null);
    try {
      const res = await checkWriting(card.id, current.direction, input);
      setWritingResult(res);
      setReveal(true);
    } catch (e) {
      toast(e instanceof Error ? e.message : 'Verifica non disponibile', 'error');
    }
  }, [card, current, input, checkWriting, toast]);

  // Si entra e si studia: la sessione parte (o riprende) da sola. La schermata di
  // configurazione compare solo se non c'è nulla da studiare o l'avvio fallisce.
  const [booting, setBooting] = useState(true);
  const autoStarted = useRef(false);
  const autoStart = useCallback(async () => {
    setBooting(true);
    try {
      const existing = useStore.getState().session;
      if (existing?.status === 'paused') {
        await resumeSession();
        return;
      }
      if (existing && existing.status === 'active' && existing.current) return;
      if (existing) await finishSession();
      if (selectedDecks.length === 0) return;
      const started = await startSession({
        deck_slugs: selectedDecks,
        mode,
        time_limit_minutes: mode === 'limited' ? timeLimit : undefined,
        include_early: false,
        new_extra: 0,
        free_mode: false,
      });
      if (!started.current && started.answered === 0) await abandonSession();
    } catch (e) {
      toast(e instanceof Error ? e.message : 'Impossibile avviare la sessione', 'error');
    } finally {
      setBooting(false);
    }
  }, [selectedDecks, mode, timeLimit, startSession, resumeSession, finishSession, abandonSession, toast]);

  useEffect(() => {
    if (autoStarted.current) return;
    autoStarted.current = true;
    void autoStart();
  }, [autoStart]);

  const pauseAndLeave = async () => {
    await pauseSession();
    navigate('/');
  };

  const undoLast = useCallback(async () => {
    if (busy) return;
    setBusy(true);
    try {
      if (await undoAnswer()) toast('Ultima risposta annullata.', 'success', { key: 'undo' });
    } finally {
      setBusy(false);
    }
  }, [busy, undoAnswer, toast]);

  // Z (o Ctrl+Z a campo vuoto) annulla l'ultima risposta, anche dal riepilogo finale.
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (e.key.toLowerCase() !== 'z' || e.altKey || e.shiftKey || confirmEnd || menuOpen || !canUndo) return;
      const field = e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement ? e.target : null;
      // Dentro un campo con del testo, Ctrl+Z resta l'annulla del campo.
      if (field && !((e.ctrlKey || e.metaKey) && field.value === '')) return;
      e.preventDefault();
      void undoLast();
    };
    window.addEventListener('keydown', handler);
    return () => window.removeEventListener('keydown', handler);
  }, [canUndo, undoLast, confirmEnd, menuOpen]);

  // Scorciatoie da tastiera
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      const typing = target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA');
      if (!session || session.status !== 'active' || !current || confirmEnd || menuOpen) return;
      // Su un pulsante o un link, Invio e Spazio fanno solo ciò che il controllo promette.
      if (!typing && (e.key === 'Enter' || e.key === ' ') && target?.closest('button, a')) return;
      if (typing) {
        if (e.key === 'Enter') {
          e.preventDefault();
          if (isKanaKind(current.kind)) void verifyKana();
          else if (writingEnabledForCard) void verifyWriting();
          else setReveal(true);
        }
        return;
      }
      if (!reveal && (e.key === 'Enter' || e.key === ' ')) {
        e.preventDefault();
        setReveal(true);
        return;
      }
      if (reveal && ['1', '2', '3', '4'].includes(e.key)) {
        e.preventDefault();
        void doAnswer(Number(e.key));
      }
    };
    window.addEventListener('keydown', handler);
    return () => window.removeEventListener('keydown', handler);
  }, [session, current, reveal, verifyKana, verifyWriting, writingEnabledForCard, doAnswer, confirmEnd, menuOpen]);

  // Il menu si chiude con Esc o toccando fuori.
  useEffect(() => {
    if (!menuOpen) return;
    const onKey = (e: KeyboardEvent) => e.key === 'Escape' && setMenuOpen(false);
    const onDown = (e: PointerEvent) => {
      if (!menuRef.current?.contains(e.target as Node)) setMenuOpen(false);
    };
    window.addEventListener('keydown', onKey);
    window.addEventListener('pointerdown', onDown);
    return () => {
      window.removeEventListener('keydown', onKey);
      window.removeEventListener('pointerdown', onDown);
    };
  }, [menuOpen]);

  const endSession = async () => {
    const done = session?.answered ?? 0;
    setConfirmEnd(false);
    await finishSession();
    toast(`Sessione terminata: ${done} ${done === 1 ? 'risposta salvata' : 'risposte salvate'}.`, 'success');
    navigate('/');
  };

  // ---------------- RENDER ----------------

  if (booting) {
    return (
      <div className="study" style={{ justifyContent: 'center', alignItems: 'center' }}>
        <div className="spinner" role="status" aria-label="Preparazione della sessione" />
      </div>
    );
  }

  // 1. Nessuna sessione: configurazione
  if (!session) {
    const totalNew = boot.plan.budget.decks
      .filter((d) => selectedDecks.includes(d.slug))
      .reduce((s, d) => s + Math.max(0, d.budget - (boot.plan.new_used_today[d.slug] ?? 0)), 0);
    return (
      <div className="study">
        <div className="study-top">
          <button className="icon-btn" onClick={() => navigate('/')} aria-label="Torna alla Home">
            <IconArrowLeft size={20} />
          </button>
          <h1 style={{ fontSize: '1.45rem', flex: 1 }}>Nuova sessione</h1>
        </div>

        <div className="card-glass stack">
          <div className="row-between">
            <strong>Capacità di apprendimento</strong>
            <span className={`badge ${boot.plan.band === 'overload' ? 'badge-danger' : boot.plan.band === 'moderate' ? 'badge-amber' : boot.plan.band === 'optimal' ? 'badge-lavender' : 'badge-sage'}`}>
              {Math.round(boot.plan.capacity.capacity)}/100 · {boot.plan.band_label}
            </span>
          </div>
          <p className="muted" style={{ fontSize: '0.9rem' }}>
            {boot.plan.capacity.explanations[0]?.detail ?? 'Il piano si adatta in base alle tue prestazioni.'}
          </p>
          {boot.plan.capacity.overdue_recovery_cap > 0 && (
            <p className="tiny">
              Recupero graduale: oggi al massimo {boot.plan.capacity.overdue_recovery_cap} carte arretrate.
            </p>
          )}
        </div>

        <div className="section">
          <div className="section-title">Mazzi</div>
          <div className="chip-list">
            {unlocked.map((d) => (
              <button
                key={d.slug}
                aria-pressed={selectedDecks.includes(d.slug)}
                className={`chip ${selectedDecks.includes(d.slug) ? 'active' : ''}`}
                onClick={() =>
                  setSelectedDecks((cur) => (cur.includes(d.slug) ? cur.filter((s) => s !== d.slug) : [...cur, d.slug]))
                }
              >
                <span className="jp">{deckIcons[d.slug]}</span> {d.name}
              </button>
            ))}
          </div>
          {unlocked.length === 0 && <p className="tiny">Nessun mazzo sbloccato: completa i prerequisiti o attiva «Salta prerequisiti».</p>}
        </div>

        <div className="section">
          <div className="section-title">Modalità</div>
          <div className="chip-list">
            {(
              [
                ['standard', 'Standard'],
                ['light', 'Giornata leggera'],
                ['intensive', 'Intensiva'],
                ['limited', 'Tempo limitato'],
              ] as const
            ).map(([v, label]) => (
              <button key={v} aria-pressed={mode === v} className={`chip ${mode === v ? 'active' : ''}`} onClick={() => setMode(v)}>
                {label}
              </button>
            ))}
          </div>
          {mode === 'limited' && (
            <div className="chip-list" style={{ marginTop: 8 }}>
              {[5, 10, 15, 30, 45, 60].map((m) => (
                <button key={m} aria-pressed={timeLimit === m} className={`chip ${timeLimit === m ? 'active' : ''}`} onClick={() => setTimeLimit(m)}>
                  {m} min
                </button>
              ))}
            </div>
          )}
        </div>

        <div className="card stack" style={{ marginTop: 14 }}>
          <div className="toggle-row">
            <div className="toggle-text">
              <strong>Studio anticipato</strong>
              <span>Mostra anche carte future senza modificarne le scadenze originali</span>
            </div>
            <button type="button" role="switch" aria-checked={includeEarly} aria-label="Studio anticipato" className={`switch ${includeEarly ? 'on' : ''}`} onClick={() => setIncludeEarly((v) => !v)} />
          </div>
          <div style={{ padding: '12px 0', borderBottom: '1.5px dashed var(--paper-line)' }}>
            <div className="toggle-text" style={{ marginBottom: 10 }}>
              <strong>Nuove carte extra</strong>
              <span>Oltre il programma giornaliero, contrassegnate come «extra»</span>
            </div>
            <NumberStepper
              label="Nuove carte extra"
              value={newExtra}
              onChange={setNewExtra}
              min={0}
              max={10}
              presets={[0, 2, 5, 10]}
              compact
            />
          </div>
          <div className="toggle-row" style={{ paddingBottom: 0 }}>
            <div className="toggle-text">
              <strong>Modalità libera</strong>
              <span>Sfoglia liberamente le carte senza riprogrammare le scadenze</span>
            </div>
            <button type="button" role="switch" aria-checked={freeMode} aria-label="Modalità libera" className={`switch ${freeMode ? 'on' : ''}`} onClick={() => setFreeMode((v) => !v)} />
          </div>
        </div>

        <div className="info-banner" style={{ marginTop: 12 }}>
          <IconInfo size={18} />
          <span>
            Nuove carte disponibili oggi per i mazzi selezionati: <strong>{totalNew}</strong>. Le ripetizioni scadute hanno
            priorità; il budget giornaliero è condiviso tra le sessioni.
          </span>
        </div>

        <button className="btn btn-primary btn-lg btn-block" style={{ marginTop: 16 }} onClick={handleStart} disabled={starting || selectedDecks.length === 0}>
          <IconPlay size={20} /> {starting ? 'Preparazione…' : 'Inizia sessione'}
        </button>
        <button className="btn btn-ghost btn-block" style={{ marginTop: 8 }} onClick={() => navigate('/')}>
          Annulla
        </button>
      </div>
    );
  }

  // 2. Sessione in pausa
  if (session.status === 'paused') {
    return (
      <div className="study" style={{ justifyContent: 'center', textAlign: 'center' }}>
        <div className="card-glass stack" style={{ textAlign: 'center' }}>
          <div style={{ fontSize: '2.2rem' }} aria-hidden="true">⏸</div>
          <h1>Sessione in pausa</h1>
          <p className="muted">
            {session.remaining} carte rimaste · {session.answered} completate. Nessun progresso è andato perso.
          </p>
        </div>
        <button className="btn btn-primary btn-lg btn-block" style={{ marginTop: 16 }} onClick={handleResumeExisting}>
          <IconPlay size={20} /> Riprendi la sessione
        </button>
        <button
          className="btn btn-outline btn-block"
          style={{ marginTop: 8 }}
          onClick={() => setConfirmAbandon(true)}
        >
          Abbandona sessione
        </button>
        <button className="btn btn-ghost btn-block" style={{ marginTop: 8 }} onClick={() => navigate('/')}>
          Torna alla Home (la sessione resta in pausa)
        </button>
        {confirmAbandon && (
          <Modal title="Abbandonare la sessione?" onClose={() => setConfirmAbandon(false)}>
            <p className="muted" style={{ fontSize: '0.92rem', textAlign: 'left' }}>
              Le risposte già date restano salvate. Le {session.remaining} carte rimaste escono da questa sessione e non potrai riprenderla.
            </p>
            <div className="row" style={{ marginTop: 16 }}>
              <button className="btn btn-outline grow" onClick={() => setConfirmAbandon(false)}>Tienila in pausa</button>
              <button
                className="btn btn-danger grow"
                onClick={async () => {
                  await abandonSession();
                  navigate('/');
                }}
              >
                Abbandona
              </button>
            </div>
          </Modal>
        )}
      </div>
    );
  }

  // 3. Sessione completata: riepilogo
  if (session.status === 'completed' || !current) {
    const results = session.state.results ?? [];
    const correct = results.filter((r) => r.correct).length;
    const totalMs = results.reduce((s, r) => s + (r.elapsed_ms || 0), 0);
    const known = results.filter((r) => r.known_before).length;
    const extras = results.filter((r) => r.is_extra).length;
    const early = results.filter((r) => r.was_early).length;
    return (
      <div className="study">
        <div className="card-glass stack" style={{ textAlign: 'center', marginTop: 8 }}>
          <div style={{ fontSize: '2.2rem' }} aria-hidden="true">🌸</div>
          <h1>Sessione completata</h1>
          <p className="muted">Bel lavoro! Ecco il riepilogo della sessione.</p>
          <div className="stat-grid" style={{ marginTop: 8 }}>
            <div className="stat-tile">
              <span className="value">{results.length}</span>
              <span className="label">Carte</span>
            </div>
            <div className="stat-tile accent-sage">
              <span className="value">{results.length ? Math.round((correct / results.length) * 100) : 0}%</span>
              <span className="label">Accuratezza</span>
            </div>
            <div className="stat-tile accent-lavender">
              <span className="value">{formatDuration(totalMs).replace(' ', '\u00a0')}</span>
              <span className="label">Tempo</span>
            </div>
          </div>
          {(known > 0 || extras > 0 || early > 0) && (
            <div className="card-soft" style={{ textAlign: 'left' }}>
              {known > 0 && <p className="tiny">✦ {known} parole già conosciute: non consumano il budget e non contano come apprese.</p>}
              {extras > 0 && <p className="tiny">✦ {extras} nuove carte extra oltre il programma giornaliero.</p>}
              {early > 0 && <p className="tiny">✦ {early} carte in studio anticipato: scadenze originali non modificate.</p>}
            </div>
          )}
          {sessionIsLocal && (
            <p className="tiny">
              Sessione offline: {useStore.getState().outboxCount} revisioni in attesa di sincronizzazione.
            </p>
          )}
          {(session.state.notes! ?? []).length > 0 && (
            <div className="card-soft" style={{ textAlign: 'left' }}>
              {session.state.notes!.slice(0, 3).map((n, i) => (
                <p key={i} className="tiny">• {n}</p>
              ))}
            </div>
          )}
        </div>
        <button
          className="btn btn-primary btn-lg btn-block"
          style={{ marginTop: 16 }}
          onClick={async () => {
            await finishSession();
            navigate('/');
          }}
        >
          Torna alla Home
        </button>
        <button
          className="btn btn-outline btn-block"
          style={{ marginTop: 8 }}
          onClick={() => void autoStart()}
        >
          Nuova sessione
        </button>
        {canUndo && (
          <button className="btn btn-ghost btn-block" style={{ marginTop: 8 }} disabled={busy} onClick={() => void undoLast()}>
            <IconRefresh size={16} /> Annulla ultima risposta
          </button>
        )}
      </div>
    );
  }

  if (!card || !current) {
    return (
      <div className="study" style={{ justifyContent: 'center' }}>
        <div className="empty">
          <div className="glyph">空</div>
          <p>Nessuna carta disponibile per questa sessione.</p>
          <button className="btn btn-primary" onClick={() => finishSession().then(() => navigate('/'))}>Torna alla Home</button>
        </div>
      </div>
    );
  }

  // 5. Carta attiva
  const dir = current.direction;
  const isKana = isKanaKind(card.kind);
  const isVocabCard = card.kind === 'vocab';
  const showFurigana = boot.settings.show_furigana;
  const promptLabel = isKana
    ? 'Come si legge?'
    : isVocabCard
      ? dir === 'it_jp'
        ? 'Come si scrive in giapponese?'
        : 'Cosa significa?'
      : 'Cosa esprime questa struttura?';
  const examples = Array.isArray(extra.examples)
    ? (extra.examples as { jp: string; it: string }[])
    : extra.example_jp
      ? [{ jp: String(extra.example_jp), it: String(extra.example_it ?? '') }]
      : [];
  const rules = Array.isArray(extra.rules) ? (extra.rules as string[]) : [];

  return (
    <div className="study">
      <div className="study-top">
        <button className="icon-btn" onClick={() => void pauseAndLeave()} aria-label="Metti in pausa e torna alla Home" title="Metti in pausa e torna alla Home">
          <IconArrowLeft size={20} />
        </button>
        <div className="study-title">
          <h1 className="t" style={{ margin: 0 }}>Ripasso</h1>
          <div className="row-line">
            <div
              className="study-progress"
              role="progressbar"
              aria-valuenow={Math.round(progressPct)}
              aria-valuemin={0}
              aria-valuemax={100}
              aria-label="Avanzamento sessione"
            >
              <span style={{ width: `${progressPct}%` }} />
            </div>
            <span className="count">
              {session.answered} / {progressTotal}
            </span>
          </div>
        </div>
        <div className="session-menu" ref={menuRef}>
          <button
            className="icon-btn"
            onClick={() => setMenuOpen((v) => !v)}
            aria-label="Opzioni sessione"
            aria-expanded={menuOpen}
            aria-haspopup="menu"
          >
            <IconGear size={20} />
          </button>
          {menuOpen && (
            <div className="session-pop" role="menu" aria-label="Opzioni sessione">
              {writingRelevant && (
                <button
                  type="button"
                  role="menuitemcheckbox"
                  aria-checked={writingOn}
                  className="toggle-row"
                  style={{ width: '100%', padding: '4px 0', textAlign: 'left' }}
                  onClick={() => setWritingOn((v) => !v)}
                >
                  <span className="toggle-text">
                    <strong style={{ fontSize: '0.9rem' }}>Scrittura</strong>
                    <span>{writingOn ? 'attiva in questa sessione' : 'disattivata'}</span>
                  </span>
                  <span className={`switch ${writingOn ? 'on' : ''}`} aria-hidden="true" />
                </button>
              )}
              <button
                type="button"
                role="menuitem"
                className="btn btn-outline btn-sm btn-block"
                style={{ marginTop: 10 }}
                onClick={() => {
                  setMenuOpen(false);
                  setConfirmEnd(true);
                }}
              >
                Termina sessione
              </button>
              <button
                type="button"
                role="menuitem"
                className="btn btn-ghost btn-sm btn-block"
                style={{ marginTop: 6 }}
                onClick={() => {
                  setMenuOpen(false);
                  void pauseSession();
                }}
              >
                Metti in pausa
              </button>
            </div>
          )}
        </div>
      </div>

      <div className="study-meta">
        <span className="badge badge-lavender">
          {deckIcons[current.deck_slug]} {deckNames[current.deck_slug] ?? current.deck_slug}
        </span>
        {remainingMs !== null && (
          <span className="badge badge-lavender" aria-label="Tempo rimanente">
            <IconClock size={14} /> {Math.floor(remainingMs / 60000)}:{String(Math.floor((remainingMs % 60000) / 1000)).padStart(2, '0')}
          </span>
        )}
        {isVocabCard && <span className="badge">{directionLabels[dir]}</span>}
        {current.is_new && <span className={`badge ${current.is_extra ? 'badge-amber' : 'badge-pink'}`}>{current.is_extra ? 'Nuova · extra' : 'Nuova'}</span>}
        {!current.is_new && !current.was_early && <span className="badge badge-lavender">Ripetizione</span>}
        {current.was_early && <span className="badge badge-amber">Studio anticipato</span>}
        {current.free_mode && <span className="badge">Modalità libera</span>}
        {sessionIsLocal && <span className="badge badge-amber">Offline</span>}
      </div>

      {timeUp && (
        <div className="info-banner warn" style={{ marginBottom: 10 }}>
          <IconClock size={18} />
          <div className="grow">
            <span>Tempo disponibile esaurito. Puoi terminare la sessione: i progressi sono già salvati.</span>
            <div>
              <button className="btn btn-outline btn-sm" style={{ marginTop: 6 }} onClick={() => endSession()}>
                Termina sessione
              </button>
            </div>
          </div>
        </div>
      )}

      <div className="study-card">
        <CardScene />
        <div className="study-prompt-label">{promptLabel}</div>

        {isKana ? (
          <>
            <div className="kana-big jp">{card.front}</div>
            {!reveal ? (
              <>
                <div className="study-input-row">
                  <input
                    ref={inputRef}
                    autoFocus={window.matchMedia('(pointer: fine)').matches}
                    className="input input-jp"
                    style={{ fontFamily: 'var(--font-sans)', fontSize: '1.15rem' }}
                    value={input}
                    onChange={(e) => setInput(e.target.value)}
                    placeholder="Lettura in romaji…"
                    autoCapitalize="none"
                    autoCorrect="off"
                    spellCheck={false}
                    aria-label="Lettura in romaji"
                  />
                  <button className="btn btn-primary" onClick={() => void verifyKana()}>
                    Verifica
                  </button>
                </div>
                {inputError && <p className="input-error" role="alert">{inputError}</p>}
                <button className="btn btn-ghost btn-sm" onClick={() => setReveal(true)}>
                  Mostra risposta
                </button>
              </>
            ) : (
              <div className="answer-panel">
                <div className="answer-big jp">{card.back}</div>
                {kanaDiag && (
                  <div className={`info-banner ${kanaDiag.correct ? 'sage' : 'warn'}`}>
                    {kanaDiag.correct ? <IconCheck size={17} /> : <IconInfo size={17} />}
                    <span>{kanaDiag.explanation_it}</span>
                  </div>
                )}
                {card.kind === 'kana_combination' && (
                  <p className="tiny">
                    Combinazione di <span className="jp">{String(extra.base_char ?? '')}</span> +{' '}
                    <span className="jp">{String(extra.small_char ?? '')}</span> ({String(extra.category ?? '')}).
                  </p>
                )}
              </div>
            )}
          </>
        ) : isVocabCard && dir === 'it_jp' ? (
          <>
            <div className="vocab-meaning-it">{card.back}</div>
            {extra.pos ? <span className="badge">{String(extra.pos)}</span> : null}
            {!reveal ? (
              <>
                {writingEnabledForCard ? (
                  <>
                    <div className="study-input-row">
                      <input
                        className="input input-jp"
                        value={input}
                        onChange={(e) => setInput(e.target.value)}
                        placeholder="Kana o romaji (es. がっこう / gakkou)"
                        autoCapitalize="none"
                        autoCorrect="off"
                        spellCheck={false}
                        lang="ja"
                        aria-label="Risposta in giapponese"
                      />
                      <button className="btn btn-primary" onClick={() => void verifyWriting()}>
                        Verifica
                      </button>
                    </div>
                    {inputError && <p className="input-error" role="alert">{inputError}</p>}
                    <div className="row" style={{ justifyContent: 'center', gap: 8 }}>
                      <span className="tiny">Puoi scrivere in kana o in romaji; anche col kanji se lo conosci.</span>
                    </div>
                    <button className="btn btn-ghost btn-sm" onClick={() => setReveal(true)}>
                      Salta la scrittura e mostra la risposta
                    </button>
                  </>
                ) : (
                  <button className="btn btn-outline btn-lg" onClick={() => setReveal(true)}>
                    Mostra risposta
                  </button>
                )}
              </>
            ) : (
              <div className="answer-panel">
                <div className="answer-big jp">{card.front}</div>
                {card.reading && card.reading !== card.front && <div className="vocab-reading jp">{card.reading}</div>}
                {writingResult && (
                  <div className={`feedback-panel ${writingResult.correct ? 'correct' : 'wrong'}`} style={{ marginTop: 0 }}>
                    <div className="feedback-title">
                      {writingResult.correct ? <IconCheck size={18} style={{ color: 'var(--sage)' }} /> : <IconX size={18} style={{ color: 'var(--danger)' }} />}
                      {writingResult.correct ? 'Scrittura corretta' : 'Scrittura da correggere'}
                    </div>
                    <p>{writingResult.explanation_it}</p>
                    {!writingResult.correct && (
                      <>
                        <div className="row wrap" style={{ marginTop: 8 }}>
                          <span className="badge badge-lavender">La tua risposta</span>
                          <span className="jp">{writingResult.normalized_input || '—'}</span>
                          <span className="badge badge-sage">Corretta</span>
                          <span className="jp">{writingResult.expected}</span>
                        </div>
                        {writingResult.error_labels.length > 0 && (
                          <div className="row wrap" style={{ marginTop: 8 }}>
                            {writingResult.error_labels.map((l) => (
                              <span key={l} className="badge badge-danger">{l}</span>
                            ))}
                          </div>
                        )}
                        {writingResult.diff.missing.length > 0 && <p className="tiny" style={{ marginTop: 6 }}>Mancano: <span className="jp">{writingResult.diff.missing.join(' ')}</span></p>}
                        {writingResult.diff.extra.length > 0 && <p className="tiny">In più: <span className="jp">{writingResult.diff.extra.join(' ')}</span></p>}
                        {writingResult.diff.wrong.length > 0 && (
                          <p className="tiny">
                            Errati: {writingResult.diff.wrong.map((w, i) => (
                              <span key={i}>
                                {i > 0 && ', '}
                                <span className="jp">«{w.got}» invece di «{w.expected}»</span>
                              </span>
                            ))}
                          </p>
                        )}
                        <p className="tiny" style={{ marginTop: 6 }}>
                          Un errore di scrittura non azzera la conoscenza del significato: la valutazione massima sarà «Difficile».
                        </p>
                      </>
                    )}
                  </div>
                )}
              </div>
            )}
          </>
        ) : isVocabCard ? (
          <>
            <div className="vocab-word jp">{card.front}</div>
            {showFurigana && card.reading && card.reading !== card.front && <div className="vocab-reading jp">{card.reading}</div>}
            {!reveal ? (
              <button className="btn btn-outline btn-lg" onClick={() => setReveal(true)}>
                Mostra risposta
              </button>
            ) : (
              <div className="answer-panel">
                <div className="answer-big">{card.back}</div>
                {extra.pos ? (
                  <div style={{ textAlign: 'center' }}>
                    <span className="badge badge-lavender">{String(extra.pos)}</span>
                  </div>
                ) : null}
              </div>
            )}
          </>
        ) : (
          <>
            <div className="grammar-structure jp">{card.front}</div>
            {!reveal ? (
              <button className="btn btn-outline btn-lg" onClick={() => setReveal(true)}>
                Mostra risposta
              </button>
            ) : (
              <div className="answer-panel">
                <div className="answer-big" style={{ fontSize: '1.25rem' }}>{card.back}</div>
                {rules.length > 0 && (
                  <div className="example-box">
                    <strong style={{ fontSize: '0.9rem' }}>Regole</strong>
                    <ul style={{ margin: '6px 0 0', paddingLeft: 18 }}>
                      {rules.map((r, i) => (
                        <li key={i} style={{ fontSize: '0.9rem' }}>{r}</li>
                      ))}
                    </ul>
                  </div>
                )}
                {extra.exception ? (
                  <div className="info-banner warn">
                    <IconInfo size={16} />
                    <span><strong>Eccezioni:</strong> {String(extra.exception)}</span>
                  </div>
                ) : null}
                {extra.comparison ? (
                  <div className="info-banner">
                    <IconInfo size={16} />
                    <span><strong>Confronti:</strong> {String(extra.comparison)}</span>
                  </div>
                ) : null}
              </div>
            )}
          </>
        )}

        {/* Esempi d'uso (dopo la reveal) */}
        {reveal && examples.length > 0 && (
          <div className="answer-panel" style={{ borderTop: 'none', paddingTop: 0 }}>
            {examples.map((ex, i) => (
              <div key={i} className="example-box">
                <div className="jp">{ex.jp}</div>
                <div className="tiny">{ex.it}</div>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Azioni */}
      {reveal && (
        <RatingStamps
          onRate={(r) => void doAnswer(r)}
          disabled={busy}
          preview={(r) => nextIntervalPreview(progressForCard(), r)}
        />
      )}
      <div className="study-footer">
        {canUndo && (
          <button className="btn btn-ghost btn-sm" disabled={busy} onClick={() => void undoLast()} title="Tasto Z">
            <IconRefresh size={15} /> Annulla ultima risposta
          </button>
        )}
        {writingRelevant && (
          <button
            className="btn btn-ghost btn-sm"
            onClick={() => setWritingOn((v) => !v)}
            aria-pressed={writingOn}
            title="Vale per questa sessione"
          >
            <IconPen size={15} /> Scrittura: {writingOn ? 'attiva' : 'disattiva'}
          </button>
        )}
        <span className="tiny kbd-hint">{reveal ? 'Tasti 1–4 per valutare' : isKana || writingEnabledForCard ? 'Invio per verificare' : 'Invio o Spazio per scoprire'}</span>
      </div>

      {confirmEnd && (
        <Modal title="Terminare la sessione?" onClose={() => setConfirmEnd(false)}>
          <p className="muted" style={{ fontSize: '0.92rem' }}>
            Le carte già risposte sono salvate. Le {session.remaining} rimaste non contano come completate e questa
            sessione non si potrà riprendere: per continuare più tardi scegli «Metti in pausa».
          </p>
          <div className="row" style={{ marginTop: 16 }}>
            <button className="btn btn-outline grow" onClick={() => setConfirmEnd(false)}>Continua a studiare</button>
            <button className="btn btn-primary grow" onClick={() => void endSession()}>Termina ora</button>
          </div>
        </Modal>
      )}
    </div>
  );

  function progressForCard() {
    if (!card) return undefined;
    const p = boot.progress.find((x) => x.card_id === card.id && x.direction === (isVocab(current?.deck_slug ?? '') ? current?.direction : 'default'));
    return p ? { stability: p.stability, state: p.state } : undefined;
  }
}
