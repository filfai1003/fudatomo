import { NavLink, useLocation } from 'react-router-dom';
import type { ReactNode } from 'react';
import { useStore } from './store';
import {
  IconHome,
  IconLayers,
  IconTrending,
  IconBarChart,
  IconSettings,
  IconCalendar,
  IconBrain,
  IconCloudOff,
  IconRefresh,
  IconCheck,
  IconInfo,
  IconX,
  IconSparkle,
} from '../components/ui/Icons';

/** Navigazione mobile: 4 tab (la quarta «Altro» è l'hub delle sezioni secondarie). */
const tabItems = [
  { to: '/', label: 'Home', icon: IconHome, end: true },
  { to: '/mazzi', label: 'Mazzi', icon: IconLayers, end: false },
  { to: '/progressi', label: 'Progressi', icon: IconTrending, end: false },
  { to: '/altro', label: 'Altro', icon: IconSparkle, end: false },
];

/** Sidebar desktop: tutte le sezioni. */
const sideItems = [
  { to: '/', label: 'Home', jp: 'ホーム', icon: IconHome, end: true },
  { to: '/mazzi', label: 'Mazzi', jp: 'カード', icon: IconLayers, end: false },
  { to: '/progressi', label: 'Progressi', jp: 'すすみ', icon: IconTrending, end: false },
  { to: '/statistiche', label: 'Statistiche', jp: 'とうけい', icon: IconBarChart, end: false },
  { to: '/piano', label: 'Piano di studio', jp: 'けいかく', icon: IconCalendar, end: false },
  { to: '/piano-adattivo', label: 'Saturazione', jp: 'ふか', icon: IconBrain, end: false },
  { to: '/impostazioni', label: 'Impostazioni', jp: 'せってい', icon: IconSettings, end: false },
];

export function StatusStrip() {
  const online = useStore((s) => s.online);
  const outboxCount = useStore((s) => s.outboxCount);
  const syncing = useStore((s) => s.syncing);
  const syncNow = useStore((s) => s.syncNow);

  if (online && outboxCount === 0 && !syncing) return null;
  if (!online) {
    return (
      <div className="status-strip offline" role="status">
        <IconCloudOff size={17} />
        <span>Modalità offline — i progressi restano qui e si sincronizzano al ritorno della connessione.</span>
      </div>
    );
  }
  return (
    <button className="status-strip pending" role="status" onClick={() => syncNow()}>
      <IconRefresh size={17} className={syncing ? 'spin' : undefined} />
      <span>
        {syncing ? 'Sincronizzazione in corso…' : `${outboxCount} operazioni in attesa — tocca per sincronizzare`}
      </span>
    </button>
  );
}

export function ToastStack() {
  const toasts = useStore((s) => s.toasts);
  const dismiss = useStore((s) => s.dismissToast);
  if (!toasts.length) return null;
  return (
    <div className="toast-stack" aria-live="polite" aria-atomic="false">
      {toasts.map((t) => (
        <div key={t.id} className={`toast ${t.kind}`} role={t.kind === 'error' ? 'alert' : 'status'}>
          {t.kind === 'success' ? <IconCheck size={18} /> : <IconInfo size={18} />}
          <span className="grow">{t.message}</span>
          {t.action && (
            <button
              type="button"
              className="btn btn-outline btn-sm"
              onClick={() => {
                t.action!.run();
                dismiss(t.id);
              }}
            >
              {t.action.label}
            </button>
          )}
          <button
            className="btn-ghost icon-btn"
            style={{ width: 44, height: 44, border: 'none' }}
            onClick={() => dismiss(t.id)}
            aria-label="Chiudi notifica"
          >
            <IconX size={16} />
          </button>
        </div>
      ))}
    </div>
  );
}

export function Layout({ children }: { children: ReactNode }) {
  const location = useLocation();
  return (
    <div className="app-shell">
      <aside className="sidebar" aria-label="Navigazione principale">
        <div className="sidebar-brand">
          <div className="logo" aria-hidden="true">ふ</div>
          <div>
            <strong>Fudatomo</strong>
            <span>ふだともの</span>
          </div>
        </div>
        <div className="sidebar-issue">見立て · Mitate · 日本語</div>
        {sideItems.map(({ to, label, jp, icon: Icon, end }) => (
          <NavLink key={to} to={to} end={end} className={({ isActive }) => `nav-item ${isActive ? 'active' : ''}`}>
            <Icon size={19} />
            <span>{label}</span>
            <span className="nav-jp jp">{jp}</span>
          </NavLink>
        ))}
        <div className="sidebar-foot">
          <NavLink to="/altro" className={location.pathname === '/altro' ? 'active' : ''}>
            Altro · hub delle sezioni
          </NavLink>
        </div>
      </aside>
      <div className="main-col">
        <StatusStrip />
        <main>{children}</main>
        <nav className="bottom-nav" aria-label="Navigazione inferiore">
          <div className="bottom-nav-inner">
            {tabItems.map(({ to, label, icon: Icon, end }) => (
              <NavLink
                key={to}
                to={to}
                end={end}
                // «Altro» resta evidenziata anche nelle sezioni che si raggiungono da lì.
                className={({ isActive }) =>
                  `nav-item ${isActive || (to === '/altro' && /^\/(statistiche|piano|impostazioni)/.test(location.pathname)) ? 'active' : ''}`
                }
              >
                <Icon size={21} />
                <span>{label}</span>
              </NavLink>
            ))}
          </div>
        </nav>
      </div>
    </div>
  );
}
