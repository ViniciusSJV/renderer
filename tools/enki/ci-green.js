#!/usr/bin/env node
// Confere o CI de um commit, job a job, pela API do GitHub (GitHub Actions).
// Saída: 0 verde, 1 vermelho, 2 ainda não dá para dizer (sem run, rodando, à espera, erro de rede).
// Repositório privado: defina GITHUB_TOKEN no ambiente.
'use strict';
const KNOWN = ['repo', 'sha', 'jobs', 'wait', 'api'];
const BAD = new Set(['failure', 'cancelled', 'timed_out', 'startup_failure', 'stale']);

function args(argv) {
  const o = {};
  for (let i = 0; i < argv.length; i += 2) {
    const k = argv[i].replace(/^--/, '');
    if (!KNOWN.includes(k) || argv[i + 1] === undefined) throw new Error('uso: --repo dono/nome --sha <commit> [--jobs ubuntu-latest,windows-latest] [--wait <minutos>]');
    o[k] = argv[i + 1];
  }
  if (!/^[\w.-]+\/[\w.-]+$/.test(o.repo || '')) throw new Error('--repo dono/nome');
  if (!/^[0-9a-f]{40}$/i.test(o.sha || '')) throw new Error('--sha pede o hash inteiro do commit, 40 caracteres (git rev-parse HEAD)');
  return o;
}
async function get(url) {
  const headers = { accept: 'application/vnd.github+json', 'user-agent': 'ci-green' };
  if (process.env.GITHUB_TOKEN) headers.authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
  const r = await fetch(url, { headers, signal: AbortSignal.timeout(30000) });
  if (!r.ok) throw new Error(`a API respondeu ${r.status}`);
  return r.json();
}
async function pages(url, key) {
  const all = [];
  for (let p = 1; ; p++) {
    const page = (await get(`${url}${url.includes('?') ? '&' : '?'}per_page=100&page=${p}`))[key];
    all.push(...page);
    if (page.length < 100) return all;
  }
}
async function check(o) {
  const base = `${o.api || 'https://api.github.com'}/repos/${o.repo}/actions/runs`;
  const runs = await pages(`${base}?head_sha=${o.sha}`, 'workflow_runs');
  if (!runs.length) return { code: 2, why: 'nenhum run para este commit (só a ponta do push tem run)' };
  const jobs = [];
  let red = false, wait = false;
  for (const r of runs) {
    console.log(`Run ${r.run_number} (id ${r.id}) ${r.name}: ${r.status}/${r.conclusion ?? '-'}`);
    if (BAD.has(r.conclusion)) red = true;
    else if (r.status !== 'completed' || r.conclusion !== 'success') wait = true;
    for (const j of await pages(`${base}/${r.id}/jobs`, 'jobs')) {
      jobs.push(j);
      console.log(`  ${j.name}: ${j.status}/${j.conclusion ?? '-'}`);
      if (BAD.has(j.conclusion)) red = true;
      else if (j.status !== 'completed') wait = true;
      else if (j.conclusion !== 'success') console.log('    AVISO: este job não rodou de verdade');
    }
  }
  if (red) return { code: 1, why: 'há job que falhou ou foi cancelado' };
  if (wait) return { code: 2, why: 'há run ou job rodando, ou à espera de aprovação' };
  if (!jobs.length) return { code: 2, why: 'nenhum job encontrado' };
  for (const want of (o.jobs || '').split(',').map(s => s.trim()).filter(Boolean)) {
    const hit = jobs.filter(j => j.name.includes(want));
    if (!hit.length || hit.some(j => j.conclusion !== 'success')) return { code: 1, why: `"${want}" não está com sucesso` };
  }
  if (!jobs.some(j => j.conclusion === 'success')) return { code: 2, why: 'nenhum job rodou de verdade' };
  return { code: 0, why: 'todos os jobs exigidos passaram' };
}
(async () => {
  const o = args(process.argv.slice(2));
  const end = Date.now() + Number(o.wait || 0) * 60000;
  let r;
  for (;;) {
    r = await check(o);
    if (r.code !== 2 || Date.now() >= end) break;
    await new Promise(ok => setTimeout(ok, 30000));
  }
  console.log(`${['VERDE', 'VERMELHO', 'NÃO É VERDE AINDA'][r.code]}: ${r.why}`);
  process.exitCode = r.code;
})().catch(e => { console.error(`NÃO CONFERIU: ${e.message}`); process.exitCode = 2; });
