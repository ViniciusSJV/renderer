# Passo 3, Parada 9: P7 e P8, inversa sem conta repetida e compilação

**Data:** 2027-01-02. **Estado:** validada em 2027-01-02, com a opção (a) da seção 10 (D-51). Aceitos também o portão mais lento (D-52) e o sinal do NaN (D-53).
**Escopo:** só a P7 e a P8 da [spec](../../plan/spec-03-speed.md), numa rodada (D-41). A P9 não começou.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Resumo
**O que preocupa**
- **O limite perto de zero da inversa não tem teste.** Três erros nele passam pelos 261 testes e pelo portão; só a comparação pega, e ela não roda no CI. Com a P7, o limite fica escrito em dois lugares. O código está certo. É a decisão 1.
- **A P8 no Linux só se vê depois do push.** É o maior risco dela. `cargo test` não a testa; no CI, só os jobs `regua` e `sistemas`.
- **A P8 deixa o portão mais lento:** de 15,5 para 24,4 s aqui, e uns 20 a 40 s a mais em cada job `regua` do CI [previsão].
- **Na `cena_video`, a P7 rendeu menos que o previsto:** -4,4%, e não -6%. É maior que a variação do controle, e essa cena não tem piso.
- **O sinal de um NaN pode mudar na inversa,** com a entrada já estragada. O NaN fica no mesmo lugar, e nada em `src/` olha o sinal.

**O que está bom:** nas duas, 261 testes, 12 `identica` e contagem igual à tabela. Em 90,7 milhões de matrizes, 0 número diferente e as mesmas quebras. Na `librarian_measure`, a P7 dá -23,4% (piso -20%). A P8 dá -13,9% e -14,3% (piso -11%).

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Ramo e commit | `enki`, `a6856c0` | iguais, também no remoto |
| Árvore | limpa | limpa |
| CI de `a6856c0` | verde em Linux e Windows | verde nos 6 jobs, run 53238884856, por `ci-green.js` |
| Ferramentas | Rust 1.98.1 | Rust 1.98.1, Node 24.19.0 |

Tudo [verificado].

## 3. O que mudou

| Mudança | Arquivo | O que mudou |
|---|---|---|
| P7 | `src/matrix.rs:200-228` | `inverse`: os 16 cofatores são calculados uma vez só; o determinante sai deles |
| P8 | `Cargo.toml:71-73` | `[profile.release]`, `lto = "fat"`, `codegen-units = 1` |

- **O corpo da P7 é o de `p7.diff`:** sem as linhas de comentário, as duas mudanças são iguais, conferidas por comando. [verificado]
- **O comentário é meu,** em `src/matrix.rs:202-203`. A primeira versão dizia que outra ordem da soma muda a imagem. Os erros plantados mostraram que não muda nas 12 cenas, e corrigi. Depois do revisor, troquei "cada uma feita uma vez só" por "cada cofator": os determinantes 2x2 ainda se repetem, 48 contas para 36 distintas, como na spec.
- **Uma repetição que fica:** o limite perto de zero agora está escrito em dois lugares, em `is_invertible` e em `inverse`. É assim na spec.

## 4. Previsão e resultado
Previsões escritas às 00:02, antes de mudar o código: [forecast-p7.json](forecast-p7.json), sha256 `d38ef9373158...`, e [forecast-p8.json](forecast-p8.json), sha256 `26e7ae378647...`.

| | P7 | P8, sobre a P7 |
|---|---|---|
| `cargo test --locked` | 261 passam, 0 falham, sem avisos | 261 passam, 0 falham |
| `cargo test --release --locked` | 261 passam, só pelo revisor | 261 passam, 0 falham, em cópia |
| Testes da régua | 22 passam | `tools/` não mudou |
| Portão, sem previsão | saída 0, APROVADO, 12 `identica`, medida nova | saída 0, APROVADO, 12 `identica`, medida nova |
| Fontes, sha256 | `dcbe2597225c...` (em cópia) | `796119f96d81...` |

**`cargo test` não testa a P8:** ele usa o perfil de teste, que a P8 não toca, e a compilação com LTO não entra nele. Por isso rodei também com `--release`. O CI só vê a P8 pelos jobs `regua` e `sistemas`.

**Contagem da malha 64x64** [verificado]. As duas imagens têm o sha256 de sempre, `640dc34ef3e5...`.

