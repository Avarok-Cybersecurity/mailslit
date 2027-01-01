// Generates assets/mark.svg and assets/mark-ondark.svg from the palette: an envelope whose upper edge
// has just been slit open. Usage: node scripts/brand-mark.mjs
import { readFileSync, writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

export const loadPalette = () => JSON.parse(readFileSync(new URL('../assets/palette.json', import.meta.url), 'utf8'));

// The body with its fold, the strip that was cut off (tilted around its left end), and the blade.
const BODY = 'M5 27 H59 V53 A4 4 0 0 1 55 57 H9 A4 4 0 0 1 5 53 Z';
const FOLD = 'M13 34.5 L32 47.5 L51 34.5';
const STRIP = 'M5 22.5 L5 17.5 L50 6.5 L51.6 12 Z';
const BLADE = 'M36 21 L62 14.5 L62 20 L42 24 Z';

export function markBody({ envelope, blade }) {
  return [
    `<mask id="fold"><rect width="64" height="64" fill="#fff"/><path d="${FOLD}" fill="none" stroke="#000" stroke-width="4.5" stroke-linecap="round" stroke-linejoin="round"/></mask>`,
    `<path d="${BODY}" fill="${envelope}" mask="url(#fold)"/>`,
    `<path d="${STRIP}" fill="${envelope}"/>`,
    `<path d="${BLADE}" fill="${blade}"/>`,
  ].join('\n  ');
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const p = loadPalette();
  for (const [file, colours] of [['mark.svg', p.mark.light], ['mark-ondark.svg', p.mark.dark]]) {
    writeFileSync(
      new URL(`../assets/${file}`, import.meta.url),
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64" role="img" aria-label="${p.name}">\n  <title>${p.name}</title>\n  ${markBody(colours)}\n</svg>\n`,
    );
  }
  console.log('wrote assets/mark.svg and assets/mark-ondark.svg');
}
