import { Link, useNavigate } from 'react-router-dom';
import { useStore } from '../app/store';
import { HomeHero, DeckCover, type DeckCoverKind } from '../components/ui/Landscape';
import {
  IconPlay,
  IconFlame,
  IconCloud,
  IconRefresh,
  IconLock,
  IconBell,
} from '../components/ui/Icons';
import { deckIcons, formatDateIt, greeting, todayISO } from '../utils/format';

export function Home() {
  const boot = useStore((s) => s.boot)!;
  const session = useStore((s) => s.session);
  const online = useStore((s) => s.online);
  const navigate = useNavigate();

  const plan = boot.plan;
  const unlocked = boot.decks.filter((d) => d.unlocked);
  const newAvailable = plan.budget.decks
    .filter((d) => unlocked.some((u) => u.slug === d.slug))
    .reduce((sum, d) => sum + Math.max(0, d.budget - (plan.new_used_today[d.slug] ?? 0)), 0);
  const dueToday = boot.stats.due_today;
  const cardsToday = dueToday + newAvailable;
  const hasActive = !!session && session.status !== 'completed';
  const name = boot.user.display_name && boot.user.display_name !== 'Studente' ? boot.user.display_name : null;
  const capacity = Math.round(plan.capacity.capacity);
  const ringR = 21;
  const ringC = 2 * Math.PI * ringR;

  return (
    <div className="page page-narrow home-page">
      {/* Immagine di sfondo: non occupa spazio nel flusso, il contenuto le passa davanti */}
      <div className="home-backdrop" aria-hidden="true">
        <div className="hero-frame">
          <HomeHero />
        </div>
      </div>

      <header className="topbar">
        <div className="topbar-brand">
          <span className="topbar-logo" aria-hidden="true">ふ</span>
          <span className="brand-text">
            <strong>Fudatomo</strong>
            <span>ふだともの</span>
          </span>
        </div>
        <Link to="/impostazioni/aspetto" className="icon-btn" aria-label="Notifiche e promemoria">
          <IconBell size={20} />
        </Link>
      </header>

      <div className="home-hello">
        <span className="kicker">今日 · {formatDateIt(todayISO(), true)}</span>
        <h1>{greeting()}!</h1>
        <p>{name ? `${name}, riprendi il tuo studio giapponese.` : 'Riprendi il tuo studio giapponese.'}</p>
      </div>

      <button
        className="cta-card"
        onClick={() => navigate('/studio', { state: hasActive ? {} : { decks: unlocked.map((d) => d.slug) } })}
      >
        <span className="play" aria-hidden="true">
          <IconPlay size={24} />
        </span>
        <span className="grow">
          <strong>{hasActive ? 'Riprendi ora' : 'Studia ora'}</strong>
          <span className="line">
            {hasActive
              ? `${session!.remaining} ${session!.remaining === 1 ? 'carta rimasta' : 'carte rimaste'} · ${session!.answered} ${session!.answered === 1 ? 'completata' : 'completate'}`
              : cardsToday === 0
                ? 'Nessuna carta in scadenza oggi'
                : `${cardsToday} ${cardsToday === 1 ? 'carta da ripassare' : 'carte da ripassare'}`}
          </span>
        </span>
        <span className="go" aria-hidden="true">›</span>
      </button>

      <div className="mini-grid">
        <div className="mini-card">
          <span className="icon-disc" aria-hidden="true">
            <IconFlame size={20} />
          </span>
          <span>
            <span className="big">{boot.stats.active_days_7}</span>
            <span className="lbl">giorni attivi · ultimi 7</span>
          </span>
        </div>
        <button className="mini-card" onClick={() => navigate('/piano-adattivo')} aria-label={`Piano adattivo: capacità ${capacity} su 100, ${plan.band_label}`}>
          <span className="ring-mini" aria-hidden="true">
            <svg viewBox="0 0 52 52">
              <circle cx="26" cy="26" r={ringR} fill="none" stroke="rgba(247,181,141,0.18)" strokeWidth="5" />
              <circle
                cx="26"
                cy="26"
                r={ringR}
                fill="none"
                stroke="#f39268"
                strokeWidth="5"
                strokeLinecap="round"
                strokeDasharray={`${(ringC * capacity) / 100} ${ringC}`}
                transform="rotate(-90 26 26)"
              />
            </svg>
            <b>{capacity}%</b>
          </span>
          <span>
            <span className="big" style={{ fontSize: '1.05rem' }}>Piano adattivo</span>
            <span className="lbl">{plan.band_label}</span>
          </span>
        </button>
      </div>

      {!online && (
        <div className="info-banner warn" style={{ marginTop: 14 }}>
          <IconCloud size={18} />
          <span>
            Stai studiando offline. I progressi vengono salvati sul dispositivo e sincronizzati automaticamente quando
            torni online.
          </span>
        </div>
      )}

      {boot.stats.overdue > 0 && (
        <div className="info-banner" style={{ marginTop: 12 }}>
          <IconRefresh size={18} />
          <span>
            Hai {boot.stats.overdue} carte arretrate: il motore le distribuisce gradualmente nei prossimi giorni, senza
            azzerare i progressi. Oggi ne mostrerà al massimo {plan.capacity.overdue_recovery_cap}.
          </span>
        </div>
      )}

      <div className="section">
        <div className="section-title">
          <span>I tuoi mazzi</span>
          <Link to="/mazzi" className="link">
            Tutti →
          </Link>
        </div>
        <div className="deck-grid">
          {boot.decks.map((deck) => {
            const total = Math.max(1, deck.counts.base_cards || deck.counts.total_cards);
            // include anche ciò che conoscevi già prima dell'app
            const learned = Math.min(total, deck.counts.learned_new + deck.counts.known_existing + deck.counts.placement);
            const pct = Math.min(100, Math.round((learned / total) * 100));
            const kind = (['hiragana', 'katakana', 'vocabolario', 'grammatica'].includes(deck.slug)
              ? deck.slug
              : 'hiragana') as DeckCoverKind;
            return (
              <Link
                key={deck.slug}
                to={deck.unlocked ? `/mazzi/${deck.slug}` : '/mazzi'}
                className={`deck-tile ${deck.unlocked ? '' : 'locked'}`}
                aria-label={`${deck.name}: ${deck.unlocked ? `${learned} apprese su ${total}` : deck.unlock_reason}`}
              >
                <DeckCover kind={kind} />
                {deck.unlocked ? (
                  <span className="glyph" aria-hidden="true">{deckIcons[deck.slug]}</span>
                ) : (
                  <span className="glyph lock" aria-hidden="true"><IconLock size={16} /></span>
                )}
                <span className="tile-body">
                  <b>{deck.name}</b>
                  {deck.unlocked ? (
                    <>
                      <span className="count">{learned} / {total}</span>
                      <span className="progress-bar" aria-hidden="true">
                        <span style={{ width: `${pct}%` }} />
                      </span>
                    </>
                  ) : (
                    <span className="reason">Bloccato</span>
                  )}
                </span>
              </Link>
            );
          })}
        </div>
      </div>
    </div>
  );
}
