import { Link } from 'react-router-dom';
import { useStore } from '../app/store';
import { CapacityRing, HBar } from '../components/ui/ProgressRing';
import { Disclosure } from '../components/ui/Disclosure';
import { IconInfo, IconLeaf, IconSparkle, IconShield, IconBrain } from '../components/ui/Icons';

const BANDS = [
  { range: 'Sopra 90', label: 'Margine disponibile', desc: 'Aumento solo dopo più giorni consecutivi in fascia alta, max +1 carta/giorno per mazzo.', cls: 'badge-sage' },
  { range: '75–90', label: 'Carico ottimale', desc: 'Prestazioni buone e carico sostenibile: le nuove carte restano stabili.', cls: 'badge-lavender' },
  { range: '40–74', label: 'Carico moderato', desc: 'Il carico inizia a pesare: nuove carte ridotte leggermente.', cls: 'badge-amber' },
  { range: 'Sotto 40', label: 'Possibile sovraccarico', desc: 'Priorità alle ripetizioni e nuove carte fino al 50% in meno.', cls: 'badge-danger' },
];

const STATE_TEXT: Record<string, string> = {
  overload: 'Il carico è alto: riduciamo le nuove carte e diamo priorità alle ripetizioni.',
  moderate: 'Il carico è sostenibile ma da tenere d’occhio: nuove carte leggermente ridotte.',
  optimal: 'Stai apprendendo con buona efficacia: il carico resta stabile.',
  high_headroom: 'C’è margine per crescere: aumentiamo solo dopo più giorni in zona alta.',
};

