# Documentação do passo 4, parada 1: estudo, protótipo e prévia

**Data:** 2027-01-02. **Estado:** aguarda as decisões da pessoa.
**Escopo:** só medir e propor. A spec não foi escrita. Nada mudou em `src/`, `tests/` ou nas referências. Sem commit.

Legenda: **[verificado]** li ou executei nesta sessão; **[revisor]** executado pelo revisor separado, não refeito por mim; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir. Resultado de protótipo vale como previsão para o código final.

As imagens estão em `raytracer-video\passo4`, fora do repositório. Comece pelas folhas `lado-a-lado-*.png`.

## 1. O que preocupa
1. **A mudança simples estraga a `cap11`.** Se a luz atravessa o vidro em todo lugar, ela acende também a parede de dentro. A bola estoura em branco nas cinco opções, e na `librarian_measure` fica toda branca. O conserto é deixar a parede de dentro como hoje (decisão 2).
2. **Na `cap11` e na `librarian_measure`, três das opções dão a mesma imagem:** nenhuma sombra, transparência, e transparência com cor. O vidro é branco e 100% transparente. A bola fica sem sombra nenhuma e parece flutuar. Só as opções com borda, que eu acrescentei, deixam marca no chão.
3. **As malhas têm buracos:** 160 arestas soltas no bule e 42 na Suzanne da `cap15`. A minha primeira regra para a R2 contava faces, par ou ímpar. O revisor mostrou que ela errava o lado da parede em 8,8% dos raios que chegam ao vidro na `cap15` e em 6,7% na `cena_video`. Troquei a regra (decisão 3).
4. **A regra nova depende da ordem dos vértices no `.obj`.** Arquivo com faces ao contrário, ou malha com vértices espelhados, inverte a refração sem aviso. Os `.obj` com vidro de hoje estão certos.
5. **Dois testes do livro quebram em toda opção da R3** (decisão 4).
6. **Há um corte azul-claro com uma faixa vermelha onde o bico do bule encontra o corpo.** Pode ser a emenda real das duas peças ou efeito de buraco. Nem eu nem o revisor conseguimos provar. Ver `bico-do-bule-sem-regra-nova-com-e-sem-pilha.png`: a regra antiga, a nova, e a nova sem guardar em quais vidros o raio está.
7. **Erros fáceis na sombra filtrada passam por todos os testes de hoje:** seis novos, plantados pelo revisor (seção 8).

**O que está bom:** o ganho da P6 não se perdeu, e as 7 cenas sem vidro continuam idênticas.

