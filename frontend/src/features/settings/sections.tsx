import { useEffect, useRef, useState, type ReactNode } from 'react';
import { useNavigate } from 'react-router-dom';
import { useStore } from '../../app/store';
import * as api from '../../api';
import { NumberStepper } from '../../components/ui/NumberStepper';
import {
  IconCloud,
  IconDownload,
  IconLogout,
  IconRefresh,
  IconTrash,
  IconUpload,
  IconShield,
  IconInfo,
} from '../../components/ui/Icons';

export const SECTIONS: Record<string, { jp: string; title: string }> = {
  account: { jp: 'アカウント', title: 'Account' },
  studio: { jp: 'べんきょう', title: 'Lingua, direzioni e scrittura' },
  carico: { jp: 'ふか', title: 'Nuove carte, tempo e piano adattivo' },
  aspetto: { jp: 'みため', title: 'Aspetto, accessibilità e notifiche' },
  sincronizzazione: { jp: 'どうき', title: 'Sincronizzazione e offline' },
  backup: { jp: 'バックアップ', title: 'Backup e ripristino' },
  dati: { jp: 'データ', title: 'Elimina tutti i dati' },
  info: { jp: 'について', title: 'Informazioni' },
};

function Toggle({ checked, onChange, label }: { checked: boolean; onChange: (v: boolean) => void; label: string }) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      className={`switch ${checked ? 'on' : ''}`}
      onClick={() => onChange(!checked)}
    />
  );
}

function Row({ title, hint, children }: { title: string; hint?: string; children: ReactNode }) {
  return (
    <div className="toggle-row">
      <div className="toggle-text">
        <strong>{title}</strong>
        {hint && <span>{hint}</span>}
      </div>
      {children}
    </div>
  );
}

export function AccountSection() {
  const boot = useStore((s) => s.boot)!;
  const online = useStore((s) => s.online);
  const login = useStore((s) => s.login);
  const register = useStore((s) => s.register);
  const logout = useStore((s) => s.logout);
  const toast = useStore((s) => s.toast);

  const [authMode, setAuthMode] = useState<'register' | 'login'>('register');
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [name, setName] = useState(boot.user.display_name === 'Studente' ? '' : boot.user.display_name);
  const [authBusy, setAuthBusy] = useState(false);

  async function handleAuth() {
    if (!email.includes('@') || password.length < 8) {
      toast('Inserisci un’email valida e una password di almeno 8 caratteri.', 'info');
      return;
    }
    setAuthBusy(true);
    try {
      if (authMode === 'register') {
        await register(email.trim(), password, name.trim());
        toast('Account creato: i progressi sono ora associati all’email e sincronizzabili tra dispositivi.', 'success');
      } else {
        await login(email.trim(), password);
        toast('Accesso effettuato.', 'success');
      }
    } catch (e) {
      toast(e instanceof Error ? e.message : 'Accesso non riuscito', 'error');
    } finally {
      setAuthBusy(false);
    }
  }

  return (
    <div className="card stack">
      {boot.user.is_guest ? (
        <>
          <p className="muted" style={{ fontSize: '0.92rem' }}>
            Stai usando un account locale ospite. Per sincronizzare i progressi tra più dispositivi e recuperarli su un
            altro browser, associa un’email e una password.
          </p>
          <div className="segmented" role="tablist" aria-label="Crea account o accedi">
            <button type="button" role="tab" aria-selected={authMode === 'register'} className={authMode === 'register' ? 'active' : ''} onClick={() => setAuthMode('register')}>
              Crea account
            </button>
            <button type="button" role="tab" aria-selected={authMode === 'login'} className={authMode === 'login' ? 'active' : ''} onClick={() => setAuthMode('login')}>
              Ho già un account
            </button>
          </div>
          {authMode === 'register' && (
            <div className="field" style={{ marginBottom: 0 }}>
              <label htmlFor="acc-name">Nome</label>
              <input id="acc-name" className="input" value={name} onChange={(e) => setName(e.target.value)} placeholder="Il tuo nome" autoComplete="name" />
            </div>
          )}
          <div className="field" style={{ marginBottom: 0 }}>
            <label htmlFor="acc-email">Email</label>
            <input id="acc-email" className="input" type="email" value={email} onChange={(e) => setEmail(e.target.value)} placeholder="nome@esempio.it" autoComplete="email" inputMode="email" />
          </div>
          <div className="field" style={{ marginBottom: 0 }}>
            <label htmlFor="acc-pass">Password (min. 8 caratteri)</label>
            <input
              id="acc-pass"
              className="input"
              type="password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              autoComplete={authMode === 'register' ? 'new-password' : 'current-password'}
            />
          </div>
          <button className="btn btn-primary btn-block" disabled={authBusy || !online} onClick={() => void handleAuth()}>
            {authBusy ? 'Attendere…' : authMode === 'register' ? 'Crea account e sincronizza' : 'Accedi'}
          </button>
          {!online && <p className="tiny">La creazione dell’account richiede la connessione a Internet.</p>}
          <p className="tiny">
            Le informazioni personali sono separate dai contenuti didattici condivisi. La password è protetta con Argon2;
            il token di sessione è salvato solo come hash.
          </p>
        </>
      ) : (
        <>
          <div className="row">
            <div className="seal" aria-hidden="true">
              {(boot.user.display_name || boot.user.email || '?').slice(0, 1).toUpperCase()}
            </div>
            <div className="grow">
              <strong>{boot.user.display_name}</strong>
              <div className="tiny">{boot.user.email}</div>
            </div>
            <span className="badge badge-sage">Sincronizzato</span>
          </div>
          <button className="btn btn-outline btn-sm" onClick={() => void logout()}>
            <IconLogout size={16} /> Esci dall’account
          </button>
          <p className="tiny">Uscendo tornerai a un account ospite locale; i dati dell’account restano sul server e li ritrovi effettuando l’accesso.</p>
        </>
      )}
    </div>
  );
}

