# Spec do passo 4: sombra do vidro

**Estado:** validada em 2027-01-02, com as decisões D-62 a D-66 e dois ajustes da pessoa: o Linux conferido antes das referências (D-67), e a primeira tarefa do revisor na P2.
**Tamanho:** completo, porque muda imagens.

**Lê junto:** `CLAUDE.md`, `status.md`. Estudo: [parada 1](../reports/documentation-04/stop-1.md). Ensaio desta spec: [parada 2](../reports/documentation-04/stop-2.md) e [prototype/](../reports/documentation-04/prototype/). Decisões: [step-04](decisions/step-04.md).

## Objetivo
1. **R2:** numa malha de vidro, a luz que entra também sai.
2. **R3:** o vidro filtra a luz, em vez de fazer sombra de objeto opaco.

**Não faz:** não faz o ponto de luz concentrada que uma bola de vidro real faz; não tinge o que se vê através do vidro; não corrige a R5, a R6 nem o granulado do `cap12`; não fecha os buracos dos `.obj`; não muda `caps/` nem os materiais das cenas.

## Decisões que cumpre
D-55 a D-67, e mais: D-7, tolerância zero; D-29, a regra do que é ganho; D-30, contadores; D-36, rever a sombra e medir o tempo de novo; D-54, os oito erros da sombra.

**Decididas com a spec:**

| N | Decisão | Recusada |
|---|---|---|
| D-62 | Ao carregar um `.obj` com material de vidro, conferir a ordem das faces e **avisar** se estiver ao contrário. Em malha lida com `load_bvh_smooth` e transform espelhado, corrigir a ordem | recusar o arquivo: com buracos, a conferência é indício, e não prova |
| D-63 | Vidro com índice de refração infinito, NaN, zero ou negativo, ou com cor NaN, e transparência infinita, NaN ou negativa, **quebram com mensagem,** tanto no objeto que se vê quanto no que a luz da sombra atravessa. A cor é conferida mesmo com um desenho por cima | limite escrito: hoje dá cor NaN ou uma cor qualquer, calada |
| D-64 | O `count!()` de `is_shadowed` muda para a função que o render passa a chamar, e conta a mesma coisa. O de `any` continua no lugar; a função muda de nome | não mover: a contagem cairia a zero |
| D-65 | `Intersection::prepare_computations`, o caminho antigo, **recusa malha de vidro com mensagem** | só documentar: responderia errado, calado |
| D-66 | A piora de tempo que faz parar: mais de **5%** na `cena_video` ou de **10%** na `librarian_measure`, contra hoje | sem limite |

## Dependências
Depende dos passos 1, 2 e 3. O passo 5 herda a R5, com uma pergunta obrigatória.

## O que muda
O código ensaiado está em [p1-r2.diff](../reports/documentation-04/prototype/p1-r2.diff) e [p2-r3.diff](../reports/documentation-04/prototype/p2-r3.diff). As linhas abaixo são as de hoje.

### P1. R2: o raio sai da malha
- **`Hit` ganha dois campos.** `src/intersection.rs:111`
  - `body`: 0 para objeto solto; senão, a posição do grupo no mundo, mais 1. Separa a mesma malha usada em dois grupos.
  - `entering`: se o raio entra pela face. Só vale para triângulo.
- **`Object::enters`**, em `src/object.rs`: a normal guardada é `e2 x e1` (`src/triangle.rs:27`) e, com as faces na ordem do OBJ, aponta para dentro. Entrar é ter direção e normal do mesmo lado. **A conta é feita no espaço do próprio triângulo.**
- **`Hit::prepare_computations`** (`src/intersection.rs:132`) guarda a lista dos vidros em que o raio está:
  - triângulos da mesma malha e do mesmo material são um corpo só;
  - cada uma das outras formas é um corpo, **pelo endereço, e não pelo valor:** hoje, duas bolas iguais em dois subgrupos contam como uma. O comentário da D-27 ali muda junto;
  - quem sai de uma malha sem ter entrado passou por um buraco: o índice de antes é o da própria malha.
- **O caminho antigo** (`src/intersection.rs:76`) recusa malha de vidro (D-65).
- **`src/obj.rs`:** a conferência das faces e a correção do espelho (D-62). Entram aqui porque são a condição da regra do lado da face.
- `tests/speed_guard.rs:670` ganha os dois campos para compilar. Nenhum valor esperado muda.

