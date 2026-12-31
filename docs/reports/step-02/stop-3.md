# Passo 2, Parada 3: fechamento

**Data:** 2026-12-31. **Estado:** validada em 2026-12-31, sabendo que quase toda a base do cubo de vidro do `cap12` tem a cor em dúvida (3,49% da imagem). O passo fechou com o CI verde (seção 15).
**Escopo:** a P3 da [spec](../../plan/spec-02-camera.md). As seções 2 a 8 são da 3a, antes de gravar; as seguintes, da 3b.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Resumo
- **Seis das 9 imagens continuam com defeito conhecido:** `cap11`, `cap12`, `cap13`, `cap14`, `cap15` e `cena_video` (seção 6). A pessoa aprovou a posição e o tamanho das coisas, não a luz nem a sombra (ViniciusSJV, 2026-12-31).
- `cap7`, `cap9` e `cap10` ficam sem defeito conhecido. Isso não prova que não haja outro.
- **O que bateu:** a previsão inteira. 12 hashes, 221 e 22 testes, portão com saída 0, contorno do `cap14` e tabela do Librarian. Depois de gravar, o portão sem previsão deu saída 0, com 12 `identica`.
- **O passo está fechado:** o CI ficou verde depois do push, que é a prova do Linux (seção 15).

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Ramo e commit | `enki`, `638746f` | iguais |
| Árvore | limpa | limpa |
| Remoto | sem commit novo | `enki` em `7c84b7f`, depois do `git fetch` |
| Ferramentas | Rust 1.98.1 | Rust 1.98.1, Node 24.19.0 |

Tudo [verificado]. O código não mudou nesta parada.

## 3. Previsão e resultado
- **Previsão:** [forecast-p3.json](forecast-p3.json), sha256 `392368c24bc0b01f479b099c4f02c325c47c3cfc0da638a438abaeb4f138a2cc`, escrita às 00:18, antes de medir. Vale para a 3a e a 3b.
- **Portão:** `node tools/enki/gate-run.js --again --forecast docs/reports/step-02/forecast-p3.json`, saída 0, APROVADO, medida nova. Fontes: sha256 `2ad254a5f907...`, o mesmo da P2. Dois avisos, esperados: nenhuma cena `quebrou` nem `instavel`.
- **Testes:** `cargo test --locked`, 221 passam. O `node --test` rodou na 3a, mas o filtro da saída escondeu o resultado; os 22 só foram confirmados na 3b (seção 9).
- **Fora da previsão:** nada.

| Cena | Categoria | Pixels que mudam | Hash obtido, igual ao previsto nos 64 caracteres |
|---|---|---:|---|
| `cap4` | identica | 0 | `1a0d9527d7c5` |
| `cap5` | identica | 0 | `532139b29cd3` |
| `cap6` | identica | 0 | `b5c787b01ea4` |
| `cap7` | diferente | 32,47% | `dd5c03306b40` |
| `cap9` | diferente | 20,85% | `a757e66d59aa` |
| `cap10` | diferente | 28,67% | `f49d767047db` |
| `cap11` | diferente | 27,30% | `6034bed8fb9a` |
| `cap12` | diferente | 18,57% | `12585325ee53` |
| `cap13` | diferente | 29,51% | `864eb33515f5` |
| `cap14` | diferente | 53,63% | `d9e7919307cd` |
| `cap15` | diferente | 15,96% | `1e7ab00d10a1` |
| `cena_video` | diferente | 63,25% | `14705debc35b` |

Tudo [verificado]. As porcentagens são as previstas.

## 4. Os quatro desenhos por ângulos
À esquerda, sobre a referência de hoje; à direita, sobre a imagem nova. As linhas são as mesmas nos dois lados e vêm só de seno e cosseno, pela fórmula da spec. O programa é descartável; do projeto, usa só as funções que abrem e gravam PNG.

| Cena | Desenho |
|---|---|
| `cap12` | ![](cap12-desenho.png) |
| `cap13` | ![](cap13-desenho.png) |
| `cap14` | ![](cap14-desenho.png) |
| `cena_video` | ![](cena_video-desenho.png) |

**Medida a mais, não pedida pela spec:** quanto do comprimento das linhas previstas cai sobre uma troca de cor da imagem. [verificado]

| Cena | Linhas | Antes | Depois |
|---|---|---:|---:|
| `cap12` | juntas do chão | 38,5% | 95,4% |
| `cap12` | arestas do cubo verde | 53,4% | 97,6% |
| `cap13` | juntas do chão | 27,9% | 96,1% |
| `cap13` | faixas da parede | 16,1% | 100% |
| `cena_video` | juntas do chão | 35,1% | 90,3% |
| `cena_video` | juntas da parede | 40,1% | 99,1% |

