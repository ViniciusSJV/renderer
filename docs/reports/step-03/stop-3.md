# Passo 3, Parada 3: P3 e P4

**Data:** 2027-01-01. **Estado:** validada em 2027-01-01.
**Escopo:** só a P3 e a P4 da [spec](../../plan/spec-03-speed.md), numa rodada (D-41). A P5a não começou.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Resumo
**O que preocupa**
- **A P3 muda um resultado que a spec não lista.** Quando aparece NaN ou infinito no raio, alguns casos que quebravam agora terminam. O mais visível: luz no infinito e malha de triângulos; a P2 quebra, a P3 entrega a imagem com 1040 pixels inválidos e um aviso. A spec só admite uma exceção, a da sombra na P6. É a decisão 1.
- **Chega a acontecer com números finitos:** cubo num grupo ampliado 100 mil vezes, sem nenhuma luz. Achado do revisor; eu tinha escrito que só vinha de entrada inválida.
- **A P4 cala um `t` NaN no raio que deixou de ser lançado.** Está em "Limites que ficam", na spec; reproduzido com um cubo ampliado 131072 vezes.
- **Quatro erros passam pelos testes e pela régua:** subgrupo com transform ignorado, última linha da matriz, `<=` no lugar de `<`, e NaN contado como "atrás". O código de hoje não tem nenhum deles. É a decisão 2.
- **Só Windows.** O Linux aparece no CI, depois do push.

**O que está bom:** nas duas, 238 testes, 12 `identica` e contagem igual à tabela. `cena_video`: P3 -73,3% e P4 -15,8%, acima dos pisos. Com números válidos, 300 mil cores iguais, bit a bit.

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Ramo e commit | `enki`, `05090ac` | iguais, também no remoto |
| Árvore | limpa | limpa |
| CI de `05090ac` | verde em Linux e Windows | verde nos 6 jobs, run 53047127299, conferido com `ci-green.js` |
| Ferramentas | Rust 1.98.1 | Rust 1.98.1, Node 24.19.0 |

Tudo [verificado].

## 3. O que mudou

| Mudança | Arquivo | O que mudou |
|---|---|---|
| P3 | `src/matrix.rs:81-86` | `is_identity`: compara os 16 números com `==` |
| P3 | `src/ray.rs:22-26` | `to_local`: com a identidade, devolve o mesmo raio |
| P3 | `src/groups.rs:88`, `src/object.rs:31` | usam `to_local` |
| P3 | `src/object.rs:35-46` | a normal: com a identidade, sem matriz; senão, inverte uma vez, e não duas |
| P3 | `src/patterns.rs:13-20` | o ponto do padrão, do mesmo jeito |
| P4 | `src/world.rs:49-52` | as duas linhas da spec, letra por letra, e o comentário |

Diferença para o protótipo: os comentários com a origem e, em `patterns.rs`, nomes mais longos.

## 4. Previsão e resultado
Previsões escritas às 16:07, antes de mudar `src/`: [forecast-p3.json](forecast-p3.json), sha256 `a0c2d727950c...`, e [forecast-p4.json](forecast-p4.json), sha256 `8e670e9ca82a...`.

| | P3 | P4, sobre a P3 |
|---|---|---|
| `cargo test --locked` | 238 passam, 0 falham, sem avisos | 238 passam, 0 falham, sem avisos |
| Portão, sem previsão | saída 0, APROVADO, 12 `identica`, medida nova | saída 0, APROVADO, 12 `identica`, medida nova |
| Fontes, sha256 | `aa9d0081756b...` | `09ab274fe7b8...` |

**Contagem da malha 64x64** [verificado]. As três imagens têm o mesmo sha256, `640dc34ef3e5...`.

| | P2 | P3 | P4 | Tabela da spec |
|---|---:|---:|---:|---|
| Inversas | 527966 | 26870 | 25856 | igual |
| Grupos | 321274 | 321274 | 280884 | igual |
| Caixas | 321274 | 321274 | 280884 | igual |
| Objetos em grupo | 186522 | 186522 | 160085 | igual |
| Triângulos | 186522 | 186522 | 160085 | igual |
| `is_shadowed` | 5694 | 5694 | 5187 | igual |
| `shade_hit` | 5694 | 5694 | 5694 | igual |
| `color_at` | 5853 | 5853 | 5853 | igual |

## 5. Erros replantados
Um por vez, em cópias, com os 238 testes. Sem erro nenhum, a cópia dá 238. Os que nenhum teste pega rodaram também na régua. [verificado]

**P3**