export function StudioSection() {
  const boot = useStore((s) => s.boot)!;
  const settings = boot.settings;
  const updateSettings = useStore((s) => s.updateSettings);

  const deckWriting = (slug: string) => settings.writing_decks.includes(slug);
  const toggleWritingDeck = (slug: string) => {
    const next = deckWriting(slug) ? settings.writing_decks.filter((s) => s !== slug) : [...settings.writing_decks, slug];
    void updateSettings({ writing_decks: next });
  };

  return (
    <>
      <div className="card stack">
        <div className="field" style={{ marginBottom: 0 }}>
          <label htmlFor="mother-tongue">Lingua madre</label>
          <select id="mother-tongue" className="input" value={settings.mother_tongue} onChange={(e) => updateSettings({ mother_tongue: e.target.value })}>
            <option value="it">Italiano</option>
            <option value="en">English</option>
            <option value="es">Español</option>
            <option value="fr">Français</option>
            <option value="de">Deutsch</option>
            <option value="pt">Português</option>
          </select>
          <span className="hint">L’interfaccia è in italiano; la lingua madre definisce la lingua di confronto dei vocaboli.</span>
        </div>

        <div className="field" style={{ marginBottom: 0 }}>
          <span className="label" id="vocab-dir-label">Direzioni del vocabolario</span>
          <div className="segmented" role="radiogroup" aria-labelledby="vocab-dir-label">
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
                role="radio"
                aria-checked={settings.vocab_direction_mode === v}
                className={settings.vocab_direction_mode === v ? 'active' : ''}
                onClick={() => updateSettings({ vocab_direction_mode: v })}
              >
                {label}
              </button>
            ))}
          </div>
          <span className="hint">Le due direzioni hanno progressi, difficoltà e pianificazioni indipendenti.</span>
        </div>

        {settings.vocab_direction_mode === 'both' && (
          <div>
            <label htmlFor="share" className="label" style={{ display: 'block', marginBottom: 4 }}>
              Distribuzione: {settings.vocab_jp_it_share}% giapponese → italiano · {100 - settings.vocab_jp_it_share}% italiano → giapponese
            </label>
            <input
              id="share"
              type="range"
              min={10}
              max={90}
              step={5}
              value={settings.vocab_jp_it_share}
              onChange={(e) => updateSettings({ vocab_jp_it_share: Number(e.target.value) })}
            />
          </div>
        )}
      </div>

      <div className="section">
        <div className="section-title">Pratica di scrittura · かく</div>
        <div className="card">
          <Row title="Attiva la scrittura" hint="Facoltativa globalmente; attivabile anche durante una sessione (carte successive)">
            <Toggle checked={settings.writing_enabled} onChange={(v) => updateSettings({ writing_enabled: v })} label="Pratica di scrittura" />
          </Row>
          <div style={{ paddingTop: 12 }}>
            <div className="label" style={{ fontSize: '0.72rem', fontWeight: 600, color: 'var(--ink-2)', marginBottom: 8, fontFamily: 'var(--font-mono)', letterSpacing: '0.06em', textTransform: 'uppercase' }}>
              Mazzi con scrittura attiva
            </div>
            <div className="chip-list">
              {boot.decks.map((d) => (
                <button
                  key={d.slug}
                  type="button"
                  className={`chip ${deckWriting(d.slug) ? 'active' : ''}`}
                  onClick={() => toggleWritingDeck(d.slug)}
                  aria-pressed={deckWriting(d.slug)}
                >
                  {d.name}
                </button>
              ))}
            </div>
            <p className="tiny" style={{ marginTop: 10 }}>
              La verifica controlla kana, kana piccoli, sokuon, dakuten/handakuten, vocali lunghe, varianti valide e kanji.
              Accetta tastiera giapponese e romaji. Un errore di scrittura non azzera la conoscenza del significato.
            </p>
          </div>
        </div>
      </div>
    </>
  );
}

