# Passo 3, documentação, Parada 1: medir e propor

**Data:** 2026-12-31. **Estado:** decisões tomadas em 2026-12-31 ([D-27 a D-34](../../plan/decisions/step-03.md)). **A seção 13, escrita depois, substitui a ordem, os ganhos e a parte do NaN das seções 5, 8 e 9.**
**Escopo:** medição e esboço da spec. Nenhum código deste projeto mudou, sem commit nem push. Não começaram: a spec e o passo 3.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir, ou resultado de cópia descartável que o passo ainda vai confirmar.

## 1. O que está errado ou arriscado
1. **Os testes de hoje quase não protegem o que o passo 3 vai mexer.** De 10 erros plantados, 8 passam pelos 221 testes, e 2 passam também pela régua (seção 8). [verificado]
2. **O risco do `cap12` é real.** Trocar uma divisão por multiplicação muda 8635 pixels dele; trocar quem ganha no empate muda 64975 (seção 6). [verificado]
3. **A primeira mudança, sozinha, deixa a `cena_video` cerca de 2% mais lenta.** Ela corta quase metade da `librarian_measure` (seção 4). [verificado]
4. **Os `count!()` são congelados, e o caminho novo do render deixa de passar por dois deles.** Sem decidir isso, a contagem do Librarian cairia sem ser ganho (seção 9). [verificado]
5. **Nada disto foi testado no Linux.** Só o CI prova. [leitura]

**O que está bom:** o conjunto recomendado deixa o render de 9 a 12 vezes mais rápido, com as 12 cenas `identica`.

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Ramo e commit | `enki`, `e2309d3` | iguais |
| Árvore | `status.md` e `handoff.md` alterados | só eles |
| Testes, numa cópia | 221 passam | 221 passam |
| As 12 cenas, numa cópia | hashes de `refs.json` | os 12 iguais |

**Máquina:** AMD Ryzen 9 9900X, 12 núcleos, 24 threads, 32 GB, Windows 11, plano "Alto desempenho". Rust 1.98.1, Node 24.19.0. Tudo [verificado].

## 3. Pergunta 1: linha de base
Commit `e2309d3`, release, 24 threads, 5 vezes cada, com a gravação pausada. "Render" é o tempo que o programa informa; "total" soma a leitura das malhas e o PNG. [verificado]

| Cena | Render: mediana | Menor | Maior | Total: mediana |
|---|---:|---:|---:|---:|
| `librarian_measure` 3840x2160 | 4249 ms | 4166 | 4280 | 4362 ms |
| `cena_video` 1920x1080 | 7341 ms | 7298 | 7354 | 7550 ms |
| `cena_video` 3840x2160 | 29347 ms | 29226 | 29392 | 29653 ms |

**Contagens** (chamadas no render) [verificado]

| `count!()` | `librarian_measure` 4K | `cena_video` 1080 | `cena_video` 4K | malha 64x64 |
|---|---:|---:|---:|---:|
| Inversa, `src/matrix.rs:194` | 86.971.116 | 702.671.389 | 2.810.268.514 | 527.966 |
| Grupo, `src/groups.rs:87` | 0 | 434.684.260 | 1.738.630.353 | 321.274 |
| Caixa, `src/bounds.rs:60` | 0 | 434.684.260 | 1.738.630.353 | 321.274 |
| Objeto em grupo, `src/object.rs:30` | 0 | 245.024.887 | 979.791.907 | 186.522 |
| Triângulo, `src/triangle.rs:39` | 0 | 245.024.887 | 979.791.907 | 186.522 |
| `color_at`, `src/world.rs:110` | 22.550.880 | 5.157.932 | 20.632.025 | 5.853 |
| `shade_hit`, `src/world.rs:46` | 20.612.382 | 4.759.333 | 19.037.121 | 5.694 |
| `is_shadowed`, `src/world.rs:93` | 41.224.764 | 9.518.666 | 38.074.242 | 5.694 |

Nenhum número de antes da câmera foi usado.

## 4. Pergunta 2: onde o tempo é gasto
Amostras de onde o programa está, com 1 thread, para a espera não se misturar com a conta. [verificado]

| Parte | `cena_video` | `librarian_measure` |
|---|---:|---:|
| Inverter matriz | 82% | 44% |
| Pedir memória e copiar objetos | 4% | 26% |
| Testar raio contra forma e caixa | 13% | 16% |
| Resto, inclusive cor e luz | 1% | 11% |

A divisão em partes é minha, pelos nomes das funções; as somas têm arredondamento.