| | Tabela da spec | P7 | P8 |
|---|---:|---:|---:|
| Inversas | 25276 | 25276 | 25276 |
| Grupos: `collect` 190190 + `any` 46503 | 236693 | 236693 | 236693 |
| Caixas | 236693 | 236693 | 236693 |
| Objetos em grupo | 127230 | 127230 | 127230 |
| Triângulos | 127230 | 127230 | 127230 |
| `is_shadowed` | 5187 | 5187 | 5187 |
| `shade_hit` | 5694 | 5694 | 5694 |
| `color_at` | 5853 | 5853 | 5853 |

## 5. P7: a inversa nova contra a antiga
Programa: [p7-compare.rs](p7-compare.rs). Liga a P6 e a P7 no mesmo executável. Duas sementes fixas, 20270102 e 777, com 5,04 milhões de matrizes por classe em cada: 90,7 milhões. [verificado]

| Classe | Matrizes | Diferentes | Quebram nas duas, mesma mensagem | Com NaN na resposta |
|---|---:|---:|---:|---:|
| comuns | 10080000 | **0** | 2 | 0 |
| transforms de cena, até escala 0,01 | 10080000 | **0** | 2771684 | 0 |
| determinante em cima do limite, mirado a até 4 bits dele | 10080000 | **0** | 4647497 | 0 |
| linhas quase dependentes | 10080000 | **0** | 7468576 | 0 |
| escalas extremas, de 2^-1074 a 2^1023 | 10080000 | **0** | 2410581 | 1405996 |
| com -0 e 0 | 10080000 | **0** | 2768145 | 0 |
| com NaN | 10080000 | **0** | 2345 | 10005004 |
| com infinito | 10080000 | **0** | 2200 | 10005604 |
| NaN e infinito na mesma matriz (achado do revisor) | 10080000 | **0** | 132 | 10075355 |

- **NaN conta como igual a NaN no mesmo lugar, e o sinal dele pode mudar.** Com NaN e infinito na mesma matriz, 3532815 das 10,08 milhões trocam bits de dentro do NaN. Nas outras oito classes, nenhuma; fora delas, o revisor viu o mesmo sem infinito na entrada, com números de 1e200 ou com dois NaN diferentes. O Rust não garante esses bits, a previsão já aceitava, e nada em `src/` olha para eles [leitura].
- Com NaN ou infinito no determinante, a inversa não quebra: devolve NaN ou zero, como antes.
- **Com a compilação da P8,** a semente 20270102 dá 0 diferença e o mesmo hash de todas as respostas, com o NaN igualado: `b8d960eb9734255b` nas oito primeiras classes e `711da5e90cc798b6` na última.

## 6. P7: erros plantados
Cada um numa cópia, com a sua pasta `target`. Antes, a cópia sem erro passou nos 261 testes e deu 0 na comparação; e uma cópia sem erro deu 12 `identica` no portão. O roteiro exigiu a linha `Compiling renderer` em toda compilação. A comparação usou 3,84 milhões de matrizes. [verificado]

| Erro | Testes que falham | Comparação: diferentes | Portão |
|---|---:|---:|---|
| multiplicar por `1/determinant` | 2 (casos 4 e 18) | 1517634 | **reprova:** `cap12` 8635 pixels, `cap13` 1 |
| soma do determinante da direita para a esquerda | 2 (os mesmos) | 525518 | 12 `identica` |
| soma do determinante começando pelo último | 2 (os mesmos) | 284434 | 12 `identica` |
| soma do cofator em outra ordem | 2 (os mesmos) | 1240413 | 12 `identica` |
| sinal do meio distribuído: só muda o sinal do zero | 2 (os mesmos) | 342298 | 12 `identica` |
| **limite: só o zero exato quebra** | **0** | 777155 | 12 `identica` |
| **limite: `<=` no lugar de `<`** | **0** | 41205 | 12 `identica` |
| **limite dez vezes maior** | **0** | 391210 | 12 `identica` |
| limite sem valor absoluto | 4 | 787246 | 12 `identica` |
| limite que pega o NaN | 3 | 961234 | 12 `identica` |
| mensagem trocada | 1 | 955777 | 12 `identica` |

**Três erros do limite só a comparação pega, e ela não roda no CI.** A previsão acertou isso.

## 7. P8: threads e compilação
**Threads:** os 12 hashes de `refs.json`, com `RAYON_NUM_THREADS` em 1, 2 e 24: 36 de 36 iguais. A `cena_video` foi de 917 ms com 1 thread para 53 ms com 24: a troca valeu. [verificado]

**Compilação,** do zero, com as dependências, em cópia [verificado]

