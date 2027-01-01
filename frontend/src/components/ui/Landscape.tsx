/**
 * Sistema illustrativo «Mitate»: opere in stile ukiyo-e (offline) con un unico
 * linguaggio — forme piatte, due toni d'ombra, schiuma crema, inchiostro prugna.
 * - HomeScene: alba sul Fuji con ramo di sakura.
 * - CardScene: onda di Hokusai, sakura e sole per la carta di studio.
 * - ToriiScene: torii al tramonto per l'intestazione Progressi.
 * - DeckCover: copertine dei quattro mazzi (WebP in /art, con fallback SVG).
 */

import { useState } from 'react';

function Cloud({ x, y, w, fill, opacity = 1 }: { x: number; y: number; w: number; fill: string; opacity?: number }) {
  const half = w / 2;
  return (
    <g transform={`translate(${x} ${y})`} fill={fill} opacity={opacity}>
      <rect x={-half} y={-9} width={w} height={22} rx={11} />
      <circle cx={-half * 0.45} cy={-9} r={13} />
      <circle cx={-half * 0.05} cy={-14} r={18} />
      <circle cx={half * 0.36} cy={-8} r={12} />
    </g>
  );
}

function Blossom({ x, y, s = 1, color = '#e8654a', center = '#f6d7a8' }: { x: number; y: number; s?: number; color?: string; center?: string }) {
  return (
    <g transform={`translate(${x} ${y}) scale(${s})`}>
      {[0, 72, 144, 216, 288].map((a) => (
        <ellipse key={a} cx="0" cy="-5" rx="3.4" ry="5.2" fill={color} transform={`rotate(${a})`} />
      ))}
      <circle r="1.9" fill={center} />
    </g>
  );
}

