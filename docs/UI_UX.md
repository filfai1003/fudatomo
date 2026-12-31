# Fudatomo — UI/UX, ergonomia e design system

Direzione visiva: **«Mitate» (見立て)** — editoriale giapponese contemporaneo + illustrazione ukiyo-e. Notte d'inchiostro prugna (`#170F1C`), sole terracotta (`#E8643F` → `#F39268`), crema washi (`#F6E2C4`), onda indaco (`#1D4A6A`), bambù oliva (`#4F5D39`), lanterne (`#C94A37`). Tipografia editoriale **Fraunces** (display serif) + **Karla** (interfaccia) + **Shippori Mincho** (giapponese). Illustrazioni originali SVG disegnate a mano e disponibili offline: alba sul Fuji con ramo di sakura oltre la cornice, carta di studio con Grande Onda di Hokusai, torii al tramonto, copertine dei mazzi (Onda, Bambù, Lanterne, Pagoda). Il documento completo di direzione artistica è in [`ART_DIRECTION.md`](ART_DIRECTION.md).

Screenshot di anteprima: [`design-preview/`](../design-preview) — `home-mobile.png`, `home-mobile-full.png`, `home-desktop.png`, `studio-carta.png`, `studio-valutazione.png`, `studio-feedback.png`, `studio-setup.png`, `mazzi.png`, `mazzo-dettaglio.png`, `progressi.png`, `statistiche-top.png`, `piano.png`, `altro.png`, `impostazioni-indice.png`, `impostazioni-carico.png`, `onboarding.png`. Le tre proposte di stile valutate in precedenza restano in `design-preview/styles/`.

---

## 1. Regole di ergonomia applicate (con fonti)

| Regola | Fonte | Applicazione in Fudatomo |
|---|---|---|
| Target minimo 24×24 px (AA), **44×44 px (AAA/Apple)**, **48×48 dp (Material)** con ≥ 8 px di spazio | WCAG 2.2 SC 2.5.8 e 2.5.5; Apple HIG; Material Design | Pulsanti `.btn` min 50 px (`.btn-sm` 44 px), pulsanti icona circolari 48×48, stepper − / + 52×52, voci di navigazione 58 px, chip 44 px, bottoni di valutazione 2×2 da 96+ px, schede mazzo con area intera cliccabile. |
| **Niente spinner nativi** di `<input type="number">`; stepper larghi − / + con valore digitabile, limiti espliciti e preset | Nielsen Norman Group (input steppers); gov.cy / UI Bible; Adam Silver | `components/ui/NumberStepper.tsx`: pulsanti − / + larghi, input `type="text" inputMode="numeric" pattern="[0-9]*"`, clamp ai limiti con pulsanti disabilitati, preset rapidi (1·3·5·10, 5·10·20·30), frecce ↑/↓ solo da tastiera fisica, focus ring caldo. |
| Contrasto ≥ 4,5:1 per il testo, ≥ 3:1 per componenti e testo grande | WCAG 2.2 SC 1.4.3 / 1.4.11 | Testo `#FCF2E4` su prugna `#170F1C` **≈16:1**; secondario `#C9B2AA` **≈8:1**; terziario `#9C8680` **≈5:1**; inchiostro `#33221F` su crema `#F6E2C4` **≈12:1**; crema su rosso `#B04136` **5,3:1**; inchiostro su arancio `#DD8540` **≈5,8:1**; crema su oliva `#4F5D39` **≈6:1**; pesca su prugna **≈9:1**. |
| Il colore non è mai l'unico portatore d'informazione | WCAG 1.4.1 | Valutazioni con icona dedicata (✕, onda, ✓, doppia ✓) + etichetta + intervallo; badge «Nuova», «Extra», «Studio anticipato», «Offline»; feedback con icona e testo; copertine dei mazzi con glifo e stato di blocco. |
| Focus visibile e ordine logico | WCAG 2.4.7 | Outline `3px solid #F7B58D` offset 2 px; focus ring composito su stepper e campi. |
| Etichette sempre visibili; font input ≥ 16 px | WCAG 3.3.2 | `<label>`/`aria-label` ovunque, hint separati, nessun campo identificato dal solo placeholder. |
| Feedback immediato, movimento riducibile | WCAG 2.3.3 | Transizioni ≤ 280 ms, `prefers-reduced-motion`, impostazioni «Riduci animazioni» e «Testo grande». |
| Zona del pollice, mobile-first | Linee guida mobile | Barra inferiore flottante a **4 tab** (Home, Mazzi, Progressi, Altro), CTA a tutta larghezza, valutazioni e «Continua» in basso; durante il ripasso scompaiono le distrazioni e le opzioni sono in un menu a ingranaggio. |
| Gerarchia per scala, peso e spazio | Editoria | Titoli in Fraunces 2–2.6 rem, numeri display, etichette 0.68–0.76 rem maiuscole; un solo accento terracotta per schermata. |
| Errori e stati vuoti espliciti | WCAG 3.3.1 | Messaggi inline accanto al campo; stati vuoti con glifo e testo. |