| | Sem a P8 | Com a P8 |
|---|---:|---:|
| Tudo, 24 threads, 2 vezes | 4,2 e 4,1 s | 8,9 e 8,8 s |
| Só o pacote `renderer`, 24 threads | 1,4 s | 6,1 s |
| **Portão inteiro, 24 threads** | **15,5 s** | **24,4 s** |
| Tudo, preso a 4 threads, 1 vez | 7,8 s | 19,3 s |
| **Portão inteiro, preso a 4 threads, 1 vez** | **24,8 s** | **47,3 s** |

- **No repositório,** com as dependências já compiladas antes, o portão final da P8 levou 26,6 s.
- **O portão compila duas vezes:** uma pelo `enki.json`, outra dentro do `measure.js`, que limpa o pacote antes. Paga a P8 duas vezes.
- **No CI,** os jobs `regua` de `a6856c0` levaram 58 s no Linux e 75 s no Windows. A máquina de lá tem poucas threads: a conta de 4 threads sugere uns 20 a 40 s a mais em cada um [previsão]. Os jobs de teste do CI não mudam.
- **No Librarian,** `librarian.json:11` roda `cargo test --release`, que usa este perfil: compilar do zero foi de 5,2 para 18,8 s, medido só pelo revisor. O limite lá é de 1800 s.
- A `cena_video` da régua é pequena; o ganho de tempo de render não paga a compilação dentro do portão.

## 8. Revisão separada
Outro agente, em cópias, uma mudança por vez. Não achou entrada com número, imagem ou quebra diferente.

| | O que achou | O que fiz |
|---|---|---|
| P7 | O sinal do NaN muda com NaN e infinito na mesma matriz. Meu comparador não tinha essa classe, e o relatório dizia "iguais em todas" | classe nova na comparação; texto corrigido |
| P7 | O limite perto de zero não tem teste, e agora está em dois lugares, `src/matrix.rs:197` e `:218`. Ele ensaiou um teste que pega os três erros | nada: teste está fora do escopo; decisão 1 |
| P7 | O comentário dizia que nenhuma conta se repete | corrigido |
| P8 | Faltava o custo no `cargo test --release` do Librarian | incluído, seção 7 |
| P8 | Os tempos do portão eram de cópia, sem dizer; no repositório, deram 34,0 s | incluído. Os 34,0 s foram com outras compilações ao lado e com as dependências do zero; sozinho, 26,6 s |
| Relatório | "até 0,02" e "até 4 bits" imprecisos | corrigidos |

**Procurou e não procede**
- **P7:** gerador e sementes dele, e uma terceira conta escrita por ele: 67 milhões de matrizes, em release, com LTO e em debug, 0 diferença; quebra e mensagem nos mesmos casos; contador igual com 1 e 24 threads; a P7 sozinha passa nos 261, em debug e em release; malhas e tamanhos fora da régua, 0 pixel diferente.
- **P8:** 72 de 72 hashes, P7 e P8 com 1, 2 e 24 threads; contagens iguais; mensagens de quebra com o mesmo texto e lugar.

**Não conferiu:** a P8 no Linux, o ganho de tempo, o portão completo, os 22 testes da régua e os tempos presos a 4 threads, que só comparou com os logs.

**Releu as correções:** o corpo da P7 e as oito classes antigas não mudaram, e a classe nova deu a ele os mesmos números. Pediu mais quatro acertos de texto, feitos como ele escreveu: três neste relatório e um comentário em `p7-compare.rs`. Depois disso, ele não releu.

## 9. Tempo de render
Ryzen 9 9900X, 24 threads, Windows 11, Rust 1.98.1. Um bloco só, das 00:26:55 às 00:27:51, com a gravação pausada e o revisor encerrado. Rodízio `ABDC BCAD CDBA DACB`, duas vezes, conferido pelo roteiro antes de medir; uma medida jogada fora por cena. `render_ms`, em ms; entre parênteses, a posição. A P6 e o controle são o mesmo executável. [verificado]

| Cena | Versão | Rodadas 1 a 8 (posição) | Mediana | Total: mediana |
|---|---|---|---:|---:|
| `cena_video` 1920x1080 | P6 | 805(1) 809(3) 803(4) 803(2) 813(1) 808(3) 807(4) 803(2) | 806 | 1011 |
| | P6, controle | 808(2) 803(1) 803(3) 805(4) 803(2) 806(1) 805(3) 804(4) | 804 | 1011 |
| | **P7** | 774(4) 774(2) 771(1) 770(3) 767(4) 772(2) 767(1) 767(3) | **771** | 978 |
| | **P8** | 663(3) 671(4) 664(2) 663(1) 659(3) 654(4) 661(2) 661(1) | **662** | 851 |
| `librarian_measure` 3840x2160 | P6 | 715(1) 779(3) 709(4) 710(2) 709(1) 711(3) 709(4) 709(2) | 710 | 823 |
| | P6, controle | 708(2) 705(1) 713(3) 708(4) 711(2) 716(1) 710(3) 707(4) | 709 | 821 |
| | **P7** | 551(4) 553(2) 541(1) 541(3) 554(4) 546(2) 545(1) 542(3) | **545** | 658 |
| | **P8** | 469(3) 472(4) 466(2) 467(1) 466(3) 475(4) 465(2) 466(1) | **467** | 580 |

