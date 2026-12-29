// Testes do medidor e da conferencia do historico, com imagens e repositorios fabricados.
// Uso: node --test tools/ruler/measure.test.js. Os numeros sao os da tabela de casos da spec do passo 1.
'use strict';
const test = require('node:test'), assert = require('node:assert/strict');
const fs = require('fs'), os = require('os'), path = require('path'), zlib = require('zlib'), { execFileSync, spawnSync } = require('child_process');
const M = require('./measure.js'), { checkHistory } = require('./history.js');

const temp = t => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'ruler-test-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true, maxRetries: 5 }));
  return dir;
};
const image = (width = 4, height = 3) => ({ width, height, rgb: Buffer.from(Array.from({ length: width * height * 3 }, (_, i) => (i * 7) % 256)) });
const ppm = m => Buffer.from(`P3\n${m.width} ${m.height}\n255\n${[...m.rgb].join(' ')}\n`);
const changed = (m, at, by) => { const rgb = Buffer.from(m.rgb); rgb[at] += by; return { ...m, rgb }; };

/** Uma regua de mentira: cada cena e um programa em Node. body recebe fs e good (a imagem certa). */
function ruler(t, bodies) {
  const dir = temp(t), good = path.join(dir, 'good.png');
  fs.writeFileSync(good, M.encodePng(image()));
  const scenes = Object.entries(bodies).map(([id, body]) => {
    const file = path.join(dir, `${id}.js`);
    fs.writeFileSync(file, `const fs = require('fs'), good = fs.readFileSync(${JSON.stringify(good)});\n${body}\n`);
    return { id, program: 'node', args: [file], output: 'a.png', size: [4, 3] };
  });
  return { dir, scenes, refsDir: path.join(dir, 'refs'), out: path.join(dir, 'out'), baseline: path.join(dir, 'baseline.json'), objs: [], programs: new Map([['node', process.execPath]]), limit: 20000 };
}
const GOOD = `fs.writeFileSync('a.png', good);`;
const by = { step: '1', approvedBy: 'Pessoa de Teste, 2026-01-31' };
const quiet = async fn => { const { log, error } = console; console.log = console.error = () => {}; try { return await fn(); } finally { Object.assign(console, { log, error }); } };
const run = r => quiet(() => M.measure(r));
const accept = (r, o) => quiet(() => M.accept(r, { ...by, ...o }));
/** Mede e aceita tudo: a regua passa a ter referencia. */
async function withRefs(r) { await run(r); await accept(r, { ids: r.scenes.map(s => s.id).join(',') }); return r; }
const rewrite = (r, id, body) => fs.writeFileSync(r.scenes.find(s => s.id === id).args[0], `const fs = require('fs');\n${body}\n`);
const writes = m => `fs.writeFileSync('a.png', Buffer.from('${M.encodePng(m).toString('base64')}', 'base64'));`;

test('D-12: a regua tem as 12 cenas', () => {
  const scenes = M.readScenes(path.join(__dirname, 'scenes.json'));
  assert.deepEqual(scenes.map(s => s.id), ['cap4', 'cap5', 'cap6', 'cap7', 'cap9', 'cap10', 'cap11', 'cap12', 'cap13', 'cap14', 'cap15', 'cena_video']);
  assert.deepEqual(scenes.at(-1).args.slice(1), ['480', '270']);
});

test('PNG e PPM da mesma imagem dao o mesmo hash, com qualquer filtro do PNG', () => {
  const m = image(5, 4), line = 15;
  assert.equal(M.pixelHash(M.decode(ppm(m))), M.pixelHash(m));
  assert.equal(M.pixelHash(M.decode(M.encodePng(m))), M.pixelHash(m));
  // Um PNG com os filtros 0, 1, 3 e 4, um por linha; o encodePng so usa o 2.
  const paeth = (a, b, c) => { const p = a + b - c, d = [a, b, c].map(v => Math.abs(p - v)); return d[0] <= d[1] && d[0] <= d[2] ? a : d[1] <= d[2] ? b : c; };
  const raw = Buffer.concat([0, 1, 3, 4].map((filter, y) => Buffer.from([filter, ...Array.from({ length: line }, (_, i) => {
    const v = (yy, ii) => (yy < 0 || ii < 0 ? 0 : m.rgb[yy * line + ii]), a = v(y, i - 3), b = v(y - 1, i), c = v(y - 1, i - 3);
    return (v(y, i) - { 0: 0, 1: a, 3: (a + b) >> 1, 4: paeth(a, b, c) }[filter]) & 255;
  })])));
  const base = M.encodePng(m), body = zlib.deflateSync(raw), idat = Buffer.alloc(body.length + 12);
  idat.writeUInt32BE(body.length); idat.write('IDAT', 4); body.copy(idat, 8); idat.writeUInt32BE(zlib.crc32(idat.subarray(4, body.length + 8)), body.length + 8);
  assert.equal(M.pixelHash(M.decodePng(Buffer.concat([base.subarray(0, 33), idat, base.subarray(-12)]))), M.pixelHash(m));
});