Fonti: [W3C WCAG 2.2](https://www.w3.org/TR/WCAG22/) · Apple HIG (44×44 pt) · Material Design (48×48 dp) · [NN/g — Input Steppers](https://www.nngroup.com/articles/input-steppers/) · gov.cy / UI Bible (numeric inputs) · Adam Silver (number input) · raccolte anti-AI-slop (`aladicf/better-web-ui`, `oim3690.github.io/guides/ai-slop`, `samvllaco.com`).

---

## 2. Perché non è AI-slop

- **Una direzione illustrativa proprietaria**: ogni schermata ha un'opera diversa (Fuji, Onda, Torii, Pagoda, Lanterne, Bambù) disegnata a mano in SVG, non un set di icone generiche né emoji.
- **Palette affilata e coerente**: prugna quasi nero + terracotta + crema + indaco/bambù; un solo accento caldo; niente viola-blu neon, niente glow, niente glassmorphism decorativo.
- **Tipografia con carattere**: Fraunces (serif «wonky» editoriale) per i display, Karla per l'interfaccia, Shippori Mincho per il giapponese; niente Inter, niente monospace «da terminale».
- **Composizioni asimmetriche**: ramo di sakura che esce dalla cornice dell'hero, torii che invade l'intestazione dei Progressi, copertine a tutta altezza nei banner dei mazzi, CTA con pattern seigaiha.
- **Componenti con personalità**: valutazioni 2×2 colorate con icone; righe statistiche con dischi icona; filtri a pillola; mini-card streak/piano con anello; hub «Altro» per le sezioni secondarie.
- **Copy specifico in italiano**, nessun testo marketing generico; nessun dato inventato (le righe statistiche mostrano solo misure reali).

## 3. Token principali (`frontend/src/styles/global.css`)

```
--bg #170F1C · --panel #241528 · --panel-2 #2E1B34 · --panel-3 #3A2341
--line rgba(246,226,196,.10) · --line-strong rgba(246,226,196,.22)
--text #FCF2E4 · --text-2 #C9B2AA · --text-3 #9C8680
--sun #E8643F · --sun-2 #F39268 · --sun-3 #EF7A55 · --peach #F7B58D
--cream #F6E2C4 · --cream-2 #EDD3AE · --ink #33221F · --ink-2 #6B544A
--wave #1D4A6A · --olive #4F5D39 · --bamboo #8A9A55 · --lantern #C94A37 · --gold #D7A45A
--red #B04136 · --orange #DD8540
--font-display Fraunces · --font-sans Karla · --font-serif Shippori Mincho
```

## 4. Architettura dell'informazione

```
Navigazione mobile: Home · Mazzi · Progressi · Altro
Altro → Statistiche · Piano di studio · Saturazione · Impostazioni · Sincronizzazione · Backup
Desktop: sidebar con tutte le sezioni (01 Home … 07 Impostazioni)

Home → hero «Alba sul Fuji» → saluto → CTA «Studia ora» → mini-card (giorni attivi, anello Piano adattivo) → mazzi 2×2 con copertine
Mazzi → titolo + ricerca → filtri Tutti/Attivi/Bloccati → banner illustrati → Dettaglio mazzo (copertina, statistiche, configurazione, combinazioni, carte)
Ripasso (SRS) → indietro · titolo · ingranaggio (scrittura, termina, pausa) → avanzamento + contatore → carta crema illustrata → valutazioni 2×2
Progressi → intestazione con torii → tab Panoramica / Mazzi / Costanza → contenuti appresi, conoscenze mature, stati e attività; per mazzo; costanza
Statistiche → tab Panoramica / Prestazioni / Evoluzione → 4 metriche chiave (accuratezza, ritenzione, tempo, stabilità), distribuzioni e andamento della capacità in pannelli espandibili
Saturazione → dashboard: anello capacità + stato sintetico + 3 fatti, indicatori raggruppati, decisioni di oggi; fasce, funzionamento e spiegazioni in pannelli espandibili
Piano di studio → riepilogo oggi/settimana → striscia dei 7 giorni selezionabile con dettaglio → giornate speciali, motore adattivo ed elenco testuale in pannelli espandibili
Impostazioni (indice a gruppi + sottopagine): Studio (Lingua, direzioni e scrittura · Nuove carte, tempo e piano adattivo) · Aspetto e notifiche · Account e dati (Account · Sincronizzazione e offline · Backup e ripristino · Elimina tutti i dati) · Informazioni
```

**Progressive disclosure**: i contenuti secondari (metriche rare, distribuzioni, spiegazioni del motore, configurazioni avanzate) vivono in pannelli `.disclosure` espandibili (`components/ui/Disclosure.tsx`, `aria-expanded`/`aria-controls`): visibili solo su richiesta, sempre raggiungibili da tastiera e screen reader. I dati restano invariati: nessuna metrica o funzionalità è stata rimossa.

**Divisione Progressi / Statistiche**: Progressi racconta l'evoluzione dell'apprendimento (contenuti acquisiti, conoscenze mature, stati, mazzi, costanza); Statistiche misura le prestazioni (accuratezza, ritenzione, tempi, stabilità, distribuzioni, andamento della Learning Capacity). Le metriche non vengono ripetute tra le due pagine.

## 5. Verifiche
- `tsc --noEmit`, `npm run check:dto` (102 DTO sincronizzati), 18 test frontend, build PWA: verdi.
- Verifica in Chromium reale (390×844 e 1280×900) di onboarding, Home, Mazzi, Dettaglio mazzo, Ripasso SRS (setup → carta → verifica → valutazione → feedback), Progressi, Statistiche, Piano, Saturazione, Altro, Impostazioni e sottopagine: nessun errore console.
- Test offline → online con service worker: sessione locale, coda svuotata, revisione applicata una sola volta.