| Comparação, rodada a rodada | `cena_video`: mediana (extremos) | `librarian_measure`: mediana (extremos) | Piso |
|---|---:|---:|---|
| controle contra P6 | -0,1% (-1,2 a +0,3) | -0,1% (-9,5 a +0,7) | |
| **P7 contra P6** | **-4,4%** (-5,7 a -3,9) | **-23,4%** (-28,9 a -21,9) | `librarian_measure` -20%: passa |
| **P8 contra P7** | **-13,9%** (-15,2 a -13,2) | **-14,3%** (-15,8 a -13,0) | -11% nas duas: passa |
| as duas contra a P6 | -17,7% (-19,0 a -17,0) | -34,3% (-39,3 a -33,2) | |

- **O ganho da P7 na `cena_video` é maior que a variação do controle:** o menor ganho foi 3,9%, e o controle variou no máximo 1,2%. Contra o controle, a conta dá -4,3%.
- **A P6 teve uma rodada fora do comum** na `librarian_measure`, 779 ms na segunda. Ela explica o -9,5% do controle e o -28,9% da P7. Contra o controle, a P7 dá -23,3% (-24,1 a -21,5): a conclusão é a mesma.
- **O controle não pende mais para um lado,** como pendia até a P6.
- Os PNG são iguais em todas as rodadas, em cada cena.

## 10. Decisão (respondida: (a); D-51)

### Decisão 1. O teste do limite perto de zero
- **O que é:** a inversa quebra quando o determinante fica a menos de 0,00001 de zero. Se alguém trocar esse limite, nenhum teste nem o portão avisa.
- **Analogia:** o fusível está certo, mas ninguém confere se alguém pôs um de outra amperagem.
- **Opções:** (a) um commit só de teste, antes da P9, como na D-46 e na D-49; a contagem passa de 261. O revisor ensaiou: passa no código de hoje e falha nos três erros. (b) Deixar como atenção do revisor.
- **Recomendo (a):** é pequeno e não muda `src/`. Não impede os dois commits de agora.

## 11. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `src/matrix.rs:224` | `cofactors[row][colunm] / determinant` | a divisão continua divisão |
| `src/matrix.rs:218` | `determinant.equivalent(0.0)` | o limite é o de antes |
| `Cargo.toml:71-73` | as três linhas da spec | nada mais mudou na compilação |
| `git status` | `Cargo.toml`, `src/matrix.rs` e `docs/` | nenhum outro arquivo mudou |

**Executado por mim:** consulta do CI, testes, contagem, comparação, 11 erros plantados, portão, threads, compilação e tempo de render. **Só pelo revisor:** o que as seções 4, 5, 7 e 8 dizem. **Só lido:** o que está marcado [leitura]. **Ninguém conferiu:** a P8 no Linux.

**Tropeços meus:** na primeira leva dos erros plantados, a comparação não compilou por um caminho errado; na medida da compilação, uma rodada reaproveitou o resultado e a trava de 4 threads não pegou. Refiz as três, e só os números refeitos estão aqui.

## 12. Para o fechamento
- `docs/plan/status.md`, "Para acompanhar", cita `src/matrix.rs:190` e `:195-197`: com a P7, são `:196-198` e `:218-220`. Acertado no commit da P8.
- O `CLAUDE.md` diz "cerca de 57 s" para o portão. Ele não está entre os arquivos destes commits: fica para a P9.

## 13. Tempo gasto
Das 00:01 às 00:28: cerca de 27 minutos. O revisor levou cerca de 9, e a medida de tempo, 1.

## 14. Commits propostos
Dois, nesta ordem. Cada um compila e passa sozinho: a P7 foi testada sem a P8.

1. `src/matrix.rs`, `docs/reports/step-03/forecast-p7.json` e `p7-compare.rs`:
```
Passo 3, P7: inversa com as mesmas contas, sem repetir
```
2. `Cargo.toml`, `docs/reports/step-03/forecast-p8.json`, este relatório, e o estado, a passagem e a decisão, depois do "validado":
```
Passo 3, P8: compilacao com LTO e uma unidade so (D-28)
```
Sem push.