/** Saturazione — dashboard visuale della Learning Capacity. */
export function HowItWorks() {
  const boot = useStore((s) => s.boot)!;
  const plan = boot.plan;
  const cap = plan.capacity;

  return (
    <div className="page page-narrow">
      <header className="masthead">
        <div className="masthead-left">
          <span className="kicker">負荷 · Saturazione</span>
          <h1>Saturazione</h1>
        </div>
        <span className="seal rotate" aria-hidden="true">負</span>
      </header>

      {/* Hero: capacità attuale + stato sintetico */}
      <div className="card" style={{ marginTop: 2 }}>
        <CapacityRing capacity={cap.capacity} band={cap.band} />
        <p className="muted" style={{ textAlign: 'center', fontSize: '0.92rem', marginTop: 2, maxWidth: '34ch', marginInline: 'auto' }}>
          {STATE_TEXT[cap.band] ?? plan.band_label}
        </p>
        {boot.stats.total_reviews === 0 && (
          <p className="tiny" style={{ textAlign: 'center', marginTop: 6 }}>
            Stima iniziale: diventa personale dopo le prime ripetizioni.
          </p>
        )}
        <div className="summary-facts" style={{ marginTop: 14 }}>
          <div className="summary-fact">
            <span className="v">{cap.review_capacity}</span>
            <span className="l">Ripetizioni stimabili oggi</span>
          </div>
          <div className="summary-fact">
            <span className="v">{cap.overdue_recovery_cap}</span>
            <span className="l">Max arretrate oggi</span>
          </div>
          <div className="summary-fact">
            <span className="v">{Math.round(cap.pressure * 100)}%</span>
            <span className="l">Pressione del carico</span>
          </div>
        </div>
      </div>

      {/* Indicatori raggruppati in un'unica sezione */}
      <div className="card" style={{ marginTop: 12 }}>
        <div className="row-between" style={{ marginBottom: 10 }}>
          <strong style={{ fontFamily: 'var(--font-display)', fontSize: '1.05rem' }}>Indicatori</strong>
          <span className="tiny">componenti della capacità</span>
        </div>
        <div className="hbar-list">
          <HBar label="Accuratezza" value={cap.accuracy_score} max={100} suffix={Math.round(cap.accuracy_score)} />
          <HBar label="Velocità" value={cap.speed_score} max={100} suffix={Math.round(cap.speed_score)} />
          <HBar label="Ritenzione" value={cap.retention_score} max={100} suffix={Math.round(cap.retention_score)} />
          <HBar label="Carico di studio" value={cap.workload_score} max={100} suffix={Math.round(cap.workload_score)} />
          <HBar label="Costanza" value={cap.consistency_score} max={100} suffix={Math.round(cap.consistency_score)} />
        </div>
      </div>

      {/* Decisioni di oggi (sintetiche) */}
      <div className="card" style={{ marginTop: 12 }}>
        <div className="row-between" style={{ marginBottom: 8 }}>
          <strong style={{ fontFamily: 'var(--font-display)', fontSize: '1.05rem' }}>Decisioni di oggi</strong>
          <span className={`badge ${plan.band === 'overload' ? 'badge-danger' : plan.band === 'moderate' ? 'badge-amber' : plan.band === 'optimal' ? 'badge-lavender' : 'badge-sage'}`}>
            {plan.band_label}
          </span>
        </div>
        <div className="compact-list">
          {(plan.decisions ?? []).map((d, i) => (
            <div key={i} className="compact-row">
              <IconSparkle size={16} />
              <span>
                <strong>{d.title}</strong> — {d.impact}
              </span>
            </div>
          ))}
          {(plan.decisions ?? []).length === 0 && (
            <div className="compact-row">
              <IconInfo size={16} />
              <span>Nessuna modifica al piano in questo momento.</span>
            </div>
          )}
        </div>
      </div>

      {/* Approfondimenti in pannelli espandibili */}
      <div className="section">
        <div className="section-title">Approfondimenti</div>
        <Disclosure title="Le fasce di capacità" subtitle="Soglie iniziali 40 / 75 / 90, configurabili">
          <div className="stack">
            {BANDS.map((b) => (
              <div key={b.range} className="row-between" style={{ alignItems: 'flex-start', gap: 12 }}>
                <div className="grow">
                  <strong style={{ fontSize: '0.9rem' }}>{b.range}</strong>
                  <p className="tiny" style={{ marginTop: 2 }}>{b.desc}</p>
                </div>
                <span className={`badge ${b.cls}`}>{b.label}</span>
              </div>
            ))}
            <p className="tiny">Sono parametri iniziali configurabili, non valori scientifici universali.</p>
          </div>
        </Disclosure>

        <Disclosure title="Come si adatta il piano" subtitle="Riduzione, recupero graduale, aumenti prudenti">
          <div className="compact-list">
            <div className="compact-row">
              <IconLeaf size={16} />
              <span><strong>Riduce le nuove carte, mai lo storico.</strong> Le ripetizioni hanno priorità e le conoscenze non vengono azzerate.</span>
            </div>
            <div className="compact-row">
              <IconShield size={16} />
              <span><strong>Recupero graduale degli arretrati.</strong> Dopo giorni saltati ne mostra solo una quota al giorno, dalle più urgenti.</span>
            </div>
            <div className="compact-row">
              <IconSparkle size={16} />
              <span><strong>Aumenti prudenti.</strong> Una singola sessione positiva non basta: servono più giorni sopra 90 e max +1 carta/giorno per mazzo.</span>
            </div>
            <div className="compact-row">
              <IconBrain size={16} />
              <span><strong>Un solo motore, spiegato.</strong> Ogni decisione nasce da accuratezza, velocità, ritenzione, carico e costanza.</span>
            </div>
          </div>
        </Disclosure>

        <Disclosure title="Spiegazioni complete di oggi" subtitle="Dati e calcoli dietro le decisioni del motore">
          <div className="compact-list">
            {(plan.explanations ?? []).map((e, i) => (
              <div key={i} className="compact-row">
                <IconInfo size={16} />
                <span><strong>{e.title}</strong> — {e.detail}</span>
              </div>
            ))}
            {(plan.decisions ?? []).map((d, i) => (
              <div key={`d${i}`} className="compact-row">
                <IconInfo size={16} />
                <span><strong>{d.title}</strong> — {d.detail}</span>
              </div>
            ))}
          </div>
        </Disclosure>

        <Disclosure title="Suggerimenti" subtitle="Per mantenere il carico sostenibile">
          <ul className="wipe-list">
            <li>Imposta il tempo che puoi davvero dedicare: il piano si adatta ai 5–60 minuti configurati.</li>
            <li>Prevedi giornate piene? Inserisci una giornata leggera o una pausa nel piano di studio.</li>
            <li>Preferisci sessioni brevi e frequenti: la costanza conta più di una singola maratona.</li>
            <li>Rispondi con onestà: «Ancora» e «Difficile» aiutano il motore prima del sovraccarico.</li>
          </ul>
        </Disclosure>
      </div>

      <div className="row" style={{ marginTop: 16 }}>
        <Link to="/piano" className="btn btn-primary grow">Piano di studio</Link>
        <Link to="/impostazioni/carico" className="btn btn-outline grow">Impostazioni</Link>
      </div>
    </div>
  );
}
