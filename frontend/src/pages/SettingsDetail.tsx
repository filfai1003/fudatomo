import { useLocation, useNavigate, useParams } from 'react-router-dom';
import { IconArrowLeft } from '../components/ui/Icons';
import {
  SECTIONS,
  AccountSection,
  StudioSection,
  CaricoSection,
  AspettoSection,
  SyncSection,
  BackupSection,
  DataSection,
  InfoSection,
} from '../features/settings/sections';

export function SettingsDetail() {
  const { section = '' } = useParams();
  const navigate = useNavigate();
  const location = useLocation();
  const meta = SECTIONS[section];
  // Se siamo arrivati dall'indice delle impostazioni (o da un'altra sottopagina)
  // torniamo indietro nella cronologia: nessun doppione e il tasto Indietro del
  // browser continua a riportare alla pagina precedente reale (Altro, Home...).
  const cameFromSettings = !!(location.state as { fromSettings?: boolean } | null)?.fromSettings;
  const goBack = () => {
    if (cameFromSettings) navigate(-1);
    else navigate('/impostazioni');
  };

  if (!meta) {
    return (
      <div className="page page-narrow">
        <div className="empty">
          <div className="glyph">?</div>
          <p>Sezione non trovata.</p>
          <button className="btn btn-outline" onClick={() => navigate('/impostazioni')}>
            Torna alle impostazioni
          </button>
        </div>
      </div>
    );
  }

  return (
    <div className="page page-narrow">
      <header className="page-header">
        <button className="icon-btn" onClick={goBack} aria-label="Torna alle impostazioni">
          <IconArrowLeft size={20} />
        </button>
        <div className="grow">
          <span className="kicker jp">{meta.jp}</span>
          <h1 style={{ fontSize: '1.6rem' }}>{meta.title}</h1>
        </div>
        <span className="seal" aria-hidden="true">設</span>
      </header>

      {section === 'account' && <AccountSection />}
      {section === 'studio' && <StudioSection />}
      {section === 'carico' && <CaricoSection />}
      {section === 'aspetto' && <AspettoSection />}
      {section === 'sincronizzazione' && <SyncSection />}
      {section === 'backup' && <BackupSection />}
      {section === 'dati' && <DataSection />}
      {section === 'info' && <InfoSection />}
    </div>
  );
}