export function CaricoSection() {
  const boot = useStore((s) => s.boot)!;
  const settings = boot.settings;
  const updateSettings = useStore((s) => s.updateSettings);

  return (
    <>
      <div className="card stack">
        <div>
          <div className="label" style={{ fontSize: '0.72rem', fontWeight: 600, color: 'var(--ink-2)', marginBottom: 10, fontFamily: 'var(--font-mono)', letterSpacing: '0.06em', textTransform: 'uppercase' }}>
            Nuove carte al giorno (base, prima dell’adattamento)
          </div>
          <div className="number-grid">
            {(
              [
                ['hiragana', 'Hiragana', 100, [1, 3, 5, 10]],
                ['katakana', 'Katakana', 100, [1, 3, 5, 10]],
                ['vocabolario', 'Vocaboli', 200, [5, 10, 20, 30]],
                ['grammatica', 'Grammatica', 100, [1, 2, 3, 5]],
              ] as const
            ).map(([key, label, max, presets]) => (
              <div className="field" key={key}>
                <label>{label}</label>
                <NumberStepper
                  label={`Nuove carte al giorno: ${label}`}
                  value={settings.new_cards_per_day[key]}
                  min={0}
                  max={max}
                  presets={[...presets]}
                  compact
                  onChange={(v) => void updateSettings({ new_cards_per_day: { ...settings.new_cards_per_day, [key]: v } })}
                />
              </div>
            ))}
          </div>
          <p className="tiny" style={{ marginTop: 10 }}>
            Usa − / + oppure scrivi il numero. Puoi anche scegliere un valore rapido. Il motore adattivo può ridurre le
            nuove carte o aumentarle di una al giorno per mazzo dopo più giorni in fascia alta.
          </p>
        </div>

        <div>
          <div className="label" style={{ fontSize: '0.72rem', fontWeight: 600, color: 'var(--ink-2)', marginBottom: 8, fontFamily: 'var(--font-mono)', letterSpacing: '0.06em', textTransform: 'uppercase' }}>
            Tempo disponibile al giorno
          </div>
          <div className="chip-list" role="radiogroup" aria-label="Tempo disponibile al giorno">
            {[5, 10, 15, 30, 45, 60].map((m) => (
              <button
                key={m}
                type="button"
                role="radio"
                aria-checked={settings.daily_minutes === m}
                className={`chip ${settings.daily_minutes === m ? 'active' : ''}`}
                onClick={() => updateSettings({ daily_minutes: m })}
              >
                {m} min
              </button>
            ))}
          </div>
        </div>
      </div>

      <div className="section">
        <div className="section-title">Piano adattivo · 負荷</div>
        <div className="card">
          <Row title="Piano adattivo" hint="Adatta le nuove carte alla Learning Capacity (soglie 40/75/90 configurabili)">
            <Toggle checked={settings.adaptive_enabled} onChange={(v) => updateSettings({ adaptive_enabled: v })} label="Piano adattivo" />
          </Row>
          <Row title="Salta prerequisiti" hint="Sblocca subito Katakana, Vocabolario e Grammatica (per utenti avanzati)">
            <Toggle checked={settings.skip_prerequisites} onChange={(v) => updateSettings({ skip_prerequisites: v })} label="Salta prerequisiti" />
          </Row>
          <div className="field" style={{ marginBottom: 0, paddingTop: 12 }}>
            <label htmlFor="session-mode">Modalità predefinita delle sessioni</label>
            <select id="session-mode" className="input" value={settings.session_mode} onChange={(e) => updateSettings({ session_mode: e.target.value })}>
              <option value="standard">Standard</option>
              <option value="light">Giornata leggera</option>
              <option value="intensive">Intensiva</option>
              <option value="limited">Tempo limitato</option>
            </select>
          </div>
        </div>
      </div>
    </>
  );
}

