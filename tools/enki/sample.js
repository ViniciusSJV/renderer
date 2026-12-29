#!/usr/bin/env node
// Sorteia casos com semente e por estratos, monta o lote para a pessoa validar e confere o lote preenchido.
//   node sample.js --pool pool.json --seed <texto> --quota "raro=5,comum=10" --out lote-1.md
//   node sample.js --check lote-1.md
// pool.json: [{"id": "...", "stratum": "...", "where": "arquivo:linha", "answer": "...", "tool": "...", "must": true}]
// "must" obriga a conferir no fonte; vale sozinho quando a resposta e a ferramenta discordam ou a ferramenta cala.
'use strict';
const fs = require('fs'), crypto = require('crypto');
const { parse } = require('./gate.js');
const cell = v => String(v ?? '').replace(/\\/g, '\\\\').replace(/\|/g, '\\|').replace(/\s*\r?\n\s*/g, ' ');
const order = (seed, id) => crypto.createHash('sha256').update(`${seed}|${id}`).digest('hex');

function draw(o) {
  const pool = JSON.parse(fs.readFileSync(o.pool, 'utf8')), ids = new Set(pool.map(p => p.id));
  if (ids.size !== pool.length || ids.has(undefined)) throw new Error('cada caso precisa de um id, sem repetir');
  const picked = [];
  for (const q of o.quota.split(',')) {
    const [s, n] = q.split('=').map(x => x.trim()), all = pool.filter(p => p.stratum === s);
    if (!/^\d+$/.test(n || '')) throw new Error(`cota invalida: ${q}`);
    if (!all.length) throw new Error(`estrato sem casos: ${s}`);
    if (all.length < +n) console.log(`AVISO  ${s}: pedidos ${n}, existem ${all.length}`);
    picked.push(...all.sort((a, b) => (order(o.seed, a.id) < order(o.seed, b.id) ? -1 : 1)).slice(0, +n));
  }
  const left = [...new Set(pool.map(p => p.stratum))].filter(s => !picked.some(p => p.stratum === s));
  if (left.length) console.log(`AVISO  estratos fora do sorteio: ${left.join(', ')}`);
  const must = p => !!p.must || p.tool === undefined || p.tool === '' || p.tool !== p.answer;
  picked.sort((a, b) => must(b) - must(a));
  if (fs.existsSync(o.out)) throw new Error(`${o.out} ja existe; o lote preenchido nao se sobrescreve`);
  fs.writeFileSync(o.out, [`# Lote`, '', `Semente: \`${o.seed}\`. Cotas: \`${o.quota}\`. Casos: ${picked.length} de ${pool.length}.`, '',
    'So a pessoa preenche as duas ultimas colunas. "Como conferiu" e `fonte` (abriu o codigo ou o dado, ou refez a conta a mao) ou `tabela` (leu so esta linha).', '',
    '| Id | Estrato | Onde | Resposta | Ferramenta | Fonte obrigatoria | Verdade | Como conferiu |', '|---|---|---|---|---|---|---|---|',
    ...picked.map(p => `| ${[p.id, p.stratum, p.where, p.answer, p.tool].map(cell).join(' | ')} | ${must(p) ? 'sim' : 'nao'} |  |  |`)].join('\n') + '\n');
  console.log(`${picked.length} casos em ${o.out}, ${picked.filter(must).length} com fonte obrigatoria`);
  return 0;
}
function check(file) {
  const rows = fs.readFileSync(file, 'utf8').split(/\r?\n/).filter(l => l.startsWith('|')).slice(2).map(l => l.split(/(?<!\\)\|/).slice(1, -1).map(x => x.trim()));
  if (!rows.length) throw new Error('nenhum caso no lote');
  const fail = [];
  for (const r of rows) {
    if (r.length !== 8) { fail.push(`${r[0]}: a linha nao tem 8 colunas`); continue; }
    const how = r[7].replace(/`/g, '').toLowerCase();
    if (!r[6]) fail.push(`${r[0]}: falta a verdade`);
    if (!['fonte', 'tabela'].includes(how)) fail.push(`${r[0]}: "como conferiu" tem de ser fonte ou tabela`);
    else if (r[5] === 'sim' && how !== 'fonte') fail.push(`${r[0]}: este caso pede fonte, e esta como tabela`);
  }
  for (const f of fail) console.log(`FALTA  ${f}`);
  console.log(fail.length ? `INCOMPLETO: ${fail.length} pendencias` : `COMPLETO: ${rows.length} casos`);
  return fail.length ? 1 : 0;
}
try {
  const o = parse(process.argv.slice(2), { pool: 1, seed: 1, quota: 1, out: 1, check: 1 });
  if (!o.check && !(o.pool && o.seed && o.quota && o.out)) throw new Error('uso: --pool <json> --seed <texto> --quota "estrato=n,..." --out <md>  |  --check <md>');
  process.exitCode = o.check ? check(o.check) : draw(o);
} catch (e) { console.error(`NAO DEU  ${e.message}`); process.exitCode = 2; }
