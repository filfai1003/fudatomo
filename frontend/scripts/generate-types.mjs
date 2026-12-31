#!/usr/bin/env node
// Genera src/types/generated.ts a partire dallo schema JSON (draft-07)
// esportato dai DTO Rust in src/types/dto.schema.json.
// Nessuna dipendenza esterna: solo Node ESM.

import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..');
export const schemaPath = resolve(root, 'src/types/dto.schema.json');
export const generatedPath = resolve(root, 'src/types/generated.ts');

const HEADER = [
  '// File generato da scripts/generate-types.mjs — non modificare a mano.',
  '// Fonte: backend DTO Rust (cargo run --bin export_dto)',
].join('\n');

const IDENT_RE = /^[A-Za-z_$][\w$]*$/;

function propKey(name) {
  return IDENT_RE.test(name) ? name : JSON.stringify(name);
}

function literal(value) {
  if (typeof value === 'string') return `'${value.replace(/\\/g, '\\\\').replace(/'/g, "\\'")}'`;
  if (value === null) return 'null';
  return String(value);
}

/**
 * Converte uno schema JSON in un'espressione di tipo TypeScript.
 * Gestisce: $ref, enum, const, anyOf/oneOf, allOf, type (anche array/nullable),
 * array, object con properties/additionalProperties, schema libero (`true`/`{}`).
 */
export function convertSchema(schema) {
  if (schema === true || schema === undefined || schema === null) return 'unknown';
  if (schema === false) return 'never';
  if (typeof schema !== 'object' || Array.isArray(schema)) return 'unknown';

  if (typeof schema.$ref === 'string') {
    const m = schema.$ref.match(/^#\/definitions\/(.+)$/);
    if (m) return m[1];
    return 'unknown';
  }

  if ('const' in schema) return literal(schema.const);

  if (Array.isArray(schema.anyOf) || Array.isArray(schema.oneOf)) {
    const variants = schema.anyOf ?? schema.oneOf;
    const parts = [];
    for (const variant of variants) {
      const t = convertSchema(variant);
      if (!parts.includes(t)) parts.push(t);
    }
    return parts.length ? parts.join(' | ') : 'never';
  }

  if (Array.isArray(schema.allOf)) {
    const parts = [];
    for (const variant of schema.allOf) {
      const t = convertSchema(variant);
      if (!parts.includes(t)) parts.push(t);
    }
    return parts.length ? parts.join(' & ') : 'unknown';
  }

  if (Array.isArray(schema.enum)) {
    const parts = [];
    for (const v of schema.enum) {
      const t = literal(v);
      if (!parts.includes(t)) parts.push(t);
    }
    if (Array.isArray(schema.type) && schema.type.includes('null') && !schema.enum.includes(null)) {
      parts.push('null');
    }
    return parts.length ? parts.join(' | ') : 'never';
  }

  const types = Array.isArray(schema.type) ? schema.type : schema.type ? [schema.type] : [];

  if (types.length > 1) {
    const parts = [];
    for (const t of types) {
      const sub = convertSchema({ ...schema, type: t });
      if (!parts.includes(sub)) parts.push(sub);
    }
    return parts.join(' | ');
  }

  const type = types[0];

  if (type === 'null') return 'null';
  if (type === 'boolean') return 'boolean';
  if (type === 'integer' || type === 'number') return 'number';
  if (type === 'string') return 'string';

  if (type === 'array') {
    if (schema.items === undefined || schema.items === true || schema.items === false) return 'unknown[]';
    const item = convertSchema(schema.items);
    // Parentesi necessarie per unioni/intersezioni e per oggetti inline con `;`.
    if (/ \| | & /.test(item) && !/^\(.*\)$/.test(item)) return `(${item})[]`;
    if (item.startsWith('{')) return `(${item})[]`;
    return `${item}[]`;
  }

  if (type === 'object' || schema.properties || schema.additionalProperties) {
    if (schema.properties && typeof schema.properties === 'object') {
      const required = new Set(Array.isArray(schema.required) ? schema.required : []);
      const entries = Object.entries(schema.properties).sort(([a], [b]) => a.localeCompare(b));
      const fields = entries.map(([key, propSchema]) => {
        const optional = required.has(key) ? '' : '?';
        return `${propKey(key)}${optional}: ${convertSchema(propSchema)}`;
      });
      if (schema.additionalProperties && typeof schema.additionalProperties === 'object') {
        fields.push(`[key: string]: ${convertSchema(schema.additionalProperties)}`);
      }
      return `{ ${fields.join('; ')} }`;
    }
    if (schema.additionalProperties && typeof schema.additionalProperties === 'object') {
      return `Record<string, ${convertSchema(schema.additionalProperties)}>`;
    }
    if (schema.additionalProperties === true) return 'Record<string, unknown>';
    // Oggetto libero senza proprietà note (es. serde_json::Value serializzato come object).
    return 'Record<string, unknown>';
  }

  // Schema vuoto `{}` o tipo sconosciuto: valore JSON libero.
  return 'unknown';
}

/** Indica se una definizione va emessa come `interface` (oggetto con proprietà). */
function isInterfaceDefinition(def) {
  return (
    def &&
    typeof def === 'object' &&
    !Array.isArray(def.anyOf) &&
    !Array.isArray(def.oneOf) &&
    !Array.isArray(def.enum) &&
    !('const' in def) &&
    !def.$ref &&
    !Array.isArray(def.allOf) &&
    (def.type === 'object' || def.type === undefined) &&
    !!def.properties &&
    typeof def.properties === 'object'
  );
}

/** Genera il contenuto completo di src/types/generated.ts come stringa deterministica. */
export function generateTypes(schema) {
  const definitions = schema?.definitions && typeof schema.definitions === 'object' ? schema.definitions : {};
  const names = Object.keys(definitions).sort((a, b) => a.localeCompare(b));
  const blocks = [];

  for (const name of names) {
    const def = definitions[name];
    if (isInterfaceDefinition(def)) {
      const required = new Set(Array.isArray(def.required) ? def.required : []);
      const props = Object.entries(def.properties).sort(([a], [b]) => a.localeCompare(b));
      const lines = [`export interface ${name} {`];
      for (const [key, propSchema] of props) {
        const optional = required.has(key) ? '' : '?';
        lines.push(`  ${propKey(key)}${optional}: ${convertSchema(propSchema)};`);
      }
      if (def.additionalProperties && typeof def.additionalProperties === 'object') {
        lines.push(`  [key: string]: ${convertSchema(def.additionalProperties)};`);
      }
      lines.push('}');
      blocks.push(lines.join('\n'));
    } else {
      blocks.push(`export type ${name} = ${convertSchema(def)};`);
    }
  }

  return `${HEADER}\n\n${blocks.join('\n\n')}\n`;
}

// Esecuzione diretta da CLI: rigenera src/types/generated.ts.
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const schema = JSON.parse(readFileSync(schemaPath, 'utf8'));
  const output = generateTypes(schema);
  writeFileSync(generatedPath, output, 'utf8');
  const defs = Object.keys(schema.definitions ?? {}).length;
  console.log(`Tipi generati: ${defs} definizioni -> src/types/generated.ts`);
}
