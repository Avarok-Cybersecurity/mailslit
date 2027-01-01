#!/usr/bin/env node
// Writes assets/bench[-dark].svg, the benchmark section of the README and its headline from the
// results that bench/charts.json names. Every benchmark number in the README comes from here.
// Usage: node scripts/bench-charts.mjs --write | --check   (--check fails on any stale output)
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { barChart } from './bench/svg.mjs';

const mode = process.argv[2];
if (mode !== '--write' && mode !== '--check') throw new Error('usage: bench-charts.mjs --write | --check');
const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const { input, ours, theirs, groups, chart, headline } = JSON.parse(readFileSync(join(root, 'bench/charts.json'), 'utf8'));
if (input === null) {
  console.log('no results yet');
  process.exit(0);
}
const lines = readFileSync(join(root, input), 'utf8').trim().split('\n').map((line) => JSON.parse(line));
const machine = lines.find((line) => line.kind === 'machine');
const mails = lines.filter((line) => line.kind === 'mail');
const find = (group, id) => {
  const found = lines.find((l) => l.kind === 'group' && l.group === group && l.package === id);
  if (!found) throw new Error(`no result for ${group}, ${id}`);
  return found;
};
const digits = (v) => v.toFixed(v >= 100 ? 0 : v >= 10 ? 1 : 2);
const ms = (v) => (v >= 1000 ? `${digits(v / 1000)} s` : `${digits(v)} ms`);
const times = (a, b) => `${digits(b / a)}×`;

const outputs = new Map();
const label = (id) => groups.find((g) => g.id === id).label;
for (const theme of ['light', 'dark']) {
  outputs.set(`assets/bench${theme === 'dark' ? '-dark' : ''}.svg`, barChart({
    title: 'Time for one mail',
    subtitle: 'The median of each group in milliseconds, lower is better. Every line is ten times the one before.',
    groups: chart.map((id) => ({ label: label(id), values: [find(id, ours.id).median_ms, find(id, theirs.id).median_ms] })),
    series: [ours.label, theirs.label],
    theme,
    format: ms,
  }));
}

const rows = groups.map(({ id, label }) => {
  const [a, b] = [find(id, ours.id), find(id, theirs.id)];
  // Saving and PDF files are measured apart from reading, and have their own lines.
  const apart = lines.filter((m) => m.kind === id);
  const ratios = (apart.length > 0 ? apart : mails.filter((m) => id === 'all' || m.group === id)).map((m) => m.theirs_ms / m.ours_ms);
  const least = ratios.length > 0 ? `${digits(Math.min(...ratios))}×` : '';
  return `| ${label} | ${a.mails} | ${ms(a.total_ms)} | ${ms(b.total_ms)} | ${times(a.total_ms, b.total_ms)} | ${ms(a.median_ms)} | ${ms(b.median_ms)} | ${least} |`;
});
const basic = [ours.id, theirs.id, 'oxmsg'].map((id) => find('text only', id));
const section = `
Machine: ${machine.cpu}, ${machine.cores} logical cores, ${machine.os}, Python ${machine.python}. Of ${machine.mails} mails, extract-msg reads ${machine.mails - machine.refused.extract_msg} and mailslit ${machine.mails - machine.refused.mailslit}; the other ${machine.refused.mailslit} are damaged on purpose or hold no message. Every row has the mails that both can do. Each time is the median of ${machine.processes} processes; PDF files are made in one, because extract-msg starts wkhtmltopdf for each. Raw data: [\`${input}\`](${input}).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-dark.svg">
  <img src="assets/bench.svg" alt="Time for one mail in each group, from the medians in the table below" width="100%">
</picture>

| | mails | ${ours.label} | ${theirs.label} | faster | median mail | median, extract-msg | the mail that gains least |
|---|---:|---:|---:|---:|---:|---:|---:|
${rows.join('\n')}

Next to python-oxmsg ${machine.versions.oxmsg}, with what it offers (subject, sender, date, text, attachments) and the ${basic[0].mails} mails that all three read: mailslit ${ms(basic[0].total_ms)}, python-oxmsg ${ms(basic[2].total_ms)}, extract-msg ${ms(basic[1].total_ms)}.
`;

const replace = (text, name, body) => {
  const from = text.indexOf('-->', text.indexOf(`<!-- ${name}:start`)) + 3;
  const end = text.indexOf(`<!-- ${name}:end -->`);
  if (end < from) throw new Error(`README.md has no ${name} markers`);
  return text.slice(0, from) + body + text.slice(end);
};
const [a, b] = [find(headline, ours.id), find(headline, theirs.id)];
const smallest = `${digits(Math.min(...mails.map((m) => m.theirs_ms / m.ours_ms)))}×`;
let readme = readFileSync(join(root, 'README.md'), 'utf8');
readme = replace(readme, 'headline', `${times(a.total_ms, b.total_ms)} faster than ${theirs.label} on ${a.mails} public mails (${ms(a.total_ms)} against ${ms(b.total_ms)}), and ${smallest} on the one that gains least`);
readme = replace(readme, 'bench', section);
const badge = /\d+(\.\d+)?(?=%C3%97%20faster%20than%20extract--msg)/g;
if ((readme.match(badge) ?? []).length !== 1) throw new Error('README.md has no speed badge');
outputs.set('README.md', readme.replace(badge, digits(b.total_ms / a.total_ms)));

let stale = 0;
for (const [name, text] of outputs) {
  const path = join(root, name);
  if ((existsSync(path) ? readFileSync(path, 'utf8') : null) === text) continue;
  if (mode === '--write') writeFileSync(path, text);
  else {
    console.error(`stale: ${name}`);
    stale += 1;
  }
}
if (stale > 0) process.exit(1);
console.log(mode === '--write' ? 'chart and README sections written' : 'chart and README sections are current');