- **Quase toda inversa é inútil.** Na `cena_video`, 99% são da matriz identidade, cuja inversa é ela mesma. `src/object.rs:31`, `src/groups.rs:88` [verificado]
- **A trava da tela pesa quando os pixels são baratos.** Cada pixel trava a tela inteira, e os pixels saem de uma fila única. Sem isso, a `librarian_measure` cai quase pela metade. `src/camera.rs:99`, `:103` [verificado]
- **Cada acerto copia um objeto de 688 bytes** (tamanho medido no [mapa](../mapping/01-render-flow.md)), e na `cena_video` em 4K são montadas 3,9 bilhões de listas, a maioria vazia. `src/triangle.rs:66`, `src/intersection.rs:115` [verificado]
- **De 10% a 15% dos raios de sombra não servem para nada:** a luz está atrás da superfície, e a cor sai igual com ou sem sombra. `src/world.rs:49`, `src/materials.rs:65` [verificado]

## 5. Pergunta 3: as mudanças
Cada uma foi montada em cima da anterior e medida em rodízio com ela, 5 rodadas por bloco, em dois blocos. O ganho é a mediana da diferença rodada a rodada. Sinal de menos é mais rápido. Valores brutos em [times.json](times.json). [verificado]

| # | Mudança | `cena_video` 1080 | `librarian_measure` 4K | Linhas (+/-) | Risco para a imagem |
|---|---|---:|---:|---:|---|
| 1 | Cada thread pinta as próprias linhas, sem trava | **+1,7 a +2,2%** | -49% | 12 / 13 | nenhum: um pixel não depende do outro |
| 2 | Não inverter nem multiplicar pela identidade | -73 a -74% | -19% | 21 / 8 | muito baixo: só o sinal do zero pode mudar |
| 3 | Inversa com as mesmas contas, cada uma feita uma vez | -2% | -9 a -16% | 17 / 3 | **médio**: mexe onde o `cap12` é sensível |
| 4 | Não lançar raio de sombra com a luz atrás da superfície | -16 a -17% | -1 a -8% | 3 / 1 | baixo: usa a mesma conta de `lighting` |
| 5 | Uma lista só por raio, apontando para o objeto | -41% | -54 a -55% | 155 / 64 | **médio**: a ordem no empate tem de ser a mesma |
| 6 | Sombra para no primeiro acerto | -21% | -19 a -20% | 36 / 6 | baixo: a resposta é sim ou não |
| 7 | Compilação com LTO e uma unidade só (`Cargo.toml`) | -14% | -14% | 3 / 0 | baixo aqui; **não testado no Linux** |

**As sete juntas:**

| Cena | Antes | Depois | Vezes |
|---|---:|---:|---:|
| `librarian_measure` 3840x2160 | 4182 ms | 457 ms | 9 |
| `cena_video` 1920x1080 | 7350 ms | 652 ms | 11 |
| `cena_video` 3840x2160 | 29347 ms | 2507 ms | 12 |

As duas primeiras linhas são do mesmo bloco; na terceira, o antes é do bloco 1 e o depois, do bloco 2.

**O conjunto medido levava também a F,** que não tem efeito medível (tabela abaixo). As sete sem a F e sem a A, exatamente, ainda não foram montadas juntas. A régua oficial e os erros plantados também rodaram com a F.

**A mudança 3 parece pequena porque foi medida cedo.** Ela economiza um tempo quase fixo por inversa; com o resto já rápido, a mesma economia deve pesar mais. Por isso proponho fazê-la depois da 6. [previsão]

**Testei e não recomendo:**

| | Mudança | Resultado | Por que não |
|---|---|---|---|
| A | Parar no acerto mais perto, pulando caixas distantes | -2% na `cena_video` 4K, -9% na `librarian_measure` | é a de maior risco: depende de uma folga na borda da caixa e do empate; 40 linhas |
| B | Compilar para o processador desta máquina | -21% e -11%, imagens iguais aqui | o programa pode não abrir em outro processador, e o CI usa outro |
| C | Guardar os triângulos enxutos, à parte | -3% e -2% | 41 linhas e a conta do triângulo escrita em dois lugares |
| D | Folhas de até 4 triângulos, em vez de 8 | 0% | sem ganho |
| E | Visitar primeiro a caixa mais próxima | **6% mais lento** | piora |
| F | Dividir o trabalho linha a linha | 0% | sem ganho |
| G | Passar a matriz por referência | 0% | sem ganho |

B, C, D e E foram medidas em cima de "1 a 7 e A"; C também em cima de 1 a 7, que é o número da tabela; em cima da A, deu -7% e +2%.