### P2. R3: a sombra filtrada
- **Arquivo novo, `src/shadow.rs`:** guarda a luz que sobra, começando em 1. Cada superfície no caminho:
  - opaca: zera, e a busca para;
  - vidro: multiplica por `transparência x cor x (1 - borda)`, com transparência e cor limitadas a 0..1.
- **A borda** é a conta de Schlick, só com `reflective` maior que zero, como em `shade_hit`. Supõe ar do outro lado.
  - **O ângulo é o do mundo:** a normal passa pela inversa de todos os grupos. Com a escala (1, 1, 8) no grupo, o protótipo deixava passar 4,3 vezes mais luz.
- **Vidro com desenho** tinge com a cor do desenho, no mesmo ponto em que `lighting` a pergunta.
- **`World::light_left`** responde quanto da luz chega. `is_shadowed` (`src/world.rs:114-133`) continua, e diz se não chega nenhuma.
- **`Groups::any` vira `filter`** (`src/groups.rs:138`): vidro não encerra a busca, nem nos filhos, nem nos subgrupos.
- **`lighting_through`**, em `src/materials.rs`: a luz que sobra filtra a difusa e o brilho, e não o ambiente. `lighting` continua igual por fora.
- **A parede de dentro** (D-56): quando o raio do olho **sai** do vidro, todo vidro no caminho da luz conta como opaco, que é a conta de hoje. Isso vale com a lâmpada fora ou dentro.
- **Números inválidos** quebram com mensagem (D-59, D-63): `check_glass`, em `src/materials.rs`, chamada no objeto que se vê e em cada superfície da sombra; a cor do desenho é conferida na hora de tingir.

**Comentários no código:** o que é, o porquê e a origem, `Passo 4 (D-n): ...`, sem acentos.

### A conferência das faces, e por que avisa
Dá para avisar ao montar, **sem custo por raio**. São duas contas, feitas só quando o material é vidro:
1. **Vizinhas:** duas faces boas percorrem a aresta comum em sentidos opostos. Aresta com mais de duas faces fica de fora.
2. **Volume com sinal de cada peça solta:** negativo quer dizer peça virada do avesso. Peça quase sem volume, como uma folha, não conta. **Peça dentro da caixa de outra também não:** o vão de uma garrafa é virado mesmo.

| Modelo | Buracos (arestas abertas) | Peças | Como está | Virado de propósito |
|---|---:|---:|---|---|
| `teapot.obj` | 160 | 3 | nada a avisar | avisa |
| `suzanne.obj` | 42 | 1 | nada a avisar | avisa |
| `suzanne-suave.obj` | 168 | 3 | nada a avisar | avisa |

[verificado, em cópia] Uma face virada também é pega. **Custo:** 1 ms no bule e 1,7 ms na Suzanne suave, uma vez, ao carregar. **Não vê:** malha montada à mão; material trocado por vidro depois da leitura; uma peça virada que esteja dentro da caixa de outra, como um olho dentro da cabeça. O texto do aviso diz que a refração **pode** sair errada.

## O destino de cada defeito do protótipo

| Defeito | Destino | Custo |
|---|---|---|
| Triângulo com transform próprio em grupo saía invertido | **corrigido,** P1, caso 1 | uma inversa por acerto, só nesse triângulo |
| Dois vidros de índices diferentes cruzados: 302 de 900 raios errados. **Achado no ensaio desta spec** | **corrigido,** P1, caso 2 | nenhum |
| Borda errada com escala desigual no grupo | **corrigido,** P2, caso 9 | uma multiplicação de matrizes por grupo aninhado com transform |
| Vidro com desenho tingia pela cor do material | **corrigido,** P2, caso 10 | só nesse vidro |
| Índice infinito ou -1 dava NaN; -1,5, uma cor de centenas de milhares negativos; índice 0, sombra preta; cor NaN virava sombra clara; transparência infinita ou negativa. **Visto direto, parte disso já acontece hoje** | **recusado com mensagem,** P2, caso 14 | poucas comparações por objeto visto e por superfície na sombra |
| Duas formas iguais em dois subgrupos contavam como uma. **Achado do revisor; já é assim hoje** | **corrigido,** P1, caso 3 | nenhum |
| Malha espelhada pelos vértices | **corrigido,** só no vidro, P1, caso 16 | um determinante por malha |
| `.obj` com faces ao contrário | **avisado,** P1, casos 17 e 18 | até 2 ms por malha |
| Caminho antigo com outra regra | **recusado com mensagem,** P1, caso 4 | nenhum no render |
| Forma que não é triângulo, em grupo deslocado ou girado: parede de dentro errada | **pergunta obrigatória do passo 5,** pela R5 | |
| Raio exatamente na aresta de duas faces | **limite escrito** | consertar pede guardar e ordenar os vidros de cada raio de sombra, ou mudar a conta do triângulo, que muda imagens |
| Entrar pela face e sair pelo buraco, como no bico do bule, ou o contrário | **limite escrito** | consertar pede fechar a malha |
| Folha única de vidro; salto da borda no `reflective` zero; índice 1 ainda com borda; tangente; último bit | **limite escrito** | |