/** Alba sul Fuji: hero della Home e dell'onboarding. */
export function HomeScene({ className = 'hero-scene' }: { className?: string }) {
  return (
    <svg
      className={className}
      viewBox="0 0 390 300"
      preserveAspectRatio="xMidYMid slice"
      role="img"
      aria-label="Alba giapponese: Monte Fuji, sole terracotta, nuvole pesca, un viandante con gatto e un ramo di ciliegio in fiore"
    >
      <defs>
        <linearGradient id="hh-sky" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#47264a" />
          <stop offset="0.55" stopColor="#2c1733" />
          <stop offset="1" stopColor="#1a0f1e" />
        </linearGradient>
        <linearGradient id="hh-sun" x1="0" y1="0" x2="0.2" y2="1">
          <stop offset="0" stopColor="#f5926a" />
          <stop offset="0.55" stopColor="#ea6c48" />
          <stop offset="1" stopColor="#d55434" />
        </linearGradient>
        <linearGradient id="hh-fuji" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#f8e8d2" />
          <stop offset="0.55" stopColor="#e8ceb2" />
          <stop offset="1" stopColor="#b99383" />
        </linearGradient>
        <radialGradient id="hh-glow" cx="0.5" cy="0.5" r="0.5">
          <stop offset="0" stopColor="#f39268" stopOpacity="0.55" />
          <stop offset="1" stopColor="#f39268" stopOpacity="0" />
        </radialGradient>
      </defs>

      <rect width="390" height="300" fill="url(#hh-sky)" />

      {/* stelle */}
      {[[26, 30], [58, 16], [96, 34], [130, 22], [342, 28], [368, 46], [200, 20]].map(([x, y], i) => (
        <circle key={i} cx={x} cy={y} r={i % 2 ? 1.1 : 1.6} fill="#f8d3b0" opacity={0.5} />
      ))}

      {/* alone e sole */}
      <circle cx="272" cy="112" r="160" fill="url(#hh-glow)" />
      <circle cx="272" cy="112" r="92" fill="url(#hh-sun)" />
      <circle cx="272" cy="112" r="104" fill="none" stroke="#f7b58d" strokeOpacity="0.18" strokeWidth="1.5" />

      {/* nuvole */}
      <Cloud x={60} y={128} w={96} fill="#f3b08c" opacity={0.85} />
      <Cloud x={322} y={64} w={90} fill="#f8c7a6" opacity={0.8} />
      <Cloud x={250} y={206} w={118} fill="#f39268" opacity={0.75} />
      <Cloud x={352} y={232} w={100} fill="#2b1732" opacity={0.9} />
      <Cloud x={30} y={214} w={86} fill="#2b1732" opacity={0.85} />

      {/* Monte Fuji */}
      <path d="M8 286 C84 246 122 176 144 116 L166 116 C190 178 234 248 300 286 Z" fill="#321d3a" />
      <path d="M46 286 C102 236 134 176 148 118 L162 118 C176 174 206 242 268 286 Z" fill="url(#hh-fuji)" />
      <path d="M162 118 C176 174 206 242 268 286 L214 286 C192 238 176 184 160 134 Z" fill="#6d4a6e" opacity="0.55" />
      {/* neve */}
      <path d="M144 116 L166 116 L178 140 L168 136 L161 148 L153 137 L143 144 L135 135 L126 142 Z" fill="#fff6e8" />
      <path d="M148 118 L157 130 L151 128 L145 137 L138 130 L131 135 Z" fill="#f0c8a8" opacity="0.45" />

      {/* colline e primo piano */}
      <path d="M0 264 C70 242 150 260 232 254 C300 250 345 262 390 254 L390 300 L0 300 Z" fill="#1d1022" />
      <path d="M0 276 C86 260 170 272 254 268 C314 266 352 274 390 268 L390 300 L0 300 Z" fill="#170d1b" />

      {/* viandante con zaino e gatto */}
      <g fill="#120a16">
        <path d="M292 278 C290 262 296 251 306 250 C317 250 324 262 324 278 Z" />
        <circle cx="306" cy="243" r="6.5" />
        <path d="M282 246 C288 234 324 234 330 246 Z" />
        <ellipse cx="306" cy="246" rx="25" ry="4.2" />
        <path d="M318 255 C336 253 346 267 342 280 L328 280 C330 268 322 260 314 258 Z" />
        <path d="M296 252 C296 246 300 242 304 242 C308 242 312 246 312 252 Z" />
        <path d="M296 278 L314 278 L312 284 L298 284 Z" />
        <path d="M258 278 C258 268 264 263 271 264 L272 257 L276 262 L281 257 L282 264 C289 265 294 271 294 278 Z" />
        <path d="M292 276 C302 274 308 268 306 260" fill="none" stroke="#120a16" strokeWidth="3" strokeLinecap="round" />
      </g>

      {/* ramo di ciliegio che entra dal bordo in alto a destra */}
      <g fill="none" stroke="#1a0f1e" strokeLinecap="round">
        <path d="M396 26 C356 34 326 20 300 40 C286 50 274 58 258 56" strokeWidth="6" />
        <path d="M338 26 C330 44 330 60 336 76" strokeWidth="4" />
        <path d="M304 38 C300 54 296 66 286 76" strokeWidth="3.5" />
      </g>
      <g fill="#e8654a">
        {[[292, 42, 1.5], [318, 20, 1.3], [340, 44, 1.5], [362, 24, 1.4], [376, 50, 1.3], [318, 70, 1.15], [282, 68, 1.1], [348, 80, 1.05], [368, 72, 1.2], [262, 58, 1]].map(([x, y, s], i) => (
          <Blossom key={i} x={x} y={y} s={s} color={i % 3 === 0 ? '#d9543c' : i % 3 === 1 ? '#f0825f' : '#e8654a'} />
        ))}
      </g>
      {[[256, 84], [360, 96], [420, 70]].map(([x, y], i) => (
        <ellipse key={i} cx={x} cy={y} rx="4.5" ry="7" fill="#f0825f" opacity="0.85" transform={`rotate(${30 + i * 30} ${x} ${y})`} />
      ))}
    </svg>
  );
}

