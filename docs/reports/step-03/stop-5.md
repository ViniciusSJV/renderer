# Passo 3, Parada 5: P5b

**Data:** 2027-01-01. **Estado:** validada em 2027-01-01.
**Escopo:** só a P5b da [spec](../../plan/spec-03-speed.md). A P6 não começou.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Resumo
**O que preocupa**
- **Os testes da P5a ainda deixam passar código errado** (seção 7, A1 a A4). O principal: se o cilindro ou o cone perdesse as tampas só com o raio subindo, os 245 testes passariam. O código não tem esses erros. Pesa mais agora, porque o render chama `each_t` direto. **Não mudei nenhum teste:** entram antes da P6 (D-46).
- **R7, R8 e R9 continuam sem teste no repositório.** O código não os tem, e a comparação os pega, mas ela é uma ferramenta à parte: não roda no CI.
- **A folga na `librarian_measure` é pequena:** -49,3%, para um piso de -48%. Nenhuma das 8 rodadas ficou abaixo do piso; a pior deu -48,04%.
- **O tempo só foi medido no Windows.** Testes e imagens passaram também no Linux: o CI do `781ed01` ficou verde nos 6 jobs, nos dois sistemas ([run](https://github.com/ViniciusSJV/renderer/actions/runs/53200620153)), conferido depois do push, na sessão da D-46.

**O que está bom:** 245 testes; portão com 12 `identica`; contagem igual à da P4; 0 diferenças entre o caminho novo e o antigo em 8 milhões de raios; os dois pisos de tempo cumpridos. A P5a não precisa voltar para decisão.

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Ramo e commit | `enki`, `66bb227` | iguais, também no remoto |
| Árvore | limpa | limpa |
| CI de `66bb227` | verde em Linux e Windows | verde nos 6 jobs, run 53196144318, conferido com `ci-green.js` |
| Ferramentas | Rust 1.98.1 | Rust 1.98.1 |

Tudo [verificado].

## 3. O que mudou

| Arquivo | O que mudou |
|---|---|
| `src/intersection.rs` | `Hit`, que guarda `t` e a referência ao objeto, e o `prepare_computations` dele |
| `src/object.rs` | `intersect_t`, com contador novo; o comentário de `each_t`, que dizia por onde o render passa |
| `src/groups.rs` | `collect`, com contador novo: filhos e depois subgrupos, sem ordenar |
| `src/world.rs` | `trace` junta tudo e ordena uma vez, com `sort_by`; `is_shadowed` e `color_at` passam a usá-lo |

O caminho antigo não mudou: `intersect_world`, `Groups::intersect`, `Intersection` e `Intersections`.
Diferença para o protótipo: os comentários com a origem e nomes por extenso.

## 4. Previsão e resultado
Previsão escrita às 17:42, antes de mudar `src/`: [forecast-p5b.json](forecast-p5b.json), sha256 `a893efaac380...`.

- **Testes:** `cargo test --locked`, no código final: 245 passam, 0 falham, sem avisos. [verificado]
- **Portão:** `node tools/enki/gate-run.js`, sem previsão, uma vez, no código final: saída 0, APROVADO, 12 `identica`, medida nova. Fontes: sha256 `12749ec4adf1...`. [verificado]
- **Tempo:** dentro da previsão (seção 8).
- **Erros plantados:** os sete saíram como previsto; o R6 derruba também dois testes que eu não tinha listado.

**Contagem da malha 64x64** [verificado]. Medida antes do último ajuste, que só mudou comentários de `src/`. As três imagens têm o mesmo sha256, `640dc34ef3e5...`.

| | P4 | P5a | P5b | Onde conta na P5b |
|---|---:|---:|---:|---|
| Inversas | 25856 | 25856 | 25856 | `inverse` |
| Grupos | 280884 | 280884 | 280884 | `collect`; `Groups::intersect` dá 0 |
| Caixas | 280884 | 280884 | 280884 | `Bounds::intersects` |
| Objetos em grupo | 160085 | 160085 | 160085 | `intersect_t`; `intersect` dá 0 |
| Triângulos | 160085 | 160085 | 160085 | `each_t` |
| `is_shadowed` | 5187 | 5187 | 5187 | |
| `shade_hit` | 5694 | 5694 | 5694 | |
| `color_at` | 5853 | 5853 | 5853 | |

## 5. Novo contra antigo, em mundos sorteados
Programa: [p5b-compare.rs](p5b-compare.rs). Liga o código da P5a e o da P5b no mesmo executável, em cópia, com `trace` aberto. Sementes fixas: 20270101 e 777. Em cada uma, 200 mil mundos e 4 milhões de raios, em cinco classes.

Compara, em bits: cada `t`, a ordem, o objeto, o acerto que ganha, tudo o que `prepare_computations` devolve para cada acerto da lista, a sombra, a cor com 5 saltos, e se quebra.

**Resultado: 0 diferenças nas duas sementes.** [verificado] Houve duas versões do comparador, antes e depois do revisor; as duas deram 0. Os números abaixo são da última, na semente 20270101.

| O que apareceu | Raios |
|---|---:|
| objeto solto e grupo na mesma lista | 1729253 |
| empate objeto com objeto / objeto com grupo / grupo com grupo | 1189888 / 812060 / 1027494 |
| empate filho com subgrupo | 591765 |
| empate no acerto que ganha | 725579 |
| acerto no 3º nível de grupo, ou mais fundo | 1567270 |
| filho e subgrupo do mesmo grupo | 1596834 |
| `t` negativo | 1568076 |
| luz exatamente numa superfície | 3044833 |
| listas que quebram por NaN ou infinito, nas duas versões | 560188 |
| `t` NaN sozinho na lista | 29984 |

Acertos de vidro para vidro: 5447891, contados por acerto, e não por raio.

**Limites**
- **Mais de 20 acertos com empate:** a ordem antiga não era garantida e não serve de gabarito. Ali a lista nova é conferida contra os acertos do caminho antigo, forma por forma, na ordem do mundo, com ordenação estável. `n1` e `n2` saem da conta antiga sobre essa lista. A cor não é comparada.
- **Em 15333 raios sem NaN, das classes "grade" e "vidro", a cor quebra, nas duas versões.** O revisor atribui ao defeito R5, da normal em grupo [leitura].

## 6. Erros replantados
Um por vez, no caminho novo, em oito cópias. Cada cópia rodou antes sem erro: 245 testes e comparador igual. Em toda rodada, o roteiro conferiu a linha `Compiling renderer` nas duas compilações. **27 plantados: o comparador pega os 27; os testes pegam 13.** [verificado]

| Erro | Testes que falham, de 245 |
|---|---:|
| **R3** transform do subgrupo ignorado | 1 |
| **R5** grupos antes dos objetos | 1 |
| **R6** ordenar antes de juntar os grupos | 4 |
| **R7** `n1` e `n2` só pelo `t` | **0** |
| **R8** subgrupos antes dos filhos | **0** |
| **R9** filhos ignorados se há subgrupos | **0** |
| **R15** acertos negativos jogados fora | 1 |
| R2 transform do filho ignorado | 1 |
| 1 da P1, empate com a ordem trocada | 2 |
| 2, transform do grupo ignorado | 5 |
| 3, grupos não fazem sombra | 7 |
| 4, malha depois da luz faz sombra | 3 |
| 8, inversa guardada fora de hora | 7 |
| 9, sombra cortada pela metade | 5 |
| 10, grupos do mundo ignorados | 8 |
| NaN calado na ordenação | 1 |
| `sort_unstable_by`: só aparece com mais de 20 acertos | **0** |
| acerto em `t` = 0 aceito na cor | **0** |
| os seis pontos cegos que o revisor achou no comparador (seção 7) | **0** em cada |
| A1, cilindro e cone: tampa só com o raio descendo (2 erros) | **0** em cada |
| A3, triângulo que só responde por uma face | **0** |

**Dois tropeços meus:** na primeira rodada, o erro 3 não compilou; e o comparador não via o erro 8, porque nenhum mundo ganhava objeto depois de `World::new`. Corrigi e rodei tudo de novo.

## 7. Revisão separada
Outro agente, em cópias, na ordem pedida. **Não achou entrada em que o código novo responda errado.** Plantou 137 erros: 81 pegos pelos testes, 56 não. O que segue foi executado **por ele**; (*) eu também reproduzi.

**1. Os testes corrigidos da P5a.** Refez à mão valores das seis formas: todos certos. Passam pelos testes, e o comparador pega:

| | Erro que passa | Onde seria |
|---|---|---|
| A1 (*) | tampas perdidas em `each_t` só com o raio subindo: todo caso de tampa do teste desce | `src/cylinder.rs:109`, `src/cone.rs:115` |
| A2 | cone: tampas perdidas no raio paralelo à lateral; e esse raio calado quando `b > 0` | `src/cone.rs:115`, `:45-51` |
| A3 (*) | triângulo que só responde por uma das faces | `src/triangle.rs:58` |
| A4 | cone com `<=` no limite, ou tampa sem a borda | `src/cone.rs`, lateral e tampas |

Outros passam, fora do que os testes prometem. Desses, estes escapam **também** do comparador:
- raio da esfera ao quadrado ou fixo em 1, que é defeito já conhecido;
- `origin` do cubo usada na conta;
- igualdade exata com EPSILON no cubo e no triângulo;
- cilindro com `a == 0.` ou `direction.y == 0.`;
- tampas do cilindro testadas só se faltou a lateral;
- `count!()` retirado, que só a contagem da malha vê.

**2. R7, R8 e R9 no código novo.** Nenhum está lá.

| Erro | Linha em que olhou | O que leu |
|---|---|---|
| R7 | `src/intersection.rs:119`, e `:133` | compara `t` **e** objeto; quem está dentro é achado pelo objeto inteiro |
| R8 | `src/groups.rs:95` e `:98` | filhos, depois subgrupos, como no caminho antigo, `:111` e `:114` |
| R9 | `src/groups.rs:95` | o laço dos filhos não tem condição |

**3. Empate entre objeto e grupo, e vidro dentro de vidro.** 60 mil mundos dele, com o esperado vindo de conta com inteiros, sem usar nenhuma das versões: 826778 acertos, **0 erros** em `t`, dono, `n1` e `n2`. 54097 chamadas de `prepare_computations` quebraram e ficaram sem conferência; a cor quebra nos mesmos raios nas duas versões. Os mundos dele não foram guardados.

**Pontos cegos do meu comparador (*):** no máximo 2 subgrupos e 3 grupos; transform mudado depois de `World::new`; `n1` e `n2` nas listas longas; duas formas diferentes com o mesmo vidro; luz exatamente na superfície. **Corrigi:** os seis erros que passavam agora são pegos.

**Também corrigido:**
- dois números errados neste relatório, já substituídos;
- o comentário de `src/world.rs:45-50`, que não avisava da exceção das listas longas;
- a origem dos comentários sobre ordem e empate: D-27, e não D-35, que só fala da divisão em paradas.

**Tentou e não procede**
- mais de 20 acertos sem empate: cor igual;
- transform mudado, objeto trocado ou removido depois de `World::new`, e filho de grupo mudado: igual ao antigo;
- NaN no material; ponto ou luz na superfície: iguais;
- objetos idênticos, um solto e um em grupo: os índices parecem errados, mas são os do caminho antigo, que compara por valor.

**Não conferiu:** tempo, portão, contagem, `local_same.rs`, CI, Linux, e as correções feitas depois dele, que em `src/` são só de comentário.

## 8. Tempo de render
Ryzen 9 9900X, 24 threads, Windows 11, Rust 1.98.1. Um bloco só, no fim, com a gravação pausada e o revisor encerrado. `render_ms`, em ms; entre parênteses, a posição no rodízio. [verificado]

| Cena | Versão | Rodadas 1 a 8 (posição) | Mediana | Total: mediana | Contra a P4: mediana (menor a maior) |
|---|---|---|---:|---:|---:|
| `cena_video` 1920x1080 | P4 | 1763(1) 1682(3) 1705(4) 1671(2) 1702(4) 1697(1) 1690(2) 1678(3) | 1693 | 1901 | |
| | P4, controle | 1715(2) 1696(1) 1681(3) 1680(4) 1685(3) 1702(2) 1681(4) 1656(1) | 1683 | 1890 | -0,8% (-2,7 a +0,8) |
| | P5a | 1744(4) 1707(2) 1706(1) 1717(3) 1721(1) 1739(4) 1708(3) 1717(2) | 1717 | 1925 | +1,3% (-1,1 a +2,7) |
| | **P5b** | 1038(3) 1027(4) 1023(2) 1034(1) 1037(2) 1041(3) 1026(1) 1034(4) | **1034** | 1244 | **-39,0%** (-41,1 a -38,1); piso -34% |
| `librarian_measure` 3840x2160 | P4 | 1603(1) 1671(3) 1744(4) 1592(2) 1598(4) 1647(1) 1630(2) 1743(3) | 1638 | 1751 | |
| | P4, controle | 1657(2) 1680(1) 1588(3) 1646(4) 1641(3) 1593(2) 1621(4) 1692(1) | 1644 | 1755 | 0,0% (-9,0 a +3,4) |
| | P5a | 1681(4) 1590(2) 1649(1) 2259(3) 1758(1) 1727(4) 1695(3) 1649(2) | 1688 | 1817 | +4,4% (-5,5 a +41,9) |
| | **P5b** | 831(3) 828(4) 832(2) 827(1) 828(2) 830(3) 830(1) 830(4) | **830** | 943 | **-49,3%** (-52,4 a -48,0); piso -48% |

- **8 rodadas, e não as 5 da spec:** com 4 versões, só um múltiplo de 4 põe cada uma 2 vezes em cada posição. Estava na previsão.
- **Falha do rodízio:** da rodada 5 para a 6 e da 7 para a 8, a mesma versão rodou duas vezes seguidas. Vale acertar antes da P7.
- **O controle não saiu sempre mais lento:** na `librarian_measure`, foi mais lento em 4 rodadas e mais rápido em 4. Combina com a suspeita da posição, mas um bloco não prova.
- O 2259 da P5a é uma medida fora da curva; não muda a mediana.
- Os PNG das quatro são iguais em todas as rodadas, em cada cena.

## 9. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `src/world.rs:60` | `hits.sort_by(...)`, uma vez, depois dos dois laços | ordena uma vez só, estável |
| `src/world.rs:50-62` | objetos antes dos grupos | no empate, ganha o primeiro do mundo |
| `src/groups.rs:95` e `:98` | filhos antes dos subgrupos, sem condição | não há R8 nem R9 |
| `src/intersection.rs:119` | `t` e objeto | não há R7 |
| `git status` | os quatro arquivos de `src/` e `docs/` | testes, régua e congelados não mudaram |

**Executado por mim:** CI (consulta), testes, contagem, comparador, 27 erros, portão, tempo, casos (*).
**Executado só pelo revisor:** o resto da seção 7. **Só lido:** o que está marcado [leitura]. **No Linux:** testes e imagens, pelo CI do `781ed01`, depois do push. **Ninguém conferiu:** o tempo no Linux.

## 10. Decisão: os testes que faltam (respondida: (a), D-46)
- **O que é:** os furos A1 a A4, e R7, R8 e R9, só são pegos pelo comparador, que não roda no CI.
- **Analogia:** o carro passou na vistoria completa, mas o painel não tem luz para essas peças. Se uma falhar depois, ninguém avisa.
- **Opções:** (a) commitar a P5b assim e pôr os testes num commit só deles, antes da P6, como na D-43. (b) Pôr os testes agora, no commit da P5b. (c) Deixar sem teste e rodar o comparador em cada parada.
- **Recomendo (a):** a P6 mexe nos mesmos grupos e precisa dessa rede, e a P5b fica só com a mudança que já foi conferida. As contagens de 245 e 247 da spec mudariam.

## 11. Tempo gasto
Das 17:41 às 18:09, cerca de meia hora, contando a espera pela pausa: 13 minutos do revisor e 2 da medida.

## 12. Commit proposto
Arquivos: `src/object.rs`, `src/groups.rs`, `src/intersection.rs`, `src/world.rs` e `docs/`.
```
Passo 3, P5b: uma lista de acertos por raio, sem copiar o objeto
```
O estado e a passagem para a próxima parada entram no mesmo commit, depois do "validado".