## O que não muda
- As 7 cenas sem vidro: `cap4`, `cap5`, `cap6`, `cap7`, `cap9`, `cap10` e `cap14`, idênticas em toda parada.
- A cor do que se vê através do vidro, fora a correção da R2.
- Os 262 testes de hoje, fora os dois do livro.
- **Congelados,** `caps/`, `README.md`, imagens da raiz, `.obj`, `Cargo.toml`, `Cargo.lock`, `.github/`, `tools/`. Só as referências e a linha de base mudam, no fechamento.

**O que passa a quebrar,** e hoje não quebra: NaN ou transform sem inversa depois de um vidro (D-59); vidro com número inválido, visto ou no caminho da luz (D-63); malha de vidro no caminho antigo (D-65). Nenhuma cena do repositório chega lá.

## Previsão por cena
Escrita antes do código do projeto. [previsão], medida em cópia com o código dos dois diffs. Pixels diferentes da referência de hoje:

| Cena | P1 (R2) | P2 (R2 e R3) | Hash depois da P1 | Hash depois da P2 |
|---|---:|---:|---|---|
| `cap11` | 0 | 66.102 | o de hoje | `3a081b49` |
| `cap12` | 0 | 122.068 | o de hoje | `9afa3839` |
| `cap13` | 0 | 52.489 | o de hoje | `28744fef` |
| `cap15` | 217.928 | 279.820 | `75b094bf` | `85e579f2` |
| `cena_video` | 8.602 | 12.285 | `55301b9d` | `81b1aff8` |
| as outras 7 | 0 | 0 | o de hoje | o de hoje |

- Os 64 caracteres estão em [forecast-hashes.json](../reports/documentation-04/prototype/forecast-hashes.json). **Hash diferente do previsto: parar e mostrar.**
- As cinco cenas com vidro deram o mesmo hash com 1, 2 e 24 threads. O Linux não foi testado.
- **No portão,** a previsão lista as que mudam, todas `diferente`: 2 na P1 e 5 na P2. A referência continua a de hoje até o fechamento. O portão não separa a P1 da P2; quem separa é o hash.
- **Fora da régua:** `cena_video` em 1920x1080 muda 196.555 pixels; `librarian_measure` em 1920x1080, 120.777, todos pela R3. A `librarian_measure_mesh` também muda.
- **O que se vê:** `cap11`, a bola com contorno escuro no chão; `cap12`, sombra clara do cubo; `cap13`, o cilindro dentro do copo mais claro; `cap15`, outro desenho dentro da Suzanne; `cena_video`, bule transparente e sombra azulada.

**Contagem da malha 64x64** [previsão, medida em cópia]. O bule dela é de vidro, e os raios passam a seguir outro caminho. **A queda não é ganho de velocidade.**

| | Hoje | Depois da P1 | Depois da P2 |
|---|---:|---:|---:|
| Inversas | 25.276 | 23.564 | 23.726 |
| Grupos e caixas | 236.693 | 188.122 | 194.690 |
| Objetos em grupo e triângulos | 127.230 | 96.537 | 101.392 |
| Perguntas de sombra | 5.187 | 4.844 | 4.844 |
| `shade_hit` | 5.694 | 5.227 | 5.227 |
| `color_at` | 5.853 | 5.357 | 5.357 |

