#!/usr/bin/env node
// As travas do Enki: hook PreToolUse do Claude Code. Recusa poucos comandos, os que nao tem uso legitimo num passo.
// Antes de cada git commit e git push, manda o Claude Code perguntar a pessoa ("ask"): o clique e dela.
// So age em projeto que tem um enki.json na raiz; nos outros, sai sem fazer nada.
// Limites: le o texto do comando. Nao ve o que roda dentro de sh -c "...", de um script ou de um alias, nem o valor
// de uma variavel. O projeto e o da pasta em que a sessao esta: de uma pasta acima dele, a trava nao age.
// Passam sem pergunta, embora criem commit ou mudem o remoto: git merge, revert, cherry-pick, rebase e gh pr merge.
// Formas raras que passam sem aviso: /usr/bin/env git ..., sudo.exe git ..., timeout $T git ..., sudo --user ana git ...
'use strict';
const fs = require('fs'), os = require('os'), path = require('path');

const slash = p => p.replace(/\\/g, '/');

/** A pasta mais proxima, para cima, que tem enki.json. */
function findRoot(dir) {
  for (let d = path.resolve(dir); ; d = path.dirname(d)) {
    if (fs.existsSync(path.join(d, 'enki.json'))) return d;
    if (d === path.dirname(d)) return null;
  }
}
// ---------- leitura do comando
/** Separa o texto em comandos simples: {words, docs, out, sep, depth, sub}. As aspas saem e a palavra fica inteira;
 *  o que esta dentro de $(...) vira comando tambem. sub conta os subshells, onde um cd nao vale para fora. */
