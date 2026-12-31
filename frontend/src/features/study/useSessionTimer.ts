import { useEffect, useState } from 'react';
import type { SessionView } from '../../types';

/** Orologio da 1s e calcolo del tempo rimanente per la sessione attiva. */
export function useSessionTimer(session: SessionView | null | undefined) {
  const [now, setNow] = useState(Date.now());

  useEffect(() => {
    if (!session || session.status !== 'active') return;
    const t = window.setInterval(() => setNow(Date.now()), 1000);
    return () => window.clearInterval(t);
  }, [session?.id, session?.status]);

  const timeLimitMs = session?.state?.time_limit_ms ?? null;
  const remainingMs = timeLimitMs ? Math.max(0, session!.started_at + timeLimitMs - now) : null;
  const timeUp = remainingMs !== null && remainingMs <= 0 && session?.status === 'active' && !!session?.current;

  return { remainingMs, timeUp };
}
