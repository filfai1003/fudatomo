#!/usr/bin/env node
// Verifica il contratto tra i DTO Rust (src/types/dto.schema.json) e i tipi TypeScript:
// 1. lo schema esiste e si legge;
// 2. src/types/generated.ts coincide esattamente con l'output di scripts/generate-types.mjs;
// 3. ogni definizione dello schema è esportata in generated.ts;
// 4. src/types/index.ts fa il re-export del barrel e non ridichiara a mano tipi
//    con lo stesso nome di una definizione dello schema.
// Nessuna dipendenza esterna: solo Node ESM.

import { readFileSync, existsSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';
import { generateTypes, schemaPath, generatedPath } from './generate-types.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..');
const tsBarrelPath = resolve(root, 'src/types/index.ts');
const endpointsPath = resolve(root, 'src/api/endpoints.ts');

function fail(lines) {
  for (const line of Array.isArray(lines) ? lines : [lines]) console.error(line);
  process.exit(1);
}

if (!existsSync(schemaPath)) {
  fail([
    'Schema DTO non trovato: src/types/dto.schema.json',
    'Esegui prima `cargo run --bin export_dto` in backend/ (oppure `npm run dto`).',
  ]);
}

let schema;
try {
  schema = JSON.parse(readFileSync(schemaPath, 'utf8'));
} catch (err) {
  fail(`Impossibile leggere ${schemaPath}: ${err instanceof Error ? err.message : String(err)}`);
}

const definitions = schema?.definitions && typeof schema.definitions === 'object' ? schema.definitions : {};
const defNames = Object.keys(definitions).sort((a, b) => a.localeCompare(b));
if (defNames.length === 0) fail('Lo schema DTO non contiene definizioni in `definitions`.');

// 1/2. generated.ts deve essere sincronizzato con lo schema.
if (!existsSync(generatedPath)) {
  fail(['src/types/generated.ts mancante.', 'Esegui `npm run dto` (o `npm run generate:types`) per generarlo.']);
}
const expected = generateTypes(schema);
const actual = readFileSync(generatedPath, 'utf8');
if (actual !== expected) {
  fail([
    'src/types/generated.ts non è sincronizzato con src/types/dto.schema.json.',
    'Esegui `npm run dto` per rigenerare i tipi dai DTO Rust.',
  ]);
}

// 3. Ogni definizione dello schema deve avere un export in generated.ts.
const exportedNames = new Set();
for (const m of actual.matchAll(/^export\s+(?:interface|type)\s+([A-Za-z_$][\w$]*)/gm)) {
  exportedNames.add(m[1]);
}
const missingExports = defNames.filter((name) => !exportedNames.has(name));
const extraExports = [...exportedNames].filter((name) => !(name in definitions));
if (missingExports.length || extraExports.length) {
  const lines = ['generated.ts non copre esattamente le definizioni dello schema.'];
  if (missingExports.length) lines.push(`  - export mancanti: ${missingExports.join(', ')}`);
  if (extraExports.length) lines.push(`  - export in eccesso: ${extraExports.join(', ')}`);
  lines.push('Esegui `npm run dto`.');
  fail(lines);
}

// 4. index.ts: re-export del barrel e nessun tipo scritto a mano che ombreggi lo schema.
if (!existsSync(tsBarrelPath)) fail('src/types/index.ts mancante.');
const barrelSource = readFileSync(tsBarrelPath, 'utf8');
const withoutComments = barrelSource.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '').trimStart();
if (!/^export\s+\*\s+from\s+['"]\.\/generated['"]\s*;?/.test(withoutComments)) {
  fail([
    "src/types/index.ts deve iniziare con il re-export del barrel: export * from './generated';",
    'Esegui `npm run dto` o ripristina il barrel.',
  ]);
}

const declaredNames = (source) =>
  [...source.matchAll(/export\s+(?:interface|type)\s+([A-Za-z_$][\w$]*)/g)].map((m) => m[1]);

const shadowed = declaredNames(barrelSource).filter((name) => name in definitions);
if (shadowed.length) {
  fail([
    `Tipi scritti a mano in src/types/index.ts che duplicano definizioni dello schema: ${shadowed.join(', ')}`,
    'Rimuovili: i tipi devono provenire da src/types/generated.ts (esegui `npm run dto`).',
  ]);
}

// Controllo extra: nessun tipo hand-written con nome di un DTO anche in endpoints.ts.
if (existsSync(endpointsPath)) {
  const endpointsSource = readFileSync(endpointsPath, 'utf8');
  const endpointShadowed = declaredNames(endpointsSource).filter((name) => name in definitions);
  if (endpointShadowed.length) {
    fail([
      `Tipi scritti a mano in src/api/endpoints.ts che duplicano definizioni dello schema: ${endpointShadowed.join(', ')}`,
      'Usa alias dei tipi generati (src/types/generated.ts).',
    ]);
  }
}

console.log(
  `DTO controllati: ${defNames.length} · generated.ts sincronizzato · nessun tipo in conflitto`,
);
process.exit(0);
