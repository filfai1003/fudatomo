import { useEffect, useState } from 'react';
import { onRovingKey } from '../utils/rovingKeys';
import { useNavigate } from 'react-router-dom';
import { useStore } from '../app/store';
import * as api from '../api';
import { HomeHero } from '../components/ui/Landscape';
import { IconArrowLeft, IconCheck, IconPen, IconClock, IconLeaf, IconTarget } from '../components/ui/Icons';
import type { PlacementItem } from '../types';

const LEVELS = [
  { value: 'absolute_beginner', title: 'Principiante assoluto', desc: 'Parto da zero: hiragana dal primo carattere.' },
  { value: 'knows_hiragana', title: 'Conosco già gli Hiragana', desc: 'I 46 hiragana saranno segnati come già conosciuti e verificati più avanti.' },
  { value: 'knows_katakana', title: 'Conosco già i Katakana', desc: 'I 46 katakana saranno segnati come già conosciuti.' },
  { value: 'knows_both', title: 'Conosco entrambi', desc: 'Hiragana e katakana già conosciuti, verifiche programmate.' },
  { value: 'knows_some_vocab', title: 'Conosco già alcuni vocaboli', desc: 'Hiragana e katakana già conosciuti, tutti i mazzi sbloccati; il test facoltativo individua i vocaboli che conosci.' },
  { value: 'advanced', title: 'Utente avanzato', desc: 'Sblocco tutti i prerequisiti e segno kana e vocaboli di base come già conosciuti.' },
];

type Step = 'welcome' | 'basics' | 'study' | 'placement' | 'done';