Comando, numa pasta fora do repositório com o `teapot.obj`: `librarian_measure_mesh <saida.png> teapot.obj 64 64`, compilado com `--features librarian-count`.

## Os dois testes do livro
A conta foi feita à parte, em outro programa, só com geometria: [livro.js](../reports/documentation-04/prototype/livro.js). Não usa o código do projeto. O revisor refez a conta com a cena inteira, num programa dele, e chegou a 1,125465 e 1,107245. **O caminho:** o raio do olho entra no chão de vidro e acerta a bola vermelha em (0; -2,69538; -1,09379). A luz chega nela com cosseno 0,84018, atravessa o chão uma vez e não toca as outras bolas.

| Teste | Livro | Luz que passa | O que ela acrescenta | Novo |
|---|---:|---:|---:|---:|
| `shade_hit_with_a_transparent_material`, `src/world.rs:548` | 0,93642 | 0,5 | 0,9 x 0,84018 x 0,5 x 0,5 = 0,18904 | **1,12546** |
| `shade_hit_with_a_reflective_or_transparent_material`, `src/world.rs:575` | 0,93391 | 0,5 x (1 - borda) = 0,47858 | 0,17333 | **1,10724** |

Verde e azul não mudam. O ensaio deu 1,125465 e 1,107245, dentro da folga do teste, que é 0,00001.

## Casos perigosos e testes
Arquivo novo, `tests/glass.rs`, ensaiado em [glass.rs](../reports/documentation-04/prototype/glass.rs).

| # | Caso | O que confere | Falha com a regra desligada? | Parada |
|---|---|---|---|---|
| 1 | Cubo de vidro em malha | mesma cor do `Cube` em 900 raios: solto, em grupo com transform, espelhado e com triângulos de transform próprio | sim | P1 |
| 2 | Duas e três malhas de vidro | uma dentro da outra e cruzadas, com índices iguais e diferentes | sim | P1 |
| 3 | Os índices de cada superfície | malha fechada; copo sem tampa; dois sólidos na mesma malha; a mesma malha duas vezes; dois vidros no mesmo grupo; duas formas iguais | sim | P1 |
| 4 | Malha de vidro no caminho antigo | quebra; malha opaca, não | sim | P1 |
| 5 | Quanto cada vidro tira da luz | um, dois, quase opaco, cor, cor e transparência acima de 1, com opaco antes ou depois, vidro depois da luz, ponto ou luz dentro | sim | P2 |
| 6 | Vidro em grupo | não encerra a busca: irmãos, grupos, subgrupos, filho e subgrupo; malha igual ao `Cube` | sim | P2 |
| 7 | Brilho e difusa | os dois são filtrados; o ambiente, não | sim | P2 |
| 8 | Os dois testes do livro | os valores da conta à parte | sim | P2 |
| 9 | Borda | de frente e de lado, com valores feitos à mão; escala desigual num grupo e em dois | sim | P2 |
| 10 | Vidro com desenho | cada listra tinge com a sua cor; em grupo deslocado, a cor que se vê ali | sim | P2 |
| 11 | Superfície a 5e-8 do ponto | conta, no vidro e no opaco | sim | P2 |
| 12 | Parede de dentro | sem a luz de fora; com a luz de dentro; com outro vidro no meio; na esfera, na malha e em triângulos soltos; num tubo sem tampa, a mesma cor pela boca e de dentro | sim | P2 |
| 13 | NaN ou objeto sem inversa depois do vidro | quebra; depois do opaco, não. O NaN, solto e em grupo | sim | P2 |
| 14 | Vidro com número inválido | quebra com a mensagem certa, na sombra e visto de frente; desenho com cor NaN; índice entre 0 e 1 é válido | sim | P2 |
| 15 | Caixa um fio atrás do ponto | o triângulo ainda conta, no vidro e no opaco | sim | P2 |
| 16 | Modelo espelhado | entra pela frente e sai por trás | sim | P1 |
| 17 | Ordem das faces | cubo certo, virado, com buraco, com uma face virada; folha; garrafa oca; os três `.obj` | sim | P1 |
| 18 | O aviso | sai com vidro virado, pelos dois jeitos de ler; não sai com vidro certo nem com opaco virado | sim | P1 |

**Contagem prevista:** hoje, 262; na P1, 269; na P2, 280.