- **Esta medida tem folga:** compara a cor 3 pixels de cada lado da linha (1,5 na `cena_video`), então não prova precisão de 1 pixel. Quem prova é o contorno do `cap14`.
- **As juntas do chão do `cap12` não provam o zoom:** com a imagem da P1, só R1, dão 95,9%. As outras separam: arestas do cubo verde, 82,2%; faixas do `cap13`, 23,7%; parede da `cena_video`, 9,9%. Medido pelo revisor.
- As juntas do chão só contam até z = 5; mais longe, ficam juntas demais para medir. O que falta para 100% são trechos cobertos por objeto ou em sombra. [leitura]
- No `cap14` esta medida não serve, porque o desenho inclui as arestas de trás do cubo, que não aparecem. Vale o contorno.
- Na `cena_video`, as linhas passam por cima das bolinhas, e o desenho foi ampliado três vezes.

**Contorno do `cap14`, em pixels** [verificado]

| | Esquerda | Topo | Direita | Base |
|---|---:|---:|---:|---:|
| Cubo, previsto | 373,2 | 266,4 | 617,9 | 506,5 |
| Cubo, depois | 373 | 266 | 618 | 506 |
| Cubo, antes | 370 | 265 | 620 | 521 |
| Esfera, prevista | 217,2 | 286,7 | coberta | 461,6 |
| Esfera, depois | 217 | 287 | coberta | 462 |
| Esfera, antes | 203 | 286 | coberta | 470 |

A maior diferença entre previsto e medido é 0,5 pixel; o critério é menos de 1.

## 5. Librarian, medido no código final
Só neste projeto; o outro clone não foi tocado. Cada imagem e cada contagem foi feita duas vezes, com o mesmo resultado. O "antes" vem da spec e não foi medido de novo. [verificado] no "depois".

| Imagem | Antes, sha256 do arquivo | Depois, sha256 do arquivo | Previsto? |
|---|---|---|---|
| `librarian_measure`, 2048x1080 | `ae8e47b18748f22b2ce6f92d21c51368b593b3bffe424735f141397b93919a23` | `8bd321ff7ea97b60bb958ee437bbee9895731d1c9eb8f13ae0e7625967a138c1` | sim |
| `librarian_measure_mesh`, 64x64 | `b986c80c81b805345b2a472a0728d48ce034532eab0efcf99d36be1072fbdafb` | `640dc34ef3e54ba74e2daa499e4f82c1d3519c4455415957c5d43bccc29b63ca` | sim |

| Contagem, malha 64x64 | Antes | Depois | Queda | Prevista? |
|---|---:|---:|---:|---|
| `src/triangle.rs:39` e `src/object.rs:30` | 212761 | 186522 | 12,3% | sim |
| `src/matrix.rs:194` | 597067 | 527966 | 11,6% | sim |
| `src/bounds.rs:60` e `src/groups.rs:87` | 363580 | 321274 | 11,6% | sim |
| `src/world.rs:46` e `:93` | 5924 | 5694 | 3,9% | sim |
| `src/world.rs:110` | 6098 | 5853 | 4,0% | sim |

**A queda é efeito da câmera, não ganho de velocidade.** Esta tabela não solta a trava do passo 3: o tempo não foi medido, e a medida tem de ser feita no commit que fechar o passo 2 (D-23).

## 6. Defeitos que continuam nas imagens novas
Medido de novo, porque os números da P4 do passo 1 eram com a câmera antiga. Cada cópia descartável tem um defeito desligado; o número é a parte dos pixels que mudaria. A cópia sem alteração saiu idêntica nas 9. [verificado]

| Cena | R2, vidro em malha | R3, sombra do vidro | Tampa do cone | Outro |
|---|---:|---:|---:|---|
| `cap7`, `cap9`, `cap10` | | | | |
| `cap11` | | 16,90% | | |
| `cap12` | | 23,51% | | base do cubo de vidro: 3,49% |
| `cap13` | | 1,43% | ver nota | borda de cone e cilindro abertos: 1 pixel |
| `cap14` | | | 0,40% | |
| `cap15` | 10,51% | 16,71% | | |
| `cena_video` | 6,72% | 9,33% | | |

