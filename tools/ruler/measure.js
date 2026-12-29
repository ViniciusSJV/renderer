#!/usr/bin/env node
// O medidor da regua: roda cada cena duas vezes, compara os pixels com a referencia e da a categoria.
// Uso: node tools/ruler/measure.js
//      node tools/ruler/measure.js --accept <cenas> --step <n> --approved-by "Nome, AAAA-MM-DD" [--forecast <json>]
// Saida: 0 mediu (mesmo com cena quebrada: quem reprova e o portao), 2 parou sem medir.
'use strict';
const fs = require('fs'), os = require('os'), path = require('path'), zlib = require('zlib'), crypto = require('crypto');
const { spawn, spawnSync } = require('child_process');
const G = require('../enki/gate.js');

// Passo 1 (D-16): outra versao do compilador poderia mudar a imagem e parecer erro do codigo.
const RUST = '1.98.1';
// Passo 1 (D-6): programa preso conta como quebrado. A cena mais lenta leva segundos; 5 minutos e folga para o CI.
const LIMIT_MS = 5 * 60 * 1000;

// ---------- imagens: sempre { width, height, rgb } ----------

const SIGNATURE = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);

function decodePng(buf) {
  if (!buf.subarray(0, 8).equals(SIGNATURE)) throw new Error('nao e PNG');
  let at = 8, header = null, ended = false;
  const data = [];
  while (!ended) {
    if (at + 12 > buf.length) throw new Error('PNG cortado');
    const size = buf.readUInt32BE(at), type = buf.toString('latin1', at + 4, at + 8), end = at + 8 + size;
    if (end + 4 > buf.length) throw new Error('PNG cortado');
    if (zlib.crc32(buf.subarray(at + 4, end)) !== buf.readUInt32BE(end)) throw new Error(`PNG corrompido em ${type}`);
    const body = buf.subarray(at + 8, end);
    if (!header && type !== 'IHDR') throw new Error('PNG sem cabecalho');
    if (type === 'IHDR') header = body; else if (type === 'IDAT') data.push(body); else if (type === 'IEND') ended = true;
    // Outro bloco pode mudar o que se ve sem mudar os pixels (tRNS, gAMA). O renderer nao grava nenhum.
    else throw new Error(`PNG com bloco inesperado: ${type}`);
    at = end + 4;
  }
  const width = header.readUInt32BE(0), height = header.readUInt32BE(4), channels = { 2: 3, 6: 4 }[header[9]];
  if (header[8] !== 8 || !channels || header[12] !== 0) throw new Error('PNG de formato inesperado: so RGB ou RGBA de 8 bits');
  const line = width * channels, total = (line + 1) * height;
  const raw = zlib.inflateSync(Buffer.concat(data), { maxOutputLength: total + 1 });
  if (!total || raw.length !== total) throw new Error('PNG com pixels a menos ou a mais');
  const px = Buffer.alloc(line * height);
  for (let y = 0; y < height; y++) {
    const filter = raw[y * (line + 1)], from = y * (line + 1) + 1, to = y * line;
    if (filter > 4) throw new Error('PNG com filtro invalido');
    for (let i = 0; i < line; i++) {
      const a = i >= channels ? px[to + i - channels] : 0, b = y ? px[to + i - line] : 0;
      let add = 0;
      if (filter === 1) add = a;
      else if (filter === 2) add = b;
      else if (filter === 3) add = (a + b) >> 1;
      else if (filter === 4) {
        const c = i >= channels && y ? px[to + i - line - channels] : 0;
        const pa = Math.abs(b - c), pb = Math.abs(a - c), pc = Math.abs(a + b - 2 * c);
        add = pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
      }
      px[to + i] = raw[from + i] + add;
    }
  }
  if (channels === 3) return { width, height, rgb: px };
  const rgb = Buffer.alloc(width * height * 3);
  for (let i = 0, o = 0; i < px.length; i += 4) {
    // O hash so cobre RGB; aceitar transparencia esconderia uma mudanca nela.
    if (px[i + 3] !== 255) throw new Error('PNG com pixel transparente');
    rgb[o++] = px[i]; rgb[o++] = px[i + 1]; rgb[o++] = px[i + 2];
  }
  return { width, height, rgb };
}