test('caso 5: um pixel mudado em 1 nivel e diferente, com 1 pixel, maxima 1 e a regiao', async t => {
  const r = await withRefs(ruler(t, { a: GOOD, b: GOOD }));
  assert.deepEqual((await run(r)).categories, { a: 'identica', b: 'identica' });
  for (const channel of [0, 1, 2]) {
    rewrite(r, 'a', writes(changed(image(), 3 * (4 * 2 + 1) + channel, 1))); // pixel x=1, y=2
    assert.deepEqual((await run(r)).categories, { a: 'diferente', b: 'identica' });
    assert.match(fs.readFileSync(path.join(r.out, 'ruler.md'), 'utf8'), /\| a \| diferente \| `\w{12}` \| 1 \(8\.33%\) \| 1 \| 1,2 a 1,2 \|/);
  }
  for (const f of ['a.png', 'a-ref.png', 'a-map.png']) assert.ok(fs.existsSync(path.join(r.out, 'images', f)), f);
});

/** Troca os blocos de um PNG: [[tipo, corpo]], na ordem. */
const png = chunks => Buffer.concat([M.encodePng(image()).subarray(0, 8), ...chunks.map(([type, body]) => {
  const c = Buffer.alloc(body.length + 12);
  c.writeUInt32BE(body.length); c.write(type, 4); body.copy(c, 8); c.writeUInt32BE(zlib.crc32(c.subarray(4, body.length + 8)), body.length + 8);
  return c;
})]);
const header = (m, type) => { const h = Buffer.alloc(13); h.writeUInt32BE(m.width); h.writeUInt32BE(m.height, 4); h[8] = 8; h[9] = type; return h; };

test('PNG RGBA, o que o renderer grava, abre com as cores na ordem; transparencia e bloco extra sao recusados', () => {
  const m = image(), rgba = alpha => zlib.deflateSync(Buffer.concat(Array.from({ length: m.height }, (_, y) => Buffer.from([0, ...Array.from({ length: m.width }, (_, x) => [...m.rgb.subarray(3 * (y * m.width + x), 3 * (y * m.width + x) + 3), x + y ? 255 : alpha]).flat()]))));
  const file = (alpha, ...extra) => png([['IHDR', header(m, 6)], ...extra, ['IDAT', rgba(alpha)], ['IEND', Buffer.alloc(0)]]);
  assert.equal(M.pixelHash(M.decodePng(file(255))), M.pixelHash(m));
  assert.throws(() => M.decodePng(file(254)), /transparente/);
  for (const type of ['tRNS', 'gAMA']) assert.throws(() => M.decodePng(file(255, [type, Buffer.alloc(6)])), /bloco inesperado/, type);
});

test('referencia de outro tamanho e diferente, nunca identica', async t => {
  const r = await withRefs(ruler(t, { a: GOOD }));
  r.scenes[0].size = [3, 4];
  rewrite(r, 'a', writes(image(3, 4)));
  assert.deepEqual((await run(r)).categories, { a: 'diferente' });
  assert.match(fs.readFileSync(path.join(r.out, 'ruler.md'), 'utf8'), /tamanho 4x3 -> 3x4/);
});

