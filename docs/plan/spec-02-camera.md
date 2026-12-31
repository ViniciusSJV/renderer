# Spec do passo 2: câmera

**Estado:** validada em 2026-12-30. A P1 foi validada em 2026-12-30 ([relatório](../reports/step-02/stop-1.md)); a P2 foi validada em 2026-12-31 ([relatório](../reports/step-02/stop-2.md)); a P3, com as 9 referências, foi validada em 2026-12-31, e o passo fechou com o [CI verde](https://github.com/ViniciusSJV/renderer/actions/runs/52895935407) em `e2309d3` ([relatório](../reports/step-02/stop-3.md)). Mudou depois de validada: um teste a mais na P2 (D-24), que confere também a distância (D-25).
**Tamanho:** completo, porque muda 9 das 12 imagens.

**Lê junto:** `CLAUDE.md`, `status.md`. Detalhe das medidas: [relatório](../reports/documentation-02/stop-1.md), seções 3 a 8. Decisões: [step-02](decisions/step-02.md).

## Objetivo
Fazer a câmera apontar os raios para o lugar certo e entregar o ângulo de visão pedido, reta ou inclinada.

**Não faz:** não mexe em vidro, sombra ou formas; não acelera nada; não muda o README nem as imagens da raiz; não atualiza o Librarian.

## Decisões que cumpre
- **D-1:** o erro da câmera é um passo próprio.
- **D-14:** a troca de referência tem commit próprio, no mesmo push.
- **D-19:** R1 e zoom, em dois commits de código; referências trocadas uma vez só.
- **D-20:** a câmera se afasta do livro num ponto.
- **D-21:** os testes de hash ficam, com valores calculados fora do código.
- **D-22:** as imagens da raiz esperam o passo 5.
- **D-23:** o Librarian não é atualizado; o passo 3 fica travado até haver medida nova.
- **D-24:** a P2 ganha o teste do raio do centro, com a câmera girada e inclinada.
- **D-25:** esse teste confere também a distância do alvo.
- **D-26:** a câmera olhando na direção do `up` fica para o passo 6.

## Dependências
Depende do passo 1. Os passos 3, 4 e 6 dependem deste.

## O que muda

### 1. R1 (P1)
Em `src/transformations.rs:18`, a terceira linha da matriz passa a usar as três partes do olhar:

```
hoje:   [-forward.x, -forward.x, -forward.z, 0.]
certo:  [-forward.x, -forward.y, -forward.z, 0.]
```

### 2. Zoom (P2)
Em `src/transformations.rs:12`, o eixo lateral passa a ter comprimento 1. O vertical sai dele e fica certo junto:

```
hoje:   let left = forward.cross(upn);
certo:  let left = forward.cross(upn).normalize();
```

Um comentário no código diz o que é, o porquê e a origem: `Passo 2 (D-20)`.

**As duas linhas são escritas exatamente assim.** Outra ordem de contas muda o arredondamento, e os hashes de `cap12` e `cap13` podem não bater.

### 3. Testes
Na tabela "Casos perigosos e testes".

### 4. Referências (P3)
9 PNG e o `refs.json` em `tools/ruler/refs/`, e a linha de base.

## O que não muda
- As imagens de `cap4`, `cap5` e `cap6`, que não usam a câmera.
- A assinatura de `view_transform`, `src/camera.rs` fora dos testes, e os programas de `caps/` e `src/bin/`.
- `Cargo.toml`, `Cargo.lock`, os `.obj`, o CI, `tools/enki/`, `tools/ruler/scenes.json` e os programas de `tools/ruler/`.
- **Congelados:** `ai/`, `librarian.json`, `src/bin/librarian_measure*.rs`, `src/count.rs`, os `count!()`, as três regras do `.gitattributes`, `src/scene.rs`, `.idea/` e `renderer.iml`.
- **O README e as imagens da raiz.** Elas mostram a câmera antiga. As de conferência estão em `tools/ruler/refs/` e mostram o que o código desenha.

## Previsão das 12 cenas
[previsão], medida em cópias. Porcentagem de pixels que mudam.

**Não mudam em nenhuma parte:** `cap4`, `cap5` e `cap6`, com 0 pixel. Se uma mudar, é erro grave 3.

| Cena | Parte 1: só o R1 (referência de hoje → P1) | Parte 2: só o zoom (P1 → P2) | Total (referência de hoje → P2) |
|---|---:|---:|---:|
| `cap7` | 33,66% | 17,97% | 32,47% |
| `cap9` | 22,74% | 15,64% | 20,85% |
| `cap10` | 33,13% | 20,72% | 28,67% |
| `cap11` | 28,57% | 14,64% | 27,30% |
| `cap12` | 20,18% | 11,21% | 18,57% |
| `cap13` | 31,67% | 17,85% | 29,51% |
| `cap14` | 61,76% | 50,66% | 53,63% |
| `cap15` | 19,94% | 9,46% | 15,96% |
| `cena_video` | 67,94% | 63,94% | 63,25% |

O total não é a soma: o zoom muda de novo pixels que o R1 já mudou.

**Hashes dos pixels** (início; os 64 caracteres estão em [forecast-hashes.json](../reports/documentation-02/forecast-hashes.json)):

| Cena | Depois da P1 | Depois da P2 | De onde vem |
|---|---|---|---|
| `cap4` | `1a0d9527d7c5` | `1a0d9527d7c5` | a referência de hoje |
| `cap5` | `532139b29cd3` | `532139b29cd3` | a referência de hoje |
| `cap6` | `b5c787b01ea4` | `b5c787b01ea4` | a referência de hoje |
| `cap7` | `9dda5eca745e` | `dd5c03306b40` | a matriz por ângulos |
| `cap9` | `e703d7c66342` | `a757e66d59aa` | a matriz por ângulos |
| `cap10` | `e272da9fa23e` | `f49d767047db` | a matriz por ângulos |
| `cap11` | `4869601bde74` | `6034bed8fb9a` | a matriz por ângulos |
| `cap12` | `fe2e28b61240` | `12585325ee53` | a correção, numa cópia |
| `cap13` | `6c532c2d29a2` | `864eb33515f5` | a correção, numa cópia |
| `cap14` | `7059defbb30c` | `d9e7919307cd` | a matriz por ângulos |
| `cap15` | `33edc3073a26` | `1e7ab00d10a1` | a matriz por ângulos |
| `cena_video` | `1d89358f589f` | `14705debc35b` | a matriz por ângulos |

- **`cap12` e `cap13` têm prova mais fraca.** A matriz por ângulos deu quase a mesma imagem: no `cap13`, 1 pixel diferente; no `cap12`, 2380 na P1 e 63 na P2, com diferença máxima de 18. Atribuo a arredondamento [leitura]. Por isso o hash delas vem da correção, e a grade confere a posição.
- **Hash diferente do previsto, em qualquer cena, é parada.**
- **No portão,** a previsão lista só as 9, todas `diferente`. Listar as outras 3 reprova.

## Casos perigosos e testes

| # | Caso | O que o teste confere | Commit | Falha com a regra desligada? |
|---|---|---|---|---|
| 1 | Matriz do livro, `src/transformations.rs:68` | P1: os 12 valores do livro. P2: as duas primeiras linhas divididas por √(34/35) | P1 e P2 | sim |
| 2 | Profundidade com a câmera inclinada | de (0, 4, -3) para a origem: a origem fica em z = -5 e o ponto (0, 1, 0), em z = -4,2 | P1 | sim |
| 3 | Reto para baixo, com `up` em z | não quebra; matriz feita à mão | P1 | sim |
| 4 | Ângulo de visão entregue, na horizontal e na vertical | câmera reta, inclinada 45 graus, e inclinada e girada | P2 | sim, nas duas inclinadas |
| 5 | `render_preserves_complete_reflective_scene`, `src/camera.rs:328` | hash da imagem pequena | P1 e P2 | sim |
| 6 | `external_scene_render_is_visually_stable`, `src/camera.rs:370` | hash da imagem pequena | P1 e P2 | sim |
| 7 | `cap4`, `cap5` e `cap6` | `identica` no portão | P1 e P2 | não (guarda) |
| 8 | Raio do centro e distância, com a câmera girada e inclinada (D-24, D-25) | o raio do centro da imagem passa pelo alvo (`to`), e o alvo fica em (0, 0, -distância) para a câmera | P2 | não com o zoom desligado, que não desvia o centro (guarda); sim com a parte x do olhar estragada, pela distância |

Os casos 1 a 7 já rodaram em cópias, com a regra ligada e desligada. [verificado] O caso 8 entrou depois; rodou na P2, ligado e estragado numa cópia. [verificado]

**De onde vem cada valor**
- **Caso 1, P1:** o livro, numa [cópia pública](https://www.mkamimura.com/2019/05/Python-Making-a-Scnene-World-View-Transformation-Camera.html).

  | | | | |
  |---:|---:|---:|---:|
  | -0,50709 | 0,50709 | 0,67612 | -2,36643 |
  | 0,76772 | 0,60609 | 0,12122 | -2,82843 |
  | -0,35857 | 0,59761 | -0,71714 | 0 |

- **Caso 1, P2:** o olhar é (3, -5, 6)/√70 e o `up`, (1, 1, 0)/√2. O produto escalar dos dois é -2/√140, então os eixos do livro têm comprimento √(1 - 4/140) = √(34/35). O comentário do teste mantém os valores do livro e essa conta.
- **Caso 2:** o olhar é (0, -0,8, 0,6) e a distância, 5. O ponto (0, 1, 0) está 0,8 mais perto. Com o erro de hoje, os dois ficam em -1,8.
- **Caso 3:** lateral (-1, 0, 0), vertical (0, 0, 1), olhar (0, -1, 0), distância 5.
- **Caso 4:** o esperado não usa `view_transform`; a câmera testada usa. Entre os centros do primeiro e do último de *n* pixels: 2 · atan(tan(ângulo/2) · (n - 1)/n). Na vertical, tan(ângulo/2) é multiplicado por altura/largura.

  | 60 graus pedidos, 201 pixels; esperado 59,75 | Hoje | Só R1 | R1 e zoom |
  |---|---|---|---|
  | Câmera reta | 59,75, passa | 59,75, passa | 59,75, passa |
  | Câmera inclinada 45 graus | 44,22, falha | 78,18, falha | 59,75, passa |

- **Casos 5 e 6:** a conta da próxima seção.

  | Teste | P1 | P2 |
  |---|---|---|
  | caso 5 | `3a245800d8a37ef12f7a701cf740d3ec5f480e21cf8fe9a8fc4a0ec9c876da87` | `23c7124696353485114cf8f0608f9b774e95310f79fab52c58d21f6daeb9119e` |
  | caso 6 | `f95d2f3a78cf226612a4a0a7dec034d4dfb9af1200f85bc54a5ae72c488d12ff` | `04a01563ed880b5ebd832df7cfee28a4b1a6de12ce992f9b71cfb7b542b13fc2` |

  O comentário de cada teste diz a origem do valor, o que ele prova (a imagem não mudou sem aviso) e o que não prova (que ela está certa). **Se o hash sair diferente, parada. O esperado não é trocado pelo obtido.**

- **Caso 8:** o alvo é escolhido no teste, fora de x = 0 e com `from` também fora; o esperado é o próprio alvo e a distância entre `from` e `to`, sem conta que use `view_transform`. O raio sozinho não acusa o olhar estragado (D-25).

**Contagem de testes:** hoje 215; na P1, 217; na P2, 221. O caso 4 são três testes, e o caso 8, um.

## Como refazer a conta por ângulos
Para chegar aos quatro hashes sem usar `view_transform`. Só vale com `up` = (0, 1, 0).

1. Rode isto com o Node. Saem quatro matrizes: as duas primeiras são do caso 5; as outras, do caso 6.

```js
const cameras = [[[0, 1, -5], [0, 0, 0]], [[0, 2.5, -10], [0, 0.5, 1]]]; // from, to; up = (0, 1, 0)
const { sin, cos, atan2, hypot } = Math, dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
for (const [from, to] of cameras) for (const zoom of [false, true]) {
  const d = to.map((v, i) => v - from[i]), g = atan2(d[0], d[2]), p = atan2(d[1], hypot(d[0], d[2]));
  const k = zoom ? 1 : cos(p); // a formula do livro encolhe a lateral e a vertical por cos p
  const side = [-cos(g), 0, sin(g)].map(v => v * k);
  const up = [-sin(g) * sin(p), cos(p), -cos(g) * sin(p)].map(v => v * k);
  const back = [sin(g) * cos(p), sin(p), cos(g) * cos(p)].map(v => -v);
  const rows = [side, up, back].map(r => [...r, -dot(r, from)]).concat([[0, 0, 0, 1]]);
  console.log(JSON.stringify(from), zoom ? 'R1 e zoom' : 'so R1', JSON.stringify(rows));
}
```

2. Numa cópia descartável do commit `7c84b7f`, sem a correção, faça `view_transform` devolver a matriz escrita à mão, com `Matrix::from([...])`. Como os dois testes usam câmeras diferentes, faça um por vez. No Rust, cada número leva ponto: `0` vira `0.0`.
3. Rode `cargo test --locked --lib <nome do teste>`. Ele falha, porque o esperado é o antigo. O hash novo está na linha `left:`.

## Como a pessoa confere as imagens (P3)
**Só com ângulos,** o ponto P cai no pixel:
- d = P - `from`; profundidade = olhar · d; m = tan(30°), a metade da largura; tamanho do pixel = 2m / largura;
- coluna = (m - lateral · d / profundidade) / tamanho do pixel;
- linha = (m · altura / largura - vertical · d / profundidade) / tamanho do pixel.

O programa que desenha é descartável e não usa o código do projeto. As imagens com o desenho vão para `docs/reports/step-02/`.

| Cena | O que é desenhado | Ensaiado? |
|---|---|---|
| `cap12` | as juntas do chão e as arestas do cubo verde | sim, no olho |
| `cap13` | as juntas do chão e as faixas da parede | sim, no olho |
| `cap14` | as arestas do cubo e o contorno da esfera | sim, com medida |
| `cena_video` | as juntas do chão e da parede | sim, no olho |

Essas quatro cobrem as quatro câmeras da régua. As outras cinco cenas usam a mesma câmera do `cap12`.

**Contorno medido no `cap14`, em pixels** [verificado], numa cópia:

| Depois da P2 | Esquerda | Topo | Direita | Base |
|---|---:|---:|---:|---:|
| Cubo, previsto | 373,2 | 266,4 | 617,9 | 506,5 |
| Cubo, medido | 373 | 266 | 618 | 506 |
| Esfera, previsto | 217,2 | 286,7 | coberta | 461,6 |
| Esfera, medido | 217 | 287 | coberta | 462 |

**Sem número nenhum:** no `cap13`, a câmera olha para baixo, então as faixas da parede têm de abrir para cima. Hoje saem paralelas.

## Efeito no Librarian (D-23)
Nenhum arquivo dele muda, e ele mede outro clone, em `e38254b`. Os valores abaixo são para o dia em que a pessoa o levar para um commit novo. O "antes" é igual em `e38254b` e em `7c84b7f`. [verificado] O "depois" é [previsão], medida numa cópia.

| Imagem | Antes, sha256 do arquivo | Depois da P2, sha256 do arquivo | Pixels que mudam |
|---|---|---|---:|
| `librarian_measure`, 2048x1080 | `ae8e47b18748f22b2ce6f92d21c51368b593b3bffe424735f141397b93919a23` | `8bd321ff7ea97b60bb958ee437bbee9895731d1c9eb8f13ae0e7625967a138c1` | 24,08% |
| `librarian_measure_mesh`, 64x64 | `b986c80c81b805345b2a472a0728d48ce034532eab0efcf99d36be1072fbdafb` | `640dc34ef3e54ba74e2daa499e4f82c1d3519c4455415957c5d43bccc29b63ca` | 53,03% |

| Contagem, só na malha 64x64 | Antes | Depois da P2 | Queda |
|---|---:|---:|---:|
| `src/triangle.rs:39` e `src/object.rs:30` | 212761 | 186522 | 12,3% |
| `src/matrix.rs:194` | 597067 | 527966 | 11,6% |
| `src/bounds.rs:60` e `src/groups.rs:87` | 363580 | 321274 | 11,6% |
| `src/world.rs:46` e `:93` | 5924 | 5694 | 3,9% |
| `src/world.rs:110` | 6098 | 5853 | 4,0% |

**A queda é efeito da câmera, não ganho de velocidade:** os raios vão para outros lugares e encontram menos triângulos. A outra imagem não tem contagem no `librarian.json`.

**Trava do passo 3:** ele não começa sem medida nova de tempo e de contagem, feita no commit que fechar este passo. Nenhum número anterior entra na comparação.

## Limites que ficam
- **Olhar paralelo ao `up`** não tem câmera certa. Quando a conta dá zero exato, como em reto para baixo com `up` (0, 1, 0), o programa quebra, como antes. **Texto corrigido na P2; o defeito fica:** quando sobra arredondamento, a P1 quebrava e a P2 grava uma imagem torta, sem aviso ([relatório](../reports/step-02/stop-2.md), seção 6). `from` igual a `to` e `up` zero quebram. Nenhuma cena faz isso, e nenhuma cena nova da régua pode fazer até o passo 6, que não fecha sem resolver (D-26).
- **A câmera do livro é espelhada** em relação ao three.js [leitura]. Passo 6.
- **As imagens da raiz mostram a câmera antiga.** Com a P2, só `cap4`, `cap5` e `cap6`, das 11 que os capítulos gravam, continuam iguais às do código. Gatilho na D-22.
- **As referências novas ainda guardam defeitos:** vidro (R2, R3) e tampa do cone. Mostram o que o código desenha.
- **Os testes de hash não provam que a imagem está certa.**
- **O portão não separa a P1 da P2:** nas duas, as 9 cenas saem `diferente`. Quem separa é o hash previsto.
- **Granulado do `cap12`:** continua, com outro desenho.

## Decisão → onde entrou

| Decisão | Item da spec | Teste ou conferência |
|---|---|---|
| D-1 | objetivo; item 1 | casos 1 a 3 |
| D-14 | P3; commits | `history.js` com 0 misturados |
| D-19 | itens 1 e 2; previsão em duas partes; P1 a P3 | casos 1 e 4; hashes por parada |
| D-20 | item 2; comentário no código e no teste | casos 1 e 4 |
| D-21 | casos 5 e 6; "Como refazer a conta" | os quatro hashes |
| D-22 | "O que não muda"; "Limites que ficam" | nenhum arquivo da raiz no diff, fora o `CLAUDE.md` |
| D-23 | "Efeito no Librarian"; P3; `plan.md`, passo 3 | tabela preenchida no fechamento |
| D-24, D-25 | "Casos perigosos e testes"; P2 | caso 8 |
| D-26 | "Limites que ficam"; `plan.md`, passos 5 e 6; `status.md` | nenhum teste vigia até o passo 6 |

## Paradas

### P1, R1, num commit próprio
- **Previsão:** parte 1 da tabela; 217 testes passam; hashes da coluna "Depois da P1".
- **Conferências:** casos 1, 2, 3, 5 e 6, com a regra ligada e desligada; portão com a previsão das 9, saída 0; os 12 hashes.
- **Você confere no olho:** `src/transformations.rs:18` com `-forward.y`; o teste da matriz igual à tabela do livro; o comentário dos dois hashes.
- **O revisor tenta quebrar:** um valor esperado que veio do código; uma direção de câmera que os testes não cobrem; mudança além da linha 18 e dos testes.
- **Nenhuma referência é gravada. Pare.**

### P2, zoom, num commit próprio
- **Previsão:** parte 2 da tabela, contra as imagens da P1; 221 testes passam; hashes da coluna "Depois da P2".
- **Conferências:** casos 1, 4, 5 e 6, com a regra ligada e desligada; caso 8, com a parte x do olhar certa e estragada; portão com a mesma previsão, saída 0; os 12 hashes; a comparação com as imagens da P1, guardadas antes.
- **Você confere no olho:** o comentário com os valores do livro e a conta; o teste do ângulo falhando com a fórmula do livro, no relatório.
- **O revisor tenta quebrar:** o ângulo com a imagem em pé; `up` inclinado ou de outro tamanho; uma câmera que funcionava e passou a quebrar.
- **Nenhuma referência é gravada. Pare.**

### P3, fechamento
- **3a:** mostra as 9 imagens com antes, depois e mapa; os quatro desenhos por ângulos; os 12 hashes; a tabela do Librarian medida no código final. **Pare e espere o "pode gravar".**
- **3b:** `--accept` das 9, com a previsão; portão sem previsão, com 12 `identica`; grava a linha de base; portão de novo, saída 0. Atualiza `CLAUDE.md`, estado, plano e esta spec. **Pare antes do commit.**
- **Você confere no olho:** o desenho sobre as juntas e arestas; as faixas do `cap13`; em `refs.json`, 9 registros com passo 2 e 3 com passo 1.
- **O revisor tenta quebrar:** uma referência que não é a imagem mostrada na 3a; arquivo a mais no commit.
- **Depois:** commit; push quando a pessoa pedir; todos os jobs verdes.

**Parada obrigatória:** qualquer erro grave (D-6, D-15), ou hash diferente do previsto (D-21), em qualquer parada.

## Commits
Um por parada, cada um só depois do seu "validado". Todos sobem **no mesmo push**, só a pedido. O CI roda na ponta; os commits do meio não têm run próprio.

**Antes da P1:** esta spec, as decisões, os relatórios e os documentos do fechamento do passo 1.
```
Spec do passo 2: camera, com as decisoes D-19 a D-23
```

**P1:** `src/transformations.rs`, `src/camera.rs` (só testes), `docs/`.
```
Passo 2, P1: camera usa a direcao certa do olhar (R1), com o teste igual ao livro
```

**P2:** os mesmos arquivos.
```
Passo 2, P2: camera entrega o angulo de visao pedido, reta ou inclinada (D-20)
```

**P3:** `tools/ruler/refs/`, `tools/ruler-baseline.json`, `CLAUDE.md`, `docs/`. Nada mais, ou o `historico` reprova.
```
Passo 2, P3: 9 referencias e linha de base com a camera corrigida

cap4, cap5 e cap6 nao mudam. As imagens mostram o que o codigo desenha:
vidro (R2, R3) e tampa do cone continuam com defeito conhecido.
```

## Critério de pronto
- `cargo test --locked`: 221 passam. `node --test tools/ruler/measure.test.js`: 22 passam.
- Os 12 hashes batem com a coluna "Depois da P2".
- `cap4`, `cap5` e `cap6` com 0 pixel diferente em todas as paradas.
- No `cap14`, previsto e medido diferem menos de 1 pixel. Nas outras três, a pessoa confirma o desenho no olho.
- `node tools/enki/gate-run.js`: saída 0, com 12 `identica`.
- `git diff --stat 7c84b7f --` com os congelados, `caps/`, `README.md` e as imagens da raiz sai vazio.
- `node tools/ruler/history.js`: 0 misturados.
- O relatório de fechamento tem os hashes e as contagens do Librarian, antes e depois.
- A trava do passo 3 está no `status.md` e no `plan.md`.
- CI verde em todos os jobs, em Linux e Windows, conferido com `ci-green.js`.

## O que o portão mede
As 12 cenas, contra as referências do passo 1 até a P3 e contra as novas depois.

**Não enxerga:** se a imagem nova está certa; a diferença entre a P1 e a P2; câmera que nenhuma cena usa, como reta para baixo ou girada; o Linux, antes do CI.

## Riscos

| Risco | Como aparece | O que se faz |
|---|---|---|
| O Linux dá outro hash num dos testes: 2 dos 5760 valores ficam no limite do arredondamento, como já ficam hoje | job `testes` vermelho | parada; não trocar o valor esperado |
| O Linux dá outro pixel numa cena | jobs `regua` ou `sistemas` vermelhos | erro grave: para e vai à pessoa |
| O hash de `cap12` ou `cap13` não bate | conferência da P1 ou da P2 | parada; conferir se as duas linhas estão escritas como na spec |

## O menor tamanho
**Ficou de fora:** programa permanente para o desenho por ângulos, que é descartável; câmera nova na régua, porque os casos 2 a 4 cobrem o que nenhuma cena usa; mensagem de erro para olhar paralelo ao `up`, que fica para o passo 6.