function encodePng({ width, height, rgb }) {
  const chunk = (type, body) => {
    const out = Buffer.alloc(body.length + 12);
    out.writeUInt32BE(body.length, 0); out.write(type, 4, 'latin1'); body.copy(out, 8);
    out.writeUInt32BE(zlib.crc32(out.subarray(4, body.length + 8)), body.length + 8);
    return out;
  };
  const header = Buffer.alloc(13), line = width * 3, raw = Buffer.alloc((line + 1) * height);
  header.writeUInt32BE(width, 0); header.writeUInt32BE(height, 4); header[8] = 8; header[9] = 2;
  for (let y = 0; y < height; y++) {
    raw[y * (line + 1)] = 2; // filtro "de cima": cada linha guarda a diferenca para a anterior
    for (let i = 0; i < line; i++) raw[y * (line + 1) + 1 + i] = rgb[y * line + i] - (y ? rgb[(y - 1) * line + i] : 0);
  }
  return Buffer.concat([SIGNATURE, chunk('IHDR', header), chunk('IDAT', zlib.deflateSync(raw, { level: 9 })), chunk('IEND', Buffer.alloc(0))]);
}

function decodePpm(buf) {
  const head = /^P3\n(\d{1,6}) (\d{1,6})\n255\n/.exec(buf.toString('latin1', 0, 40));
  if (!head) throw new Error('nao e PPM P3 de 255 niveis');
  const width = +head[1], height = +head[2], rgb = Buffer.alloc(width * height * 3);
  // Um numero so conta quando termina: o ultimo, sem o fim de linha, pode estar cortado e fica de fora.
  let n = 0, value = -1;
  for (let i = head[0].length; i < buf.length; i++) {
    const c = buf[i];
    if (c >= 48 && c <= 57) { value = (value < 0 ? 0 : value * 10) + c - 48; if (value > 255) throw new Error('PPM com cor acima de 255'); }
    else if (c === 32 || c === 10 || c === 13) { if (value >= 0) { if (n < rgb.length) rgb[n] = value; n++; value = -1; } }
    else throw new Error('PPM com texto no lugar de cor');
  }
  if (!n || n !== rgb.length) throw new Error('PPM com pixels a menos ou a mais');
  return { width, height, rgb };
}

const decode = buf => (buf.subarray(0, 8).equals(SIGNATURE) ? decodePng(buf) : decodePpm(buf));
/** O hash dos pixels, nao do arquivo: PNG e PPM da mesma imagem dao o mesmo. */
const pixelHash = m => crypto.createHash('sha256').update(`${m.width}x${m.height}\n`).update(m.rgb).digest('hex');

/** Compara pixel a pixel e desenha o mapa: a em cinza escuro, o que mudou em amarelo, laranja ou vermelho. */
function diffImages(a, b) {
  if (a.width !== b.width || a.height !== b.height) return { sizes: `${a.width}x${a.height} -> ${b.width}x${b.height}` };
  const map = Buffer.alloc(a.rgb.length);
  let count = 0, max = 0, x0 = a.width, y0 = a.height, x1 = -1, y1 = -1;
  for (let i = 0, p = 0; i < a.rgb.length; i += 3, p++) {
    const d = Math.max(Math.abs(a.rgb[i] - b.rgb[i]), Math.abs(a.rgb[i + 1] - b.rgb[i + 1]), Math.abs(a.rgb[i + 2] - b.rgb[i + 2]));
    if (!d) { map[i] = map[i + 1] = map[i + 2] = (a.rgb[i] + a.rgb[i + 1] + a.rgb[i + 2]) / 9; continue; }
    const x = p % a.width, y = Math.floor(p / a.width);
    count++; max = Math.max(max, d);
    x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y);
    map[i] = 255; map[i + 1] = d < 8 ? 255 : d < 64 ? 140 : 0; map[i + 2] = 0;
  }
  return { count, max, share: count / (a.width * a.height), region: count ? `${x0},${y0} a ${x1},${y1}` : '', map: { width: a.width, height: a.height, rgb: map } };
}

// ---------- conferencias antes de medir ----------

function checkRust(text) {
  const found = /^rustc (\S+)/.exec(text || '')?.[1] || 'nenhuma';
  if (found !== RUST) throw new Error(`versao do Rust: esperada ${RUST}, encontrada ${found}. O que fazer: peca autorizacao para instalar o ${RUST}; nada foi instalado`);
}