## 2. Ponto de partida [verificado]
| O quê | Esperado | Achado |
|---|---|---|
| Ramo e topo | `enki`, commit da P9 | `02a3d0b`, igual ao remoto depois do `git fetch` |
| Árvore | limpa | limpa |
| CI | verde em Linux e Windows | verde nos 6 jobs, [run 53247311553](https://github.com/ViniciusSJV/renderer/actions/runs/53247311553) |
| Protótipo com tudo desligado | igual a hoje | 12 cenas idênticas, 262 testes passam |

O estado ainda diz "a anotar" no CI da P9. Não mudei, porque pediria commit: fica para a parada 2.

## 3. Os dois defeitos
- **R3.** `src/world.rs:114-133` responde sim ou não, e qualquer objeto tapa a luz. O protótipo responde quanto da luz passa: cada superfície de vidro atravessada multiplica a luz, e um objeto opaco zera.
- **R2.** `src/intersection.rs:141` compara triângulo com triângulo. O raio entra por um e sai por outro, então nunca "sai" do vidro. O protótipo usa o lado da face, medido no espaço da malha, e dá um número a cada malha.
- **São separáveis.** A R2 não muda nenhum teste do livro. A parede de dentro, na R3, usa o mesmo lado da face: por isso a R2 deve vir primeiro.

**Prova da R2** [verificado]: um cubo de vidro feito de triângulos tem de dar a mesma cor que o `Cube`. Em 22.500 raios por caso:

| Caso | Hoje | Regra nova |
|---|---|---|
| Cubo em malha; grupo deslocado; triângulos soltos | 2.401 a 3.007 diferentes | 0 |
| Vidro dentro de vidro, índices iguais ou diferentes | 3.007 | 0 |
| Duas malhas cruzadas, ou separadas | 3.582 e 2.991 | 0 |
| Dois sólidos na mesma malha | não medido | 0 |
| Grupo girado | não medido | 3.010; é a R5, do passo 5: com ela consertada numa cópia, 0 [revisor] |

## 4. As opções da sombra
| | O que faz | Bola da `cap11` | Bule da `cena_video` | Cubo da `cap12` |
|---|---|---|---|---|
| 0 | hoje | sombra preta | sombra preta | sombra cheia |
| 1 | vidro não faz sombra | some | some | some, mesmo sendo meio transparente |
| 2 | mais clara pela transparência | some | some | clara |
| 3 | transparência e cor | some | azulada | igual à 2 |
| 4 | transparência e borda | contorno escuro | contorno cinza | quase igual à 2 |
| **5** | transparência, cor e borda | contorno escuro | azulada, com contorno | quase igual à 2 |

**Borda** é a minha opção extra: de raspão o vidro reflete mais e deixa passar menos. É a mesma conta (Fresnel) que o render já usa para o que se vê no vidro. Nenhuma opção faz o ponto de luz concentrada que uma bola de vidro real faz.

## 5. Régua: previsão e resultado
Previsão: `forecast.json`, sha256 `de58c90a…ef4c`, escrita antes de qualquer render do protótipo. Pixels diferentes da referência. [verificado]

**Não mudam, como previsto:** `cap4`, `cap5`, `cap6`, `cap7`, `cap9`, `cap10`, `cap14`.

| Cena | R2 sozinha | R3 opção 1 | R3 opção 2 | R3 opção 3 | R3 opção 4 | R3 opção 5 | R3: eu previa |
|---|---|---|---|---|---|---|---|
| `cap11` | 0 | 66.553 | 66.553 | 66.553 | 66.102 | 66.102 | 80.000 |
| `cap12` | 0 | 131.466 | 123.107 | 123.107 | 122.068 | 122.068 | 120.000 |
| `cap13` | 0 | 52.840 | 52.576 | 52.576 | 52.489 | 52.489 | 45.000 |
| `cap15` | 217.928 | 98.620 | 98.620 | 98.601 | 98.538 | 98.513 | 120.000 |
| `cena_video` (480x270) | 8.602 | 8.243 | 8.243 | 8.214 | 8.131 | 8.102 | 4.000 |

| R2 e R3 juntas | Opção 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| `cap15` | 279.352 | 279.352 | 279.812 | 279.738 | 279.820 |
| `cena_video` | 12.309 | 12.309 | 12.305 | 12.287 | 12.285 |

Nas outras três, juntas é igual à R3 sozinha. A parede de dentro está como hoje.

**Com a parede de dentro acesa** (protótipo inicial, R3 sozinha, opções 1 a 5): `cap11` cerca de 373.800 (previa 340.000); `cap12` de 519.041 a 519.917 (450.000); `cap13` de 52.489 a 52.840 (45.000); `cap15` cerca de 346.000 (300.000); `cena_video` cerca de 12.000 (6.500).

**Onde errei**
- **`cena_video`, pela metade,** na R2 (previa 4.500) e na R3. Esqueci o reflexo do bule no chão e nas bolinhas.
- **`cap15`:** previa 250.000 na R2.
- Previ que a parede de dentro mudaria muitos pixels, mas não que o vidro ficaria branco.
- Não escrevi previsão para as duas juntas com a parede como hoje.
- **Acertei:** as 7 que não mudam; quais opções dão imagens iguais; e os 2 testes que quebram.

**`librarian_measure`,** fora da régua, em 1920x1080: 121.320 pixels nas opções 1 a 3, 120.777 nas 4 e 5, zero pela R2. A `librarian_measure_mesh` não foi medida.

## 6. O que muda além da sombra no chão
Olhei as imagens e os mapas de diferença. [verificado]

| Cena | O que muda | Está certo? |
|---|---|---|
| `cap11` | chão visto através da bola e reflexo na borda dela | sim |
| `cap12` | sombra no espelho; chão visto pelo cubo | sim |
| `cap12` | o granulado na base do cubo muda de desenho | defeito antigo: a base está na altura do chão. Continua |
| `cap13` | o cilindro vermelho dentro do copo clareia; o reflexo dele no cilindro espelhado também | sim |
| `cena_video`, R2 | o bule passa a mostrar bolinhas, chão e Suzanne através dele | sim, é o objetivo |
| `cena_video` | reflexo do bule no chão, nas bolinhas, na Suzanne e no outro bule | sim |
| `cena_video` | corte no encontro do bico com o corpo | não provado |
| `cap15`, R2 | o desenho dentro da Suzanne muda quase todo | coerente com o teste do cubo; não há gabarito da própria Suzanne |
| `cap15`, R3 | contornos claros nos olhos, nas orelhas e no pescoço: luz que agora chega por dentro do vidro | coerente com a regra; é gosto |

**Diferença que fica:** a cor do vidro tinge a sombra nas opções 3 e 5, mas não tinge o que se vê através dele. Já é assim hoje, e mudar isso não faz parte deste passo.

## 7. Casos difíceis [verificado, salvo indicação]
Luz que sobra, com vidro de transparência 0,5:

| Caso | Hoje | 1 | 2 | 4 e 5 |
|---|---|---|---|---|
| Um vidro (entra e sai) | 0 | 1 | 0,25 | 0,23 |
| Vidro e opaco, em qualquer ordem | 0 | 0 | 0 | 0 |
| Opaco depois da luz | 0 | 1 | 0,25 | 0,23 |
| Dois vidros seguidos; vidro dentro de vidro | 0 | 1 | 0,06 | 0,05 |
| Cubo de vidro em malha | 0 | 1 | 0,25, igual ao `Cube` | 0,23, igual |
| Em cima do próprio vidro, do lado da luz | 1 | 1 | 1 | 1 |
| Ponto ou luz dentro do vidro | 0 | 1 | 0,5 | 0,48 |
| Vidro quase opaco (0,01) | 0 | **1** | 0,0001 | 0,0001 |
| Raio bem na aresta de dois triângulos | 0 | 1 | **0,06 em vez de 0,25** | **0,05 em vez de 0,23** |

- **A conta é por superfície:** o cubo da `cap12`, de transparência 0,5, deixa passar 0,25. É o que o render já faz com o que se vê pelo vidro.
- **Azul e vermelho** em qualquer ordem dão o mesmo. Só o último bit pode mudar [revisor].
- **Raio na aresta:** nenhum caso na `cap15` e na `cena_video` [revisor]. Mirando de propósito, de 3,6% a 6,8% contam zero, e a luz vaza.
- **Vidro e depois `t` NaN** passa a quebrar. Hoje dá sombra (decisão 5).

**Defeitos do protótipo que a spec precisa cobrir** [revisor]
- Triângulo com transform próprio dentro de um grupo sai invertido. O conserto é pequeno.
- Opções 4 e 5: com escala desigual no transform do grupo, a borda sai errada, até 4,3 vezes mais luz.
- Opções 3 e 5: vidro com padrão (xadrez, listra) tinge pela cor do material, e não pela do padrão.
- Índice de refração infinito ou -1 dá cor NaN no chão, que é erro grave.
- Forma que não é triângulo, dentro de grupo deslocado ou girado: a parede de dentro erra, por causa da R5. **Um simples deslocamento já basta.**

Nenhuma das cenas vistas usa esses casos.

## 8. Testes
**Do livro: quebram 2,** os mesmos nas cinco opções. Com a R2 sozinha, nenhum. [verificado]

| Teste | Vermelho hoje | Opção 1 | 2 e 3 | 4 e 5 |
|---|---|---|---|---|
| `shade_hit_with_a_transparent_material` (`src/world.rs:548`) | 0,93642 | 1,31451 | 1,12547 | 1,12547 |
| `shade_hit_with_a_reflective_or_transparent_material` (`src/world.rs:575`) | 0,93391 | 1,29609 | 1,11500 | 1,10725 |

**Por quê:** há uma bola vermelha embaixo de um chão meio transparente. O livro trata esse chão como opaco para a sombra, e a bola só tem a luz ambiente. Agora a luz chega nela. Verde e azul não mudam. Não mexi no valor esperado.

`tests/speed_guard.rs:670` monta `Hit` à mão. Com a R2, essa linha precisa dos campos novos para compilar; nenhum valor esperado muda.

**Os oito erros da sombra (D-54),** plantados de novo, com a opção 5 e com tudo desligado. Nenhum teste novo caiu. Nas seis cenas com vidro, só um muda imagem. [verificado]

| Erro | Com vidro que filtra |
|---|---|
| `t > 1e-7` no lugar de `t > 0` | **o que mais piora.** Com o ponto colado na superfície, respostas erradas em 400 mil raios: 52.700 no opaco, 113.000 no vidro [revisor]. No opaco, a outra face esconde a que se perdeu; no vidro, não. Muda 1 pixel da `cap13`, hoje também |
| Caixa sem folga do lado do ponto | piora pouco: de 3.743 para 4.286 em 3 milhões, só a um fio da borda [revisor] |
| Folga de 1e-12 | 4 casos a mais [revisor] |
| NaN depois de acerto válido também quebra | o sentido muda: vidro não encerra mais a busca (decisão 5) |
| "Atrás da superfície" com `point`; limite em 100 ou 1000; transform com inversa | nenhuma diferença encontrada |

**Seis erros novos que nenhum teste atual pega** [revisor]: parar nos subgrupos depois do primeiro vidro; parar no primeiro grupo com vidro; ignorar a transparência; usar a raiz dela; usar o quadrado dela; não filtrar o brilho.

## 9. Tempo [verificado]
Gravação pausada, 24 threads, mediana de 6 rodadas, as 6 versões uma vez em cada posição, nenhuma repetida em seguida. `render_ms`:

| Versão | `cena_video` 1920x1080 | `librarian_measure` 4K |
|---|---|---|
| Hoje sem a P6 | 804 | 561 |
| **Hoje** | **664** | **464** |
| Protótipo, só a R2 | 623 | 435 |
| R2 e opção 1 | 649 | 438 |
| R2 e opção 2 | 646 | 436 |
| R2 e opção 5 | 652 | 451 |

- **Nenhuma opção ficou mais lenta que hoje.** A P6 vale cerca de 21%, e o protótipo inteiro ainda fica de 1,8% a 2,7% abaixo do tempo de hoje.
- **Não sei por que o protótipo é mais rápido.** A versão só com a R2 ganha 6% até na `librarian_measure`, onde a imagem é a mesma. Pode ser o modo como o compilador arruma o código: **não conte com esses 6%.**
- **O custo da sombra, sozinho,** contra a versão só com a R2: de 3,7% a 4,7% na `cena_video` e de 0,2% a 3,7% na `librarian_measure`. Por essa conta, sobra de 79% a 84% do ganho da P6 na `cena_video`.
- As opções 3 e 4 não foram medidas. O Linux também não. O tempo final é medido de novo no passo (D-36).

## 10. Revisão separada
Duas rodadas, antes desta apresentação. **Depois da segunda não mudei mais o protótipo.**

- **Primeira:** achou o erro da malha aberta, o copo sem tampa com duas cores para a mesma parede e a mesma malha usada duas vezes. Os três levaram à regra do lado da face.
- **Segunda:** confirmou os três consertos e achou a dependência da ordem dos vértices, o triângulo com transform próprio e o corte no bico.
- **Não quebrou:** tudo desligado contra o código de hoje, 1,6 milhão de cores e 1,6 milhão de sombras, 0 diferentes; a opção 2 contra a conta por força bruta, 1,6 milhão de raios, 0 erros.
- **Ele pediu** que a parede de dentro fosse uma decisão separada. É a decisão 2.
- **Ele não conferiu** a `cap12`, a `librarian_measure`, a régua nem o tempo.

## 11. Decisões que dependem de você
### Decisão 1. Qual sombra o vidro faz?
- **O que é:** quanto da luz passa, e com que cor.
- **Analogia:** uma garrafa azul no sol. A sombra dela é clara, azulada, e mais escura no contorno.
- **Opções:** as cinco da seção 4. (1) é a mais simples, mas vidro quase opaco também perde a sombra. (2) e (3) fazem a bola da `cap11` flutuar. (4) tem contorno e não tem cor. (5) tem os dois; custa a conta da borda e os limites da seção 7.
- **Recomendo:** a 5. É a única em que se vê, nas cenas, que o objeto é vidro e de que cor ele é.

### Decisão 2. A luz acende a parede de dentro do vidro?
- **O que é:** o lado de dentro do vidro pode receber a luz que entrou, ou ficar como hoje.
- **Analogia:** um copo limpo no sol não fica leitoso. No nosso material, a parede tem "tinta" (`diffuse`), e a luz acende essa tinta.
- **Opções:** (a) como hoje: o vidro continua transparente; em troca, a regra tem uma exceção. (b) acesa: sem exceção, mas a `cap11` e a `librarian_measure` estouram em branco, e as cenas precisariam de outro material.
- **Recomendo:** (a). Compare em `parede-de-dentro-cap11.png`.

### Decisão 3. Como saber se o raio entra ou sai da malha?
- **O que é:** a regra da R2.
- **Analogia:** contar quantas portas você passou, ou olhar se a placa da porta diz "entrada" ou "saída".
- **Opções:** (a) lado da face: funciona com buraco; exige `.obj` com as faces em ordem. (b) contar faces: não liga para a ordem; erra com buraco, e os nossos dois modelos têm.
- **Recomendo:** (a), com a exigência escrita e um teste para malha espelhada.

### Decisão 4. O que fazer com os 2 testes do livro?
- **O que é:** eles esperam a sombra que este passo quer corrigir.
- **Opções:** (a) trocar só o valor do vermelho, com a conta feita à parte e um comentário com o valor do livro. (b) criar um campo por objeto, "faz sombra como opaco", ligado nesses testes: os valores ficam; em troca, há um campo novo em todo material só por causa deles.
- **Recomendo:** (a).

### Decisão 5. Vidro e depois um `t` NaN: quebra?
- **O que é:** a D-34 diz que um NaN atrás de algo que tapa a luz não importa. O vidro não tapa mais.
- **Opções:** (a) quebra com a mensagem, e a D-34 passa a valer só para objeto opaco. (b) ignora o NaN: o erro ficaria calado, o que a D-34 proíbe.
- **Recomendo:** (a). A D-48, do transform sem inversa, segue a mesma lógica.

### Decisão 6. Em que ordem entram os commits?
- **O que é:** os dois defeitos têm commits separados.
- **Opções:** (a) R2 e depois R3: a parede de dentro já nasce com a regra certa nas malhas. (b) R3 primeiro: parte da R2 teria de vir junto.
- **Recomendo:** (a).

### Decisão 7. O que fazer com os erros que passam pelos testes?
- **O que é:** os oito antigos e os seis novos.
- **Opções:** (a) teste para os seis novos, para o `t > 1e-7` e para as duas folgas da caixa; os outros cinco continuam como limite escrito. (b) teste para todos: em quatro não há caso conhecido que mude com vidro. (c) só os novos.
- **Recomendo:** (a), junto do commit da R3.

## 12. O que você confere
| Abra, em `raytracer-video\passo4` | O que deve aparecer |
|---|---|
| `lado-a-lado-cena_video.png` e `lado-a-lado-cap11.png` | as opções da decisão 1; na `cap11`, 1, 2 e 3 iguais |
| `parede-de-dentro-cap11.png` | a bola branca, no alto à direita e embaixo à direita |
| `dois-defeitos-cena_video.png` e `dois-defeitos-cap15.png` | hoje, só a R2, só a R3, as duas juntas |
| `bico-do-bule-sem-regra-nova-com-e-sem-pilha.png` | o corte, no quadro do meio: aceitável ou não? |

Cada cena tem uma pasta com as imagens inteiras. `0-hoje-antes.png` é o "antes" do vídeo.

## 13. Tempo gasto e arquivos
Cerca de 30 minutos, das 01:28 às 01:58, com as duas rodadas do revisor e a espera pela pausa. A medida de tempo levou 53 segundos.

Aqui: `forecast.json`, `times.json` e `prototype.diff`, que é o protótipo, descartável. Os roteiros estão em `passo4\registros`.
