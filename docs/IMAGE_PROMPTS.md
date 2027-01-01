# Fudatomo — Prompt per le illustrazioni «Mitate»

Set di prompt pronti per un generatore di immagini (Midjourney / DALL·E / Flux / Stable Diffusion).
Tutte le immagini devono restare coerenti con la direzione artistica [`ART_DIRECTION.md`](ART_DIRECTION.md): xilografia ukiyo-e reinterpretata in chiave editoriale contemporanea, colori piatti, palette calda.

## Blocco di stile da anteporre a ogni prompt

```text
STYLE: contemporary Japanese editorial illustration in the spirit of ukiyo-e woodblock prints,
flat shapes, subtle paper grain, limited warm palette: deep ink plum #170F1C and #2A1E2B,
terracotta sun #E8643F and salmon #F39268, warm peach clouds #F7B58D, washi cream #F6E2C4,
indigo wave #1D4A6A, olive bamboo #4F5D39, lantern red #C94A37. Clean silhouettes, no outlines,
no gradients gloss, no 3D, no photorealism, no neon, no purple-blue cyberpunk tones, no text,
no letters, no logos, no watermark, no frame, no border, high craft, premium print quality.
```

**Negative prompt (comune):**
```text
text, letters, kanji, hiragana, watermark, signature, logo, frame, border, white margin,
photo, 3d render, glossy, plastic, neon, cyberpunk, purple-blue gradient, AI slop, busy noise,
cluttered details, low contrast, cartoon mascot, emoji
```

---

## 1. Hero Home — «Alba sul Fuji» (sfuma in basso, niente cornice)
- **Uso:** `frontend/src/components/ui/Landscape.tsx` → `HomeScene` (hero a tutta larghezza, la sfumatura inferiore è già applicata via CSS `mask-image`).
- **Formato:** orizzontale **3:2**, minimo 1800×1200. PNG/WebP.
- **Composizione:** soggetto nella metà superiore, metà inferiore scura e calma (si fonde col fondo pagina). Spazio libero a sinistra in alto per il testo verticale.

```text
Dawn over Mount Fuji in Japan, large terracotta sun on the right with a soft warm halo,
cream snow-capped Fuji with plum shadow side in the center-left, layered peach clouds,
dark plum rolling hills at the bottom, small silhouettes of a traveler with a hat and backpack
sitting with a cat on a hill to the right, a cherry blossom branch with coral flowers entering
from the top-right corner, scattered petals, a few small pale stars in the deep plum sky,
calm dark lower third fading into empty darkness, no frame, no border.
```

## 2. Sfondo carta di studio — «Onda e sakura» (carta crema)
- **Uso:** `CardScene` dentro la carta crema del Ripasso SRS (il testo sta al centro: tenere il centro libero).
- **Formato:** verticale **3:4** (900×1200). PNG/WebP.
- **Nota:** la carta è già crema; l'immagine può avere sfondo crema pieno.

```text
Cream washi paper card background in warm cream #F6E2C4 tones, Hokusai Great Wave rising from
the bottom edge in indigo #1D4A6A with cream foam curls, a terracotta sun low on the right behind
the wave, a flowering cherry branch in coral and salmon entering from the top-left corner,
soft sepia clouds on the right and left edges, large empty calm cream area in the center for text,
delicate woodblock line details, no frame.
```

## 3. Intestazione Progressi — «Torii al tramonto»
- **Uso:** `ProgressHero` → `frontend/public/art/progress-hero.webp`, a filo del bordo superiore della pagina Progressi; sfuma in basso via CSS. Fallback SVG `ToriiScene`. Titolo a sinistra.
- **Formato:** orizzontale **16:5** (1920×600). PNG/WebP.
- **Composizione:** torii e sole sulla metà destra; sinistra più scura e libera per il titolo.

```text
Torii gate silhouette at sunset on the right side in front of a large terracotta sun,
plum and peach clouds, dark hills along the bottom, a few red berries on a thin branch,
deep plum night sky on the left side left calm and darker for a title, wide banner composition,
lower edge fading to dark plum, no frame.
```

## 4. Copertine dei mazzi (4 immagini, formato quadrato 1:1, 1024×1024)
Usate come copertine a piena card in **Mazzi** (sfumatura scura a sinistra via CSS), nella griglia **Home** e nel **Dettaglio mazzo**. Soggetto principale spostato a destra, zona sinistra più calma.

### 4a. Hiragana — Grande Onda
```text
Great Hokusai wave curling from the left to the right with cream foam claws, deep indigo
#1D4A6A and #153650 sea, a terracotta sun disc top-right, small foam droplets, flat woodblock
style, rich blue sea filling the frame, a calmer darker deep-blue area on the left for text.
```

### 4b. Katakana — Bambù
```text
Bamboo grove in olive and sage greens #4F5D39 #6F7F48 #8A9A55 #9FAE63, tall bamboo stalks with
nodes and graceful leaves sweeping diagonally, soft warm sunlight from top-left, flat woodblock
style, darker calm area on the left for text.
```

### 4c. Vocabolario — Lanterne
```text
Two glowing Japanese paper lanterns in warm red-orange #E8643F #C94A37 hanging from a thin
dark branch in a deep plum night #53243E #231024, soft warm glow, tiny fireflies, flat woodblock
illustration, lanterns placed right side, calm dark left area for text.
```

### 4d. Grammatica — Pagoda
```text
Silhouette of a five-tier Japanese pagoda on the right in front of a large terracotta sun
#E8643F, plum and peach clouds, dark hill silhouette, small stylized trees, deep violet night
sky #472455 #1C1024, flat woodblock illustration, calm darker left area for text.
```

## 5. Facoltativa — icona PWA / onboarding
```text
Minimal app icon: terracotta sun disc rising behind a cream Mount Fuji silhouette on a deep
plum #170F1C rounded-square background, bold flat shapes, tiny coral cherry blossom on the
corner, centered composition, no text.
```

---

## Come integrarle

1. Salvare i file in `frontend/public/art/` con nomi chiari:
   `home-hero.webp`, `study-card.webp`, `progress-header.webp`,
   `deck-hiragana.webp`, `deck-katakana.webp`, `deck-vocabolario.webp`, `deck-grammatica.webp`.
2. Preferire **WebP** (qualità 85) o PNG ottimizzati; per il PWA finiscono nel precache di Workbox (tenere ciascuna immagine sotto ~250 KB).
3. Per usarle nell'app basta sostituire i corrispondenti componenti SVG con `<img src="/art/...">`:
   `HomeScene`, `CardScene`, `ToriiScene`, `DeckCover` (in `frontend/src/components/ui/Landscape.tsx`).
   Le sfumature, le maschere e gli overlay scuri sono già gestiti dal CSS: le immagini non devono contenere cornici, testi o sfumature già incorporate.
4. Dopo la sostituzione: `cd frontend && npm run build` e redeploy.