export function AspettoSection() {
  const boot = useStore((s) => s.boot)!;
  const settings = boot.settings;
  const updateSettings = useStore((s) => s.updateSettings);
  const toast = useStore((s) => s.toast);

  return (
    <div className="card">
      <Row title="Testo grande" hint="Aumenta la dimensione base dei caratteri">
        <Toggle checked={settings.large_text} onChange={(v) => updateSettings({ large_text: v })} label="Testo grande" />
      </Row>
      <Row title="Riduci animazioni" hint="Riduce le microanimazioni e le transizioni">
        <Toggle checked={settings.reduce_motion} onChange={(v) => updateSettings({ reduce_motion: v })} label="Riduci animazioni" />
      </Row>
      <Row title="Mostra lettura (furigana)" hint="Mostra la lettura kana sotto i vocaboli giapponesi">
        <Toggle checked={settings.show_furigana} onChange={(v) => updateSettings({ show_furigana: v })} label="Mostra lettura" />
      </Row>
      <Row title="Notifiche di studio" hint="Promemoria delle ripetizioni (richiede permesso del browser)">
        <Toggle
          checked={settings.notifications_enabled}
          onChange={async (v) => {
            if (v && typeof Notification !== 'undefined') {
              try {
                const perm = await Notification.requestPermission();
                if (perm === 'granted') {
                  new Notification('Fudatomo', { body: 'Promemoria attivo: ti ricorderemo le ripetizioni.' });
                } else {
                  toast('Permesso notifiche non concesso dal browser.', 'info');
                }
              } catch {
                /* ignore */
              }
            }
            void updateSettings({ notifications_enabled: v });
          }}
          label="Notifiche di studio"
        />
      </Row>
    </div>
  );
}