/** Ramo di sakura sovradimensionato che esce dalla cornice (overlay decorativo). */
export function HeroSprig({ className = 'hero-sprig' }: { className?: string }) {
  return (
    <svg className={className} viewBox="0 0 160 120" aria-hidden="true" focusable="false">
      <path d="M160 10 C122 22 100 12 78 30 C68 38 60 46 46 46" fill="none" stroke="#1a0f1e" strokeWidth="5" strokeLinecap="round" />
      <path d="M110 18 C102 34 102 48 108 60" fill="none" stroke="#1a0f1e" strokeWidth="3.5" strokeLinecap="round" />
      <Blossom x={64} y={34} s={1.7} color="#f0825f" />
      <Blossom x={92} y={14} s={1.45} color="#e8654a" />
      <Blossom x={112} y={50} s={1.5} color="#d9543c" />
      <Blossom x={132} y={20} s={1.35} color="#f0825f" />
      <Blossom x={48} y={48} s={1.2} color="#e8654a" />
      <Blossom x={140} y={58} s={1.15} color="#e8654a" />
      <ellipse cx="84" cy="62" rx="4" ry="6.5" fill="#f0825f" transform="rotate(35 84 62)" />
      <ellipse cx="150" cy="82" rx="4" ry="6.5" fill="#e8654a" opacity="0.9" transform="rotate(-20 150 82)" />
    </svg>
  );
}

/** Arte della carta di studio: sakura, sole e Grande Onda di Hokusai. */
export function CardScene({ className = 'card-art' }: { className?: string }) {
  return (
    <svg className={className} viewBox="0 0 350 440" preserveAspectRatio="xMidYMid slice" aria-hidden="true" focusable="false">
      <defs>
        <linearGradient id="cs-wave" x1="0" y1="0" x2="0.4" y2="1">
          <stop offset="0" stopColor="#2a5d82" />
          <stop offset="1" stopColor="#153650" />
        </linearGradient>
        <linearGradient id="cs-sun" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#f0825f" />
          <stop offset="1" stopColor="#df5a3c" />
        </linearGradient>
        <linearGradient id="cs-cloud" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#e9cfad" />
          <stop offset="1" stopColor="#e0c199" />
        </linearGradient>
      </defs>

      {/* sole in basso a destra, dietro l'onda */}
      <circle cx="322" cy="330" r="72" fill="url(#cs-sun)" opacity="0.92" />
      <circle cx="322" cy="330" r="84" fill="none" stroke="#e8654a" strokeOpacity="0.25" strokeWidth="1.5" />

      {/* nuvole sepia */}
      <Cloud x={292} y={92} w={124} fill="url(#cs-cloud)" opacity={0.8} />
      <Cloud x={44} y={286} w={104} fill="url(#cs-cloud)" opacity={0.6} />
      <Cloud x={306} y={236} w={86} fill="url(#cs-cloud)" opacity={0.55} />

      {/* ramo di sakura in alto a sinistra */}
      <g fill="none" stroke="#5b3a2e" strokeLinecap="round">
        <path d="M-6 34 C40 44 70 32 98 50 C108 56 114 60 122 60" strokeWidth="6" />
        <path d="M50 40 C60 54 64 66 60 80" strokeWidth="4" />
        <path d="M94 48 C98 62 100 72 108 80" strokeWidth="3.5" />
      </g>
      <Blossom x={28} y={38} s={1.5} color="#d95a41" />
      <Blossom x={56} y={64} s={1.25} color="#ec7a5a" />
      <Blossom x={84} y={36} s={1.4} color="#e8654a" />
      <Blossom x={112} y={64} s={1.15} color="#f09272" />
      <Blossom x={124} y={64} s={0.95} color="#d95a41" />
      <Blossom x={60} y={86} s={1.05} color="#e8654a" />
      <Blossom x={110} y={86} s={0.85} color="#ec7a5a" />
      {[[90, 26, 0.65], [136, 74, 0.6], [22, 72, 0.6], [146, 50, 0.55]].map(([x, y, s], i) => (
        <ellipse key={i} cx={x} cy={y} rx={5 * s} ry={8 * s} fill="#e8654a" opacity={0.75} transform={`rotate(${i * 40} ${x} ${y})`} />
      ))}

      {/* Grande Onda (profilo basso per lasciare il centro leggibile) */}
      <g transform="translate(0 96)">
        <path
          d="M-10 452 L-10 356 C16 340 38 318 50 292 C70 316 96 316 108 288 C134 310 164 300 176 268 C206 294 238 286 250 254 C280 280 316 274 330 246 C342 262 356 268 366 268 L366 452 Z"
          fill="url(#cs-wave)"
        />
        <path
          d="M-10 452 L-10 392 C30 380 62 392 94 412 C128 432 170 426 206 410 C246 392 292 394 366 414 L366 452 Z"
          fill="#153650"
          opacity="0.85"
        />
        {/* schiuma crema sulle creste */}
        <g fill="#f4e4c8" stroke="#1d4a6a" strokeWidth="2" strokeLinejoin="round">
          <path d="M50 292 C40 276 56 268 64 280 C60 266 78 262 82 276 C86 262 102 268 96 284 C104 280 112 288 108 296 C98 306 84 306 76 300 C66 306 52 302 50 292 Z" />
          <path d="M176 268 C166 252 182 244 190 256 C186 242 204 238 208 252 C212 238 228 244 222 260 C230 256 238 264 234 272 C224 282 210 282 202 276 C192 282 178 278 176 268 Z" />
          <path d="M250 254 C242 240 256 232 264 244 C260 230 276 228 280 240 C284 228 298 234 292 248 C300 244 306 252 302 260 C292 268 280 268 272 262 C264 268 252 262 250 254 Z" />
          <path d="M330 246 C322 234 334 226 342 236 C338 224 352 222 356 232 C360 222 372 226 368 240 C368 250 352 256 342 252 C336 256 330 252 330 246 Z" />
        </g>
        {/* gocce e schiuma */}
        {[[34, 268, 4], [74, 262, 3.3], [120, 270, 4.2], [162, 248, 3.4], [206, 240, 3], [238, 232, 4], [286, 226, 3.2], [320, 222, 3.6], [350, 250, 3]].map(([x, y, r], i) => (
          <circle key={i} cx={x} cy={y} r={r} fill="#f4e4c8" stroke="#1d4a6a" strokeWidth="1.5" />
        ))}
        {/* linee d'onda interne */}
        <g fill="none" stroke="#f4e4c8" strokeOpacity="0.5" strokeWidth="2" strokeLinecap="round">
          <path d="M18 344 C46 330 74 340 96 360" />
          <path d="M120 366 C156 352 190 364 214 384" />
          <path d="M236 342 C270 330 304 342 332 360" />
          <path d="M60 402 C104 388 150 398 190 416" />
          <path d="M230 404 C268 392 310 398 348 414" />
        </g>
      </g>
    </svg>
  );
}