function readScenes(file) {
  const scenes = JSON.parse(fs.readFileSync(file, 'utf8')), ids = new Set();
  if (!Array.isArray(scenes) || !scenes.length) throw new Error('scenes.json sem cenas');
  for (const s of scenes) {
    if (!/^\w+$/.test(s.id) || ids.has(s.id)) throw new Error(`scenes.json: nome invalido ou repetido: ${s.id}`);
    if (!s.program || !Array.isArray(s.args) || path.basename(s.output || '') !== s.output || s.size?.length !== 2) throw new Error(`scenes.json: cena incompleta: ${s.id}`);
    ids.add(s.id);
  }
  return scenes;
}

/** Le as referencias e para se um PNG e o seu registro nao baterem (Passo 1, D-14): troca escondida nao vira medida. */
function readRefs(dir, scenes) {
  const refs = new Map();
  if (!fs.existsSync(dir)) return refs;
  const list = path.join(dir, 'refs.json'), stop = why => { throw new Error(`referencias: ${why}; nada foi medido`); };
  if (!fs.existsSync(list)) stop('falta o refs.json');
  const items = JSON.parse(fs.readFileSync(list, 'utf8')), pngs = new Set(fs.readdirSync(dir).filter(f => f !== 'refs.json'));
  for (const [id, item] of Object.entries(items)) {
    if (!scenes.some(s => s.id === id)) stop(`${id} esta no refs.json e nao e cena da regua`);
    if (!pngs.delete(`${id}.png`)) stop(`falta o arquivo ${id}.png`);
    let image;
    try { image = decodePng(fs.readFileSync(path.join(dir, `${id}.png`))); } catch (e) { stop(`${id}.png nao abre (${e.message})`); }
    if (pixelHash(image) !== item.hash) stop(`${id}.png nao bate com o hash do refs.json`);
    refs.set(id, { image, item });
  }
  if (pngs.size) stop(`arquivo sem registro no refs.json: ${[...pngs].join(', ')}`);
  return refs;
}

/** Compila do zero o pacote e pergunta ao cargo onde ficou cada programa. O cargo decide pela data do arquivo:
 *  fonte trocada por outra de data antiga nao recompila, e a medida seria de um executavel velho. */
function buildPrograms(root) {
  const cargo = args => {
    const r = spawnSync('cargo', args, { cwd: root, encoding: 'utf8', maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'inherit'] });
    if (r.status !== 0) throw new Error(`cargo ${args[0]} saiu com ${r.status ?? r.error?.code ?? r.signal}`);
    return r.stdout;
  };
  cargo(['clean', '--release', '--locked', '-p', 'renderer']);
  const programs = new Map();
  for (const line of cargo(['build', '--release', '--locked', '--bins', '--message-format=json-render-diagnostics']).split('\n')) {
    if (!line.startsWith('{')) continue;
    const m = JSON.parse(line);
    if (m.reason === 'compiler-artifact' && m.executable && m.target.kind.includes('bin')) programs.set(m.target.name, m.executable);
  }
  return programs;
}

// ---------- rodar e classificar ----------

/** Roda uma cena numa pasta vazia, so com copia dos .obj. Devolve { image, hash } ou { broken: motivo }. */
async function runScene(scene, exe, objs, threads, limit) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'ruler-'));
  try {
    for (const f of objs) fs.copyFileSync(f, path.join(dir, path.basename(f)));
    const env = { ...process.env };
    delete env.RAYON_NUM_THREADS;
    if (threads) env.RAYON_NUM_THREADS = String(threads);
    const r = await new Promise(done => {
      const err = [];
      let late = false;
      const child = spawn(exe, scene.args, { cwd: dir, env, stdio: ['ignore', 'ignore', 'pipe'] });
      const timer = setTimeout(() => { late = true; child.kill('SIGKILL'); }, limit);
      child.stderr.on('data', d => err.push(d));
      child.on('error', e => { clearTimeout(timer); done({ why: `nao rodou (${e.code})`, err }); });
      child.on('close', (code, signal) => { clearTimeout(timer); done({ why: late ? `passou de ${limit / 1000} s` : code === 0 ? '' : `saiu com ${code ?? signal}`, err }); });
    });
    const text = Buffer.concat(r.err).toString('utf8');
    if (text) console.error(text.trimEnd().replace(/^/gm, `[${scene.id}] `));
    if (r.why) return { broken: r.why };
    // Passo 1 (D-15): na imagem a cor invalida parece normal; so este aviso a denuncia.
    const warning = /AVISO cor invalida: \d+ pixels/.exec(text);
    if (warning) return { broken: warning[0] };
    const file = path.join(dir, scene.output);
    if (!fs.existsSync(file)) return { broken: `nao gravou ${scene.output}` };
    let image;
    try { image = decode(fs.readFileSync(file)); } catch (e) { return { broken: `imagem invalida: ${e.message}` }; }
    const [w, h] = scene.size;
    if (image.width !== w || image.height !== h) return { broken: `tamanho ${image.width}x${image.height}, esperado ${w}x${h}` };
    return { image, hash: pixelHash(image) };
  } finally { fs.rmSync(dir, { recursive: true, force: true, maxRetries: 5 }); }
}

