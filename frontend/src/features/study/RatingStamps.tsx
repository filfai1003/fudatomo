import { ratingLabels } from '../../utils/format';
import { IconCheck, IconCheckDouble, IconWave, IconX } from '../../components/ui/Icons';

interface RatingStampsProps {
  onRate: (r: number) => void;
  disabled: boolean;
  preview: (r: number) => string;
}

const ICONS: Record<number, typeof IconX> = {
  1: IconX,
  2: IconWave,
  3: IconCheck,
  4: IconCheckDouble,
};

/**
 * Quattro pulsanti di valutazione colorati con icona, etichetta e intervallo
 * previsto (Ancora / Difficile / Bene / Facile). Bersagli ≥ 104 px di altezza.
 */
export function RatingStamps({ onRate, disabled, preview }: RatingStampsProps) {
  return (
    <div className="rating-grid" role="group" aria-label="Valuta la tua risposta">
      {[1, 2, 3, 4].map((r) => {
        const Icon = ICONS[r];
        return (
          <button
            key={r}
            className={`rating-btn r${r}`}
            disabled={disabled}
            onClick={() => onRate(r)}
            aria-label={`${ratingLabels[r].label}: ${ratingLabels[r].hint}. Prossimo ripasso: ${preview(r)}`}
          >
            <span className="rating-icon" aria-hidden="true">
              <Icon size={22} strokeWidth={2.6} />
            </span>
            <span className="rating-label">{ratingLabels[r].label}</span>
            <span className="rating-hint">{ratingLabels[r].hint}</span>
            <small>tra {preview(r)}</small>
          </button>
        );
      })}
    </div>
  );
}