/** Torii al tramonto per l'intestazione dei Progressi. */
export function ToriiScene({ className = 'torii-scene' }: { className?: string }) {
  return (
    <svg className={className} viewBox="0 0 390 150" preserveAspectRatio="xMidYMid slice" aria-hidden="true" focusable="false">
      <defs>
        <linearGradient id="ts-sun" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#f5926a" />
          <stop offset="1" stopColor="#e05b3c" />
        </linearGradient>
      </defs>
      <circle cx="286" cy="72" r="54" fill="url(#ts-sun)" />
      <circle cx="286" cy="72" r="66" fill="none" stroke="#f7b58d" strokeOpacity="0.2" strokeWidth="1.5" />
      <Cloud x={64} y={42} w={98} fill="#f3b08c" opacity={0.7} />
      <Cloud x={214} y={112} w={118} fill="#f39268" opacity={0.55} />
      <Cloud x={346} y={48} w={80} fill="#f8c7a6" opacity={0.6} />
      {/* collina */}
      <path d="M0 126 C90 104 180 122 262 116 C322 112 360 122 390 116 L390 150 L0 150 Z" fill="#170d1b" />
      {/* torii */}
      <g fill="#170d1b" transform="translate(100 8)">
        <path d="M86 52 C140 44 200 44 254 52 L254 60 C200 52 140 52 86 60 Z" />
        <rect x="92" y="68" width="156" height="7" rx="2" />
        <rect x="108" y="56" width="11" height="80" />
        <rect x="222" y="56" width="11" height="80" />
        <rect x="148" y="62" width="9" height="16" />
        <rect x="184" y="62" width="9" height="16" />
      </g>
      {/* rametto con bacche */}
      <g fill="none" stroke="#170d1b" strokeWidth="3" strokeLinecap="round">
        <path d="M312 130 C322 108 336 96 352 92" />
        <path d="M330 108 C334 100 342 96 350 96" />
      </g>
      <circle cx="354" cy="90" r="4" fill="#e8654a" />
      <circle cx="342" cy="98" r="3" fill="#e8654a" />
      <circle cx="364" cy="100" r="3.5" fill="#e8654a" />
    </svg>
  );
}

