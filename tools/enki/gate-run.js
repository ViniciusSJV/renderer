#!/usr/bin/env node
// O portao inteiro num comando, pelo que o enki.json diz em "gate":
//   compila, mede, confere que nada mudou por baixo, compara com a linha de base e escreve o relatorio.
// Uso: node gate-run.js [--forecast <json>] [--sources <hash>] [--known-error <ids>] [--again] [--record --approved-by "<quem>, <data>"]
// Mesmo codigo, mesma regua e mesmos dados: usa a medida ja feita, sem medir de novo. --again obriga a medir.
// Saida: 0 aprovado, 1 reprovado, 2 nao conseguiu medir, 3 so mediu (nao ha linha de base para comparar).
// O hash nao ve variavel de ambiente, versao de programa nem o que esta fora de sources, cases e originals: na duvida, --again.
'use strict';
const fs = require('fs'), path = require('path'), crypto = require('crypto');
const { execFileSync, spawnSync } = require('child_process');
const G = require('./gate.js');
const digest = s => crypto.createHash('sha256').update(s).digest('hex');

/** O hash do codigo medido: o que o Git rastreia ou nao ignora em cada pasta, com o fim de linha igualado.
 *  Serve antes e depois do commit, e em qualquer copia. Os .md ficam fora, a menos que "sources" os cite pelo nome; left conta o que ficou. */
