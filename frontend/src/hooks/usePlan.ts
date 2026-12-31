import { useCallback, useState } from 'react';
import * as api from '../api';
import type { PlanResponse } from '../types';
import { useOnlineStatus } from './useOnlineStatus';

/** Carica il piano di studio di 7 giorni quando online. */
export function usePlan() {
  const online = useOnlineStatus();
  const [plan, setPlan] = useState<PlanResponse | null>(null);
  const [loading, setLoading] = useState(false);

  const reload = useCallback(async () => {
    if (!online) return;
    setLoading(true);
    try {
      setPlan(await api.getPlan(7));
    } catch {
      /* offline */
    } finally {
      setLoading(false);
    }
  }, [online]);

  return { plan, loading, reload };
}