/**
 * Hero della Home (e onboarding): usa l'illustrazione WebP in `/art` con
 * fallback all'alba sul Fuji in SVG se l'immagine non è disponibile.
 */
export function HomeHero({ className = 'hero-scene' }: { className?: string }) {
  const [failed, setFailed] = useState(false);
  if (failed) {
    return (
      <>
        <HomeScene className={className} />
        <HeroSprig />
      </>
    );
  }
  return (
    <img
      className={className}
      src="/art/home-hero.webp"
      alt=""
      aria-hidden="true"
      decoding="async"
      onError={() => setFailed(true)}
    />
  );
}

export function ProgressHero({ className = 'progress-hero-img' }: { className?: string }) {
  const [failed, setFailed] = useState(false);
  if (failed) return <ToriiScene />;
  return (
    <img
      className={className}
      src="/art/progress-hero.webp"
      alt=""
      aria-hidden="true"
      decoding="async"
      onError={() => setFailed(true)}
    />
  );
}

export type DeckCoverKind = 'hiragana' | 'katakana' | 'vocabolario' | 'grammatica';

/**
 * Copertine illustrate dei quattro mazzi: immagini WebP generate in `/art`
 * (con `object-fit: cover`); se l'immagine non è disponibile si usa il
 * disegno SVG equivalente.
 */
export function DeckCover({ kind, className = 'deck-cover' }: { kind: DeckCoverKind; className?: string }) {
  const [failed, setFailed] = useState(false);
  if (failed) {
    return <DeckCoverSvg kind={kind} className={className} />;
  }
  return (
    <img
      className={className}
      src={`/art/deck-${kind}.webp`}
      alt=""
      aria-hidden="true"
      loading="lazy"
      decoding="async"
      onError={() => setFailed(true)}
    />
  );
}