export function SyncSection() {
  const boot = useStore((s) => s.boot)!;
  const settings = boot.settings;
  const online = useStore((s) => s.online);
  const outboxCount = useStore((s) => s.outboxCount);
  const syncing = useStore((s) => s.syncing);
  const lastSyncAt = useStore((s) => s.lastSyncAt);
  const updateSettings = useStore((s) => s.updateSettings);
  const syncNow = useStore((s) => s.syncNow);
  const [conflicts, setConflicts] = useState<Record<string, unknown>[]>([]);

  useEffect(() => {
    if (!online || !boot.user.is_guest) return;
    api
      .getConflicts()
      .then((r) => setConflicts(r.conflicts))
      .catch(() => undefined);
  }, [online, boot.user.is_guest]);

  return (
    <>
      <div className="card">
        <Row title="Sincronizzazione automatica" hint="Invia le operazioni offline e scarica gli aggiornamenti quando torna la connessione">
          <Toggle checked={settings.sync_enabled} onChange={(v) => updateSettings({ sync_enabled: v })} label="Sincronizzazione automatica" />
        </Row>
        <Row title="Modalità offline" hint="Mantiene una cache locale di mazzi, progressi e impostazioni per studiare senza connessione">
          <Toggle checked={settings.offline_mode} onChange={(v) => updateSettings({ offline_mode: v })} label="Modalità offline" />
        </Row>
      </div>

      <div className="card-soft" style={{ marginTop: 14 }}>
        <div className="row-between wrap">
          <div>
            <span className="kicker">Stato · 状態</span>
            <div style={{ fontWeight: 800, fontSize: '1rem' }}>
              {online ? 'Online' : 'Offline'} · coda {outboxCount}
            </div>
            <div className="tiny">
              {lastSyncAt ? `Ultima sincronizzazione: ${new Date(lastSyncAt).toLocaleTimeString('it-IT')}` : 'Nessuna sincronizzazione in questa sessione'}
            </div>
            <div className="tiny">Dispositivo: {api.deviceId().slice(0, 8)}…</div>
          </div>
          <button className="btn btn-outline btn-sm" disabled={syncing || !online} onClick={() => void syncNow()}>
            <IconRefresh size={16} /> {syncing ? 'Sincronizzo…' : 'Sincronizza ora'}
          </button>
        </div>
      </div>

      <div className="info-banner" style={{ marginTop: 14 }}>
        <IconCloud size={18} />
        <span>
          Ogni operazione ha un UUID e un timestamp: le revisioni già registrate non vengono mai duplicate. In caso di
          conflitto, lo storico è preservato e la revisione viene riapplicata sulla versione più recente.
        </span>
      </div>

      {conflicts.length > 0 && (
        <div className="section">
          <div className="section-title">Conflitti risolti automaticamente</div>
          <div className="list">
            {conflicts.slice(0, 10).map((c) => (
              <div key={String(c.id)} className="list-item">
                <IconShield size={16} style={{ color: 'var(--moss)', flexShrink: 0 }} />
                <div className="grow">
                  <div className="title" style={{ fontSize: '0.86rem' }}>
                    {String(c.entity_type)} · {String(c.resolution)}
                  </div>
                  <div className="sub">{String((c.details as { reason?: string })?.reason ?? '')}</div>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </>
  );
}

export function BackupSection() {
  const toast = useStore((s) => s.toast);
  const refreshBootstrap = useStore((s) => s.refreshBootstrap);
  const fileRef = useRef<HTMLInputElement>(null);

  async function downloadBackup() {
    try {
      const data = await api.getBackup();
      const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `fudatomo-backup-${new Date().toISOString().slice(0, 10)}.json`;
      a.click();
      URL.revokeObjectURL(url);
      toast('Backup scaricato.', 'success');
    } catch (e) {
      toast(e instanceof Error ? e.message : 'Backup non disponibile offline', 'error');
    }
  }

  async function handleRestoreFile(file: File) {
    try {
      const text = await file.text();
      const parsed = JSON.parse(text);
      const res = await api.restoreBackup(parsed);
      toast(`Ripristino completato: ${res.reviews_imported} revisioni importate (nessun duplicato).`, 'success');
      await refreshBootstrap();
    } catch (e) {
      toast(e instanceof Error ? e.message : 'File di backup non valido', 'error');
    }
  }

  return (
    <div className="card stack">
      <p className="muted" style={{ fontSize: '0.92rem' }}>
        Esporta tutti i dati personali (progressi, storico delle ripetizioni, sessioni, impostazioni) in un file JSON.
        Il ripristino è idempotente: le revisioni già presenti non vengono duplicate.
      </p>
      <div className="row wrap">
        <button className="btn btn-outline btn-sm" onClick={() => void downloadBackup()}>
          <IconDownload size={16} /> Esporta backup
        </button>
        <button className="btn btn-outline btn-sm" onClick={() => fileRef.current?.click()}>
          <IconUpload size={16} /> Ripristina da file
        </button>
        <input
          ref={fileRef}
          type="file"
          accept="application/json,.json"
          className="visually-hidden"
          aria-label="File di backup da ripristinare"
          onChange={(e) => {
            const f = e.target.files?.[0];
            if (f) void handleRestoreFile(f);
            e.target.value = '';
          }}
        />
      </div>
      <div className="info-banner">
        <IconInfo size={17} />
        <span>I dati personali sono separati dai contenuti didattici condivisi. Il backend accetta solo richieste autenticate e valida i dati lato server.</span>
      </div>
    </div>
  );
}

export function InfoSection() {
  return (
    <div className="stack">
      <div className="card stack">
        <div className="row">
          <div className="deck-glyph" aria-hidden="true">ふ</div>
          <div>
            <strong style={{ fontFamily: 'var(--font-display)', fontSize: '1.2rem' }}>Fudatomo</strong>
            <div className="tiny">versione 0.1.0 · SRS adattivo per il giapponese</div>
          </div>
        </div>
        <p className="muted" style={{ fontSize: '0.92rem' }}>
          Frontend React + TypeScript (PWA offline) · backend Rust con API REST · database SQLite (locale) o PostgreSQL
          (server). Il frontend non accede mai al database: l’unico canale è l’API backend.
        </p>
      </div>
      <div className="card">
        <div className="section-title" style={{ marginTop: 0 }}>Scorciatoie da tastiera in studio</div>
        <div className="kv-grid">
          <div className="kv"><div className="k">Mostra risposta</div><div className="v" style={{ fontSize: '1.1rem' }}>Spazio / Invio</div></div>
          <div className="kv"><div className="k">Valuta</div><div className="v" style={{ fontSize: '1.1rem' }}>1 · 2 · 3 · 4</div></div>
          <div className="kv"><div className="k">Continua dopo il feedback</div><div className="v" style={{ fontSize: '1.1rem' }}>Invio</div></div>
          <div className="kv"><div className="k">Aumenta / diminuisci un valore</div><div className="v" style={{ fontSize: '1.1rem' }}>↑ / ↓</div></div>
        </div>
      </div>
      <div className="card">
        <div className="section-title" style={{ marginTop: 0 }}>Contenuti</div>
        <p className="tiny">
          Hiragana e Katakana (46 base ciascuno, kana piccoli, dakuten/handakuten, yōon, suoni estesi), 500 vocaboli,
          120 strutture grammaticali. Le combinazioni kana sono introdotte dinamicamente quando i componenti sono
          disponibili. Nessun dato di pitch accent viene inventato.
        </p>
      </div>
    </div>
  );
}

/** Sottopagina «Elimina tutti i dati»: azzeramento completo con conferma digitata. */
export function DataSection() {
  const boot = useStore((s) => s.boot)!;
  const wipeAllData = useStore((s) => s.wipeAllData);
  const toast = useStore((s) => s.toast);
  const navigate = useNavigate();
  const [confirmText, setConfirmText] = useState('');
  const [busy, setBusy] = useState(false);
  const isGuest = !!boot.user.is_guest;
  const canWipe = confirmText.trim().toUpperCase() === 'ELIMINA' && !busy;

  async function handleWipe() {
    if (!canWipe) return;
    setBusy(true);
    try {
      await wipeAllData('ELIMINA');
      toast('Tutti i dati sono stati eliminati.', 'success');
      navigate('/onboarding', { replace: true });
    } catch (e) {
      toast(e instanceof Error ? e.message : 'Eliminazione non riuscita', 'error');
      setBusy(false);
    }
  }

  return (
    <>
      <div className="card stack">
        <p className="muted" style={{ fontSize: '0.92rem' }}>
          Questa operazione elimina in modo definitivo tutti i dati personali associati al tuo account e riporta le
          impostazioni ai valori predefiniti. Non può essere annullata.
        </p>
        <div>
          <div className="kicker" style={{ marginBottom: 6 }}>Cosa viene eliminato</div>
          <ul className="wipe-list">
            <li>Progressi di tutte le carte (stabilità, scadenze, stato)</li>
            <li>Storico completo delle ripetizioni e dei tentativi di scrittura</li>
            <li>Sessioni di studio, anche quelle in pausa o interrotte</li>
            <li>Piani giornalieri, metriche adattive e Learning Capacity</li>
            <li>Pause programmate e giornate speciali</li>
            <li>Risultati del test di posizionamento</li>
            <li>Coda di sincronizzazione, conflitti e registro delle modifiche</li>
            <li>Impostazioni (direzioni, scrittura, nuove carte, aspetto): tornano ai default</li>
            <li>La copia locale dell’app (cache offline, coda e sessione locale del browser)</li>
          </ul>
        </div>
        <div className="info-banner warn">
          <IconInfo size={17} />
          <span>
            {isGuest
              ? 'Stai usando un account ospite: verrà eliminato anche l’account stesso e l’app ripartirà da zero con l’onboarding.'
              : 'Il tuo account (email e password) resta attivo e potrai continuare ad accedere: vengono azzerati solo i dati di studio e le impostazioni.'}
          </span>
        </div>
      </div>

      <div className="card danger-zone stack" style={{ marginTop: 14 }}>
        <div className="row">
          <span className="danger-icon" aria-hidden="true">
            <IconTrash size={20} />
          </span>
          <strong style={{ fontSize: '1.05rem' }}>Zona pericolosa</strong>
        </div>
        <p className="muted" style={{ fontSize: '0.9rem' }}>
          Per confermare, scrivi <strong>ELIMINA</strong> nel campo qui sotto. Il pulsante resta disabilitato finché il
          testo non corrisponde.
        </p>
        <div className="field" style={{ marginBottom: 0 }}>
          <label htmlFor="wipe-confirm">Scrivi ELIMINA per confermare</label>
          <input
            id="wipe-confirm"
            className="input"
            value={confirmText}
            onChange={(e) => setConfirmText(e.target.value)}
            placeholder="ELIMINA"
            autoComplete="off"
            autoCapitalize="characters"
            spellCheck={false}
            disabled={busy}
          />
        </div>
        <button
          type="button"
          className="btn btn-danger btn-block"
          disabled={!canWipe}
          onClick={() => void handleWipe()}
        >
          <IconTrash size={18} /> {busy ? 'Eliminazione in corso…' : 'Elimina tutti i dati'}
        </button>
        <button type="button" className="btn btn-ghost btn-block" onClick={() => navigate('/impostazioni/backup', { state: { fromSettings: true } })}>
          Prima di eliminare, esporta un backup
        </button>
      </div>
    </>
  );
}
