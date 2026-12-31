# Fudatomo — Direzione artistica «Mitate» (見立て)

> *Mitate*: in giapponese, «vedere una cosa come un'altra» — la pratica ukiyo-e di reinterpretare temi classici con linguaggio nuovo. È il principio di questo sistema: stampe giapponesi (onda di Hokusai, Fuji, sakura, lanterne, pagoda) reinterpretate come interfaccia editoriale contemporanea.

## 1. Idea

Un'app di studio con l'anima di una **rivista illustrata giapponese**: copertine dipinte per ogni mazzo, un'opera grafica per schermata, tipografia editoriale con forte contrasto di scala, composizioni asimmetriche dove l'illustrazione entra ed esce dalle cornici. Non una dashboard SaaS, non il solito template "language app".

La funzionalità resta intatta: cambia il modo in cui le informazioni vengono messe in scena.

## 2. Palette (profondità e calore)

| Ruolo | Token | Hex |
|---|---|---|
| Notte d'inchiostro | `--bg` | `#170F1C` |
| Prugna profonda (pannelli) | `--panel` / `--panel-2` | `#241528` / `#2E1B34` |
| Superficie elevata | `--panel-3` | `#3A2341` |
| Crema washi | `--cream` / `--cream-2` | `#F6E2C4` / `#EDD3AE` |
| Inchiostro su crema | `--ink` / `--ink-2` | `#33221F` / `#6B544A` |
| Sole terracotta | `--sun` / `--sun-2` | `#E8643F` / `#F39268` |
| Pesca | `--peach` | `#F7B58D` |
| Onda indaco (Hokusai) | `--wave` / `--wave-deep` | `#1D4A6A` / `#153650` |
| Bambù / oliva | `--olive` / `--bamboo` | `#4F5D39` / `#8A9A55` |
| Lanterna | `--lantern` | `#C94A37` |
| Oro | `--gold` | `#D7A45A` |
| Testo | `--text` / `--text-2` / `--text-3` | `#FCF2E4` / `#C9B2AA` / `#9C8680` |

Profondità: sfondo quasi nero-prugna con tre aloni caldi (sole in alto a destra, brace in basso) e una grana carta leggerissima; pannelli con bordo crema al 10% e luce interna dall'alto. Contrasti verificati: testo su sfondo 15+:1, secondario 8+:1, terziario 5+:1, inchiostro su crema 12+:1, crema su rosso/oliva 5+:1.

## 3. Tipografia

- **Display editoriale — Fraunces Variable** (peso 600–800, asse *SOFT/WONK*): titoli di schermata («Buonasera!», «Progressi», «Mazzi»), numeri grandi, nomi dei mazzi. Serif con personalità, non neutra.
- **Interfaccia — Karla Variable**: testi, pulsanti, etichette.
- **Giapponese — Shippori Mincho** (600–700): kana, kanji, letture, glifi dei mazzi.
- Scala: titoli 2–2.6 rem; numeri stat 1.6–2 rem; etichette maiuscole 0.68–0.74 rem con tracking; massimo una voce display per schermata.

## 4. Illustrazione come sistema

Tutte le opere sono SVG originali disegnati a mano, offline, con un unico linguaggio: forme piatte, contorni d'inchiostro assenti o sottili, ombre a due toni, schiuma crema.

| Opera | Dove | Contenuto |
|---|---|---|
| **Alba sul Fuji** | Home + onboarding | sole terracotta dietro il Fuji, nuvole pesca, ramo di sakura che **esce dalla cornice** in alto a destra, colline scure |
| **Onda e sakura** | Carta di studio (Ripasso SRS) | carta crema: ramo di sakura in alto a sinistra, sole che tramonta a destra, onda di Hokusai con schiuma crema dal basso |
| **Torii al tramonto** | Intestazione Progressi | torii in silhouette, sole, nuvole, colline |
| **Copertine dei mazzi** | Home (griglia 2×2), Mazzi (banner), Dettaglio mazzo | Hiragana = Grande Onda; Katakana = bambù; Vocabolario = lanterne; Grammatica = pagoda |
| **Seigaiha** | Pattern di riempimento | onde concentriche in filigrana sulle card scure e sulla CTA |

Le illustrazioni sono contenuto: identificano i mazzi e le schermate, non fanno da sfondo neutro.

## 5. Grammatica dei componenti

- **Card**: raggio 24–28 px, bordo `rgba(246,226,196,.10)`, gradiente prugna, ombra profonda; variante **crema** con doppio filetto interno per i contenuti di studio.
- **Pulsante primario**: gradiente salmon→terracotta, testo prugna scuro, disco play scuro, pattern seigaiha in basso a destra.
- **Filtri**: pillole (`Tutti / Attivi / Bloccati`, `Panoramica / Mazzi / Costanza`), attiva = salmon.
- **Righe statistica**: disco icona tinto + numero display + etichetta + nota reale (niente numeri inventati).
- **Valutazioni SRS**: griglia 2×2 di grandi bottoni colorati (rosso «Ancora», arancio «Difficile», crema «Bene», oliva «Facile») con icona, etichetta e intervallo; 104 px di altezza.
- **Barre**: riempimento salmon a gradiente, estremità arrotondate; grafici a barre con cappucci tondi.
- **Navigazione mobile**: 4 tab (Home, Mazzi, Progressi, Altro) con icona + etichetta; «Altro» è un hub che raccoglie Statistiche, Piano di studio, Saturazione, Impostazioni. Desktop: sidebar con tutte le voci.

## 6. Compositiva per schermata

- **Home**: barra marchio (sigillo ふ, Fudatomo/ふだともの, campanella verso le impostazioni) → alba sul Fuji con ramo fuori cornice → saluto serif → CTA «Studia ora» con conteggio → due mini-card (streak, piano adattivo con anello) → «I tuoi mazzi» in griglia 2×2 con copertine.
- **Ripasso (SRS)**: barra con indietro, titolo «Ripasso (SRS)», ingranaggio (menu sessione: scrittura, termina) → barra avanzamento + contatore → carta crema illustrata → griglia 2×2 valutazioni → toggle scrittura.
- **Progressi**: intestazione con torii al tramonto → tab Panoramica/Mazzi/Costanza → anello capacità con badge → righe statistiche → attività 30 giorni; Mazzi: evoluzione per mazzo; Costanza: streak, frequenza, regolarità.
- **Mazzi**: titolo serif + ricerca → filtri → banner illustrati con copertina a destra, glifo, avanzamento, stato di blocco.
- **Statistiche**: riepilogo, distribuzione valutazioni e difficoltà, grafico giornaliero, dettaglio per mazzo, andamento della Learning Capacity.
- **Impostazioni**: indice editoriale con icone a sigillo; sottopagine invariate nella logica (account, studio, carico, aspetto, sync, backup, elimina dati, info).

## 7. Ergonomia (invariata e rafforzata)

Target ≥ 48 px (min 44), niente spinner nativi (stepper − / +), focus visibile, contrasto AA/AAA, stati mai solo cromatici, etichette sempre visibili, aree sicure, riduzione del movimento, testo grande.