| Erro | Falham | Quem pega |
|---|---:|---|
| Identidade "quase igual" | 1 | quase identidade: `left: 1.0 right: 0.999996` |
| Identidade só na diagonal e na translação | 1 | quase identidade: `5.0 is not equivalent to 3.0` |
| Normal sem normalizar na identidade | 1 | quase identidade: `1.3038...` |
| Normal sem transpor a inversa | 1 | teste antigo da esfera |
| Raio normalizado ao entrar | 2 | escala e um teste antigo da esfera |
| Transform do grupo ignorado | 5 | casos 1, 2, 6, 11 e 15 |
| Transform do filho ignorado no grupo | 1 | escala |
| Transform do padrão ignorado | 2 | testes antigos dos padrões |
| Transform do objeto ignorado no padrão | 1 | teste antigo dos padrões |
| Padrão antes do objeto | 1 | teste antigo dos padrões |
| Inversa diferente no último bit | 2 | casos 4 e 18 |
| **Transform do subgrupo ignorado** (atenção da P1) | **0** | **ninguém; a régua dá 12 `identica`** |
| **Última linha da matriz não conferida** | **0** | **ninguém; a régua dá 12 `identica`** |
| -0 recusado, comparando bits | 0 | ninguém; não muda resultado, só deixa de acelerar |
| Nunca é identidade | 0 | a contagem: 522272 inversas, e não 26870 |

**P4**

| Erro | Falham | Quem pega |
|---|---:|---|
| Limite 0,5 | 3 | luz rente e os 2 hashes de `camera.rs` |
| Limite 0,001 | 1 | luz rente |
| Sinal trocado | 12 | luz rente e 11 testes antigos |
| Normal sem virar, na superfície vista por dentro | 2 | testes antigos de `world.rs` |
| Para nas luzes depois de uma atrás | 1 | duas luzes |
| Sombra só da primeira luz | 1 | duas luzes |
| "Atrás" medido só com a primeira luz | 1 | duas luzes |
| **`<=` no lugar de `<`** | **0** | **ninguém; a régua dá 12 `identica`** |
| **NaN contado como "atrás"** | **0** | **ninguém; a régua dá 12 `identica`** |

**Onde a previsão errou:** "padrão antes do objeto" e "normal sem virar" são pegos por testes antigos; eu previa que ninguém pegasse.

## 6. -0 e NaN
Programa descartável, o mesmo na P2 e na P3: 7 formas, soltas, em grupo e em subgrupo, com 25 matrizes; compara os bits de cada `t`, normal e cor de padrão. [verificado]

| Caso | O que acontece |
|---|---|
| **-0 na matriz** | vale como 0: é identidade. Com raio comum, tudo igual bit a bit. Com raio alinhado aos eixos, cerca de 3% das respostas trocam +0 por -0, e nenhum número muda. Acontece também com a identidade sem nenhum -0 |
| **NaN na matriz,** em cada uma das 16 posições | nunca é identidade. 4,2 milhões de respostas, todas iguais às da P2 |
| Quase identidade: 1 bit a mais, 1e-300, 4e-6, última linha | não é identidade; com número válido, tudo igual |
| **NaN ou infinito no raio,** e não na matriz | **muda.** A conta com a matriz espalhava o NaN pelas quatro componentes (0 vezes infinito); agora ele fica só na dele |

**O último caso chega ao render?** Só quando aparece NaN ou infinito no raio. Com números finitos, só foi visto no cubo ampliado 1e5 vezes ou mais, sem luz (seção 7). Mundos sorteados, P2, P3 e P4 [verificado]:

| Mundos | Cores | P2 contra P3 | P3 contra P4 |
|---|---:|---|---|
| comuns | 100000 | 0 diferentes | 0 |
| luz quase rente ou exatamente rente | 100000 | 0 | 0 |
| olho dentro das formas | 100000 | 0 | 0 |
| luz em infinito ou NaN | 37500 | 427: quebrava, agora dá cor NaN | 0 |
| olho em infinito ou NaN | 37500 | 6327: quebrava, agora dá preto; 30: respondia, agora quebra | 0 |

Num render inteiro, com a luz no infinito e uma malha de triângulos: a P2 quebra; a P3 termina, com `AVISO cor invalida: 1040 pixels`. Com a luz NaN, quebra nas duas.

## 7. Revisão separada
Outro agente, em cópias, sem ter participado, cada mudança por vez. O que segue foi executado **por ele**; os casos marcados com (*) eu também reproduzi.

**P3: procede**

| | Achado | O que fazer |
|---|---|---|
| A | A mudança com NaN ou infinito no raio sai da única exceção que a spec admite | decisão 1 |
| B (*) | Com entrada finita também: cubo num grupo com `scaling(1e5)`, sem luz; a P2 quebra, a P3 dá preto. Com 1e3, iguais. Com uma luz, as duas quebram | decisão 1; seção 6 corrigida |
| C | Subgrupo ignorado e última linha da matriz passam pelos 238 testes. **Procurados no código novo: nenhum dos dois está lá** | decisão 2 |