test('cada cena recebe copia dos .obj; a 1a execucao usa todos os threads e a 2a usa 2; programa que falta para', async t => {
  const r = ruler(t, { a: `fs.readFileSync('x.obj'); fs.appendFileSync('x.obj', 'y'); fs.appendFileSync(process.argv[2], (process.env.RAYON_NUM_THREADS || 'todos') + ' '); ${GOOD}` });
  const obj = path.join(r.dir, 'x.obj'), log = path.join(r.dir, 'log'), kept = process.env.RAYON_NUM_THREADS;
  fs.writeFileSync(obj, 'x'); r.objs.push(obj); r.scenes[0].args.push(log);
  process.env.RAYON_NUM_THREADS = '7';
  try { await run(r); } finally { if (kept === undefined) delete process.env.RAYON_NUM_THREADS; else process.env.RAYON_NUM_THREADS = kept; }
  assert.equal(fs.readFileSync(log, 'utf8'), 'todos 2 ');
  assert.equal(fs.readFileSync(obj, 'utf8'), 'x', 'o original nao muda');
  await assert.rejects(run({ ...r, programs: new Map() }), /a: o cargo nao gerou o programa node/);
});

test('o mapa pinta amarelo abaixo de 8, laranja abaixo de 64 e vermelho no resto', () => {
  const m = { width: 5, height: 1, rgb: Buffer.alloc(15, 90) }, n = { ...m, rgb: Buffer.from(m.rgb) };
  [0, 7, 8, 63, 64].forEach((d, x) => { n.rgb[x * 3] += d; });
  const rgb = M.diffImages(m, n).map.rgb;
  assert.deepEqual([0, 1, 2, 3, 4].map(x => [...rgb.subarray(x * 3, x * 3 + 3)]), [[30, 30, 30], [255, 255, 0], [255, 140, 0], [255, 140, 0], [255, 0, 0]]);
});

test('casos 6 e 7: falha, imagem ruim, demora e cor invalida sao quebrou', async t => {
  const r = ruler(t, {
    erro: `${GOOD} process.exit(3);`,
    ausente: '',
    cortada: `fs.writeFileSync('a.png', good.subarray(0, good.length - 20));`,
    corrompida: `good[45] ^= 1; ${GOOD}`,
    vazia: `fs.writeFileSync('a.png', '');`,
    tamanho: writes(image(3, 4)),
    aviso: `${GOOD} console.error('AVISO cor invalida: 7 pixels');`,
    so_na_segunda: `if (process.env.RAYON_NUM_THREADS) process.exit(1); ${GOOD}`,
    boa: `${GOOD} console.error('outra mensagem');`,
  });
  const { categories, hashes } = await run(r);
  const { boa, ...rest } = categories;
  assert.equal(boa, 'sem_referencia');
  for (const [id, c] of Object.entries(rest)) { assert.equal(c, 'quebrou', id); assert.equal(hashes[id], 'quebrou', id); }
  const text = fs.readFileSync(path.join(r.out, 'ruler.md'), 'utf8');
  for (const why of ['saiu com 3', 'nao gravou a.png', 'PNG cortado', 'PNG corrompido', 'tamanho 3x4, esperado 4x3', 'AVISO cor invalida: 7 pixels']) assert.ok(text.includes(why), why);
  assert.ok(!text.includes(r.dir) && !text.includes(os.tmpdir()), 'o relatorio nao leva caminho de maquina');

  const slow = { ...ruler(t, { lenta: 'setTimeout(() => {}, 60000);' }), limit: 500 };
  assert.deepEqual((await run(slow)).categories, { lenta: 'quebrou' });
});

test('caso 6: PPM cortado, com texto, com cor alta ou com numeros a mais e recusado', () => {
  const good = ppm(image());
  M.decodePpm(good);
  const bad = { 'sem o fim': good.subarray(0, -1), 'numero a menos': Buffer.from(good.toString().replace(/ \d+\n$/, '\n')), 'numero a mais': Buffer.concat([good, Buffer.from('1\n')]), texto: Buffer.from(good.toString().replace(' 7 ', ' x ')), 'cor 256': Buffer.from(good.toString().replace(' 7 ', ' 256 ')) };
  for (const [name, buf] of Object.entries(bad)) assert.throws(() => M.decodePpm(buf), /PPM/, name);
});

test('caso 8: execucoes diferentes sao instavel, mesmo que uma bata com a referencia', async t => {
  const r = await withRefs(ruler(t, { a: GOOD }));
  rewrite(r, 'a', `if (process.env.RAYON_NUM_THREADS === '2') { ${writes(changed(image(), 0, 1))} } else { ${writes(image())} }`);
  const { categories, hashes } = await run(r);
  assert.deepEqual([categories, hashes], [{ a: 'instavel' }, { a: 'instavel' }]);
});