function DeckCoverSvg({ kind, className = 'deck-cover' }: { kind: DeckCoverKind; className?: string }) {
  if (kind === 'hiragana') {
    return (
      <svg className={className} viewBox="0 0 200 200" preserveAspectRatio="xMidYMid slice" aria-hidden="true" focusable="false">
        <defs>
          <linearGradient id="dc-wave" x1="0" y1="0" x2="0.3" y2="1">
            <stop offset="0" stopColor="#2a6189" />
            <stop offset="1" stopColor="#122f47" />
          </linearGradient>
        </defs>
        <rect width="200" height="200" fill="url(#dc-wave)" />
        <circle cx="150" cy="46" r="30" fill="#e8654a" opacity="0.9" />
        <path d="M-20 210 L-20 128 C6 116 22 98 34 70 C54 100 82 104 98 78 C120 104 150 100 164 72 C184 96 204 94 220 82 L220 210 Z" fill="#1d4a6a" />
        <path d="M-20 210 L-20 166 C26 152 64 166 100 186 C136 204 172 196 220 178 L220 210 Z" fill="#153650" />
        <g fill="#f4e4c8" stroke="#153650" strokeWidth="2" strokeLinejoin="round">
          <path d="M34 70 C24 54 42 46 50 58 C46 44 64 42 68 54 C72 42 88 48 82 62 C90 58 98 66 94 74 C84 84 70 84 62 78 C52 84 36 80 34 70 Z" />
          <path d="M98 78 C90 64 104 56 112 68 C108 54 124 52 128 64 C132 52 146 58 140 72 C148 68 154 76 150 84 C140 92 128 92 120 86 C110 92 100 88 98 78 Z" />
          <path d="M164 72 C156 60 168 52 176 62 C172 50 186 48 190 58 C194 50 206 54 202 66 C206 74 194 84 182 80 C174 86 166 80 164 72 Z" />
        </g>
        <g fill="#f4e4c8" stroke="#153650" strokeWidth="1.5">
          <circle cx="22" cy="52" r="3.4" />
          <circle cx="58" cy="42" r="2.8" />
          <circle cx="86" cy="50" r="3" />
          <circle cx="118" cy="42" r="3.2" />
          <circle cx="148" cy="52" r="2.6" />
          <circle cx="182" cy="44" r="3" />
        </g>
        <g fill="none" stroke="#f4e4c8" strokeOpacity="0.5" strokeWidth="2" strokeLinecap="round">
          <path d="M10 120 C40 108 68 116 92 136" />
          <path d="M120 140 C150 128 180 134 206 150" />
          <path d="M0 172 C44 160 82 170 118 188" />
        </g>
      </svg>
    );
  }
  if (kind === 'katakana') {
    return (
      <svg className={className} viewBox="0 0 200 200" preserveAspectRatio="xMidYMid slice" aria-hidden="true" focusable="false">
        <defs>
          <linearGradient id="dc-bamboo" x1="0" y1="0" x2="0.4" y2="1">
            <stop offset="0" stopColor="#5d6b40" />
            <stop offset="1" stopColor="#333f25" />
          </linearGradient>
        </defs>
        <rect width="200" height="200" fill="url(#dc-bamboo)" />
        <g stroke="#2a3320" strokeWidth="2" fill="none" opacity="0.5">
          <path d="M24 0 L24 200" />
          <path d="M124 0 L124 200" />
        </g>
        <g>
          <rect x="40" y="-10" width="16" height="220" rx="8" fill="#8a9a55" />
          <rect x="40" y="44" width="16" height="4" fill="#4a5632" />
          <rect x="40" y="112" width="16" height="4" fill="#4a5632" />
          <rect x="40" y="168" width="16" height="4" fill="#4a5632" />
          <rect x="132" y="-10" width="12" height="220" rx="6" fill="#71823f" />
          <rect x="132" y="70" width="12" height="3.5" fill="#3a4529" />
          <rect x="132" y="140" width="12" height="3.5" fill="#3a4529" />
          <rect x="86" y="0" width="10" height="200" rx="5" fill="#99aa60" opacity="0.9" />
          <rect x="86" y="92" width="10" height="3.5" fill="#4a5632" />
        </g>
        {/* foglie */}
        <g fill="#9fae63">
          <ellipse cx="62" cy="58" rx="30" ry="7" transform="rotate(-28 62 58)" />
          <ellipse cx="74" cy="84" rx="26" ry="6.5" transform="rotate(14 74 84)" />
          <ellipse cx="150" cy="88" rx="32" ry="7.5" transform="rotate(-24 150 88)" />
          <ellipse cx="160" cy="116" rx="26" ry="6.5" transform="rotate(20 160 116)" />
          <ellipse cx="52" cy="128" rx="28" ry="6.5" transform="rotate(22 52 128)" />
          <ellipse cx="118" cy="40" rx="26" ry="6" transform="rotate(-34 118 40)" />
        </g>
        <g fill="#7c8d4c">
          <ellipse cx="70" cy="150" rx="30" ry="7" transform="rotate(-18 70 150)" />
          <ellipse cx="146" cy="160" rx="30" ry="7" transform="rotate(-30 146 160)" />
          <ellipse cx="106" cy="122" rx="24" ry="5.5" transform="rotate(24 106 122)" />
        </g>
      </svg>
    );
  }
  if (kind === 'vocabolario') {
    return (
      <svg className={className} viewBox="0 0 200 200" preserveAspectRatio="xMidYMid slice" aria-hidden="true" focusable="false">
        <defs>
          <linearGradient id="dc-night" x1="0" y1="0" x2="0.3" y2="1">
            <stop offset="0" stopColor="#53243e" />
            <stop offset="1" stopColor="#231024" />
          </linearGradient>
          <radialGradient id="dc-lantern" cx="0.4" cy="0.35" r="0.75">
            <stop offset="0" stopColor="#f7a072" />
            <stop offset="0.6" stopColor="#e8643f" />
            <stop offset="1" stopColor="#c24a33" />
          </radialGradient>
        </defs>
        <rect width="200" height="200" fill="url(#dc-night)" />
        <g fill="none" stroke="#140b18" strokeWidth="3" strokeLinecap="round">
          <path d="M200 22 C156 24 128 18 104 34" />
          <path d="M148 26 L148 52" />
          <path d="M180 24 L180 66" />
        </g>
        {/* lanterna grande */}
        <circle cx="150" cy="96" r="44" fill="#e8643f" opacity="0.16" />
        <g>
          <rect x="134" y="50" width="32" height="8" rx="3" fill="#140b18" />
          <ellipse cx="150" cy="96" rx="34" ry="40" fill="url(#dc-lantern)" />
          <g stroke="#a83a2c" strokeWidth="1.6" opacity="0.55" fill="none">
            <path d="M119 80 C136 88 164 88 181 80" />
            <path d="M117 96 C136 104 164 104 183 96" />
            <path d="M119 112 C136 120 164 120 181 112" />
          </g>
          <rect x="134" y="134" width="32" height="8" rx="3" fill="#140b18" />
          <path d="M150 142 L150 158" stroke="#140b18" strokeWidth="2.5" strokeLinecap="round" />
        </g>
        {/* lanterna piccola */}
        <circle cx="180" cy="104" r="26" fill="#e8643f" opacity="0.14" />
        <g>
          <rect x="169" y="68" width="22" height="6" rx="2" fill="#140b18" />
          <ellipse cx="180" cy="102" rx="22" ry="27" fill="url(#dc-lantern)" />
          <rect x="169" y="127" width="22" height="6" rx="2" fill="#140b18" />
          <path d="M180 133 L180 146" stroke="#140b18" strokeWidth="2" strokeLinecap="round" />
        </g>
        {/* lucciole */}
        {[[46, 60, 2.4], [72, 100, 1.8], [36, 140, 2], [92, 160, 1.6], [58, 176, 2]].map(([x, y, r], i) => (
          <circle key={i} cx={x} cy={y} r={r} fill="#f7b58d" opacity={0.6} />
        ))}
      </svg>
    );
  }
  // grammatica: pagoda e sole
  return (
    <svg className={className} viewBox="0 0 200 200" preserveAspectRatio="xMidYMid slice" aria-hidden="true" focusable="false">
      <defs>
        <linearGradient id="dc-pagoda" x1="0" y1="0" x2="0.3" y2="1">
          <stop offset="0" stopColor="#472455" />
          <stop offset="1" stopColor="#1c1024" />
        </linearGradient>
        <linearGradient id="dc-sun2" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#f5926a" />
          <stop offset="1" stopColor="#e05b3c" />
        </linearGradient>
      </defs>
      <rect width="200" height="200" fill="url(#dc-pagoda)" />
      <circle cx="132" cy="88" r="58" fill="url(#dc-sun2)" />
      <Cloud x={40} y={66} w={78} fill="#f3b08c" opacity={0.55} />
      <Cloud x={168} y={150} w={84} fill="#2a1630" opacity={0.8} />
      {/* collina */}
      <path d="M0 182 C46 160 100 172 146 164 C170 160 188 164 200 160 L200 200 L0 200 Z" fill="#140b19" />
      {/* pagoda */}
      <g fill="#140b19">
        <rect x="106" y="156" width="44" height="14" />
        <path d="M92 156 L128 138 L164 156 Z" />
        <rect x="110" y="128" width="36" height="12" />
        <path d="M98 128 L128 112 L158 128 Z" />
        <rect x="113" y="102" width="30" height="12" />
        <path d="M102 102 L128 88 L154 102 Z" />
        <rect x="116" y="78" width="24" height="12" />
        <path d="M106 78 L128 66 L150 78 Z" />
        <rect x="123" y="52" width="10" height="16" />
        <path d="M118 52 L128 38 L138 52 Z" />
        <rect x="127" y="26" width="2.5" height="14" />
      </g>
      {/* alberelli */}
      <g fill="#140b19">
        <path d="M44 186 C44 168 52 158 62 158 C72 158 80 168 80 186 Z" />
        <rect x="59" y="184" width="6" height="12" />
        <path d="M166 190 C166 178 172 172 178 172 C184 172 190 178 190 190 Z" />
      </g>
    </svg>
  );
}

/** Alias storico. */
export function Landscape({ className = 'hero-landscape' }: { className?: string }) {
  return <HomeScene className={className} />;
}