/** Passo 1 (D-6, D-7): tolerancia zero. quebrou e instavel sao erro grave e vencem as outras. */
function classify(first, second, ref) {
  const why = [first, second].map((r, i) => r.broken && `${i + 1}a execucao: ${r.broken}`).filter(Boolean).join('; ');
  if (why) return { category: 'quebrou', why };
  if (first.hash !== second.hash) return { category: 'instavel', why: 'as duas execucoes nao batem', diff: diffImages(first.image, second.image) };
  if (!ref) return { category: 'sem_referencia' };
  const diff = diffImages(ref.image, first.image);
  return { category: diff.count === 0 ? 'identica' : 'diferente', diff };
}

const files = out => ({ measure: path.join(out, 'measure.json'), hashes: path.join(out, 'hashes.json'), report: path.join(out, 'ruler.md'), images: path.join(out, 'images') });
const writeJson = (file, value) => fs.writeFileSync(file, JSON.stringify(value, null, 1) + '\n');

async function measure({ scenes, refsDir, out, objs, programs, limit = LIMIT_MS }) {
  const refs = readRefs(refsDir, scenes), first = new Map(), second = new Map();
  for (const s of scenes) if (!programs.has(s.program)) throw new Error(`${s.id}: o cargo nao gerou o programa ${s.program}`);
  const run = (s, threads) => runScene(s, programs.get(s.program), objs, threads, limit);
  for (const s of scenes) first.set(s.id, await run(s, 0));
  const queue = [...scenes];
  await Promise.all([1, 2].map(async () => { for (let s; (s = queue.shift());) second.set(s.id, await run(s, 2)); }));

  const f = files(out), categories = {}, hashes = {}, rows = [], details = [];
  fs.mkdirSync(f.images, { recursive: true });
  const save = (name, image) => fs.writeFileSync(path.join(f.images, name), encodePng(image));
  for (const s of scenes) {
    const a = first.get(s.id), b = second.get(s.id), ref = refs.get(s.id), { category, why, diff } = classify(a, b, ref);
    categories[s.id] = category;
    hashes[s.id] = category === 'quebrou' || category === 'instavel' ? category : a.hash;
    const size = diff?.sizes && `tamanho ${diff.sizes}`, changed = diff && !size;
    rows.push(`| ${s.id} | ${category} | ${category === 'quebrou' ? '' : `\`${hashes[s.id].slice(0, 12)}\``} | ${size || (changed ? `${diff.count} (${(diff.share * 100).toFixed(2)}%)` : '')} | ${changed ? diff.max : ''} | ${changed ? diff.region : ''} |`);
    if (why) details.push('', `**${s.id}:** ${why}`);
    if (a.image) save(`${s.id}.png`, a.image);
    if (category !== 'diferente' && category !== 'instavel') continue;
    const old = category === 'diferente' ? [`${s.id}-ref.png`, ref.image, 'Referencia', 'Nova'] : [`${s.id}-2.png`, b.image, '2a execucao', '1a execucao'];
    save(old[0], old[1]);
    if (diff.map) save(`${s.id}-map.png`, diff.map);
    details.push('', `## ${s.id}`, '', `| ${old[2]} | ${old[3]} | Mapa |`, '|---|---|---|',
      `| ![](images/${old[0]}) | ![](images/${s.id}.png) | ${diff.map ? `![](images/${s.id}-map.png)` : 'tamanhos diferentes'} |`);
  }
  fs.writeFileSync(f.report, ['# Regua', '', '| Cena | Categoria | Hash | Pixels diferentes | Maior diferenca (0 a 255) | Regiao |', '|---|---|---|---|---:|---|', ...rows, '',
    'Mapa: sem mudanca em cinza escuro; mudanca menor que 8 em amarelo, menor que 64 em laranja, o resto em vermelho.', ...details].join('\n') + '\n');
  writeJson(f.hashes, hashes);
  writeJson(f.measure, categories);
  console.log(rows.join('\n'));
  return { categories, hashes };
}

// ---------- troca de referencia ----------