**Erros plantados,** um por cópia, no ensaio: 38 erros, os 38 pegos [verificado, em cópia]. São os seis da sombra filtrada, os três da D-61 e mais 29. Um escapou no primeiro ensaio, a malha sem número, e o revisor achou outros que escapavam, no aviso, no desenho e nos números inválidos: os testes cresceram por isso. A lista e as trocas estão em [plants.js](../reports/documentation-04/prototype/plants.js), que recebe a pasta das cópias, a do código (`p4a`, só a P1; `p4b`, tudo) e, se for o caso, só alguns erros.

- **Na P1, 13:** lado trocado; lado medido com o raio do grupo; malha sem número; material ignorado; formas iguais num corpo só; cada triângulo um corpo, que é a R2 de volta; índice sempre o do próprio vidro; espelho sem troca; e cinco do aviso. Os 13 foram ensaiados também no código só da P1, e são pegos.
- **Na P2:** os 38.

## Limites que ficam
- **Buraco na malha.** Quem entra por uma face e sai por um buraco continua contado como dentro, e a saída seguinte não dobra o raio. **É o corte na base do bico do bule:** o bico é uma peça aberta embaixo, dentro do corpo. Tampar só essa base, numa cópia, muda 8.773 pixels da `cena_video` em 1920x1080, e o corte some. **No sentido contrário também:** quem entra pelo buraco e acha outro vidro lá dentro é tratado como se viesse do ar.
- **Raio exatamente na aresta de duas faces.** A luz pode contar duas vezes ou nenhuma. Mirando de propósito, de 3,6% a 6,8% contam nenhuma; na `cap15` e na `cena_video` não apareceu caso.
- **Borda:** supõe vidro no ar; some com `reflective` zero e aparece inteira com qualquer valor acima; com índice 1 ainda escurece de raspão.
- **Folha única de vidro** não tem dentro: os dois lados podem responder diferente com outro vidro no caminho.
- **Duas malhas do mesmo material no mesmo grupo, ou triângulos soltos do mesmo material,** contam como um corpo só. Só erra com um terceiro vidro, de outro índice, cruzado entre elas: 2,3% dos raios que o revisor mirou ali saem com o índice errado.
- **Esfera de vidro tocada bem de raspão,** com borda, não deixa passar luz. **A ordem dos objetos** pode mudar o último bit da sombra.
- **A cor do vidro tinge a sombra, mas não o que se vê através dele.** Já é assim hoje.
- **A conferência das faces é indício:** "O que muda" diz o que ela não vê.
- **Cinco erros da D-54 continuam sem teste** (D-61), sem caso conhecido em que o vidro mude a resposta: "atrás da superfície" com `point`; NaN depois de um objeto opaco também quebra; limite da malha em 100 e em 1000; transform com inversa aceito.
- **Forma que não é triângulo, em grupo com transform,** pode acender ou apagar a parede errada, por causa da R5. Nenhuma cena do repositório tem esse caso.

**Pergunta obrigatória da spec do passo 5 (D-56):** com a R5 corrigida, a parede de dentro do vidro em grupo deslocado, girado ou com escala fica certa em todas as formas? E a borda que se vê no vidro, que usa a mesma normal?

## Decisão → onde entrou

| Decisão | Item da spec | Teste ou conferência |
|---|---|---|
| D-36 | P2; "Como medir o tempo" | medida final contra `e2309d3` |
| D-54, D-61 | "Casos perigosos e testes"; "Limites que ficam" | casos 11 e 15; erros plantados |
| D-55 | P2 | casos 5 a 10 |
| D-56 | P2; pergunta do passo 5 | caso 12 |
| D-57 | P1 | casos 1 a 3 |
| D-58 | "Os dois testes do livro" | caso 8 |
| D-59 | P2; "O que não muda" | caso 13 |
| D-60 | "Paradas" | referências só na P3 |
| D-62 | P1; "A conferência das faces" | casos 16 a 18 |
| D-63 | P2; "O que não muda" | caso 14 |
| D-64 | P2; contagem da malha | tabela da contagem |
| D-65 | P1 | caso 4 |
| D-66 | "Como medir o tempo" | rodízio da P3 |
| D-67 | P3, "Linux" | CI no ramo temporário |