test('caso 9: referencia trocada, sem registro ou sem arquivo para o medidor', async t => {
  const r = await withRefs(ruler(t, { a: GOOD, b: GOOD })), png = path.join(r.refsDir, 'a.png'), list = path.join(r.refsDir, 'refs.json');
  const [keptPng, keptList] = [fs.readFileSync(png), fs.readFileSync(list)];
  const stops = async (why, act) => { act(); await assert.rejects(run(r), why); fs.writeFileSync(png, keptPng); fs.writeFileSync(list, keptList); };
  await stops(/a\.png nao bate com o hash/, () => fs.writeFileSync(png, M.encodePng(changed(image(), 5, 1))));
  await stops(/a\.png nao abre/, () => fs.writeFileSync(png, 'x'));
  await stops(/falta o arquivo a\.png/, () => fs.rmSync(png));
  await stops(/falta o refs\.json/, () => fs.rmSync(list));
  await stops(/sem registro no refs\.json: a\.png/, () => { const j = JSON.parse(keptList); delete j.a; fs.writeFileSync(list, JSON.stringify(j)); });
  await stops(/nao e cena da regua/, () => { const j = JSON.parse(keptList); j.c = j.a; fs.writeFileSync(list, JSON.stringify(j)); });
  await run(r);
});

test('caso 10: outra versao do Rust para, com a esperada, a encontrada e o que fazer', () => {
  M.checkRust(`rustc ${M.RUST} (48a229cea 2026-09-01)`);
  assert.throws(() => M.checkRust('rustc 1.99.0 (abc 2026-10-01)'), e => ['esperada 1.98.1', 'encontrada 1.99.0', 'peca autorizacao para instalar o 1.98.1; nada foi instalado'].every(s => e.message.includes(s)));
  assert.throws(() => M.checkRust('rustc 1.98.10 (abc 2026-10-01)'), /encontrada 1\.98\.10/);
  assert.throws(() => M.checkRust(undefined), /encontrada nenhuma/);
});

test('caso 11: --accept recusa o que nao pode e nao grava nada', async t => {
  const r = await withRefs(ruler(t, { a: GOOD, b: GOOD, c: GOOD, d: GOOD }));
  rewrite(r, 'd', `if (process.env.RAYON_NUM_THREADS) { ${writes(changed(image(), 0, 1))} } else { ${writes(image())} }`);
  for (const id of ['a', 'b']) rewrite(r, id, writes(changed(image(), 0, 9)));
  rewrite(r, 'c', 'process.exit(1);');
  await run(r);
  const state = () => fs.readdirSync(r.refsDir).sort().map(f => fs.readFileSync(path.join(r.refsDir, f)).toString('base64')).join();
  const forecast = path.join(r.dir, 'forecast.json'), before = state();
  fs.writeFileSync(forecast, '{ "a": "diferente", "c": "diferente", "d": "diferente" }');
  const refuses = async (why, o) => { await assert.rejects(accept(r, o), why); assert.equal(state(), before); };
  await refuses(/a: diferente, mas fora da previsao/, { ids: 'a' });
  await refuses(/b: diferente, mas fora da previsao/, { ids: 'a,b', forecast }); // a primeira era valida: nem ela entra
  await refuses(/c: a categoria e quebrou/, { ids: 'c', forecast });
  await refuses(/z: nao e cena/, { ids: 'z', forecast });
  await refuses(/--approved-by/, { ids: 'a', forecast, approvedBy: '' });
  await refuses(/--approved-by/, { ids: 'a', forecast, approvedBy: 'Sem Data' });
  await refuses(/--step/, { ids: 'a', forecast, step: undefined });
  for (const day of ['2026-99-99', '2026-02-30']) await refuses(/--approved-by/, { ids: 'a', forecast, approvedBy: `Pessoa de Teste, ${day}` });
  await refuses(/d: a categoria e instavel/, { ids: 'd', forecast });
  const seen = path.join(r.out, 'images', 'a.png'), kept = fs.readFileSync(seen);
  fs.writeFileSync(seen, M.encodePng(image()));
  await refuses(/nao e a que foi medida/, { ids: 'a', forecast });
  fs.writeFileSync(seen, kept);

  await accept(r, { ids: 'a', forecast, step: '4' });
  assert.deepEqual((await run(r)).categories, { a: 'identica', b: 'diferente', c: 'quebrou', d: 'instavel' });
  const { hash, ...item } = JSON.parse(fs.readFileSync(path.join(r.refsDir, 'refs.json'))).a;
  assert.deepEqual(item, { passo: 4, data: '2026-01-31', aprovado_por: 'Pessoa de Teste' });
  await assert.rejects(accept(r, { ids: 'b', forecast }), /fora da previsao/);
});

