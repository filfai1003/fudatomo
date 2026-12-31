import { Link } from 'react-router-dom';
import { useStore } from '../app/store';
import {
  IconBarChart,
  IconCalendar,
  IconBrain,
  IconSettings,
  IconCloud,
  IconShield,
  IconChevronRight,
} from '../components/ui/Icons';

/** «Altro»: hub delle sezioni secondarie (sostituisce le voci extra nella barra mobile). */
export function Altro() {
  const boot = useStore((s) => s.boot)!;
  const online = useStore((s) => s.online);
  const outboxCount = useStore((s) => s.outboxCount);

  return (
    <div className="page page-narrow">
      <header className="masthead">
        <div className="masthead-left">
          <span className="kicker">その他 · Altro</span>
          <h1>Altro</h1>
        </div>
        <span className="seal rotate" aria-hidden="true">他</span>
      </header>
      <p className="muted" style={{ marginBottom: 16 }}>
        Statistiche, piano di studio, guida alla saturazione e impostazioni.
      </p>

      <div className="hub-grid">
        <Link to="/statistiche" className="hub-card">
          <span className="icon-disc sun" aria-hidden="true">
            <IconBarChart size={20} />
          </span>
          <strong>Statistiche</strong>
          <span>Accuratezza, tempi, stabilità, distribuzioni</span>
        </Link>
        <Link to="/piano" className="hub-card">
          <span className="icon-disc" aria-hidden="true">
            <IconCalendar size={20} />
          </span>
          <strong>Piano di studio</strong>
          <span>7 giorni, pause, carico previsto</span>
        </Link>
        <Link to="/piano-adattivo" className="hub-card">
          <span className="icon-disc green" aria-hidden="true">
            <IconBrain size={20} />
          </span>
          <strong>Saturazione</strong>
          <span>Come funziona la Learning Capacity</span>
        </Link>
        <Link to="/impostazioni" className="hub-card">
          <span className="icon-disc gold" aria-hidden="true">
            <IconSettings size={20} />
          </span>
          <strong>Impostazioni</strong>
          <span>Account, studio, aspetto, backup</span>
        </Link>
        <Link to="/impostazioni/sincronizzazione" state={{ fromSettings: true }} className="hub-card wide">
          <span className="icon-disc" aria-hidden="true">
            <IconCloud size={20} />
          </span>
          <span className="grow">
            <strong>Sincronizzazione e offline</strong>
            <span>
              {online ? 'Online' : 'Offline'} · {outboxCount} operazioni in coda · cache {boot.settings.offline_mode ? 'attiva' : 'disattivata'}
            </span>
          </span>
          <IconChevronRight size={18} aria-hidden="true" />
        </Link>
        <Link to="/impostazioni/backup" state={{ fromSettings: true }} className="hub-card wide">
          <span className="icon-disc" aria-hidden="true">
            <IconShield size={20} />
          </span>
          <span className="grow">
            <strong>Backup e ripristino</strong>
            <span>Esporta o ripristina i tuoi dati personali</span>
          </span>
          <IconChevronRight size={18} aria-hidden="true" />
        </Link>
      </div>

      <p className="tiny" style={{ textAlign: 'center', marginTop: 22 }}>
        Fudatomo 0.1.0 · 見立て Mitate
      </p>
    </div>
  );
}
