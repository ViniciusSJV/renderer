#!/usr/bin/env node
// Compara duas medicoes {id: categoria}, cobra a previsao e so grava a linha de base se aprovar.
// Saida: 0 aprovado, 1 reprovado, 2 nao conseguiu medir.
'use strict';
const fs = require('fs'), crypto = require('crypto');
const ABSENT = 'ausente';
const sha = f => crypto.createHash('sha256').update(fs.readFileSync(f, 'utf8').replace(/\r\n/g, '\n')).digest('hex');
const list = s => (Array.isArray(s) ? s : (s || '').split(',')).map(x => x.trim()).filter(Boolean);

function parse(argv, known) {
  const o = {};
  for (let i = 0; i < argv.length; i++) {
    const k = argv[i].replace(/^--/, '');
    if (!argv[i].startsWith('--') || !(k in known)) throw new Error(`opcao desconhecida: ${argv[i]}`);
    if (known[k] === 0) { o[k] = true; continue; }
    if (argv[i + 1] === undefined || argv[i + 1].startsWith('--')) throw new Error(`falta o valor de --${k}`);
    o[k] = argv[++i];
  }
  return o;
}
/** Aceita {id: categoria} ou a linha de base gravada, {meta, itens}. */
function read(file) {
  const raw = JSON.parse(fs.readFileSync(file, 'utf8').replace(/^\uFEFF/, ''));
  const wrapped = raw && raw.meta && raw.itens, items = wrapped ? raw.itens : raw;
  if (!items || typeof items !== 'object' || Array.isArray(items)) throw new Error(`${file}: esperava {id: categoria}`);
  for (const [id, c] of Object.entries(items)) if (typeof c !== 'string') throw new Error(`${file}: a categoria de ${id} nao e texto`);
  return { items: new Map(Object.entries(items)), accepted: wrapped ? raw.meta.erros_conhecidos || [] : [], meta: wrapped ? raw.meta : null };
}
function compare({ now, base, forecast, serious, right, known }) {
  if (!now.size) throw new Error('a medicao nova esta vazia');
  if (forecast && !base) throw new Error('previsao sem linha de base: nao ha contra o que comparar');
  const want = forecast || new Map(), bad = new Set(list(serious)), good = new Set(list(right));
  if (!bad.size) throw new Error('diga quais categorias sao erro grave');
  const accepted = new Set([...(base ? base.accepted : []), ...list(known)]), fail = [], moved = [], warn = [], count = {};
  for (const [id, c] of now) {
    count[c] = (count[c] || 0) + 1;
    if (!bad.has(c)) continue;
    if (accepted.has(id)) warn.push(`${id}: erro grave conhecido (${c})`);
    else fail.push(`${id}: erro grave (${c}); parada obrigatoria, mesmo se previsto`);
  }
  if (base) {
    for (const id of new Set([...base.items.keys(), ...now.keys()])) {
      const a = base.items.get(id) ?? ABSENT, b = now.get(id) ?? ABSENT;
      if (a === b) continue;
      const p = want.get(id), ok = p === b;
      moved.push({ id, from: a, to: b, ok });
      if (!ok) fail.push(`${id}: ${a} -> ${b}, fora da previsao${p ? ` (previsto: ${p})` : ''}${good.has(a) ? '; perdeu uma certa' : ''}`);
    }
    for (const [id, p] of want) if (!moved.some(m => m.id === id)) fail.push(`${id}: previsto para ${p} e nao mudou`);
  }
  return { fail, moved, warn, count, total: now.size, accepted: [...accepted].filter(id => bad.has(now.get(id))) };
}
function print(r, hasBase) {
  for (const w of r.warn) console.log(`AVISO  ${w}`);
  for (const m of r.moved) console.log(`MUDOU  ${m.id}: ${m.from} -> ${m.to}${m.ok ? ' (previsto)' : ''}`);
  console.log(`Casos: ${r.total}  ${JSON.stringify(r.count)}`);
  for (const f of r.fail) console.log(`REPROVA  ${f}`);
  console.log(r.fail.length ? 'REPROVADO' : hasBase ? 'APROVADO' : 'SO MEDICAO (sem linha de base)');
}
/** Nunca grava se reprovou, nem sem o nome de quem aprovou. */
function record(file, now, r, by, extra = {}) {
  if (r.fail.length) { console.log('A linha de base NAO foi gravada: o portao reprovou.'); return false; }
  if (!by) throw new Error('gravar a linha de base pede --approved-by "<quem>, <data>"');
  const itens = Object.fromEntries([...now].sort(([a], [b]) => (a < b ? -1 : 1)));
  fs.writeFileSync(file, JSON.stringify({ meta: { aprovado_por: by, erros_conhecidos: r.accepted, ...extra }, itens }, null, 1) + '\n');
  console.log(`Linha de base gravada: sha256 ${sha(file)}`);
  return true;
}
module.exports = { parse, read, compare, print, record, sha, list };

if (require.main === module) {
  try {
    const o = parse(process.argv.slice(2), { hash: 1, base: 1, new: 1, forecast: 1, serious: 1, right: 1, record: 1, 'approved-by': 1, 'known-error': 1 });
    if (o.hash) console.log(`${sha(o.hash)}  ${o.hash}`);
    else {
      if (!o.new || !o.serious) throw new Error('uso: --new <json> --serious <categorias> [--base <json>] [--forecast <json>] [--right <categorias>] [--record <json> --approved-by <quem, data>]');
      const now = read(o.new).items;
      const r = compare({ now, base: o.base && read(o.base), forecast: o.forecast && read(o.forecast).items, serious: o.serious, right: o.right, known: o['known-error'] });
      print(r, !!o.base);
      if (o.forecast) console.log(`Previsao: sha256 ${sha(o.forecast)}`);
      if (o.record) record(o.record, now, r, o['approved-by']);
      process.exitCode = r.fail.length ? 1 : 0;
    }
  } catch (e) { console.error(`NAO MEDIU  ${e.message}`); process.exitCode = 2; }
}