**P4: procede**

| | Achado | O que fazer |
|---|---|---|
| D (*) | `t` NaN no caminho da luz deixa de quebrar, com números finitos: cubo com `scaling(131072)` e canto junto do raio. A P3 quebra, a P4 dá o ambiente, que é a cor certa | já previsto em "Limites que ficam" |
| E | Luz criada com `Tuple::vector`, atrás da superfície: a P3 quebra, a P4 dá o ambiente | uso errado da função; registrado |
| F (*) | `<=` no lugar de `<`: com a conta exatamente 0, a cor cai de 0,7364 para 0,1, e nenhum teste vê | decisão 2 |

**Tentou e não procede**
- P3: 504 mil raios em 42 mil mundos, com grupos de 3 níveis. Fora os de tamanho enorme, 0 diferenças, sem contar o sinal do zero. Nos enormes, 1501 quebram nas duas versões e só muda a mensagem. Também iguais: -0 na matriz, `w` estranho, luz a 1e308.
- P3: câmera e mundo não foram tocados; o mundo ainda multiplica pela inversa guardada, como a spec deixa.
- P4: 0 diferenças nos 504 mil raios: conta exatamente 0, luz no próprio ponto, luz dentro do objeto, vidro, 1 a 4 luzes, superfície vista por dentro.
- P4: medir com `comps.point`, e não `over_point`, não é pego por teste, mas ele não achou cor que mude.

**Erros que ele plantou:** 8. Passam pelos 238 testes os quatro da seção 1 e o do `comps.point`. Caem em testes antigos: padrão pulado junto com o objeto (1 teste), `w` da normal não zerado (13) e "atrás" decidido por `comps.inside` (2).

**Onde discordou do relatório:** o "só com entrada já inválida", a exceção fora da spec e o NaN que a P4 cala. Aceitei os três e corrigi.
**Não conferiu:** tempo, Linux, CI, o portão completo (rodou só a régua, com 12 `identica` em cada) e a contagem de 522272.
**Corrigido depois dele:** só este relatório. `src/` é o que ele leu e o que passou no portão.

## 8. Tempo de render
Ryzen 9 9900X, 24 threads, Windows 11, Rust 1.98.1. Gravação pausada, revisor encerrado, uma medida por vez, 5 rodadas em rodízio com a ordem invertida a cada rodada. `render_ms`, em ms. [verificado]

| Cena | Versão | As 5 rodadas | Mediana | Total: mediana | Diferença: mediana (menor a maior) |
|---|---|---|---:|---:|---:|
| `cena_video` 1920x1080 | P2 | 7676 7453 7562 7585 7528 | 7562 | 7774 | |
| | P2, controle | 7503 7551 7551 7541 7484 | 7541 | 7755 | -0,6% (-2,3 a +1,3) |
| | **P3** | 2043 2026 2018 2027 2011 | 2026 | 2242 | **-73,3%** contra a P2 (-73,4 a -72,8) |
| | **P4** | 1722 1706 1699 1692 1694 | 1699 | 1919 | **-15,8%** contra a P3 (-16,6 a -15,7) |
| `librarian_measure` 3840x2160 | P2 | 2187 2357 2161 2196 2124 | 2187 | 2315 | |
| | P2, controle | 2209 2277 2327 2308 2206 | 2277 | 2405 | +3,9% (-3,4 a +7,7) |
| | **P3** | 1852 1836 1807 1879 1770 | 1836 | 1962 | **-16,4%** contra a P2 (-22,1 a -14,5) |
| | **P4** | 1699 1781 1822 1698 1865 | 1781 | 1905 | **-3,0%** contra a P3 (-9,6 a +5,4) |

- **Pisos,** na `cena_video`: P3 -73,3%, contra -70%; P4 -15,8%, contra -13%. Passam.
- **Regra da D-29:** na `cena_video`, as duas são mais rápidas nas 5 rodadas. Nenhuma cena piora mais de 3%.
- **Na `librarian_measure`, os -3,0% da P4 não são ganho provado:** ficam dentro da variação do controle. A spec já previa.
- Previsto: -73% e -16%; -19% e -3%. Os PNG das quatro versões são iguais em todas as rodadas.

## 9. Decisões (respondidas: (a) nas duas)

### Decisão 1. NaN ou infinito no raio
- **O que é:** um número estragado que entrava na matriz identidade estragava as quatro contas, e o programa quebrava. Agora passa direto e estraga só a dele; às vezes o programa chega ao fim.
- **Analogia:** um fusível que queimava por acaso. Sem ele, a luz pisca errado em vez de apagar.
- **Opções:** (a) aceitar e escrever o limite na spec, sem mudar código. (b) Passar direto só quando o raio tem números válidos: volta a quebrar, mas é uma conta a mais por raio e por normal, e pede testes, revisor, portão e tempo de novo.
- **Recomendo (a):** nenhuma cena chega a isso, e cor inválida já dá aviso.