**Não testei:** outra árvore de caixas (SAH), números de 32 bits, outro alocador de memória e o compactador do PNG. O PNG e a leitura das malhas somam 0,3 s em 4K, hoje 1% do total, e passariam a uns 10%.

## 6. Pergunta 4: as imagens
- **As sete mudanças, uma a uma e juntas, mantêm os 12 hashes.** A régua oficial, numa cópia com as sete, deu 12 `identica`. [verificado]
- **Conferência mais severa:** comparei também os bits de cada cor antes de virar 0 a 255, nas 12 cenas e em mais 3 (`librarian_measure` 2048x1080, malha 256x256 e `cena_video` 960x540). Todos iguais. [verificado]
- **A a G também** mantêm os 12 hashes.

**Quem mexe na ordem das contas**

| Mudança | O que mexe |
|---|---|
| 1, 4, 6 | nada: só decide quem calcula, ou se calcula |
| 2 | deixa de somar zeros e multiplicar por 1; o valor é o mesmo |
| 3 | mesma ordem e mesmas operações; tira só as repetidas |
| 5 | as contas não mudam; muda a **ordenação**, de instável para estável |
| 7 | o compilador reorganiza o código. O Rust não troca a ordem de contas com `f64` por conta própria; seno, tangente e potência são o ponto a vigiar entre sistemas [leitura] |

**Controles que tinham de falhar** [verificado]

| Erro de propósito | Pixels que mudam |
|---|---|
| Multiplicar por `1/det` em vez de dividir por `det` | `cap12`: 8635 (0,39%), máxima 32; `cap13`: 1 |
| No empate, ganha o último em vez do primeiro | `cap12`: 64975 (2,94%), máxima 41 |

- **O empate no `cap12`:** 955 mil listas têm dois acertos com o mesmo `t`: o chão e a base do cubo. Quem vem primeiro na lista decide a cor.
- **Por que a mudança 5 não troca o vencedor:** com até 20 acertos, a ordenação de hoje já deixa os empatados na ordem de chegada [leitura], e nenhuma lista das cenas medidas passa de 20 [verificado]. **Limite:** acima de 20, com empate, a imagem poderia mudar; a ordem nova passa a ser garantida.

## 7. Pergunta 5: o que é variação da máquina

| O mesmo programa contra ele mesmo | Mediana | Pior rodada |
|---|---:|---:|
| `cena_video`, antigo ou novo | 0% | 0,9% |
| `librarian_measure`, novo | 0,2% | 3,3% |
| `librarian_measure`, antigo | 1,5% | **9,9%** |

A variação do antigo cai de vez com a mudança 5; atribuo à disputa entre threads por trava e memória. [leitura]

**Regra proposta para chamar de ganho,** numa das cenas:
- pelo menos 5 rodadas em rodízio, no mesmo bloco, com o antigo repetido como controle;
- mediana de 3% ou mais, e mais rápido em **todas** as rodadas;
- na `librarian_measure`, enquanto o controle variar mais que 3%, a mediana tem de ser de 10% ou mais;
- nenhuma cena piora mais de 3%.

Por essa regra passam 1, 2, 4, 5, 6 e 7. A 3 fica no limite: passou no segundo bloco e não no primeiro. A passa só na `librarian_measure`.

## 8. Pergunta 6: o que os testes não protegem
Dez erros plantados, um por vez, numa cópia com as mudanças 1 a 6. [verificado]

| Erro plantado | 221 testes | Régua |
|---|---|---|
| Malha atrás da lâmpada faz sombra | **não pega** | **não pega** |
| Caixa da sombra cortada pela metade | **não pega** | **não pega** |
| Empate com ordem trocada | não pega | `cap12` |
| Inversa diferente no último bit | não pega | `cap12`, `cap13` |
| Transform do grupo ignorado | não pega | `cap15` |
| Grupos não fazem sombra | não pega | `cap15`, `cena_video` |
| Grupos do mundo ignorados | não pega | `cap15`, `cena_video` |
| Normal suave trocada | não pega | `cena_video` |
| Luz atrás da superfície com o limite errado | 3 falham | não precisei rodar |
| Inversa guardada usada fora de hora | 7 falham | não precisei rodar |

**Testes a escrever antes, passando no código de hoje:**
1. grupo no mundo, com transform: cor, e sombra com a malha antes da luz, depois da luz e atrás do ponto;
2. sombra de uma malha com vários níveis de caixa, comparada com testar cada triângulo;
3. dois objetos com o mesmo `t`: ganha o primeiro do mundo, dos dois jeitos;
4. inversa comparada **bit a bit** com `cofactor()` dividido por `determinant()`, em matrizes variadas;
5. triângulo suave: normal nos três vértices e num ponto do meio; `load_bvh_smooth` com transform.