test('cena identica nao pode ser aceita de novo', async t => {
  const r = await withRefs(ruler(t, { a: GOOD }));
  await run(r);
  await assert.rejects(accept(r, { ids: 'a' }), /a categoria e identica/);
});

test('caso 11: apagar a referencia nao faz cena da linha de base passar por nova', async t => {
  const r = await withRefs(ruler(t, { a: GOOD, b: GOOD })), list = path.join(r.refsDir, 'refs.json');
  fs.writeFileSync(r.baseline, '{ "meta": {}, "itens": { "a": "identica" } }'); // b e cena nova: ainda nao esta na base
  for (const id of ['a', 'b']) { rewrite(r, id, writes(changed(image(), 0, 9))); fs.rmSync(path.join(r.refsDir, `${id}.png`)); }
  fs.writeFileSync(list, '{}');
  assert.deepEqual((await run(r)).categories, { a: 'sem_referencia', b: 'sem_referencia' });
  for (const ids of ['a', 'b,a']) await assert.rejects(accept(r, { ids }), /a: ja esta na linha de base/);
  assert.deepEqual([fs.readdirSync(r.refsDir), fs.readFileSync(list, 'utf8')], [['refs.json'], '{}'], 'nada foi gravado');
  await accept(r, { ids: 'b' });
  assert.deepEqual((await run(r)).categories, { a: 'sem_referencia', b: 'identica' });
});

// ---------- history.js ----------