function sourcesHash(root, paths) {
  const ls = (...a) => execFileSync('git', ['-C', root, 'ls-files', '-z', '--exclude-standard', ...a], { encoding: 'utf8', maxBuffer: 1 << 28 }).split('\0').filter(Boolean);
  const named = new Set(paths.map(p => p.replace(/\\/g, '/').replace(/^\.\//, ''))), all = new Set();
  for (const p of paths) {
    const got = ls('-co', '--', p).filter(f => fs.existsSync(path.join(root, f)));
    if (!got.length) throw new Error(`nenhum arquivo em "sources": ${p}`);
    got.forEach(f => all.add(f));
  }
  const files = [...all].filter(f => !/\.md$/i.test(f) || named.has(f)).sort();
  if (!files.length) throw new Error(`so ha .md em "sources": ${paths.join(', ')}`);
  const left = [[all.size - files.length, '.md'], [ls('-oi', '--directory', '--', ...paths).length, 'ignorado(s) pelo Git']].filter(([n]) => n).map(([n, t]) => `${n} ${t}`).join(', ');
  return { files: files.length, left, sha256: digest(files.map(f => `${digest(fs.readFileSync(path.join(root, f), 'latin1').replace(/\r\n/g, '\n'))}  ${f}\n`).join('')) };
}
/** O hash byte a byte dos dados originais, que a medicao nao pode mudar. */
function originalHash(root, rel, name = 'originals') {
  const lines = [], full = path.join(root, rel);
  if (!fs.existsSync(full)) throw new Error(`"${name}" nao existe: ${rel}`);
  const walk = f => {
    if (fs.statSync(f).isDirectory()) for (const e of fs.readdirSync(f).sort()) walk(path.join(f, e));
    else lines.push(`${digest(fs.readFileSync(f))}  ${path.relative(root, f).replace(/\\/g, '/')}\n`);
  };
  walk(full);
  return digest(lines.join(''));
}
function run(cmd, root) {
  const t = Date.now(), r = spawnSync(cmd, { cwd: root, shell: true, stdio: ['ignore', 'inherit', 'inherit'] });
  if (r.status !== 0) throw new Error(`"${cmd}" saiu com ${r.status ?? r.signal}`);
  return { cmd, s: ((Date.now() - t) / 1000).toFixed(1) };
}
let report = null; // para o relatorio velho nunca ficar como se fosse desta rodada
function main() {
  // 1. Tudo o que pode estar errado no pedido e conferido ANTES de medir.
  const o = G.parse(process.argv.slice(2), { forecast: 1, sources: 1, record: 0, again: 0, 'approved-by': 1, 'known-error': 1, root: 1 });
  let root = path.resolve(o.root || '.');
  while (!fs.existsSync(path.join(root, 'enki.json'))) { if (root === path.dirname(root)) throw new Error('nao achei o enki.json'); root = path.dirname(root); }
  const c = JSON.parse(fs.readFileSync(path.join(root, 'enki.json'), 'utf8').replace(/^\uFEFF/, '')).gate;
  if (c?.report) report = path.join(root, c.report);
  for (const k of ['measure', 'output', 'sources', 'cases', 'serious', 'baseline']) if (!c || !c[k] || !c[k].length) throw new Error(`falta "gate.${k}" no enki.json`);
  if (o.record && !o['approved-by']?.trim()) throw new Error('--record pede --approved-by "<quem>, <data>"');
  const at = f => path.join(root, f), src = [].concat(c.sources), orig = [].concat(c.originals || []), times = [];
  const base = fs.existsSync(at(c.baseline)) ? G.read(at(c.baseline)) : null;
  const forecast = o.forecast ? G.read(path.resolve(o.forecast)).items : null;
  if (forecast && !base) throw new Error('previsao sem linha de base: nao ha contra o que comparar');
  const out = at(c.output), stamp = `${out}.stamp.json`;

  // 2. O que define a medida: o codigo, a regua (casos, configuracao e o proprio portao) e os dados originais.
  const before = sourcesHash(root, src), kept = orig.map(f => originalHash(root, f));
  if (o.sources !== undefined && !o.sources.trim()) throw new Error('--sources veio vazio');
  if (o.sources && !before.sha256.startsWith(o.sources)) throw new Error(`as fontes sao ${before.sha256.slice(0, 12)}, e nao ${o.sources}`);
  // Os programas citados nos comandos entram na regua, mesmo que "cases" nao os cite; a saida e o que o Git ignora (gerado), nao.
  const tools = [...new Set(`${c.compile || ''} ${c.measure}`.split(/[\s"'=;&|()]+/))].filter(f => f && path.resolve(at(f)) !== path.resolve(out) && !path.relative(root, at(f)).startsWith('..') && fs.existsSync(at(f)) && fs.statSync(at(f)).isFile()
    && spawnSync('git', ['-C', root, 'check-ignore', '-q', '--', f]).status === 1);
  const rulerHash = () => digest([JSON.stringify(c), ...[].concat(c.cases).map(f => originalHash(root, f, 'cases')), ...tools.map(f => originalHash(root, f)), G.sha(__filename), G.sha(path.join(__dirname, 'gate.js'))].join('\n'));
  const ruler = rulerHash(), key = digest([before.sha256, ruler, ...kept].join('\n'));

  let old = null;
  if (!o.again && fs.existsSync(stamp) && fs.existsSync(out)) try { old = JSON.parse(fs.readFileSync(stamp, 'utf8')); } catch { /* mede de novo */ }
  const reused = !!old && old.key === key && old.output === G.sha(out);
  if (!reused) {
    fs.rmSync(out, { force: true }); fs.rmSync(stamp, { force: true }); // resultado velho nunca passa por novo
    if (c.compile) times.push(run(c.compile, root));
    times.push(run(c.measure, root));
    if (!fs.existsSync(out)) throw new Error(`a medicao nao gerou ${c.output}`);
    if (sourcesHash(root, src).sha256 !== before.sha256) throw new Error('o codigo mudou durante a medicao');
    orig.forEach((f, i) => { if (originalHash(root, f) !== kept[i]) throw new Error(`a medicao mudou o dado original: ${f}`); });
    if (rulerHash() !== ruler) throw new Error('os casos ou a configuracao mudaram durante a medicao');
    fs.writeFileSync(stamp, JSON.stringify({ key, output: G.sha(out), at: new Date().toISOString() }) + '\n');
  }
  const measured = reused ? `medida de ${old.at}, reaproveitada: mesmo codigo, mesma regua, mesmos dados` : 'medida feita agora';
  const now = G.read(out).items;
  const r = G.compare({ now, base, forecast, serious: c.serious, right: c.right, known: o['known-error'] });
  const seen = new Set([...now.values(), ...(base ? base.items.values() : [])]), notes = G.list(c.serious).filter(k => !seen.has(k)).map(k => `nenhum caso tem a categoria grave "${k}"; confira o nome. Vistas: ${[...seen].sort().join(', ')}`);
  if (before.left) notes.push(`fora do hash das fontes: ${before.left}; se a medida depende deles, use --again ou ponha em "cases"`);
  if (!tools.some(f => c.measure.includes(f) && !/\.(json|jsonl|csv|tsv|txt|md)$/i.test(f))) notes.push('nao achei o medidor no comando de "measure"; se ele nao esta em "cases", muda-lo nao obriga a medir');
  for (const x of notes) console.log(`AVISO  ${x}`);
  G.print(r, !!base);
  console.log(`Medida: ${measured}`);
  console.log(`Fontes: ${before.files} arquivos, sha256 ${before.sha256}\nRegua: sha256 ${ruler}`);
  const verdict = r.fail.length ? 'REPROVADO' : base ? 'APROVADO' : 'SO MEDICAO';
  const md = [`# Portao: ${verdict}`, '', `- Fontes: ${before.files} arquivos, \`${before.sha256}\``,
    `- Regua (casos, configuracao e portao): \`${ruler}\``, `- Medida: ${measured}`,
    `- Linha de base: ${base ? `\`${G.sha(at(c.baseline))}\`` : 'nenhuma'}`,
    `- Previsao: ${o.forecast ? `\`${G.sha(path.resolve(o.forecast))}\`` : 'nenhuma'}`,
    ...orig.map((f, i) => `- Original \`${f}\`: \`${kept[i]}\`, igual antes e depois`),
    ...times.map(t => `- \`${t.cmd}\`: ${t.s} s`), '', '| Categoria | Casos |', '|---|---:|', ...Object.entries(r.count).sort().map(([k, n]) => `| ${k} | ${n} |`)];
  if (notes.length) md.push('', ...notes.map(x => `- Aviso: ${x}`));
  if (r.moved.length) md.push('', '| Caso | Antes | Depois | Previsto? |', '|---|---|---|---|', ...r.moved.map(m => `| ${m.id} | ${m.from} | ${m.to} | ${m.ok ? 'sim' : '**nao**'} |`));
  if (r.fail.length) md.push('', '## Por que reprovou', '', ...r.fail.map(f => `- ${f}`));
  if (c.report) { fs.mkdirSync(path.dirname(at(c.report)), { recursive: true }); fs.writeFileSync(at(c.report), md.join('\n') + '\n'); }
  if (o.record) G.record(at(c.baseline), now, r, o['approved-by'], { fontes: before.sha256, regua: ruler });
  return r.fail.length ? 1 : base || o.record ? 0 : 3;
}
try { process.exitCode = main(); } catch (e) {
  console.error(`NAO MEDIU  ${e.message}`); process.exitCode = 2;
  if (report && fs.existsSync(report)) fs.writeFileSync(report, `# Portao: NAO MEDIU\n\n- ${e.message}\n`);
}