**Dois defeitos que o estado liga ao passo 3:**
- **Transform mudado depois de `World::new`:** continua ignorado. `src/world.rs:30-33`
- **`t` NaN:** continua quebrando na cor, mas a sombra passaria a ignorá-lo, em vez de quebrar. É mudança de comportamento sem efeito nas 12 cenas. `src/intersection.rs:115` [leitura]

## 9. Pergunta 7: paradas, `count!()` e Librarian

| Parada | Commit | Muda imagem? |
|---|---|---|
| P1 | Documentos pendentes e os testes da seção 8, sem mexer no resto do código | não |
| P2 | Mudança 1, linhas sem trava | não |
| P3 | Mudança 2, identidade | não |
| P4 | Mudança 4, luz atrás da superfície | não |
| P5 | Mudança 5, lista única | não; a maior, com revisor separado |
| P6 | Mudança 6, sombra para no primeiro | não |
| P7 | Mudança 3, inversa sem repetição | não |
| P8 | Mudança 7, compilação | não |
| P9 | Fechamento: medida final, CI verde nos dois sistemas | não |

- **Em toda parada:** testes, portão sem previsão (qualquer `diferente` reprova) e o ganho em rodízio com a parada anterior.
- **Ensaiei a cadeia com a 3 no lugar original,** logo depois da 2. A ordem acima ainda não foi montada. [previsão]
- **A P2 piora um pouco a `cena_video`;** está dentro do limite de 3% da regra.

**Contagem depois das sete** [previsão, medida em cópia]

| | `librarian_measure` 4K | `cena_video` 4K | malha 64x64 |
|---|---:|---:|---:|
| Inversas | 86,97 mi → 24,14 mi | 2810 mi → 24,0 mi | 527.966 → 25.276 |
| Triângulos testados | 0 | 979,8 mi → 512,4 mi | 186.522 → 127.230 |
| Caixas testadas | 0 | 1738,6 mi → 1094,7 mi | 321.274 → 236.693 |
| `is_shadowed` | 41,2 mi → 35,2 mi | 38,1 mi → 34,1 mi | 5.694 → 5.187 |

- **Os `count!()`:** no protótipo, o de `Bounds::intersects` foi para a função que faz a conta, e as funções novas ganharam o seu. Os de `Groups::intersect` e `Intersectable::intersect` ficam no lugar, mas o render não passa mais por eles. As linhas mudam em seis arquivos.
- **As imagens do Librarian não mudam.** A da malha 64x64 saiu com o mesmo `640dc34e...` da spec do passo 2. [verificado]
- **Ele mede outro clone (D-23),** então nada muda lá até a pessoa o levar para um commit novo. Nesse dia, as linhas citadas em `at=arquivo:linha` serão outras.
- `ai/`, `librarian.json`, `src/bin/librarian_measure*.rs` e `src/count.rs` não precisam mudar.

## 10. Esboço da spec
- **Tamanho:** completo, porque toca o caminho de toda imagem.
- **Muda:** `camera.rs`, `canvas.rs`, `matrix.rs`, `ray.rs`, `object.rs`, `patterns.rs`, `world.rs`, `groups.rs`, `bounds.rs`, `intersection.rs`, as seis formas e `Cargo.toml`.
- **Não muda:** nenhuma referência, `caps/`, os congelados e os resultados das funções públicas de hoje.
- **O caminho antigo fica** (`intersect_world`, `Groups::intersect`): os testes do livro o usam, e ele serve de gabarito para o novo.
- **Pronto quando:** testes novos e antigos passam; 12 `identica` em cada parada; ganho pela regra da seção 7; CI verde em Linux e Windows.

## 11. Decisões que dependem da pessoa
Uma por vez, na conversa. As recomendações são do agente.

1. **Quais mudanças entram.** (a) As sete. (b) As sete e a A. (c) Só as pequenas, 1 a 4. **Recomendo (a).**
2. **A compilação (mudança 7).** (a) Entra, por último. (b) Fica de fora. **Recomendo (a):** 3 linhas; o custo é compilar mais devagar e o risco é o Linux, que o CI confere.
3. **A regra do que é ganho.** (a) A da seção 7. (b) Mais dura, 5% em toda cena. **Recomendo (a).** Com (b), a P2 não passaria.
4. **Os `count!()`.** (a) Autorizar mover um e pôr outros nas funções novas. (b) Não tocar: a contagem de caixas, grupos e triângulos perde o sentido. **Recomendo (a).**
5. **Os dois defeitos ligados ao passo 3.** (a) Continuam em "Para acompanhar", com o limite escrito. (b) Corrigir em paradas próprias. **Recomendo (a):** nenhuma cena os alcança, e são correção, não velocidade.

