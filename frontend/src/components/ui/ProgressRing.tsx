import { bandLabels } from '../../utils/format';

interface Props {
  capacity: number;
  band?: string;
  size?: number;
}

/**
 * Gauge "sole al tramonto": arco spesso con estremità arrotondate, riempimento
 * in gradiente pesca→terracotta, tacche morbide. Nessun bordo netto.
 */
export function CapacityRing({ capacity, band, size = 230 }: Props) {
  const value = Math.max(0, Math.min(100, capacity));
  const r = 80;
  const cx = 115;
  const cy = 108;
  const circumference = Math.PI * r;
  const fraction = value / 100;
  const bandKey =
    band ?? (value < 40 ? 'overload' : value < 75 ? 'moderate' : value <= 90 ? 'optimal' : 'high_headroom');
  const color =
    bandKey === 'overload'
      ? '#e37a6c'
      : bandKey === 'moderate'
        ? '#e9b06a'
        : bandKey === 'optimal'
          ? 'url(#cap-grad)'
          : '#b4bd7a';
  const badgeClass =
    bandKey === 'overload'
      ? 'badge-danger'
      : bandKey === 'moderate'
        ? 'badge-amber'
        : bandKey === 'optimal'
          ? 'badge-lavender'
          : 'badge-sage';

  const ticks = Array.from({ length: 9 }, (_, i) => {
    const angle = Math.PI * (1 - i / 8);
    const x1 = cx + Math.cos(angle) * (r + 15);
    const y1 = cy - Math.sin(angle) * (r + 15);
    const x2 = cx + Math.cos(angle) * (r + 20);
    const y2 = cy - Math.sin(angle) * (r + 20);
    return { x1, y1, x2, y2 };
  });

  return (
    <div className="capacity-wrap">
      <div className="capacity-ring" style={{ width: size, height: size * 0.56 }}>
        <svg
          viewBox="0 0 230 136"
          role="img"
          aria-label={`Capacità di apprendimento ${Math.round(value)} su 100, ${bandLabels[bandKey] ?? ''}`}
        >
          <defs>
            <linearGradient id="cap-grad" x1="0" y1="0" x2="1" y2="0">
              <stop offset="0" stopColor="#f9c7a6" />
              <stop offset="0.55" stopColor="#f39a72" />
              <stop offset="1" stopColor="#e8654a" />
            </linearGradient>
          </defs>
          {/* binario */}
          <path
            d={`M ${cx - r} ${cy} A ${r} ${r} 0 0 1 ${cx + r} ${cy}`}
            fill="none"
            stroke="rgba(255,210,175,0.14)"
            strokeWidth="16"
            strokeLinecap="round"
          />
          {/* valore */}
          <path
            d={`M ${cx - r} ${cy} A ${r} ${r} 0 0 1 ${cx + r} ${cy}`}
            fill="none"
            stroke={color}
            strokeWidth="16"
            strokeLinecap="round"
            strokeDasharray={`${circumference * fraction} ${circumference}`}
            style={{ transition: 'stroke-dasharray 0.5s ease' }}
          />
          {/* tacche morbide */}
          {ticks.map((t, i) => (
            <line key={i} x1={t.x1} y1={t.y1} x2={t.x2} y2={t.y2} stroke="rgba(246,181,143,0.42)" strokeWidth="2.5" strokeLinecap="round" />
          ))}
        </svg>
        <div className="capacity-center">
          <div className="capacity-value">{Math.round(value)}%</div>
          <div className="capacity-label">Capacità di apprendimento</div>
        </div>
      </div>
      <div className="capacity-band">
        <span className={`badge ${badgeClass}`}>{bandLabels[bandKey] ?? bandKey}</span>
      </div>
    </div>
  );
}

/** Barra orizzontale riutilizzabile. */
export function HBar({
  label,
  value,
  max,
  suffix,
  tone,
}: {
  label: string;
  value: number;
  max: number;
  suffix?: string | number;
  tone?: string;
}) {
  const pct = max > 0 ? Math.min(100, Math.max(0, (value / max) * 100)) : 0;
  return (
    <div className="hbar-row">
      <span className="name" title={label}>
        {label}
      </span>
      <div className="track" role="progressbar" aria-valuenow={Math.round(pct)} aria-valuemin={0} aria-valuemax={100} aria-label={label}>
        <span style={{ width: `${pct}%`, background: tone }} />
      </div>
      <span className="num">{suffix ?? Math.round(value)}</span>
    </div>
  );
}

/** Grafico a barre giornaliero dei giorni di studio. */
export function DailyBars<T extends { date: string }>({
  data,
  valueKey = 'reviews',
  label = 'Ripetizioni per giorno',
  secondaryKey,
}: {
  data: T[];
  valueKey?: string;
  label?: string;
  secondaryKey?: string;
}) {
  const get = (d: T, k: string) => Number((d as Record<string, unknown>)[k] ?? 0);
  const values = data.map((d) => get(d, valueKey));
  const max = Math.max(1, ...values);
  const first = data[0]?.date?.slice(5).replace('-', '/') ?? '';
  const last = data[data.length - 1]?.date?.slice(5).replace('-', '/') ?? '';
  return (
    <div>
      <div className="bar-chart" role="img" aria-label={label}>
        {data.map((d) => {
          const v = get(d, valueKey);
          const s = secondaryKey ? get(d, secondaryKey) : 0;
          const h = v > 0 ? Math.max(6, (v / max) * 100) : 2;
          const hs = secondaryKey && s > 0 ? Math.max(4, (s / max) * 100) : 0;
          return (
            <div className="bar-col" key={d.date} title={`${d.date}: ${v}${secondaryKey ? ` (${s})` : ''}`}>
              {secondaryKey && hs > 0 && <span className="bar total" style={{ height: `${hs}%` }} />}
              <span className={`bar ${v === 0 ? 'is-zero' : ''}`} style={{ height: `${h}%` }} />
            </div>
          );
        })}
      </div>
      <div className="chart-labels">
        <span>{first}</span>
        <span>{last}</span>
      </div>
    </div>
  );
}
