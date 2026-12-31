import { useCallback, useEffect, useState } from 'react';
import * as api from '../api';
import type { StatsResponse } from '../types';
import { useOnlineStatus } from './useOnlineStatus';

/** Carica le statistiche complete quando online; segnala errore offline. */
export function useStats() {
  const online = useOnlineStatus();
  const [stats, setStats] = useState<StatsResponse | null>(null);
  const [error, setError] = useState(false);
  const [tick, setTick] = useState(0);

  useEffect(() => {
    let cancelled = false;
    if (!online) {
      setError(true);
      return;
    }
    api
      .getStats()
      .then((s) => {
        if (!cancelled) setStats(s);
      })
      .catch(() => {
        if (!cancelled) setError(true);
      });
    return () => {
      cancelled = true;
    };
  }, [online, tick]);

  const reload = useCallback(() => setTick((t) => t + 1), []);
  const loading = online && !stats && !error;
  return { stats, error, loading, reload };
}