## 12. Limites e onde adivinhei
- **Só esta máquina e só Windows.** Os ganhos em outro processador serão outros.
- **Adivinhei:** a causa da piora de 2% na mudança 1; a causa da variação da `librarian_measure` antiga; que a mudança 3 rende mais no fim.
- **Errei uma suspeita:** achei que as threads ficavam paradas por má divisão do trabalho. O teste F não mostrou ganho. O amostrador tira mais amostras quando a máquina está livre, na hora do PNG, e exagera a espera; por isso a seção 4 usa 1 thread.
- **O protótipo é [previsão],** não prova: cada parada mede de novo.
- **O antes e o depois da `cena_video` em 4K** vêm de blocos diferentes; o antigo não foi repetido no segundo.
- **As contagens** vêm de um contador meu, sem relógio. Na malha 64x64 com as sete, a contagem do próprio Librarian deu os mesmos números.
- **Não houve revisor separado:** não há mudança de código para revisar.
- **Tempo:** cerca de 45 minutos, contando a escrita e as esperas; 18 foram de medida com a gravação pausada.

## 13. Depois das decisões
Duas medidas a mais, com a gravação pausada: blocos 3 e 4 do [times.json](times.json). Tudo em cópias, na ordem final, sem a F e sem a A. [verificado]

**Cada mudança contra a anterior.** Mediana da diferença; entre parênteses, a pior e a melhor das 5 rodadas.

| Parada | Mudança | `cena_video` 1080 | `librarian_measure` 4K | Bloco |
|---|---|---:|---:|---|
| P2 | 1, linhas | +1,5% (+1,9 a +0,8) | -48,4% (-42,4 a -50,0) | 3 |
| P3 | 2, identidade | -73,2% (-72,7 a -73,7) | -19,2% (-7,6 a -24,0) | 3 |
| P4 | 4, luz atrás | -15,7% (-14,5 a -17,9) | -2,7% (+3,1 a -7,6) | 3 |
| P5 | 5, lista única | -38,5% (-36,4 a -40,1) | -53,0% (-51,5 a -55,1) | 3 |
| P6 | 6, sombra, já com a D-34 | -20,6% (-11,9 a -21,0) | -13,2% (-12,5 a -14,0) | 4 |
| P7 | 3, inversa | -5,9% (-5,5 a -16,0) | -24,0% (-22,2 a -24,7) | 4 |
| P8 | 7, compilação | -14,4% (-13,5 a -14,8) | -13,9% (-12,9 a -15,4) | 4 |

**O total, com o antes e o depois no mesmo bloco (4)**

| Cena | `e2309d3` | Até a P7 | Até a P8 | Total com PNG e malhas |
|---|---:|---:|---:|---:|
| `cena_video` 1920x1080 | 7324 ms | 763 ms | 652 ms | 7531 → 843 ms |
| `cena_video` 3840x2160 | 29386 ms | 2942 ms | 2508 ms | 29695 → 2786 ms |
| `librarian_measure` 3840x2160 | 4201 ms | 540 ms | 467 ms | 4320 → 578 ms |

- **A inversa rendeu mais no fim,** como previ na seção 5: -24% na `librarian_measure`, contra -9 a -16% medida cedo.
- **A sombra rendeu menos na `librarian_measure`:** -13%, contra -19 a -20%. O protótipo da seção 5 calava o `t` NaN, na sombra e no plano; o final não cala.

**O `t` NaN**
- Manter o comportamento exatamente como hoje custou 0,4% na `cena_video` e 5,1% na `librarian_measure`.
- **Objeto com números válidos também gera NaN.** Foram 12 variações das seis formas, 19 escalas de 0,03 a 1e200 e cerca de 2,3 milhões de raios em cada variação. O cubo gera a partir da escala 90 mil (pela conta, cerca de 58 mil), num raio que sai exatamente de um canto; a esfera, só em 1e200. Até 50 mil, nenhuma forma gerou. `src/cube.rs:33`
- **A caça da sombra errada achou dois erros no protótipo,** os dois por pular uma caixa pela distância: um vértice NaN calado (5517 vezes) e a sombra perdida de um plano em grupo (1742 vezes). Com a conferência das malhas: 0 diferença em 24 milhões de raios.

**A proteção:** com os 7 testes da P1, os 10 erros da seção 8, plantados no código de hoje, são pegos por teste.