### Decisão 2. Os erros que ninguém pega
- **O que é:** o revisor deu três testes prontos: subgrupo com transform, última linha da matriz e conta exatamente 0. O NaN contado como "atrás" continuaria sem teste.
- **Opções:** (a) entram num commit próprio, antes da P5a, e a contagem da spec sobe de 238 para 241. (b) Ficam como atenção do revisor.
- **Recomendo (a):** a P5b e a P6 correm o risco do subgrupo de novo.

## 10. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `src/matrix.rs:84-86` | `*self == Self::identity()` | os 16 números têm de ser os dela |
| `src/ray.rs:25`, `src/object.rs:38-43`, `src/patterns.rs:16` | `inverse()` só depois de `is_identity()` | com a identidade, nada é invertido |
| `src/world.rs:51-52` | as duas linhas da spec | a conta é a de `src/materials.rs:56` e `:64` |
| `git status` | seis arquivos de `src/` e `docs/reports/step-03/` | nada fora da spec mudou |

**Executado por mim:** CI de `05090ac` (consulta), testes, portão, contagem, erros replantados, sondas, reprodução dos casos (*) e tempo.
**Executado só pelo revisor:** o resto da seção 7.
**Só lido:** as duas linhas da P4 contra a spec e `materials.rs`; o protótipo. **Ninguém conferiu:** o Linux.

## 11. Tempo gasto
Das 16:06 às 16:30, cerca de 24 minutos: 6 do revisor e 2 min 21 s de medida.

## 12. Para o fechamento
O `CLAUDE.md` diz que o portão leva cerca de 57 s; na P3 a medida levou 16,6 s. Não mexi.

## 13. Commits propostos
Cada um compila e passa sozinho: a P3 foi testada e passou no portão antes de a P4 existir. Nenhum arquivo de código se repete.

1. `src/matrix.rs`, `src/ray.rs`, `src/groups.rs`, `src/object.rs`, `src/patterns.rs`, `forecast-p3.json`
```
Passo 3, P3: nao inverte a matriz identidade
```
2. `src/world.rs`, `forecast-p4.json`, este relatório e, depois do "validado", `docs/plan/`
```
Passo 3, P4: sem raio de sombra quando a luz esta atras da superficie
```
Validados pela pessoa em 2027-01-01.

## 14. Depois do "validado": o preto do cubo sem luz
Conferido a pedido da pessoa, na P2 e na P4, com um raio e com um render de 40x30 [verificado]:

| Cubo num grupo, sem luz | P2, ampliado 1e3 | P2, 1e5 e 1e6 | P4, 1e3 | P4, 1e5 e 1e6 |
|---|---|---|---|---|
| comum e xadrez | preto | quebra | preto | **preto** |
| espelho e vidro | preto | quebra | preto | quebra |

**O preto é a cor certa:** sem luz, toda cor é zero, até o ambiente (`src/world.rs:47-55`). Nenhum programa avisa. A lista de quem avisa está na spec, em "Limites que ficam", lida no código. [leitura]

## 15. Os três testes da D-43
`tests/speed_guard.rs`; nenhuma linha de `src/` muda. Cada erro foi plantado sozinho, em cópia. [verificado]

| Teste | Erro plantado | Falham, de 241 | Mensagem |
|---|---|---:|---|
| `a_subgroup_keeps_its_own_transform_inside_the_group` | transform do subgrupo ignorado | 1, ele | `left: [] right: [4.0, 6.0]` |
| `the_last_row_also_decides_if_it_is_the_identity` | última linha não conferida | 1, ele | `4.13397... is not equivalent to 4.14304...`: é o `t` da esfera sem transform |
| `a_light_exactly_level_with_the_surface_still_shines` | `<=` no lugar de `<` | 1, ele | `0.1 is not equivalent to 0.7363...`: sobrou só o ambiente |
| nenhum | NaN contado como "atrás" | 0 | continua sem teste; atenção do revisor na P6 |

- **Testes:** 241 passam, 0 falham. **Portão,** sem previsão: saída 0, APROVADO, 12 `identica`, medida nova, fontes `09ab274fe7b8...`, as mesmas da P4.
- **Um tropeço meu:** na primeira rodada, a cópia sem erro falhou em 2 testes. O cargo tinha reaproveitado o programa de um erro plantado antes, porque a cópia dos arquivos manteve a data antiga. Com cópias limpas, 241 passam. Os números acima são os da rodada limpa.
- **Não houve revisor separado** para estes testes.