## Como medir o tempo
Só no fim, na P3, com a gravação pausada: o agente escreve "PAUSE A GRAVAÇÃO", espera "pausada" e, ao acabar, escreve "PODE GRAVAR".

1. **Hoje contra o novo.** Três versões: hoje (`02a3d0b`), hoje repetido como controle, e o código novo. Seis rodadas, `ABC BCA CAB ACB CBA BAC`. Uma medida jogada fora por cena. Cenas: `cena_video` em 1920x1080 e `librarian_measure` em 3840x2160.
2. **A medida final, que é o número do vídeo:** `e2309d3` contra o novo, 5 rodadas, alternando quem começa. `cena_video` em 1920x1080 e em 3840x2160, e `librarian_measure` em 3840x2160. **As imagens das duas versões não são iguais,** e o número sai com essa ressalva.

Vale o resto da spec do [passo 3](spec-03-speed.md), "Como medir o tempo".

**Faz parar (D-66):** mediana mais de 5% pior na `cena_video` ou mais de 10% pior na `librarian_measure`, contra hoje. Se o controle variar mais de 3%, repetir o bloco antes de concluir.

**O que esperar** [previsão]: numa olhada rápida, sem pausa na gravação e por isso sem valor de medida, a P1 não custou nada. Com a P2, a `cena_video` ficou de 1% a 2% mais lenta que hoje, e a `librarian_measure`, de 2% a 6%, conforme a olhada; a última, no código final do ensaio, deu 1% e 2%. O protótipo da parada 1 tinha saído um pouco mais rápido que hoje. Três ajustes não mudaram o resultado, e a causa não foi achada. Por essas olhadas, a `cena_video` em 1920x1080 fica perto de 11 vezes mais rápida que em `e2309d3`, e a `librarian_measure`, entre 8,4 e 8,8 vezes.

## Paradas
**Em toda parada de código:** a previsão por cena gravada antes de mudar o código; `cargo test --locked` e os 22 da régua; os erros plantados da parada; portão com a previsão, saída 0; os 12 hashes previstos; revisor separado. **Nenhuma referência é gravada.**

### P1, R2, num commit próprio
- **Previsão:** coluna "P1", também na contagem da malha; 269 testes, nenhum valor do livro mudado.
- **Você confere no olho:** `cena_video` e `cap15` antes e depois; em `src/intersection.rs`, a regra de quem entra e quem sai.
- **O revisor tenta quebrar:** malha aberta, vidro dentro de vidro, a mesma malha duas vezes, triângulo com transform; aviso falso, ou que falta, em malha com buraco.
- **Pare.**

### P2, R3, num commit próprio
- **Previsão:** coluna "P2"; 280 testes; contagem da malha igual à tabela.
- **Você confere no olho:** os dois valores do livro contra a tabela da conta; as cinco cenas antes e depois; em `src/shadow.rs`, a conta de uma superfície.
- **Primeira tarefa do revisor** (a pessoa, 2027-01-02): reler o último conserto dos números inválidos, que ele não viu na documentação, e tentar passar por ele. É o `check_glass` antes de `is_glass` e a conferência da cor do desenho, em `src/shadow.rs` (D-63, caso 14).
- **Depois, ele tenta quebrar:** a parede de dentro contra o código de hoje, com a lâmpada fora e dentro; vidro em subgrupo; escala desigual; NaN; a conta à parte dos dois testes, refeita por ele.
- **Pare.**

### P3, fechamento
- **Linux, antes de mostrar as imagens (D-67):** com a P2 no ramo `enki`, sem push dele, o mesmo commit vai para um ramo temporário no GitHub, `tmp-passo-4-linux`, só para o CI rodar. **Pare e peça a autorização desse push.** Tem de dar:
  - `testes`, `sistemas` e `historico` verdes. O `sistemas` roda mesmo com a `regua` vermelha e compara os hashes do Linux com os do Windows;
  - `regua` vermelha nos dois sistemas, só pelas 5 cenas previstas, todas `diferente`; as outras 7, `identica`;
  - os 12 hashes do CI iguais aos da coluna "Depois da P2", lidos no arquivo `hashes.json` que a `regua` guarda. **Baixar esse arquivo exige entrar no GitHub,** e nesta máquina o agente não tem esse acesso: a pessoa baixa os dois pacotes da `regua`, e o agente confere. Sem eles, só o `sistemas` verde não prova que são as 5 cenas previstas.
  - **Qualquer outra coisa: parar e mostrar.** Depois, **peça a autorização para apagar o ramo.**
