# Estado em uma página

**Atualizado em:** 2027-01-02. Limite: 150 linhas. O histórico fica nos relatórios.

## Próximo trabalho
1. Passo 4, [sombra do vidro](spec-04-glass-shadow.md): spec validada em 2027-01-02. O próximo trabalho é a **P1**, que corrige a R2, **só com a autorização da pessoa.**

## Em andamento
Nenhuma parada de código. O passo 4 está documentado: [estudo](../reports/documentation-04/stop-1.md) e [spec](../reports/documentation-04/stop-2.md).

## Fechados
| Passo | Data | Commit e CI | Relatórios |
|---|---|---|---|
| 3. [Performance](spec-03-speed.md) | 2027-01-02 | `387e27a` a `02a3d0b`; código até a P8, `425e122`; [CI verde](https://github.com/ViniciusSJV/renderer/actions/runs/53247311553) nos 6 jobs, em Linux e Windows | [medição](../reports/documentation-03/stop-1.md), [spec](../reports/documentation-03/stop-2.md), [P1](../reports/step-03/stop-1.md), [P2](../reports/step-03/stop-2.md), [P3 e P4](../reports/step-03/stop-3.md), [P5a](../reports/step-03/stop-4.md), [P5b](../reports/step-03/stop-5.md), [D-46](../reports/step-03/stop-6.md), [P6](../reports/step-03/stop-7.md), [D-49](../reports/step-03/stop-8.md), [P7 e P8](../reports/step-03/stop-9.md), [D-51](../reports/step-03/stop-10.md), [P9](../reports/step-03/stop-11.md) |
| 2. [Câmera](spec-02-camera.md) | 2026-12-31 | `37b561d` a `e2309d3`; [CI verde](https://github.com/ViniciusSJV/renderer/actions/runs/52895935407) nos 6 jobs, em Linux e Windows | [medição](../reports/documentation-02/stop-1.md), [spec](../reports/documentation-02/stop-2.md), [P1](../reports/step-02/stop-1.md), [P2](../reports/step-02/stop-2.md), [P3](../reports/step-02/stop-3.md) |
| 1. [CI, referências e portão](spec-01-gate.md) | 2026-12-30 | `26dff0b` a `7c84b7f`; [CI verde](https://github.com/ViniciusSJV/renderer/actions/runs/52884185894) nos 6 jobs, em Linux e Windows | [medição](../reports/documentation-01/stop-1.md), [spec](../reports/documentation-01/stop-2.md), [P1](../reports/step-01/stop-1.md), [P2](../reports/step-01/stop-2.md), [P3](../reports/step-01/stop-3.md), [P4](../reports/step-01/stop-4.md) |
| Preparação, P2 (base) | 2026-12-29 | `49b18d0`, com push; não havia CI | [base](../reports/step-00/stop-2.md) |
| Preparação, P1 (mapa) | 2026-12-29 | `897a821`, com push; não havia CI | [mapa](../reports/mapping/01-render-flow.md) |

## Congelado
Lista no [CLAUDE.md](../../CLAUDE.md).

## Para acompanhar
Nenhum é corrigido fora do passo indicado (D-3). Provas no [mapa](../reports/mapping/01-render-flow.md).

**Ligados por decisão da pessoa**

| Defeito | Onde | Passo |
|---|---|---|
| R2: em malha, a luz não sai do vidro | `src/intersection.rs:133-136` | 4 |
| R3: o vidro faz sombra de objeto opaco | `src/world.rs:121-125` | 4 |
| **A sombra que para no primeiro acerto** (P6 do passo 3) **supõe que todo objeto tapa a luz por inteiro.** Se o vidro deixar passar luz, essa regra muda, e o tempo final é medido de novo (D-36) | `src/world.rs:114-133` | 4 |
| R5: a rotação do grupo não chega à normal | `src/object.rs:46-57` | 5 |
| R6: caixa de grupo errada para formas grandes | `src/object.rs:197-200` | 5 |

**Limites conhecidos, sem passo (D-38, D-40)**
- Câmera olhando na direção do `up` pode dar imagem torta, sem aviso. O risco nasceu no passo 2 (P2); antes o programa quebrava. `src/transformations.rs:14`. **Nenhuma cena nova da régua, nem do passo 5, pode olhar assim** (D-26).
- Objeto muito pequeno (escala 0.02) quebra o programa. `src/matrix.rs:196-198`, `:218-220`. **Conferir na spec do passo 5: o CSG pode gerar pedaços pequenos?** (D-40)
- Cor NaN ou infinita vira 0 ou 1 na imagem; o aviso existe desde a P2 do passo 1 (D-15). `src/color.rs:26`

**Perguntas obrigatórias da spec do passo 5**
- **(D-56, a pessoa, 2027-01-02) Com a R5 corrigida, a parede de dentro do vidro em grupo deslocado, girado ou com escala fica certa em todas as formas?** E a borda que se vê no vidro, que usa a mesma normal? Até lá, forma que não é triângulo, em grupo com transform, pode acender ou apagar a parede errada. `src/object.rs:46-57`
- **(D-47, a pessoa, 2027-01-01) Fechar os campos de `Groups`, para ninguém mudar a malha sem remontar?** Hoje eles são públicos, e mudar a malha depois de montada pode apagar uma sombra ou calar um NaN. Os casos estão na spec do passo 3, "Limites que ficam". Fechar muda a API e testes antigos. `src/groups.rs:19-31`

**Onze erros que ainda passam pelos 262 testes (D-54, a pessoa, 2027-01-02).** Plantados na P9, um por cópia; o código não tem nenhum. O que se sabe de cada um está no [relatório](../reports/step-03/stop-11.md), seção 9. A spec do passo indicado diz o que fazer com eles. **Na [spec do passo 4](spec-04-glass-shadow.md),** o `t > 1e-7` e as duas folgas ganham teste, e os outros cinco ficam como limite (D-61).

| Erro | Onde | Passo |
|---|---|---|
| "Atrás da superfície" medido com `point`, e não `over_point` | `src/world.rs:70` | 4 |
| NaN depois de um acerto válido também quebra | `src/intersection.rs:121` | 4 |
| `t > 1e-7` no lugar de `t > 0` na sombra | `src/intersection.rs:122` | 4 |
| Caixa pulada sem folga do lado do ponto; folga de 1e-12 (2 erros) | `src/groups.rs:143`, `:142` | 4 |
| Limite da malha em 100 ou em 1000 (2 erros). Com 1000 há um caso conhecido de resposta diferente; com 100, nenhum | `src/groups.rs:13` | 4; era 5 na D-50 |
| Triângulo com transform que tem inversa aceito na malha. Só muda com a última linha da matriz fora do comum. O mesmo erro no subgrupo, `:105`, não foi plantado de novo | `src/groups.rs:101` | 4; era 5 na D-50 |
| Ordenação instável: só aparece com mais de 20 acertos e empate | `src/world.rs:60` | 5 |
| Acerto em `t` = 0 aceito na cor | `src/world.rs:138` | 5 |
| Filhos do grupo percorridos ao contrário: muda quem ganha no empate | `src/groups.rs:126` | 5 |

**Atenção do revisor na spec do passo 5, no limite da inversa (D-51, a pessoa, 2027-01-02).** Dois erros passam pelos testes; o código não tem nenhum, e nenhum muda imagem. `src/matrix.rs:196-198`, `:218-220`
- **Limite que diminui em objeto pequeno.** É o jeito natural de "consertar" a escala 0,02 (D-40). Um teste com escala 0,02 nos três eixos deve pegar; não foi ensaiado.
- **Inclinação acima de 1e6 recusada.**

**Para anotar, sem código (D-42)**
- Barrar luz ou câmera com NaN ou infinito na entrada, uma vez por cena, e não a cada raio. Hoje a cena começa, e pode quebrar no meio, sair com cor inválida ou sair preta sem aviso. `src/lights.rs`, `src/camera.rs`, `src/world.rs`. Sem passo.

**Erros que nem os testes nem a régua pegam** (a pessoa, 2026-12-31). Não são defeitos de hoje: são enganos que alguém poderia cometer sem ninguém ver. **Rever quando houver CSG,** no passo 5 (D-38). Os números são os da [P1 do passo 3](../reports/step-03/stop-1.md), seção 9; não são os R1 a R6 do mapa.

| Erro | Onde | Passo |
|---|---|---|
| R3 da P1: transform de um subgrupo ignorado. **Desde a D-43, um teste pega** | `src/groups.rs:129-130` | 5 |
| R7 da P1: `n1` e `n2` do vidro comparando só o `t`, sem o objeto. **Desde a D-46, um teste pega** | `src/intersection.rs:127` | 5 |
| R8 da P1: subgrupos olhados antes dos filhos; no empate, ganha outro. **Desde a D-46, um teste pega** | `src/groups.rs:126-131` | 5 |
| R9 da P1: filhos ignorados num grupo que também tem subgrupos. **Desde a D-46, um teste pega** | `src/groups.rs:126` | 5 |

**Passo proposto pelo agente e validado com a base**

| Defeito | Onde | Passo |
|---|---|---|
| R4: 8 das 11 imagens versionadas dos capítulos não saem iguais hoje; eram 4 antes do passo 2, que mudou a câmera de todas menos `cap4`, `cap5` e `cap6` | seção 4 do mapa | nenhum; as do README têm gatilho na D-22 |
| `cap7` grava `cap8.ppm` (fica como está, D-13) | `caps/cap7.rs:72` | nenhum |
| O fim de linha do PPM só é testado em imagem pequena; a régua só vê a falta do último | `src/canvas.rs:251` | nenhum; limite aceito na P1 |
| Transform mudado depois de `World::new` é ignorado | `src/world.rs:52-54` | sem passo; fica fora do 3 (D-31) |
| `t` NaN quebra a ordenação | `src/world.rs:60` | sem passo; no 3, só a sombra muda (D-31, D-34) |
| Cubo ampliado cerca de 58 mil vezes ou mais pode gerar `t` NaN com números válidos, quando o raio sai exatamente de um canto: zero vezes infinito. A esfera também, na escala 1e200 | `src/cube.rs:33` | sem passo (D-34) |
| Esfera com raio diferente de 1 sai com o tamanho errado | `src/sphere.rs:50` | 5 |
| Tampa do cone errada fora da altura 1 (muda o `cap14`; a referência guarda a borda quebrada) | `src/cone.rs:30` | 5 |
| Cone e cilindro abertos recebem a normal de tampa junto da borda; muda 1 pixel do `cap13`; eram 6 com a câmera antiga | `src/cone.rs:123`, `:125`; `src/cylinder.rs:117`, `:119` | 5, proposto pelo agente |
| Base do cubo de vidro do `cap12` com a cor decidida por arredondamento: a base está na altura do chão. Granulado nas duas pontas (perto de x 160 a 390 e de x 780 a 963, y 690 a 800) e faixas escuras no resto. Erguer o cubo 0,0005 muda 3,49% da imagem, quase tudo na base. Mudar as contas pode mudar esses pixels: trocar a divisão da inversa por `1/determinant` muda 8635. Não corrigir agora (a pessoa, 2026-12-30) | `caps/cap12.rs:56` | sem passo; atenção em toda mudança de conta |
| Cone: ponto errado em raio paralelo à lateral. Medido na P5a: o `t` dá 1,25, e pela geometria é 2,5. O teste da P5a compara `each_t` com a lista nesse raio, para não gravar o erro como certo. **Dois testes antigos dependem do defeito** e falham com o cone consertado (achado na D-46): esse, que conta 1 acerto onde a tampa certa daria 2, e o do livro, que espera `t` 0,35355 | `src/cone.rs:49`; `tests/speed_guard.rs`, `each_shape_gives_every_t_in_the_expected_order`; `src/cone.rs:193` | 5 |
| O teste do raio que erra a lateral do cone só funciona porque a tampa do cone é maior do que devia. Corrigida a tampa, ele passa sem vigiar nada: rever junto | `tests/speed_guard.rs`, `a_cone_tests_its_caps_only_when_the_side_math_reaches_the_end` | 5 |
| `Hit` é montado à mão num teste: um campo novo nele, caminho possível para a R5, impede o arquivo de compilar. E o teste do empate olha também `Groups::intersect`, que não promete a ordem no empate: outra versão do Rust poderia reprovar código certo | `tests/speed_guard.rs:657`, `:705` | 5 |
| Erros nas formas que continuam sem teste, achados pelo revisor da P5a; o código não tem nenhum. **Todas:** `origin` usada na conta do plano, do cubo, do cone ou do cilindro, que hoje a ignoram. **Esfera:** ignorar `radius`, ou usar `radius²`. **Cubo:** `tmin >= tmax`; limite do raio paralelo. **Triângulo:** limite do determinante; sem `u > 1`. **Cone:** limite de `a` = 0, ou parar ali e pedir as tampas; lateral sem ordenar. O `<=` no limite e a tampa com `<` têm teste desde a D-46; a tampa com `y²` é o conserto do passo 5. **Cilindro:** limite de `a` = 0; `t` repetido. **Cone e cilindro:** tampas sem o teste de raio horizontal | [relatório](../reports/step-03/stop-4.md), seção 19 | 5 |

**Imagens da raiz e README (D-22)**
**Gatilho:** regravar uma vez só, depois do passo 5 e obrigatoriamente antes do pull request da `enki` para a `master`. O pull request não abre com o README mostrando a câmera antiga.

| Imagem do README | Programa que a refaz |
|---|---|
| `cap11-final-fresnel-effect.png` | `cap11` |
| `cap12.png`, `cap13.png`, `cap14.png` | `cap12`, `cap13`, `cap14` |
| `cena-4k-formas-aa.png`, `teapots-4k.png`, `cap10.png`, `cap11-reflection-4K.png`, `cap11-with-more-than-one-light-source.png`, `cap15-groups.png` | nenhum; a pessoa decide nessa hora |

**Achados na medição do passo 2, sem correção nele**

| O quê | Onde | Passo |
|---|---|---|
| A câmera do livro é espelhada em relação ao three.js: olhando para +z, o +x fica à direita [leitura] | `src/camera.rs:83` | nenhum: só pesava na página, que saiu (D-38) |

**Librarian (D-23)**
- Ele mede outro clone, parado em `e38254b`. **Gatilho:** o dia em que a pessoa o levar para um commit novo; essa parte é dela.
- Os passos 2 e 4 devem mudar as imagens de `librarian_measure*`, mesmo sem tocar nos arquivos dele. O passo 2, medido no código final ([relatório](../reports/step-02/stop-3.md), seção 5); o 4, [previsão]. `src/bin/librarian_measure.rs:67`
- Os `count!()` ficam nas funções que o passo 3 acelerou; a D-30 diz como mudaram. [verificado] `src/object.rs:42`, `src/triangle.rs:54`

**Comparação de tempo e contagem (D-23)**
- Nenhum número de antes da câmera entra. A contagem cai 12% na malha 64x64 **por efeito da câmera, não por ganho**.

## Medidas que valem hoje
**As referências guardam o que o código desenha hoje, não o que é certo** (a pessoa, 2026-12-30). Seis das 12 têm defeito conhecido: `cap11`, `cap12`, `cap13`, `cap14`, `cap15` e `cena_video`; a lista está no [relatório da P3](../reports/step-02/stop-3.md), seção 6. **Nas 9 do passo 2, a pessoa aprovou a posição e o tamanho das coisas, não a luz nem a sombra** (2026-12-31).

| O quê | Resultado | Quem mediu |
|---|---|---|
| Linux e Windows, commit `e38254b`: vidro-4k (`librarian_measure`), `cena_video` em 1920x1080 e `cap11` | mesmo SHA256 | a pessoa, fora daqui; não conferido pelo agente |
| Linux x86-64, commit `e38254b`: `cap4`, `cap5`, `cap12` a `cap15` | iguais às imagens versionadas, como no Windows | a pessoa, fora daqui; não conferido pelo agente |
| Linux x86-64, commit `e38254b`: `cap6` com `false` | igual ao `cap6.ppm` versionado, como no Windows | a pessoa, fora daqui; não conferido pelo agente |
| Linux x86-64, commit `e38254b`: `cap7`, `cap9`, `cap10` contra as versionadas | mesma contagem de pixels diferentes do Windows: 52, 18 e 3,1%. Contagem igual não prova pixels iguais | a pessoa, fora daqui; não conferido pelo agente |
| As 12 cenas da régua, commit `165ff90`: Linux do GitHub, Windows do GitHub e Windows local | os 12 hashes iguais nos três, com os 64 caracteres; imagens abertas e conferidas ([run](https://github.com/ViniciusSJV/renderer/actions/runs/52626961125)). Medido na sessão do push da D-17 | CI e agente, 2026-12-29 |
| Referências da régua, commit `e2309d3`, com a câmera nova: Linux e Windows do GitHub | `regua` verde nos dois: as 12 cenas `identica`, com tolerância zero ([run](https://github.com/ViniciusSJV/renderer/actions/runs/52895935407)) | CI, 2026-12-31 |
| Linux x86-64, Rust 1.98.1, cópia do `7c84b7f` com as duas linhas da spec do passo 2: as 12 cenas e os quatro hashes de teste | as 12 cenas deram os hashes previstos na parte 1 e no total, comparados pelos 12 primeiros caracteres; os quatro hashes dos testes bateram inteiros. O CI confirmou as 12 cenas e os testes em `e2309d3` | a pessoa, 2026-12-30, fora daqui; não conferido pelo agente |
| Job `regua` inteiro no GitHub, commit `12505ff` | Linux 98 s; Windows 86 s, uma rodada ([run](https://github.com/ViniciusSJV/renderer/actions/runs/53244561748)) | CI, 2027-01-02 |
| Portão deste projeto, Windows, 24 threads | saída 0: 12 cenas `identica`, contra a linha de base do passo 3, no código do commit `425e122`; cerca de 15 s, e 24,4 s compilando do zero | agente, 2027-01-02 |
| Tempo de render antes e depois do passo 3 (`e2309d3` e `425e122`), Ryzen 9 9900X, 24 threads, Windows, mediana de 5 | `cena_video` 1920x1080: 7455 e 663 ms; `cena_video` 4K: 29927 e 2544 ms; `librarian_measure` 4K: 4157 e 464 ms. O passo 4 mede de novo (D-36) | agente, 2027-01-02 |
| `cena_video` em 2048x1080, 24 threads, Windows, com a câmera antiga | cerca de 9,5 s; bytes iguais em duas execuções | agente, 2026-12-29 |

## Dados fora do Git
Nenhum. Os `.obj` estão versionados.