/** Passo 1 (D-14): so depois do "pode gravar". Grava a imagem que esta em out/, a mesma que a pessoa viu.
 *  Confere todas as cenas antes de gravar a primeira. */
function accept({ scenes, refsDir, out, baseline }, { ids, step, approvedBy, forecast }) {
  const who = /^(\S.*), (\d{4}-\d{2}-\d{2})$/.exec(approvedBy || '');
  const day = who && new Date(who[2]); // 2026-02-30 vira 2 de marco: so a volta igual prova que o dia existe
  if (!who || Number.isNaN(+day) || day.toISOString().slice(0, 10) !== who[2]) throw new Error('--accept pede --approved-by "Nome, AAAA-MM-DD"');
  if (!/^[1-9]\d*$/.test(step || '')) throw new Error('--accept pede --step <numero do passo>');
  const f = files(out), refs = readRefs(refsDir, scenes), wanted = new Set(G.list(ids));
  if (!wanted.size) throw new Error('--accept sem cenas');
  const categories = G.read(f.measure).items, hashes = G.read(f.hashes).items, want = forecast ? G.read(forecast).items : new Map();
  const base = fs.existsSync(baseline) ? G.read(baseline).items : new Map();
  const items = Object.fromEntries([...refs].map(([id, r]) => [id, r.item])), images = [];
  for (const id of wanted) {
    const refuse = why => { throw new Error(`${id}: ${why}; nenhuma referencia foi gravada`); };
    const category = categories.get(id);
    if (!scenes.some(s => s.id === id)) refuse('nao e cena da regua');
    if (category !== 'diferente' && category !== 'sem_referencia') refuse(`a categoria e ${category}, e so diferente ou sem_referencia pode ser aceita`);
    if (category === 'diferente' && want.get(id) !== 'diferente') refuse('diferente, mas fora da previsao');
    // Passo 1 (D-18): sem isto, apagar a referencia faria a cena mudada parecer nova e entrar sem previsao.
    if (category === 'sem_referencia' && base.has(id)) refuse('ja esta na linha de base, entao tinha referencia; recupere a antiga e meca de novo');
    const png = fs.readFileSync(path.join(f.images, `${id}.png`)), hash = pixelHash(decodePng(png));
    if (hash !== hashes.get(id)) refuse('a imagem em out/ nao e a que foi medida');
    images.push([id, png]);
    items[id] = { hash, passo: Number(step), data: who[2], aprovado_por: who[1] };
  }
  fs.mkdirSync(refsDir, { recursive: true });
  for (const [id, png] of images) fs.writeFileSync(path.join(refsDir, `${id}.png`), png);
  writeJson(path.join(refsDir, 'refs.json'), Object.fromEntries(scenes.filter(s => items[s.id]).map(s => [s.id, items[s.id]])));
  console.log(`Referencias gravadas: ${[...wanted].join(', ')}. Rode o portao de novo, sem previsao.`);
}

async function main() {
  const o = G.parse(process.argv.slice(2), { accept: 1, step: 1, 'approved-by': 1, forecast: 1 });
  const root = path.resolve(__dirname, '../..'), out = path.join(root, 'out'), refsDir = path.join(__dirname, 'refs');
  const scenes = readScenes(path.join(__dirname, 'scenes.json'));
  const baseline = path.join(root, JSON.parse(fs.readFileSync(path.join(root, 'enki.json'), 'utf8')).gate.baseline);
  if (o.accept) return accept({ scenes, refsDir, out, baseline }, { ids: o.accept, step: o.step, approvedBy: o['approved-by'], forecast: o.forecast });
  if (Object.keys(o).length) throw new Error('--step, --approved-by e --forecast so valem com --accept');
  const f = files(out); // o resultado velho sai primeiro: se o medidor parar, ele nao passa por novo
  for (const old of Object.values(f)) fs.rmSync(old, { recursive: true, force: true });
  checkRust(spawnSync('rustc', ['--version'], { cwd: root, encoding: 'utf8' }).stdout);
  readRefs(refsDir, scenes); // antes de compilar, para parar cedo
  const objs = fs.readdirSync(root).filter(n => n.endsWith('.obj')).map(n => path.join(root, n));
  await measure({ scenes, refsDir, out, objs, programs: buildPrograms(root) });
}

module.exports = { RUST, decode, decodePng, encodePng, decodePpm, pixelHash, diffImages, checkRust, readScenes, readRefs, classify, measure, accept };
if (require.main === module) main().catch(e => { console.error(`PAROU  ${e.message}`); process.exitCode = 2; });