- **3a:** as cinco cenas que mudaram, **uma por vez**, com antes, depois e mapa. Você aprova cada uma. Depois, o tempo, e as imagens da `librarian_measure`. **Pare e espere o "pode gravar",** que só vale com o Linux conferido.
- **3b:** `--accept` das 5 aprovadas, uma vez só; portão sem previsão, com 12 `identica`; grava a linha de base; portão de novo. Atualiza `CLAUDE.md`, estado, plano e esta spec. **Pare antes do commit.**
- **Você confere no olho:** em `refs.json`, 5 registros novos e 7 iguais aos de hoje.
- **O revisor tenta quebrar:** uma referência que não é a imagem que você viu; arquivo a mais no commit.
- **Depois:** push do `enki` quando a pessoa pedir, com os três commits juntos. Sozinho, o commit da P1 ou o da P2 deixaria o CI vermelho, porque a referência ainda é a antiga.

**Parada obrigatória,** em qualquer hora: erro grave (D-6, D-15); hash diferente do previsto; uma das 7 cenas sem vidro mudar; piora além da D-66; uma cena reprovada pela pessoa.

## Commits

| Quando | Arquivos | Mensagem |
|---|---|---|
| antes da P1 | `docs/`, `CLAUDE.md` | `Spec do passo 4: sombra do vidro, com as decisoes D-55 a D-67` |
| P1 | `intersection.rs`, `object.rs`, `groups.rs`, `world.rs`, `obj.rs`, `tests/`, `docs/`, `CLAUDE.md` | `Passo 4, P1: o raio sai da malha de vidro, pelo lado da face (D-57)` |
| P2 | `shadow.rs`, `lib.rs`, `world.rs`, `groups.rs`, `intersection.rs`, `materials.rs`, `tests/`, `docs/`, `CLAUDE.md` | `Passo 4, P2: o vidro filtra a luz em vez de fazer sombra opaca (D-55)` |
| P3 | `tools/ruler/refs/`, `tools/ruler-baseline.json`, `docs/`, `CLAUDE.md` | `Passo 4, P3: fechamento, com as 5 referencias novas e o tempo` |

## Critério de pronto
- `cargo test --locked`: 280 passam. `node --test tools/ruler/measure.test.js`: 22 passam.
- Os 38 erros plantados, pegos.
- Os 12 hashes iguais aos previstos; as 7 cenas sem vidro, idênticas em toda parada.
- Linux conferido no ramo temporário antes de gravar, e o ramo apagado com autorização (D-67).
- As 5 cenas aprovadas pela pessoa, uma por uma, antes de gravar.
- `node tools/enki/gate-run.js`, sem previsão: saída 0, 12 `identica`, depois da 3b.
- Tempo dentro da D-66, e a medida final contra `e2309d3` anotada.
- Nenhuma diferença nos congelados, em `caps/`, `README.md`, `.obj`, `Cargo.toml` e `Cargo.lock`.
- `node tools/ruler/history.js`: 0 misturados.
- CI verde em todos os jobs, em Linux e Windows, conferido com `ci-green.js`.

## O que o portão mede
As 12 cenas, em pixels, contra as referências.

**Não enxerga:** se a imagem nova está certa, e por isso a pessoa olha cada cena; o tempo; vidro com desenho, espelhado, com escala desigual ou número inválido, que só os testes veem; o Linux, antes do ramo temporário.

## Riscos

| Risco | Como aparece | O que se faz |
|---|---|---|
| O Linux dá outro pixel | no ramo temporário, `sistemas` vermelho ou hash fora do previsto | erro grave: para, antes de aprovar as imagens (D-67) |
| A `librarian_measure` piora mais do que na olhada rápida | rodízio da P3 | além da D-66, para e mostra antes de gravar |
| Um `.obj` novo avisa sem motivo | `AVISO` ao carregar | é indício: olhar a malha antes de mudar qualquer coisa |
| A pessoa não gosta de uma cena | 3a | nada é gravado; volta à decisão |

## O menor tamanho
**Ficou de fora:** luz concentrada; tingir o que se vê pelo vidro; fechar os buracos dos modelos; consertar a aresta; a R5.
