import { Link } from 'react-router-dom';
import { useStore } from '../app/store';
import {
  IconChevronRight,
  IconUser,
  IconPen,
  IconLayers,
  IconEye,
  IconCloud,
  IconShield,
  IconTrash,
  IconInfo,
} from '../components/ui/Icons';

const langLabels: Record<string, string> = {
  it: 'Italiano',
  en: 'English',
  es: 'Español',
  fr: 'Français',
  de: 'Deutsch',
  pt: 'Português',
};

const directionLabels: Record<string, string> = {
  jp_it: 'Giapponese → Italiano',
  it_jp: 'Italiano → Giapponese',
  both: 'Entrambe le direzioni',
};

/** Impostazioni: pagina indice. Ogni voce apre una sottopagina dedicata. */
export function Settings() {
  const boot = useStore((s) => s.boot)!;
  const settings = boot.settings;
  const online = useStore((s) => s.online);
  const outboxCount = useStore((s) => s.outboxCount);

  const budget = settings.new_cards_per_day;
  const items = [
    {
      key: 'account',
      jp: 'アカウント',
      title: 'Account',
      summary: boot.user.is_guest
        ? 'Account locale ospite · associa un’email per sincronizzare'
        : `${boot.user.display_name} · ${boot.user.email ?? ''}`,
      icon: IconUser,
    },
    {
      key: 'studio',
      jp: 'べんきょう',
      title: 'Lingua, direzioni e scrittura',
      summary: `${langLabels[settings.mother_tongue] ?? settings.mother_tongue} · ${directionLabels[settings.vocab_direction_mode] ?? settings.vocab_direction_mode}${
        settings.vocab_direction_mode === 'both' ? ` (${settings.vocab_jp_it_share}/${100 - settings.vocab_jp_it_share})` : ''
      } · scrittura ${settings.writing_enabled ? 'attiva' : 'disattivata'}`,
      icon: IconPen,
    },
    {
      key: 'carico',
      jp: 'ふか',
      title: 'Nuove carte, tempo e piano adattivo',
      summary: `Hiragana ${budget.hiragana} · Katakana ${budget.katakana} · Vocabolario ${budget.vocabolario} · Grammatica ${budget.grammatica} al giorno · ${settings.daily_minutes} min`,
      icon: IconLayers,
    },
    {
      key: 'aspetto',
      jp: 'みため',
      title: 'Aspetto, accessibilità e notifiche',
      summary: `Testo ${settings.large_text ? 'grande' : 'normale'} · animazioni ${settings.reduce_motion ? 'ridotte' : 'standard'} · furigana ${
        settings.show_furigana ? 'sì' : 'no'
      } · notifiche ${settings.notifications_enabled ? 'attive' : 'spente'}`,
      icon: IconEye,
    },
    {
      key: 'sincronizzazione',
      jp: 'どうき',
      title: 'Sincronizzazione e offline',
      summary: `${online ? 'Online' : 'Offline'} · cache offline ${settings.offline_mode ? 'attiva' : 'disattivata'} · ${outboxCount} operazioni in coda`,
      icon: IconCloud,
    },
    {
      key: 'backup',
      jp: 'バックアップ',
      title: 'Backup e ripristino',
      summary: 'Esporta o ripristina progressi, storico e impostazioni',
      icon: IconShield,
    },
    {
      key: 'dati',
      jp: 'データ',
      title: 'Elimina tutti i dati',
      summary: 'Azzera progressi, storico, sessioni e impostazioni — richiede conferma «ELIMINA»',
      icon: IconTrash,
    },
    {
      key: 'info',
      jp: 'について',
      title: 'Informazioni',
      summary: 'Fudatomo 0.1.0 · architettura, privacy, scorciatoie',
      icon: IconInfo,
    },
  ];

  const groups: { title: string; keys: string[] }[] = [
    { title: 'Studio', keys: ['studio', 'carico'] },
    { title: 'Aspetto e notifiche', keys: ['aspetto'] },
    { title: 'Account e dati', keys: ['account', 'sincronizzazione', 'backup', 'dati'] },
    { title: 'Informazioni', keys: ['info'] },
  ];

  return (
    <div className="page page-narrow">
      <header className="masthead">
        <div className="masthead-left">
          <span className="kicker">設定 · Impostazioni</span>
          <h1>Impostazioni</h1>
        </div>
        <span className="seal rotate" aria-hidden="true">設</span>
      </header>

      {groups.map((group, gi) => (
        <div className="section" key={group.title} style={{ marginTop: gi === 0 ? 4 : 22 }}>
          <div className="section-title">
            <span>{group.title}</span>
          </div>
          <nav className="list" aria-label={`Impostazioni: ${group.title}`}>
            {group.keys.map((key) => {
              const item = items.find((it) => it.key === key);
              if (!item) return null;
              const Icon = item.icon;
              return (
                <Link key={key} to={`/impostazioni/${key}`} state={{ fromSettings: true }} className="list-item settings-row">
                  <span className="settings-icon" aria-hidden="true">
                    <Icon size={20} />
                  </span>
                  <span className="grow">
                    <span className="kicker jp" aria-hidden="true">{item.jp}</span>
                    <span className="title" style={{ display: 'block' }}>{item.title}</span>
                    <span className="sub" style={{ display: 'block' }}>{item.summary}</span>
                  </span>
                  <IconChevronRight size={18} aria-hidden="true" />
                </Link>
              );
            })}
          </nav>
        </div>
      ))}
    </div>
  );
}
