#!/usr/bin/env node
// Passo 1 (D-14): confere que referencia da regua so muda em commit proprio, para a troca nao se esconder numa mudanca de codigo.
// Uso: node tools/ruler/history.js [pasta do repositorio]
// Saida: 0 certo, 1 ha troca misturada, 2 nao conseguiu conferir.
'use strict';
const { execFileSync } = require('child_process');

const LIST = 'tools/ruler/refs/refs.json';
const isRef = f => f === 'tools/ruler/refs' || f.startsWith('tools/ruler/refs/');
const goesWith = f => isRef(f) || f === 'tools/ruler-baseline.json' || f === 'CLAUDE.md' || f.startsWith('docs/');

/** O merge do refs.json so juntou os lados? Toda troca reescreve esse arquivo: dois ramos que trocaram cenas
 *  diferentes dao, sem conflito, um texto que nao e de nenhum dos dois. O que conta e cada registro vir inteiro de um lado. */
function onlyJoins(merged, sides) {
  let now, from;
  try { [now, ...from] = [merged, ...sides].map(s => new Map(Object.entries(JSON.parse(s)).map(([id, item]) => [id, JSON.stringify(item)]))); } catch { return false; }
  return [...now].every(([id, item]) => from.some(f => f.get(id) === item)) && [...from[0].keys()].every(id => now.has(id) || from.some(f => !f.has(id)));
}

function checkHistory(root) {
  const git = (...a) => execFileSync('git', ['--no-replace-objects', '-C', root, ...a], { encoding: 'utf8', maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'pipe'] });
  if (git('rev-parse', '--is-shallow-repository').trim() !== 'false') throw new Error('historico incompleto: baixe todos os commits antes de conferir');
  const commits = git('rev-list', '--parents', 'HEAD').trim().split('\n').map(l => l.split(' ')), bad = [];
  for (const [id, ...parents] of commits) {
    const merge = parents.length > 1;
    // No merge, -c lista so o que ficou diferente de todos os lados: a uniao comum passa.
    const files = git('diff-tree', '--root', '-r', '-z', '--no-commit-id', '--name-only', '--no-renames', ...(merge ? ['-c'] : []), id).split('\0').filter(Boolean);
    const show = c => { try { return git('show', `${c}:${LIST}`); } catch { return ''; } };
    const joined = merge && files.includes(LIST) && onlyJoins(show(id), parents.map(show));
    const refs = files.filter(f => isRef(f) && !(joined && f === LIST)), others = files.filter(f => !goesWith(f));
    if (!refs.length) continue;
    if (merge) bad.push(`${id.slice(0, 12)}: o merge altera referencia por conta propria: ${refs.join(', ')}`);
    else if (others.length) bad.push(`${id.slice(0, 12)}: troca de referencia misturada com ${others.join(', ')}`);
  }
  return { total: commits.length, bad };
}

module.exports = { checkHistory };
if (require.main === module) {
  try {
    const r = checkHistory(process.argv[2] || '.');
    for (const b of r.bad) console.log(`REPROVA  ${b}`);
    console.log(`${r.total} commits conferidos, ${r.bad.length} com troca misturada`);
    process.exitCode = r.bad.length ? 1 : 0;
  } catch (e) { console.error(`NAO CONFERIU  ${e.message}`); process.exitCode = 2; }
}