- **Onde está no código:** R2, `src/intersection.rs:88-93`; R3, `src/world.rs:101-105`; tampa, `src/cone.rs:30`; borda, `src/cone.rs:108`, `:110`, `src/cylinder.rs:104`, `:106`; granulado, `caps/cap12.rs:56`.
- **As sondas não são a correção.** Usam o ajuste mais simples, com o vidro sem sombra nenhuma. Os passos 4 e 5 podem dar outros números.
- **Base do cubo de vidro do `cap12`:** é maior do que a 3a disse. A sonda ergue o cubo 0,0005 e muda 77.257 pixels, 3,49% da imagem; 75.730 deles na região da base. Além do granulado nas duas pontas (perto de x 160 a 390 e de x 780 a 963), somem faixas escuras no resto da base. O arredondamento decide se aparece a base ou o chão. [leitura] A sonda não diz qual tom é o certo.
- **O que a pessoa viu antes de aprovar:** a página dizia "área pequena" e dois trechos. Eu já tinha o número e não o relatei. A página foi corrigida depois da aprovação; as imagens são as mesmas.
- **Raio paralelo à lateral do cone** (`src/cone.rs:73`): 0 pixel nas 9, medido pelo revisor com a câmera nova.
- **Borda no `cap13`:** eram 6 pixels com a câmera antiga; agora é 1, em x 1561, y 987.
- **Nota do `cap13`:** a sonda da tampa muda 1 pixel, mas os cones dele são abertos. É efeito da sonda.

## 7. A página das 9 imagens
`out/p3a/index.html`, fora do Git. É um arquivo só, com as imagens dentro: antes, depois e mapa, o que olhar, os desenhos e o que continua errado. O programa que a monta confere o hash de cada antes com o `refs.json` e de cada depois com a previsão. Aberta num navegador, mostrou as 9 cenas, antes e depois da correção do `cap12`. [verificado]

## 8. Limites
- **Só Windows.** O Linux só aparece no CI, depois do push.
- **Os desenhos provam posição e tamanho,** não cor, luz nem sombra.
- **`cap7`, `cap9`, `cap10`, `cap11` e `cap15` não têm desenho próprio.** Usam a mesma câmera do `cap12`.
- A lista da seção 6 só tem defeitos já conhecidos.

## 9. A gravação (3b)
"Pode gravar" da pessoa em 2026-12-31, aprovador ViniciusSJV. Na ordem: [verificado]

| Etapa | Previsto | Obtido |
|---|---|---|
| `--accept` das 9, passo 2, com a previsão da 3a | 9 referências | 9; `cap4`, `cap5` e `cap6` não foram regravadas |
| `refs.json` | 9 registros com passo 2 e 3 com passo 1 | igual |
| Cada PNG contra a imagem mostrada na 3a | os mesmos bytes | iguais nas 12 |
| Portão sem previsão, em medida nova | saída 0, 12 `identica` | igual |
| Linha de base | 12 `identica` | igual, sha256 `121b577c2275...`; usou a medida de instantes antes |
| Portão de novo, em outra medida nova | saída 0, 12 `identica` | igual: `APROVADO` |
| `cargo test --locked` | 221 passam | 221 passam, 0 falham |
| `node --test tools/ruler/measure.test.js` | 22 passam | 22 passam, 0 falham |

- Na linha de base só mudaram a data e os hashes das fontes e da régua. As 12 categorias já eram `identica`, agora contra as referências novas.
- **Ensaio do commit, num clone descartável:** 21 arquivos, todos em `tools/ruler/refs/`, `tools/ruler-baseline.json`, `CLAUDE.md` e `docs/`. `history.js`: 165 commits, 0 misturados, saída 0.

## 10. Critério de pronto

| Critério da spec | Situação |
|---|---|
| 221 e 22 testes | cumprido (seção 9) |
| 12 hashes iguais à coluna "Depois da P2" | cumprido (seção 3) |
| `cap4`, `cap5` e `cap6` com 0 pixel diferente em todas as paradas | cumprido: [P1](stop-1.md), [P2](stop-2.md) e seções 3 e 9 |
| `cap14` com menos de 1 pixel entre previsto e medido; as outras três, no olho | cumprido (seção 4); a pessoa olhou e aprovou em 2026-12-31 |
| Portão com saída 0 e 12 `identica` | cumprido (seção 9) |
| Congelados, `caps/`, README e imagens da raiz sem mudança desde `7c84b7f` | cumprido: `git diff --stat` vazio |
| `history.js` com 0 misturados | cumprido no ensaio (seção 9) |
| Hashes e contagens do Librarian, antes e depois | cumprido (seção 5) |
| Trava do passo 3 no estado e no plano | cumprido: já estava nos dois |
| CI verde em Linux e Windows | cumprido (seção 15) |

## 11. Revisão separada
Feita por outro agente, que não participou e trabalhou em cópias. **Nenhum achado grave; um médio.** Código e referências não mudaram depois dela, só documentos e a página.

