import { useEffect, useRef } from 'react';
import { BrowserRouter, Navigate, Outlet, Route, Routes, useLocation, useNavigationType } from 'react-router-dom';
import { Layout, ToastStack } from './Layout';
import { useStore } from './store';
import { Onboarding } from '../pages/Onboarding';
import { Home } from '../pages/Home';
import { Decks } from '../pages/Decks';
import { DeckDetail } from '../pages/DeckDetail';
import { Study } from '../pages/Study';
import { Progress } from '../pages/Progress';
import { Stats } from '../pages/Stats';
import { Plan } from '../pages/Plan';
import { HowItWorks } from '../pages/HowItWorks';
import { Settings } from '../pages/Settings';
import { SettingsDetail } from '../pages/SettingsDetail';
import { Altro } from '../pages/Altro';
import { Landscape } from '../components/ui/Landscape';
import { IconRefresh } from '../components/ui/Icons';

/**
 * Gestione dello scorrimento tra le pagine (regole di ergonomia):
 * - nuova pagina (link, pulsanti, redirect) → si parte sempre dall'alto;
 * - Indietro/Avanti del browser → si torna alla posizione in cui si era.
 * Le posizioni sono ricordate per voce di cronologia (location.key).
 */
const scrollPositions = new Map<string, number>();

function ScrollToTop() {
  const location = useLocation();
  const navigationType = useNavigationType();
  const keyRef = useRef(location.key);
  keyRef.current = location.key;

  useEffect(() => {
    if ('scrollRestoration' in history) history.scrollRestoration = 'manual';
    const onScroll = () => scrollPositions.set(keyRef.current, window.scrollY);
    window.addEventListener('scroll', onScroll, { passive: true });
    return () => window.removeEventListener('scroll', onScroll);
  }, []);

  useEffect(() => {
    if (navigationType === 'POP') {
      const y = scrollPositions.get(location.key);
      if (y != null) {
        // un frame per lasciare che il contenuto della pagina sia montato
        requestAnimationFrame(() => window.scrollTo(0, y));
      }
      return;
    }
    window.scrollTo(0, 0);
  }, [location.key, navigationType]);
  return null;
}

const PAGE_TITLES: Record<string, string> = {
  mazzi: 'Mazzi',
  studio: 'Studio',
  progressi: 'Progressi',
  statistiche: 'Statistiche',
  piano: 'Piano di studio',
  'piano-adattivo': 'Saturazione',
  impostazioni: 'Impostazioni',
  altro: 'Altro',
  onboarding: 'Benvenuto',
};

function PageTitle() {
  const { pathname } = useLocation();
  useEffect(() => {
    const page = PAGE_TITLES[pathname.split('/')[1]];
    document.title = page ? `${page} · Fudatomo` : 'Fudatomo';
  }, [pathname]);
  return null;
}

function LayoutRoute() {
  const location = useLocation();
  const onboardingDone = useStore((s) => s.onboardingDone);
  if (!onboardingDone && location.pathname !== '/onboarding') {
    return <Navigate to="/onboarding" replace />;
  }
  return (
    <Layout>
      <Outlet />
    </Layout>
  );
}

function GlobalEffects() {
  const boot = useStore((s) => s.boot);
  useEffect(() => {
    useStore.getState().init();
    const onOnline = () => {
      useStore.getState().setOnline(true);
      useStore.getState().syncNow(true).then(() => useStore.getState().refreshBootstrap());
    };
    const onOffline = () => useStore.getState().setOnline(false);
    window.addEventListener('online', onOnline);
    window.addEventListener('offline', onOffline);
    const interval = window.setInterval(() => {
      const st = useStore.getState();
      if (navigator.onLine && !st.session && st.online) st.refreshBootstrap();
    }, 60_000);
    const onVisible = () => {
      const st = useStore.getState();
      if (document.visibilityState === 'visible' && navigator.onLine && !st.session) st.refreshBootstrap();
    };
    document.addEventListener('visibilitychange', onVisible);
    // Controlla aggiornamenti del service worker a ogni ritorno nell'app, così
    // una nuova versione sostituisce subito la shell in cache (niente pagine
    // "vecchie" dopo un deploy).
    const checkSwUpdate = () => {
      if (!('serviceWorker' in navigator)) return;
      navigator.serviceWorker
        .getRegistration()
        .then((reg) => reg?.update())
        .catch(() => undefined);
    };
    const onVisibleSw = () => {
      if (document.visibilityState === 'visible') checkSwUpdate();
    };
    document.addEventListener('visibilitychange', onVisibleSw);
    checkSwUpdate();
    const swInterval = window.setInterval(checkSwUpdate, 30 * 60 * 1000);
    return () => {
      window.removeEventListener('online', onOnline);
      window.removeEventListener('offline', onOffline);
      window.clearInterval(interval);
      window.clearInterval(swInterval);
      document.removeEventListener('visibilitychange', onVisible);
      document.removeEventListener('visibilitychange', onVisibleSw);
    };
  }, []);

  useEffect(() => {
    document.body.classList.toggle('large-text', !!boot?.settings.large_text);
    document.body.classList.toggle('reduce-motion', !!boot?.settings.reduce_motion);
  }, [boot?.settings.large_text, boot?.settings.reduce_motion]);
  return null;
}

export default function App() {
  const ready = useStore((s) => s.ready);
  const boot = useStore((s) => s.boot);
  const online = useStore((s) => s.online);

  return (
    <BrowserRouter>
      <ScrollToTop />
      <PageTitle />
      <GlobalEffects />
      {!ready ? (
        <div className="loading-screen">
          <div className="spinner" aria-hidden="true" />
          <div>
            <h1 style={{ fontSize: '1.5rem' }}>Fudatomo</h1>
            <p className="muted">Preparazione dell'applicazione…</p>
          </div>
        </div>
      ) : !boot ? (
        <div className="loading-screen">
          <Landscape className="hero-landscape" />
          <div style={{ position: 'relative', zIndex: 1, maxWidth: 420 }} className="stack">
            <h1>Fudatomo</h1>
            <p className="muted">
              {online
                ? 'Non riesco a caricare i contenuti. Riprova tra qualche istante.'
                : 'Sei offline e non c’è ancora una copia locale dei contenuti. Connettiti a Internet almeno una volta per scaricare i mazzi; dopo potrai studiare offline.'}
            </p>
            <button className="btn btn-primary" onClick={() => useStore.getState().init(true)}>
              <IconRefresh size={18} /> Riprova
            </button>
          </div>
        </div>
      ) : (
        <Routes>
          <Route path="/onboarding" element={<Onboarding />} />
          <Route path="/studio" element={<Study />} />
          <Route element={<LayoutRoute />}>
            <Route path="/" element={<Home />} />
            <Route path="/mazzi" element={<Decks />} />
            <Route path="/mazzi/:slug" element={<DeckDetail />} />
            <Route path="/progressi" element={<Progress />} />
            <Route path="/statistiche" element={<Stats />} />
            <Route path="/piano" element={<Plan />} />
            <Route path="/piano-adattivo" element={<HowItWorks />} />
            <Route path="/impostazioni" element={<Settings />} />
            <Route path="/impostazioni/:section" element={<SettingsDetail />} />
            <Route path="/altro" element={<Altro />} />
            <Route path="*" element={<Navigate to="/" replace />} />
          </Route>
        </Routes>
      )}
      <ToastStack />
    </BrowserRouter>
  );
}