export function Onboarding() {
  const navigate = useNavigate();
  const boot = useStore((s) => s.boot);
  const online = useStore((s) => s.online);
  const completeOnboarding = useStore((s) => s.completeOnboarding);
  const markOnboardingDone = useStore((s) => s.markOnboardingDone);
  const toast = useStore((s) => s.toast);

  const [step, setStep] = useState<Step>('welcome');
  const [name, setName] = useState('');
  const [level, setLevel] = useState('absolute_beginner');
  const [skipPrereq, setSkipPrereq] = useState(false);
  const [directionMode, setDirectionMode] = useState<'jp_it' | 'it_jp' | 'both'>('jp_it');
  const [share, setShare] = useState(70);
  const [writing, setWriting] = useState(false);
  const [minutes, setMinutes] = useState(15);
  const [saving, setSaving] = useState(false);

  // Test di posizionamento
  const [placement, setPlacement] = useState<PlacementItem[]>([]);
  const [pIndex, setPIndex] = useState(0);
  const [revealed, setRevealed] = useState(false);
  const [answers, setAnswers] = useState<{ card_id: string; direction: string; correct: boolean }[]>([]);
  const [loadingPlacement, setLoadingPlacement] = useState(false);

  useEffect(() => {
    if (boot && !name) setName(boot.user.display_name && boot.user.display_name !== 'Studente' ? boot.user.display_name : '');
  }, [boot]);

  const levelImpliesSkip = ['knows_some_vocab', 'advanced'].includes(level);

  async function savePart(markDone: boolean) {
    setSaving(true);
    try {
      await completeOnboarding(
        {
          level,
          display_name: name.trim() || undefined,
          vocab_direction_mode: directionMode,
          vocab_jp_it_share: share,
          writing_enabled: writing,
          daily_minutes: minutes,
          skip_prerequisites: skipPrereq || levelImpliesSkip,
        },
        markDone,
      );
    } catch (e) {
      toast(e instanceof Error ? e.message : 'Errore durante il salvataggio', 'error');
    } finally {
      setSaving(false);
    }
  }

  async function goPlacement() {
    if (!online) {
      await savePart(true);
      navigate('/', { replace: true });
      return;
    }
    setLoadingPlacement(true);
    try {
      const sample = await api.getPlacementSample(level);
      setPlacement(sample.items);
      setPIndex(0);
      setRevealed(false);
      setAnswers([]);
      setStep('placement');
    } catch {
      toast('Test di posizionamento non disponibile: puoi continuare senza.', 'info');
      await savePart(true);
      navigate('/', { replace: true });
    } finally {
      setLoadingPlacement(false);
    }
  }

  function answerPlacement(correct: boolean) {
    const item = placement[pIndex];
    const nextAnswers = [...answers, { card_id: item.card_id, direction: item.direction, correct }];
    setAnswers(nextAnswers);
    setRevealed(false);
    if (pIndex + 1 >= placement.length) {
      void finishPlacement(true, nextAnswers);
    } else {
      setPIndex((i) => i + 1);
    }
  }

  async function finishPlacement(submit: boolean, finalAnswers: { card_id: string; direction: string; correct: boolean }[] = answers) {
    setSaving(true);
    try {
      await savePart(false);
      if (submit && finalAnswers.length > 0 && online) {
        try {
          const res = await api.submitPlacement(finalAnswers);
          toast(`Posizionamento completato: ${res.marked_as_known} contenuti già conosciuti su ${res.total} verificati.`, 'success');
          await useStore.getState().refreshBootstrap();
        } catch {
          toast('Posizionamento non salvato; i progressi partiranno senza conoscenze pregresse dal test.', 'info');
        }
      }
      // anche dopo il test: senza questo si veniva rimandati all'inizio dell'onboarding
      markOnboardingDone();
      navigate('/', { replace: true });
    } catch (e) {
      toast(e instanceof Error ? e.message : 'Errore', 'error');
    } finally {
      setSaving(false);
    }
  }

  const stepIndex = { welcome: 0, basics: 0, study: 1, placement: 2, done: 2 }[step];

  return (
    <div className="onboarding">
      <div className="onboarding-steps" aria-hidden="true">
        {[0, 1, 2].map((i) => (
          <span key={i} className={i <= stepIndex && step !== 'welcome' ? 'done' : ''} />
        ))}
      </div>

      {step !== 'welcome' && <p className="tiny">Passo {stepIndex + 1} di 3</p>}

      {step === 'welcome' && (
        <div className="stack" style={{ flex: 1, display: 'flex', flexDirection: 'column' }}>
          <div className="hero">
            <HomeHero className="hero-landscape" />
            <div className="hero-content">
              <div className="brand-jp">日本語</div>
              <div className="brand-sub">Fudatomo · ripasso intelligente</div>
            </div>
          </div>
          <div style={{ marginTop: 20 }}>
            <h1 style={{ fontSize: '1.9rem' }}>Benvenuto in Fudatomo</h1>
            <p className="muted" style={{ marginTop: 8 }}>
              Impara il giapponese con ripetizione dilazionata e un piano che si adatta al tuo ritmo. Funziona anche
              offline e sincronizza i progressi tra i tuoi dispositivi.
            </p>
          </div>
          <div className="card-soft stack" style={{ marginTop: 16 }}>
            {[
              'Hiragana, Katakana, 500 vocaboli e 120 strutture grammaticali',
              'Combinazioni kana introdotte dinamicamente quando conosci i componenti',
              'Direzioni di studio indipendenti e scrittura facoltativa',
              'Nessun progresso perso: giorni saltati e sessioni interrotte sono gestiti',
            ].map((t) => (
              <div className="row" key={t} style={{ alignItems: 'flex-start' }}>
                <IconCheck size={18} style={{ color: 'var(--sage)', flexShrink: 0, marginTop: 2 }} />
                <span style={{ fontSize: '0.92rem' }}>{t}</span>
              </div>
            ))}
          </div>
          <div className="field" style={{ marginTop: 18 }}>
            <label htmlFor="ob-name">Come vuoi essere chiamato?</label>
            <input id="ob-name" className="input" value={name} onChange={(e) => setName(e.target.value)} placeholder="Il tuo nome (facoltativo)" maxLength={40} />
          </div>
          <button className="btn btn-primary btn-lg btn-block" onClick={() => setStep('basics')}>
            Iniziamo <IconArrowLeft size={18} style={{ transform: 'rotate(180deg)' }} />
          </button>
        </div>
      )}

      {step === 'basics' && (
        <div className="stack">
          <div>
            <h1 style={{ fontSize: '1.7rem' }}>Quanto giapponese conosci già?</h1>
            <p className="muted" style={{ marginTop: 6 }}>
              Serve a distinguere i contenuti già conosciuti prima di Fudatomo da quelli che apprenderai con l'app:
              le conoscenze pregresse non vengono conteggiate come nuove unità apprese.
            </p>
          </div>
          <div className="level-list" role="radiogroup" onKeyDown={onRovingKey} aria-label="Livello di conoscenza">
            {LEVELS.map((l) => (
              <button
                key={l.value}
                type="button"
                role="radio"
                aria-checked={level === l.value} tabIndex={level === l.value ? 0 : -1}
                className={`level-option ${level === l.value ? 'active' : ''}`}
                onClick={() => setLevel(l.value)}
              >
                <span className="bullet">{level === l.value && <IconCheck size={14} />}</span>
                <span>
                  <strong>{l.title}</strong>
                  <span>{l.desc}</span>
                </span>
              </button>
            ))}
          </div>
          <div className="card-soft">
            <div className="toggle-row" style={{ padding: 0, border: 'none' }}>
              <div className="toggle-text">
                <strong>Salta i prerequisiti</strong>
                <span>Sblocca subito Katakana, Vocabolario e Grammatica</span>
              </div>
              <button
                type="button"
                role="switch"
                aria-checked={skipPrereq || levelImpliesSkip}
                aria-label="Salta i prerequisiti"
                className={`switch ${skipPrereq || levelImpliesSkip ? 'on' : ''}`}
                onClick={() => setSkipPrereq((v) => !v)}
              />
            </div>
          </div>
          <div className="row" style={{ marginTop: 12 }}>
            <button className="btn btn-ghost" onClick={() => setStep('welcome')}>
              <IconArrowLeft size={18} /> Indietro
            </button>
            <button className="btn btn-primary grow" onClick={() => setStep('study')}>
              Continua
            </button>
          </div>
        </div>
      )}

      {step === 'study' && (
        <div className="stack">
          <div>
            <h1 style={{ fontSize: '1.7rem' }}>Come vuoi studiare?</h1>
            <p className="muted" style={{ marginTop: 6 }}>Puoi cambiare tutto in qualsiasi momento dalle impostazioni.</p>
          </div>

          <div className="card stack">
            <div className="row">
              <IconLeaf size={20} style={{ color: 'var(--lavender)' }} />
              <strong>Direzioni del vocabolario</strong>
            </div>
            <p className="tiny">Giapponese → Italiano: vedi la parola e ne riconosci il significato. Italiano → Giapponese: vedi il significato e richiami la parola. I progressi sono indipendenti.</p>
            <div className="segmented" role="radiogroup" onKeyDown={onRovingKey} aria-label="Direzioni di studio del vocabolario">
              {(
                [
                  ['jp_it', 'Giapponese → Italiano'],
                  ['it_jp', 'Italiano → Giapponese'],
                  ['both', 'Entrambe'],
                ] as const
              ).map(([v, label]) => (
                <button key={v} type="button" className={directionMode === v ? 'active' : ''} role="radio" aria-checked={directionMode === v} tabIndex={directionMode === v ? 0 : -1} onClick={() => setDirectionMode(v)}>
                  {label}
                </button>
              ))}
            </div>
            {directionMode === 'both' && (
              <div>
                <label htmlFor="ob-share" className="label">
                  Distribuzione: {share}% giapponese → italiano, {100 - share}% italiano → giapponese
                </label>
                <input id="ob-share" type="range" min={10} max={90} step={5} value={share} onChange={(e) => setShare(Number(e.target.value))} />
              </div>
            )}
          </div>

          <div className="card stack">
            <div className="row">
              <IconPen size={20} style={{ color: 'var(--pink)' }} />
              <strong>Pratica di scrittura</strong>
            </div>
            <div className="toggle-row" style={{ padding: 0, border: 'none' }}>
              <div className="toggle-text">
                <strong>Attiva la scrittura (italiano → giapponese)</strong>
                <span>Facoltativa: puoi attivarla o disattivarla anche durante una sessione. Accetta tastiera giapponese e romaji.</span>
              </div>
              <button type="button" role="switch" aria-checked={writing} aria-label="Pratica di scrittura" className={`switch ${writing ? 'on' : ''}`} onClick={() => setWriting((v) => !v)} />
            </div>
          </div>

          {writing && directionMode === 'jp_it' && (
            <div className="info-banner">
              <span>La scrittura si usa da italiano a giapponese: scegli quella direzione (o «Entrambe») per esercitarti.</span>
            </div>
          )}

          <div className="card stack">
            <div className="row">
              <IconClock size={20} style={{ color: 'var(--lavender)' }} />
              <strong>Tempo disponibile al giorno</strong>
            </div>
            <div className="chip-grid-3">
              {[5, 10, 15, 30, 45, 60].map((m) => (
                <button key={m} type="button" aria-pressed={minutes === m} className={`chip ${minutes === m ? 'active' : ''}`} onClick={() => setMinutes(m)}>
                  {m} minuti
                </button>
              ))}
            </div>
            <p className="tiny">Il piano adatta il numero di nuove carte al tempo e alle tue prestazioni.</p>
          </div>

          <div className="row" style={{ marginTop: 12 }}>
            <button className="btn btn-ghost" onClick={() => setStep('basics')}>
              <IconArrowLeft size={18} /> Indietro
            </button>
            <button className="btn btn-primary grow" disabled={saving} onClick={() => setStep('placement')}>
              Continua
            </button>
          </div>
        </div>
      )}

      {step === 'placement' && (
        <div className="stack">
          {placement.length === 0 ? (
            <>
              <div className="card-soft">
                <div className="row">
                  <IconTarget size={22} style={{ color: 'var(--lavender)' }} />
                  <h1 style={{ fontSize: '1.25rem' }}>Test di posizionamento facoltativo</h1>
                </div>
                <p className="muted" style={{ marginTop: 8, fontSize: '0.92rem' }}>
                  Ti mostreremo alcuni kana, vocaboli e strutture. Indica se li conoscevi già prima di Fudatomo: i contenuti
                  conosciuti verranno segnati separatamente (con una verifica futura) e non consumeranno il budget delle nuove carte.
                </p>
              </div>
              <button className="btn btn-primary btn-lg btn-block" onClick={goPlacement} disabled={loadingPlacement || saving}>
                <IconTarget size={19} /> {loadingPlacement ? 'Preparazione…' : 'Inizia il test di posizionamento'}
              </button>
              <button className="btn btn-outline btn-block" onClick={() => finishPlacement(false)} disabled={saving}>
                Salta il test e completa la configurazione
              </button>
              <button className="btn btn-ghost btn-block" onClick={() => setStep('study')}>
                <IconArrowLeft size={18} /> Torna alle preferenze
              </button>
            </>
          ) : (
            <>
              <div className="row-between">
                <h1 style={{ fontSize: '1.4rem' }}>Test di posizionamento</h1>
                <span className="badge badge-lavender">
                  {pIndex + 1} / {placement.length}
                </span>
              </div>
              <div className="progress-bar">
                <span style={{ width: `${(pIndex / placement.length) * 100}%` }} />
              </div>
              {(() => {
                const item = placement[pIndex];
                return (
                  <div className="card study-card" style={{ minHeight: 280 }}>
                    <div className="study-prompt-label">
                      {item.deck_slug === 'hiragana' ? 'Hiragana' : item.deck_slug === 'katakana' ? 'Katakana' : item.deck_slug === 'vocabolario' ? 'Vocabolario' : 'Grammatica'}
                    </div>
                    {item.kind === 'kana' ? (
                      <div className="kana-big">{item.front}</div>
                    ) : item.kind === 'vocab' ? (
                      <>
                        <div className="vocab-word">{item.front}</div>
                        <div className="vocab-reading">{item.reading}</div>
                      </>
                    ) : (
                      <div className="grammar-structure">{item.front}</div>
                    )}
                    {revealed ? (
                      <div className="answer-panel">
                        <div className="answer-big">{item.kind === 'kana' ? item.back : item.back}</div>
                        {item.kind === 'grammar' && Array.isArray((item.extra as { rules?: string[] }).rules) && (
                          <p className="muted" style={{ fontSize: '0.9rem' }}>
                            {(item.extra as { rules: string[] }).rules.join(' · ')}
                          </p>
                        )}
                      </div>
                    ) : (
                      <button className="btn btn-outline" onClick={() => setRevealed(true)}>Mostra risposta</button>
                    )}
                  </div>
                );
              })()}
              {revealed && (
                <div className="row" style={{ gap: 10 }}>
                  <button className="btn btn-outline grow" onClick={() => answerPlacement(false)}>
                    Non lo conoscevo
                  </button>
                  <button className="btn btn-primary grow" onClick={() => answerPlacement(true)}>
                    Lo sapevo già
                  </button>
                </div>
              )}
              {pIndex > 0 && (
                <button
                  className="btn btn-ghost btn-block"
                  disabled={saving}
                  onClick={() => {
                    setAnswers((a) => a.slice(0, -1));
                    setPIndex((i) => i - 1);
                    setRevealed(false);
                  }}
                >
                  <IconArrowLeft size={18} /> Correggi la risposta precedente
                </button>
              )}
              <button
                className="btn btn-ghost btn-block"
                disabled={saving}
                onClick={() => finishPlacement(answers.length > 0)}
              >
                Interrompi il test e usa i risultati finora ({answers.filter((a) => a.correct).length} conosciuti)
              </button>
            </>
          )}
        </div>
      )}
    </div>
  );

}