| Achado | Gravidade | O que fiz |
|---|---|---|
| O defeito da base do cubo de vidro do `cap12` estava subdescrito: faltava o número, e não é só granulado | média | comparei de novo a imagem da sonda que já tinha e corrigi a seção 6, o estado e a página |
| As faixas de x do granulado estavam curtas | baixa | corrigi |
| A medida das linhas tem folga não declarada | baixa | declarada na seção 4 |
| As juntas do chão do `cap12` não separam a câmera certa da que só tem o R1 | baixa | escrito na seção 4 |
| Faltava o raio paralelo do cone com a câmera nova | texto | entrou na seção 6 |
| O estado dizia que o efeito no Librarian foi medido em cópias | texto | corrigi |

**O que ele montou e bateu:**
- os 12 PNG contra as imagens mostradas e as embutidas na página, byte a byte;
- os 12 hashes e o `refs.json`, com 9 registros do passo 2 e 3 do passo 1;
- o commit num clone: 21 arquivos, `history.js` com saída 0; com uma linha a mais em `src/lib.rs`, saída 1;
- um PNG antigo com o `refs.json` novo: o medidor para, saída 2;
- portão e testes no clone: saída 0, 221 e 22;
- as sondas da seção 6, recompiladas: os mesmos números;
- o contorno do `cap14` com a imagem da P1: não encaixa, como deve.

**Alarmes falsos, descartados por ele:**
- os hashes dos `.obj` diferem entre o repositório e o clone: é só o fim de linha;
- `cap4`, `cap5` e `cap6` pareciam diferentes das imagens da raiz: também fim de linha;
- a base do bule da `cena_video` e o `cap13` podiam ter o mesmo granulado: não têm;
- o `history.js` dá 164 no repositório, e o `CLAUDE.md` diz 165: o texto avisa que conta o commit ensaiado.

**Não conferiu:** Linux e CI; o "antes" do Librarian, nem rodou os programas dele de novo; a página aberta num navegador; a frase de que a cabeça do `cap15` sobe uns 5 pixels; as cópias que a pessoa pediu fora do repositório; o "pode gravar" em si, que os arquivos não provam.

**Segunda leitura, só das correções:** o achado médio está resolvido; nenhum achado grave, médio ou baixo. Quatro ajustes de texto, feitos: a origem do número da sonda, a região da base, o que ele não conferiu e a página reaberta. As imagens embutidas na página continuam iguais, byte a byte, às aprovadas.

**Alarmes falsos da segunda leitura:** "a base inteira" parecia exagero, e a imagem da sonda mostra quase toda ela mudando; "somem faixas escuras" podia sugerir que a sonda é o certo, e o relatório avisa que não.

## 12. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `tools/ruler/refs/refs.json` | 9 registros com passo 2 e 2026-12-31; `cap4`, `cap5` e `cap6` com passo 1 e 2026-12-30 | só entrou o que você aprovou |
| `tools/ruler-baseline.json` | 12 `identica`, `erros_conhecidos` vazio | nenhum erro grave foi aceito |
| `git status` | só `tools/ruler/refs/`, `tools/ruler-baseline.json`, `CLAUDE.md` e `docs/` | nenhum código no commit |
| `docs/plan/status.md`, "Medidas que valem hoje" | as seis cenas com defeito e a sua ressalva | a aprovação está escrita como você deu |

O `plan.md` não precisou mudar: a trava do passo 3 e as condições da D-26 já estavam lá.

## 13. Tempo
3a: cerca de 7 minutos. 3b: cerca de 12 minutos, das 00:27 às 00:39, com as duas leituras do revisor no meio; a primeira levou pouco mais de 7.

## 14. Commit proposto
Arquivos: `tools/ruler/refs/`, `tools/ruler-baseline.json`, `CLAUDE.md` e `docs/`. Nada mais.
```
Passo 2, P3: 9 referencias e linha de base com a camera corrigida

cap4, cap5 e cap6 nao mudam. As imagens mostram o que o codigo desenha:
vidro (R2, R3) e tampa do cone continuam com defeito conhecido.
A base do cubo de vidro do cap12 tem a cor decidida por arredondamento.
```
Validado pela pessoa, que autorizou também o push do ramo `enki`, sem forçar.

## 15. Commit, push e CI
- Commit `e2309d3`, com push do ramo `enki`.
- [CI verde](https://github.com/ViniciusSJV/renderer/actions/runs/52895935407) nos 6 jobs, em Linux e Windows, em 2026-12-31. A `regua` deu as 12 cenas `identica` nos dois sistemas.
- `node tools/ruler/history.js` no projeto, depois do commit: 165 commits, 0 misturados.
