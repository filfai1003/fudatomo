import { useStore } from '../app/store';

/** Restituisce lo stato di connettività gestito dallo store (aggiornato da App). */
export function useOnlineStatus(): boolean {
  return useStore((s) => s.online);
}