function lex(s, ps) {
  const cmds = [], esc = ps ? '`' : '\\';
  let i = 0, pending = [];
  /** De s[i], passados n caracteres, le comandos ate o end; devolve o texto original do trecho. */
  const nested = (n, end, depth, sub) => { const from = i; i += n; list(end, depth + 1, ps ? sub : sub + 1); i++; return s.slice(from, i); };
  function quoted(depth, sub) {
    let t = '';
    for (i++; i < s.length;) {
      const ch = s[i], nx = s[i + 1];
      if (ch === '"') { i++; if (ps && nx === '"') { t += '"'; i++; continue; } return t; }
      if (ch === esc) { t += ps || /["$`\\]/.test(nx) ? nx ?? '' : nx === '\n' ? '' : ch + (nx ?? ''); i += 2; }
      else if (ch === '$' && nx === '(') t += nested(2, ')', depth, sub);
      else if (ch === '`') t += nested(1, '`', depth, sub);
      else { t += ch; i++; }
    }
    return t;
  }
  function list(end, depth, sub) {
    let c = null, w = null, skip = false;
    const open = () => { if (!c) cmds.push(c = { words: [], docs: [], out: [], sep: '', depth, sub }); return c; };
    const add = x => { open(); w = (w ?? '') + x; };
    const word = () => { if (w !== null) open()[skip ? 'out' : 'words'].push(w); if (w !== null) skip = false; w = null; };
    const close = sep => { word(); skip = false; if (!c && /[&|]/.test(sep)) open(); if (c) c.sep = sep; c = null; };
    while (i < s.length) {
      const ch = s[i], nx = s[i + 1];
      if (ch === end) break;
      if (ch === esc) {
        if (nx === '\n' || (nx === '\r' && s[i + 2] === '\n')) i += nx === '\n' ? 2 : 3;
        else { add(ps || !/\w/.test(nx ?? '') ? nx ?? '' : ch + nx); i += 2; } // C:\pasta sem aspas continua legivel
      } else if (ps && ch === '@' && /^['"]\r?\n/.test(s.slice(i + 1, i + 4))) {
        const to = s.indexOf(`\n${nx}@`, i + 2); add(s.slice(i + 2, to < 0 ? s.length : to)); i = to < 0 ? s.length : to + 3;
      } else if (ch === "'") {
        let to = s.indexOf("'", i + 1);
        while (ps && to >= 0 && s[to + 1] === "'") to = s.indexOf("'", to + 2);
        add(s.slice(i + 1, to < 0 ? s.length : to)); i = to < 0 ? s.length : to + 1;
      } else if (ch === '"') { open(); add(quoted(depth, sub)); }
      else if (ch === ' ' || ch === '\t' || ch === '\r') { word(); i++; }
      else if (ps && ch === '<' && nx === '#') { const to = s.indexOf('#>', i); i = to < 0 ? s.length : to + 2; }
      else if (ch === '#' && w === null) { const to = s.indexOf('\n', i); i = to < 0 ? s.length : to; }
      else if (ch === '\n') { close('\n'); i++; for (const p of pending.splice(0)) heredoc(p); }
      else if (ch === ';') { close(';'); i++; }
      else if (ch === '&' && nx === '>') { word(); i += 2; skip = true; }
      else if (ch === '&' || ch === '|') { const two = nx === ch; if (ps && !two && ch === '&' && !c) { i++; continue; } close(two ? ch + ch : ch); i += two || (ch === '|' && nx === '&') ? 2 : 1; }
      else if (ch === '$' && nx === '(') { open(); add(nested(2, ')', depth, sub)); }
      else if (ch === '$' && nx === '{') { const to = s.indexOf('}', i); add(s.slice(i, to < 0 ? s.length : to + 1)); i = to < 0 ? s.length : to + 1; }
      else if (!ps && ch === '$' && nx === '"') i++;
      else if (!ps && ch === '$' && nx === "'") { const m = /^\$'((?:\\[\s\S]|[^'\\])*)'?/.exec(s.slice(i)); add(m[1].replace(/\\n/g, '\n').replace(/\\(['"\\])/g, '$1')); i += m[0].length; }
      else if (ch === '`') { open(); add(nested(1, '`', depth, sub)); }
      else if (!ps && (ch === '<' || ch === '>') && nx === '(') { open(); add(nested(2, ')', depth, sub)); }
      else if (ch === '(') { close('('); nested(1, ')', depth, sub); }
      else if (ch === ')' || (ps && (ch === '{' || ch === '}'))) { close(';'); i++; }
      else if (ch === '<' || ch === '>') {
        if (/^[\d*]$/.test(w ?? '')) w = null; else word();
        const h = !ps && /^<<(-?)[ \t]*(?:'([^'\n]+)'|"([^"\n]+)"|\\?([\w.-]+))/.exec(s.slice(i, i + 200));
        if (h && s[i + 2] !== '<') { pending.push({ c: open(), dash: h[1], mark: h[2] || h[3] || h[4] }); i += h[0].length; }
        else { i += /^(<<<|>>|[<>]&|>\||<>|[<>])/.exec(s.slice(i, i + 3))[0].length; skip = true; }
      } else { add(ch); i++; }
    }
    close('');
  }
  /** So uma linha com o marcador sozinho fecha o heredoc. Sem ela, o texto continua a ser lido como comando. */
  function heredoc({ c, dash, mark }) {
    for (let at = i; at < s.length;) {
      let to = s.indexOf('\n', at); if (to < 0) to = s.length;
      const line = s.slice(at, to).replace(/\r$/, '');
      if ((dash ? line.replace(/^\t+/, '') : line) === mark) { c.docs.push(s.slice(i, at)); i = to; return; }
      at = to + 1;
    }
  }
  list(null, 0, 0);
  return cmds;
}
const WRAP = new Set(['command', 'builtin', 'exec', 'time', 'nohup', 'sudo', 'env', 'timeout', 'nice', 'winpty', 'xargs', 'return', 'if', 'then', 'elif', 'else', 'while', 'until', 'do', '!', '{']);
/** Opcoes desses programas que levam um valor separado. */
const TAKES = { sudo: /^-[ug]$/, env: /^-u$/, timeout: /^-[sk]$/, xargs: /^-[nIPLd]$/ };
/** Tira o que vem antes do programa: X=1, $x =, sudo -E, timeout 60, then... */
function program(words, ps) {
  const t = [...words];
  for (;;) {
    if (/^\w+\+?=/.test(t[0] ?? '')) t.shift();
    else if (ps && /^(\[[^\]]+\])*\$/.test(t[0] ?? '') && /^\+?=$/.test(t[1] ?? '')) t.splice(0, 2);
    else if (ps && /^(\[[^\]]+\])*\$[\w:.]+\+?=./.test(t[0] ?? '')) t[0] = t[0].replace(/^[^=]*=/, '');
    else if (WRAP.has(t[0])) { const w = t.shift(); while (/^-/.test(t[0] ?? '') || (/^(timeout|nice)$/.test(w) && /^\d/.test(t[0] ?? ''))) { const o = t.shift(); if (TAKES[w]?.test(o)) t.shift(); } }
    else return t;
  }
}
/** Os comandos com o programa em exe (sem pasta nem .exe, em minusculas), os argumentos em args e o anterior do mesmo | em from. */
function read(cmd, ps) {
  const last = [];
  return lex(cmd, ps).map(c => {
    const t = program(c.words, ps), before = last[c.depth];
    last[c.depth] = c;
    return Object.assign(c, { exe: slash(t[0] ?? '').replace(/^.*\//, '').replace(/\.exe$/i, '').toLowerCase(), args: ps ? t.slice(1).flatMap(a => (REMOVE.has((t[0] ?? '').toLowerCase()) ? a.split(',') : a)) : t.slice(1), from: before && before.sep === '|' ? before : null });
  });
}
const MOVE = new Set(['cd', 'chdir', 'sl', 'pushd', 'popd', 'set-location', 'push-location', 'pop-location']);
/** A pasta em que c roda, se da para ter certeza: sem cd, ou com um so, no comeco, para uma pasta que existe. Senao, null. */
function folder(cmds, c, cwd) {
  const moves = cmds.filter(x => MOVE.has(x.exe) && (!x.sub || c.sub));
  if (!moves.length) return cwd;
  const m = moves[0], to = m.args.at(-1), stop = cmds.findIndex(x => !x.depth && /^[;\n]$/.test(x.sep));
  if (moves.length > 1 || m !== cmds[0] || !/^(&&|;|\n)$/.test(m.sep) || !to || VAR.test(to)) return null;
  if (cmds.slice(0, stop < 0 ? cmds.length : stop + 1).some(x => !x.depth && x.sep === '&')) return null; // cd x && y & : o cd ficou no segundo plano
  const dir = path.resolve(cwd, native(to));
  return fs.existsSync(dir) ? dir : null;
}

// ---------- git
const VALUE = new Set(['-C', '-c', '--git-dir', '--work-tree', '--namespace', '--exec-path', '--config-env']);
/** A chamada ao git em c: {sub, rest, dir}, ou null. */
function gitCall(c) {
  if (c.exe !== 'git') return null;
  let i = 0, dir = '.';
  while ((c.args[i] ?? '').startsWith('-')) { if (c.args[i] === '-C') dir = path.join(dir, native(c.args[i + 1] ?? '.')); i += VALUE.has(c.args[i]) ? 2 : 1; }
  return c.args[i] ? { sub: c.args[i], rest: c.args.slice(i + 1), dir } : null;
}
const has = (rest, long, short) => rest.some(a => a === long || (short && new RegExp(`^-[A-Za-z]*${short}`).test(a)));

/** O que o commit leva: {skip, text, sure}. sure e falso quando a mensagem vem de onde nao da para ler. */
function commitMessage(rest, c, dirs, cmds) {
  const r = { skip: false, text: '', sure: true };
  const say = v => {
    const from = /^\s*\$\(\s*(?:cat|type|gc|get-content)\s+["']?([^\s"')<]+)["']?\s*\)\s*$/i.exec(v);
    if (from) return file(from[1]);
    r.text += `\n${v}`;
    if (/\$[\w{]|\$\((?!\s*cat\s*<<)/.test(v)) r.sure = false;
  };
  const file = f => {
    if (f === '-') { if (c.docs.length) say(c.docs.join('\n')); else r.sure = false; return; }
    // Se este mesmo comando escreve o arquivo, o que esta no disco e o velho: vale o heredoc.
    const at = x => path.resolve(dirs[0], native(x)), by = cmds.filter(x => [...x.out, ...(x.exe === 'tee' ? x.args : [])].some(o => at(o) === at(f)));
    if (by.length) { for (const x of by) if (x.docs.length) say(x.docs.join('\n')); else r.sure = false; return; }
    for (const d of dirs) try { r.text += '\n' + fs.readFileSync(path.resolve(d, native(f)), 'utf8'); return; } catch { /* tenta a outra pasta */ }
    r.sure = false;
  };
  for (let i = 0; i < rest.length && rest[i] !== '--'; i++) {
    const a = rest[i], long = /^--(message|file|trailer|author|date|template|fixup|squash|reuse-message|reedit-message|cleanup)(?:=([\s\S]*))?$/.exec(a);
    if (/^--no-veri/.test(a)) r.skip = true;
    else if (long) { const v = long[2] ?? rest[++i] ?? ''; if (long[1] === 'file') file(v); else if (/^(message|trailer)$/.test(long[1])) say(v); }
    else if (/^-\w/.test(a)) for (let j = 1; j < a.length; j++) {
      if (a[j] === 'n') r.skip = true;
      if (/[uS]/.test(a[j])) break; // o resto da palavra e o valor
      if (/[mFCct]/.test(a[j])) { const v = a.slice(j + 1) || (rest[++i] ?? ''); if (a[j] === 'm') say(v); if (a[j] === 'F') file(v); break; }
    }
  }
  return r;
}
function gitReason(cmds, cmd, cwd, cfg) {
  for (const c of cmds) {
    const g = gitCall(c); if (!g) continue;
    const { sub, rest } = g;
    if (sub === 'reset' && rest.includes('--hard')) return 'git reset --hard joga fora trabalho sem commit.';
    if (sub === 'clean' && has(rest, '--force', 'f') && !has(rest, '--dry-run', 'n')) return 'git clean apaga arquivos que o Git nao guarda.';
    if (sub === 'stash' && ['drop', 'clear'].includes(rest[0])) return 'git stash drop e clear apagam trabalho guardado.';
    if (sub === 'checkout' && rest.some(a => a === '.' || a === './' || a === '*')) return 'git checkout . joga fora trabalho sem commit.';
    if (sub === 'restore' && (!has(rest, '--staged', 'S') || has(rest, '--worktree', 'W')) && rest.some(a => ['.', './', '*', ':/'].includes(a))) return 'git restore . joga fora trabalho sem commit.';
    if (sub === 'push' && rest.some(a => /^--no-veri/.test(a))) return NO_VERIFY;
    if (sub === 'push' && rest.some(a => /^--force/.test(a) || /^-[a-z]*f/.test(a) || a === '--mirror' || /^\+/.test(a))) return 'Push forcado nao e permitido: ele reescreve o historico.';
    if (sub !== 'commit') continue;
    const dirs = [...cmds.filter(x => MOVE.has(x.exe) && x.args.length).map(x => path.resolve(cwd, native(x.args.at(-1)))), cwd].map(d => path.resolve(d, g.dir));
    const m = commitMessage(rest, c, dirs, cmds);
    if (m.skip) return NO_VERIFY;
    if (/^\s*co-authored-by\s*[:=]/im.test(m.text) || (!m.sure && /co-authored-by\s*[:=]\s*[^\n]*<[^\n>]*@/i.test(cmd))) return 'Commit sem coautoria: tire a linha Co-Authored-By.';
    if (cfg.asciiCommits && /[^\x00-\x7f]/.test(m.text)) return 'Mensagem de commit sem acentos nem simbolos especiais.';
  }
  return null;
}
const NO_VERIFY = 'Pular as verificacoes (--no-verify) nao e permitido.';

// ---------- apagar
const REMOVE = new Set(['rm', 'remove-item', 'ri', 'del', 'erase', 'rd', 'rmdir']);
/** Pastas que nunca se apagam inteiras: a raiz, a do usuario, a atual, a de cima, a .git e as do sistema. O projeto, com qualquer nome, tambem. */
const PRECIOUS = [/^([a-z]:)?\/?\*?$/i, /^(~|\$home|\$\{home\}|\$env:userprofile|\$env:home|%userprofile%)(\/\*?)?$/i, /^\.{1,2}(\/\.{1,2})*(\/\*?)?$/, /(^|\/)\.git(\/\*?)?$/,
  /^([a-z]:|\/[a-z])?\/(home|users|root|etc|usr|var|bin|opt|windows|program files)(\/[^/]+)?(\/\*?)?$/i];
/** O caminho depende de algo que so o shell sabe. */
const VAR = /[$%`]|^~/;
/** O caminho real, mesmo que o fim dele ainda nao exista. */
const real = p => { try { return fs.realpathSync.native(p); } catch { const up = path.dirname(p); return up === p ? p : path.join(real(up), path.basename(p)); } };
const inside = (p, dir) => { const r = path.relative(dir, p); return r !== '' && !r.startsWith('..') && !path.isAbsolute(r); };
/** /tmp e /c/... do Git Bash, como o Windows os le. */
const native = p => process.platform !== 'win32' ? p : slash(p).replace(/^\/tmp(?=\/|$)/i, () => os.tmpdir()).replace(/^\/([a-z])(?:\/|$)/i, '$1:/');

/** Os alvos de um apagar recursivo; [] se nao for recursivo. */
function targets(c) {
  const out = []; let deep = false, only = false;
  for (let i = 0; i < c.args.length; i++) {
    const a = c.args[i];
    if (only) out.push(a);
    else if (a === '--') only = true;
    else if (/^-(exclude|include|filter|erroraction|ea)$/i.test(a)) i++;
    else if (/^-(?=[a-z]*r)[rfivd]+$/i.test(a) || a === '--recursive' || /^\/s$/i.test(a) || (a.length > 1 && '-recurse'.startsWith(a.toLowerCase()))) deep = true;
    else if (!/^(-|\/[qf]$)/i.test(a)) out.push(a);
  }
  return deep ? out : [];
}
/** Copia na pasta temporaria, fora do projeto, pode ir embora com o .git dela. Na duvida sobre a pasta, vale a lista. */
function keeps(target, dir, cwd, root) {
  const a = slash(target).replace(/^(\$PWD|\$\{PWD\}|\$\(pwd( -\w)?\))(?=\/|$)/i, '.'), known = !VAR.test(a) && (dir || path.isAbsolute(native(a)));
  if (known) {
    const t = real(path.resolve(dir || cwd, native(a.replace(/\*$/, '')))), r = real(root);
    if (t === r || inside(r, t)) return true;
    if (inside(t, real(os.tmpdir())) && !inside(t, r)) return false;
    if (dir && dir !== cwd && /^(\.\/)?\*$/.test(a) && inside(t, r) && !/(^|\/)\.git(\/|$)/.test(slash(t))) return false; // cd build && rm -rf *
  }
  return PRECIOUS.some(re => re.test(a));
}

// ---------- rede e segredos
const NET = new Set(['curl', 'wget', 'iwr', 'irm', 'invoke-webrequest', 'invoke-restmethod']), SHELL = new Set(['sh', 'bash', 'zsh', 'dash', 'ksh']), IEX = new Set(['iex', 'invoke-expression']);
const CREDENTIAL = /(^|\/)(\.ssh|\.aws)\/|(^|\/)(\.netrc|\.npmrc|\.env(\.(?!example|sample|template)[\w-]+)?)$/;
const dumps = c => c.exe === 'printenv' || (c.words.join(' ') === 'env') || (/^(gci|get-childitem|dir|ls)$/.test(c.exe) && c.args.some(a => /^env:/i.test(a))) || (/^(cat|type|gc|get-content)$/.test(c.exe) && c.args.some(a => CREDENTIAL.test(slash(a))));
function netReason(cmds) {
  const RUN = 'Baixar e executar direto nao e permitido: baixe, leia e so entao rode.';
  for (const [i, c] of cmds.entries()) {
    const up = []; for (let p = c.from; p; p = p.from) up.push(p);
    const runs = IEX.has(c.exe) || (SHELL.has(c.exe) && !c.args.includes('-n') && (c.args.every(a => /^-/.test(a)) || c.args.includes('-s')));
    if (runs && up.some(p => NET.has(p.exe))) return RUN;
    if ((SHELL.has(c.exe) || /^(source|\.|eval)$/.test(c.exe)) && c.args.some(a => /^(<\(|\$\(|`)\s*(curl|wget)\b/.test(a))) return RUN;
    if (IEX.has(c.exe) && (NET.has(cmds[i + 1]?.exe) || cmds.slice(i).some(x => /downloadstring/i.test(x.words.join(' '))))) return RUN;
    if ((NET.has(c.exe) || c.exe === 'nc') && up.some(dumps)) return 'Isso manda credenciais pela rede.';
  }
  return null;
}
const SECRETS = [
  ['uma chave privada', /-----BEGIN (?:[A-Z]+ )?PRIVATE KEY-----/],
  ['uma chave da AWS', /\b(?:AKIA|ASIA)[0-9A-Z]{16}\b/],
  ['um token do GitHub', /\b(?:gh[pousr]_[A-Za-z0-9]{36,}|github_pat_[A-Za-z0-9_]{60,})/],
  ['uma chave de API', /\bsk-(?:ant-|proj-|svcacct-)[A-Za-z0-9_-]{30,}/],
  ['uma chave do Stripe', /\b[sr]k_live_[A-Za-z0-9]{20,}/],
  ['uma chave do Google', /\bAIza[0-9A-Za-z_-]{35}\b/],
  ['um token do Slack', /\bxox[abposr]-[A-Za-z0-9-]{20,}/],
  ['um token do npm', /\bnpm_[A-Za-z0-9]{36}\b/],
];
const secret = text => SECRETS.find(([, re]) => re.test(text))?.[0];

function shellReason(cmds, cmd, cwd, cfg, root) {
  const s = secret(cmd);
  if (s) return `O comando traz ${s}. Leia de uma variavel de ambiente.`;
  const net = netReason(cmds);
  if (net) return net;
  for (const c of cmds) if (REMOVE.has(c.exe)) {
    const dir = folder(cmds, c, cwd), t = targets(c).find(a => keeps(a, dir, cwd, root));
    if (t !== undefined) return `Apagar ${t} inteiro nao e permitido.`;
  }
  return gitReason(cmds, cmd, cwd, cfg);
}

function writeReason(input) {
  const text = [input.content, input.new_string, input.new_source, ...(input.edits || []).map(e => e.new_string)].filter(x => typeof x === 'string').join('\n');
  const s = secret(text);
  if (s) return `O arquivo levaria ${s}. Guarde fora do repositorio e deixe so o nome da variavel.`;
  return null;
}

function main() {
  let input;
  try { input = JSON.parse(fs.readFileSync(0, 'utf8')); } catch (e) { console.error(`enki: entrada ilegivel (${e.message})`); return 0; }
  const cwd = input.cwd || process.cwd(), root = findRoot(cwd);
  if (!root) return 0;
  try {
    const file = path.join(root, 'enki.json'), ti = input.tool_input || {}, shell = typeof ti.command === 'string';
    let cfg;
    try { cfg = JSON.parse(fs.readFileSync(file, 'utf8').replace(/^\uFEFF/, '')); } catch (e) {
      if (typeof ti.file_path === 'string' && path.relative(file, path.resolve(cwd, ti.file_path)) === '') return 0; // deixa consertar
      throw new Error(`enki.json ilegivel: ${e.message}`);
    }
    const cmds = shell ? read(ti.command, input.tool_name === 'PowerShell') : [];
    const why = shell ? shellReason(cmds, ti.command, cwd, cfg, root) : writeReason(ti);
    const say = (permissionDecision, m) => console.log(JSON.stringify({ hookSpecificOutput: { hookEventName: 'PreToolUse', permissionDecision, permissionDecisionReason: `enki: ${m}` } }));
    if (why) say('deny', why);
    else {
      const subs = new Set(cmds.map(c => gitCall(c)?.sub)), commit = subs.has('commit'), push = subs.has('push');
      if (commit && push) say('ask', 'este comando faz commit e push: voce validou o commit e pediu o push?');
      else if (commit || push) say('ask', commit ? 'este commit foi validado por voce?' : 'voce pediu este push?');
    }
    return 0;
  } catch (e) {
    console.error(`enki: a trava falhou (${e.message}); recusado por cautela.`);
    return 2;
  }
}
process.exitCode = main();