const REF = 'tools/ruler/refs/a.png';
function repo(t) {
  const dir = temp(t), git = (...a) => execFileSync('git', ['-C', dir, '-c', 'user.name=t', '-c', 'user.email=t@example.com', '-c', 'commit.gpgsign=false', ...a], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
  const put = files => { for (const [f, text] of Object.entries(files)) { fs.mkdirSync(path.dirname(path.join(dir, f)), { recursive: true }); fs.writeFileSync(path.join(dir, f), text); } git('add', '-A'); };
  const commit = files => { put(files); git('commit', '-qm', 'x'); return git('rev-parse', 'HEAD').slice(0, 12); };
  git('init', '-q', '-b', 'main');
  commit({ 'src/a.rs': '1', [`docs/x.md`]: '1' });
  return { dir, git, put, commit, bad: () => checkHistory(dir).bad };
}

test('caso 12: commit misto reprova, tambem no meio do historico, dentro de um merge ou na raiz', t => {
  for (const extra of ['src/a.rs', 'tools/ruler/measure.js', 'README.md', 'docs.txt', 'sub/CLAUDE.md']) {
    const r = repo(t), id = r.commit({ [REF]: '1', [extra]: '2' });
    r.commit({ 'src/a.rs': '3' });
    assert.deepEqual(r.bad(), [`${id}: troca de referencia misturada com ${extra}`]);
  }
  const m = repo(t);
  m.git('switch', '-qc', 'lado');
  const id = m.commit({ [REF]: '1', 'src/a.rs': '2' });
  m.git('switch', '-q', 'main'); m.commit({ 'src/b.rs': '1' }); m.git('merge', '-q', '--no-ff', '-m', 'm', 'lado');
  assert.equal(m.bad().length, 1); assert.ok(m.bad()[0].startsWith(id));

  const moved = repo(t);
  moved.commit({ [REF]: 'conteudo longo o bastante para parecer renomeado' });
  moved.git('mv', REF, 'src/a.png'); moved.git('commit', '-qm', 'x');
  assert.equal(moved.bad().length, 1, 'mover a referencia para fora tambem conta');

  const root = temp(t), git = (...a) => execFileSync('git', ['-C', root, '-c', 'user.name=t', '-c', 'user.email=t@example.com', ...a]);
  git('init', '-q'); fs.mkdirSync(path.join(root, 'tools/ruler/refs'), { recursive: true });
  fs.writeFileSync(path.join(root, REF), '1'); fs.writeFileSync(path.join(root, 'b.rs'), '1');
  git('add', '-A'); git('commit', '-qm', 'raiz');
  assert.equal(checkHistory(root).bad.length, 1);
});

test('caso 13: commits separados e merge comum passam', t => {
  const r = repo(t);
  r.commit({ [REF]: '1', 'tools/ruler/refs/refs.json': '1', 'tools/ruler-baseline.json': '1', 'docs/plan/status.md': '1', 'CLAUDE.md': '1' });
  r.git('switch', '-qc', 'lado'); r.commit({ 'src/a.rs': '2' }); r.commit({ [REF]: '2' });
  r.git('switch', '-q', 'main'); r.commit({ 'src/b.rs': '1' }); r.commit({ 'tools/ruler/refs/b.png': '1' });
  r.git('merge', '-q', '--no-ff', '-m', 'm', 'lado');
  assert.deepEqual(r.bad(), []);
});

const LIST = 'tools/ruler/refs/refs.json';
/** Dois ramos trocam referencias de cenas diferentes; change mexe no refs.json do merge antes do commit. */
function twoBranches(t, change) {
  const r = repo(t), list = o => JSON.stringify(Object.fromEntries(['a', 'b', 'c', 'd', 'e'].map(id => [id, { hash: '0', passo: 1, ...o[id] }])), null, 1);
  r.commit({ [LIST]: list({}), [REF]: '0', 'tools/ruler/refs/e.png': '0' });
  r.git('switch', '-qc', 'lado'); r.commit({ [LIST]: list({ e: { hash: '2' } }), 'tools/ruler/refs/e.png': '2' });
  r.git('switch', '-q', 'main'); r.commit({ [LIST]: list({ a: { hash: '1' } }), [REF]: '1' });
  r.git('merge', '-q', '--no-ff', '--no-commit', 'lado');
  if (change) r.put({ [LIST]: change(JSON.parse(fs.readFileSync(path.join(r.dir, LIST), 'utf8')), r) });
  r.git('commit', '-qm', 'm');
  return r;
}

test('caso 13: merge limpo de ramos que trocaram cenas diferentes passa', t => {
  assert.deepEqual(twoBranches(t).bad(), []);
});

test('caso 14: merge que inventa, muda, apaga ou estraga registro no refs.json reprova', t => {
  for (const change of [
    j => JSON.stringify({ ...j, a: { ...j.a, hash: '9' } }),
    j => JSON.stringify({ ...j, a: { ...j.a, passo: 2 } }), // hash de um lado, resto de nenhum
    j => JSON.stringify({ ...j, z: { hash: '9' } }),
    j => JSON.stringify({ ...j, c: undefined }),
    () => '{ cortado',
  ]) assert.equal(twoBranches(t, change).bad().length, 1);
});

test('caso 14: juntar o refs.json direito nao libera um PNG inventado no mesmo merge', t => {
  const r = twoBranches(t, (j, r) => { r.put({ [REF]: '9' }); return JSON.stringify(j); });
  assert.match(r.bad().join(), /tools\/ruler\/refs\/a\.png$/);
});

test('caso 14: merge que altera, cria ou apaga referencia por conta propria reprova', t => {
  for (const act of [r => r.put({ [REF]: '9' }), r => r.put({ 'tools/ruler/refs/novo.png': '9' }), r => r.git('rm', '-q', REF)]) {
    const r = repo(t);
    r.commit({ [REF]: '1' });
    r.git('switch', '-qc', 'lado'); r.commit({ 'src/a.rs': '2' });
    r.git('switch', '-q', 'main'); r.commit({ 'src/b.rs': '1' });
    r.git('merge', '-q', '--no-ff', '--no-commit', 'lado'); act(r); r.git('commit', '-qm', 'm');
    assert.equal(r.bad().length, 1); assert.match(r.bad()[0], /o merge altera referencia por conta propria/);
  }
});

test('caso 15: com historico incompleto, para com erro e saida 2', t => {
  const r = repo(t), copy = path.join(temp(t), 'c');
  r.commit({ 'src/a.rs': '2' });
  execFileSync('git', ['clone', '-q', '--depth', '1', `file://${r.dir.replace(/\\/g, '/').replace(/^(?=[A-Za-z]:)/, '/')}`, copy], { stdio: 'ignore' });
  assert.throws(() => checkHistory(copy), /historico incompleto/);
  assert.equal(spawnSync(process.execPath, [path.join(__dirname, 'history.js'), copy]).status, 2);
});
