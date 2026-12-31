# Passo 2, documentação, Parada 1: medir e propor

**Data:** 2026-12-30. **Estado:** decisões tomadas em 2026-12-30: [D-19 a D-23](../../plan/decisions/step-02.md). A quarta não seguiu a recomendação daqui.
**Escopo:** medição e esboço da spec. Nenhum código mudou, sem commit nem push. Não começaram: a spec e o passo 2.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir, ou resultado de cópia descartável que o passo ainda vai confirmar.

## 1. O que está errado ou arriscado
1. **Corrigir só o R1 deixa um segundo erro na câmera.** A fórmula do livro abre o campo de visão quando a câmera inclina: quem pede 60 graus recebe 62 no `cap14` e na `cena_video`, e receberia 78,5 com a câmera a 45 graus. É a decisão 1. [verificado]
2. **O centro da imagem não serve de prova.** O ponto para onde a câmera olha cai no centro com ou sem o erro. O que denuncia é o resto da imagem. [verificado]
3. **O portão não vê se a imagem nova está certa.** Ele só vê "diferente". A prova precisa vir de fora (seções 3 e 6).
4. **Duas imagens do Librarian mudam,** e o hash guardado lá deixa de bater (seção 8).
5. **Três testes falham com a correção,** e dois deles são só um hash do resultado do próprio código (seção 4).

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Ramo e commit | `enki`, `7c84b7f` | iguais |
| Árvore | `status.md` e `handoff.md` alterados | só eles |
| Testes, numa cópia | 215 passam | 215 passam |
| Ferramentas | Rust 1.98.1 | Rust 1.98.1, Node 24.19.0 |

Tudo [verificado]. Linha de base: `tools/ruler-baseline.json`, 12 cenas `identica`.

## 3. Pergunta 1: a conta certa e a prova de fora

**O erro.** A terceira linha da matriz é a direção do olhar com o sinal trocado: `-x, -y, -z`. O código põe `-x, -x, -z`. [verificado] `src/transformations.rs:18`

**Fontes de fora** (consultadas em 2026-12-30) [verificado]

| Fonte | O que diz | Limite |
|---|---|---|
| [Cópia pública do teste do livro](https://www.mkamimura.com/2019/05/Python-Making-a-Scnene-World-View-Transformation-Camera.html) | mesma câmera do nosso teste; terceira linha `-0.35857, 0.59761, -0.71714, 0` | é de um leitor, não do autor |
| [gluLookAt, OpenGL](https://registry.khronos.org/OpenGL-Refpages/gl2.1/xhtml/gluLookAt.xml) | terceira linha `-f0, -f1, -f2` | |
| [three.js, `lookAt`](https://github.com/mrdoob/three.js/blob/r170/src/math/Matrix4.js) | os três eixos têm tamanho 1 | é o que a página do passo 6 deve usar |

**Prova sem o nosso código.** Calculei a câmera de cada cena só com ângulos (seno e cosseno), num programa em Node, antes de aplicar a correção. Pus esses números numa cópia, no lugar da função, e gravei os hashes. Só depois rodei a correção em outra cópia.
- **10 das 12 cenas saíram com o mesmo hash,** nas duas variantes da decisão 1. [verificado]
- `cap13`: 1 pixel diferente. `cap12`: 2380 pixels só com R1, ou 63 com R1 e abertura; diferença máxima de 18. A região inclui a base do cubo de vidro, onde o estado já registra o granulado. Atribuo a arredondamento [leitura].
- **Limite:** a prova cobre a matriz. O resto do render é o nosso código, sem mudança.

**Os dois erros são separados:**

| Câmera | Abertura hoje | Só R1 | R1 e abertura |
|---|---:|---:|---:|
| Pedido de 60 graus, horizontal | 60 | 60 | 60 |
| Inclinada 45 graus | 44 | 78 | 60 |
| Inclinada 80 graus | 11 | 146 | 60 |
| Reto para baixo, `up` em z | quebra | 60 | 60 |
| Reto para baixo, `up` em y | quebra | quebra | quebra |

Medido entre os centros do primeiro e do último pixel de uma linha de 200, o que tira cerca de 0,3 grau. [verificado]

## 4. Pergunta 2: os testes

Com qualquer das variantes, falham os mesmos 3 de 215. [verificado]

| Teste | O que protege hoje | O que fazer | De onde vem o valor novo |
|---|---|---|---|
| `an_arbitrary_view_transformation`, `src/transformations.rs:68`, valor em `:78` | o erro: espera -0,35857 e 2,86855 | trocar a terceira linha | do livro: 0,59761 e 0 |
| `render_preserves_complete_reflective_scene`, `src/camera.rs:328`, hash em `:354` | a imagem inteira, com o erro | trocar o hash | da matriz por ângulos, numa cópia sem a correção; saiu igual ao da correção |
| `external_scene_render_is_visually_stable`, `src/camera.rs:370`, hash em `:391` | o mesmo | o mesmo | o mesmo |

| Hash novo (início) | Só R1 | R1 e abertura |
|---|---|---|
| `render_preserves...` | `3a245800d8a3` | `23c712469635` |
| `external_scene...` | `f95d2f3a78cf` | `04a01563ed88` |

- Se a decisão 1 for R1 e abertura, as duas primeiras linhas do teste do livro também mudam: são as do livro divididas pelo próprio comprimento. O comentário do teste diz isso.
- **Por que o erro passou:** nos outros três testes de `transformations.rs`, o olhar é horizontal e o erro vale zero. `src/transformations.rs:35`, `:46`, `:57` [verificado]
- **Linux:** dos 5760 valores de cor que entram nos dois hashes, 2 ficam em cima do limite de arredondamento. O código de hoje também tem 2 e passa nos dois sistemas. A folga dos outros é a mesma de hoje, perto de 6e-9. Risco baixo; só o CI prova. [leitura]

**Testes novos, com conta feita à mão**

| Caso perigoso | Conferência |
|---|---|
| Erro com inclinação | câmera em (0, 4, -3) olhando para a origem: o olhar é (0, -0,8, 0,6), e a terceira linha tem de ser (0, 0,8, -0,6, -5) |
| Ponto fora do centro | o ponto (0, 1, 0) dessa câmera fica a 4,2 de profundidade; com o erro, 1,8 |
| Reto para baixo, `up` em z | não quebra e olha para (0, -1, 0) |
| Abertura, se for escolhida | inclinada 45 graus, a abertura continua a pedida |

## 5. Pergunta 3: a previsão das 12 cenas

Porcentagem de pixels que mudam em relação à referência. [previsão], medida em cópias.

| Cena | Só R1 | R1 e abertura | Por quê |
|---|---:|---:|---|
| `cap4`, `cap5`, `cap6` | **0** | **0** | não usam a câmera; se mudarem, é erro grave |
| `cap7` | 33,66% | 32,47% | inclinação de 5,7 graus |
| `cap9` | 22,74% | 20,85% | 5,7 |
| `cap10` | 33,13% | 28,67% | 5,7 |
| `cap11` | 28,57% | 27,30% | 5,7 |
| `cap12` | 20,18% | 18,57% | 5,7 |
| `cap13` | 31,67% | 29,51% | 9,1 |
| `cap14` | 61,76% | 53,63% | 15,9 |
| `cap15` | 19,94% | 15,96% | 5,7 |
| `cena_video` | 67,94% | 63,25% | 15,9 |

- Os números de "só R1" são os mesmos que a P4 do passo 1 mediu.
- **Hashes previstos** (início), calculados de fora para as cenas em que a prova bateu:

| Cena | Só R1 | R1 e abertura |
|---|---|---|
| `cap7` | `9dda5eca745e` | `dd5c03306b40` |
| `cap9` | `e703d7c66342` | `a757e66d59aa` |
| `cap10` | `e272da9fa23e` | `f49d767047db` |
| `cap11` | `4869601bde74` | `6034bed8fb9a` |
| `cap12`, da correção na cópia | `fe2e28b61240` | `12585325ee53` |
| `cap13`, da correção na cópia | `6c532c2d29a2` | `864eb33515f5` |
| `cap14` | `7059defbb30c` | `d9e7919307cd` |
| `cap15` | `33edc3073a26` | `1e7ab00d10a1` |
| `cena_video` | `1d89358f589f` | `14705debc35b` |

- **A previsão do portão lista só as 9 que mudam.** Listar as outras 3 como `identica` reprova. Com 9, saída 0; esquecendo o `cap9`, saída 1. [verificado]

## 6. Pergunta 4: como a pessoa confere que está certo

**1. O contorno calculado de fora.** As linhas brancas vêm só dos ângulos, não do render. À esquerda, a referência de hoje; à direita, só R1 corrigido.

![Contorno previsto sobre o cap14](heck.png)

| `cap14`, caixa do objeto em pixels | Esquerda | Topo | Direita | Base |
|---|---:|---:|---:|---:|
| Cubo, previsto (só R1) | 378,1 | 269,6 | 613,3 | 500,4 |
| Cubo, corrigido | 378 | 270 | 613 | 500 |
| Cubo, hoje | 370 | 265 | 620 | 521 |
| Esfera, previsto (só R1) | 228,1 | 289,1 | coberta | 457,3 |
| Esfera, corrigido | 228 | 289 | coberta | 457 |
| Esfera, hoje | 203 | 286 | coberta | 470 |

O cubo cobre o lado direito da esfera. Com R1 e abertura, a diferença entre previsto e medido também fica abaixo de 1 pixel. [verificado]

**2. No olho, sem número: `cap13`.** A câmera olha para baixo, então as faixas verticais da parede têm de se abrir para cima. Hoje saem paralelas. Corrigido, abrem. [verificado]

**3. Na parada das imagens,** a proposta é mostrar o contorno em `cap12`, `cap13`, `cap14` e `cena_video`, que cobrem as quatro câmeras da régua, e as 9 imagens com antes, depois e mapa.

## 7. Pergunta 5: a ordem dos commits (D-14)

1. **Documentos:** a spec, as decisões, este relatório, e o estado e a passagem que já estão alterados. Entram também as linhas velhas que a passagem lista.
2. **Código e testes juntos.** Separados, um dos dois commits teria teste vermelho. O portão aprova com a previsão das 9.
   - Se a decisão 1 for R1 e abertura, são dois commits: primeiro R1, com o teste igual ao livro; depois a abertura.
3. **"Pode gravar"**, e então a troca das 9 referências, a linha de base e os documentos, sem código.
4. **Um push só,** quando a pessoa pedir. O CI roda na ponta; em cada commit de código sozinho, a régua fica vermelha.

Ensaiei numa cópia, só com R1 e sem commit: gravadas as 9, o portão deu saída 0 com 12 `identica`. As referências continuam em cerca de 1,1 MB. Não ensaiei o `history.js` com esses commits. [verificado]

**O que o portão não vê:** com dois commits de código, as 9 cenas são "diferente" nos dois. A segunda mudança se confere pelo hash previsto.

## 8. Pergunta 6: Librarian e congelados

| Imagem, com os argumentos do `librarian.json` | Só R1 | R1 e abertura |
|---|---:|---:|
| `librarian_measure`, 2048x1080 | 25,99% | 24,08% |
| `librarian_measure_mesh`, 64x64 | 57,37% | 53,03% |

- Os arquivos dele não são tocados. O que muda é a função que os dois programas chamam. [verificado] `src/bin/librarian_measure.rs:67`, `src/bin/librarian_measure_mesh.rs:80`
- O hash que ele guarda não está neste repositório; não sei onde nem quem o atualiza. [leitura]
- **A contagem também muda,** porque os raios mudam. Na malha 64x64, com os dois erros corrigidos, os testes de triângulo caem de 212761 para 186522 (12%), e as inversas, de 597067 para 527966 (12%). Medido depois da decisão 1; duas execuções iguais por versão. [verificado]
- **Consequência:** tempo ou contagem de antes do passo 2 não se compara com os de depois. A queda seria da câmera, não de velocidade.
- `src/transformations.rs` está nas fontes dele, `ai/acervo/renderer-sources.json:3`, mas não é congelado e não tem `count!()`. [verificado]
- **Congelados:** nenhum precisa mudar. Critério: `git diff --stat` nesses caminhos sai vazio.

## 9. Pergunta 7: o que fica fora
- Vidro, sombra, cone, esfera e o granulado do `cap12`: passos 3 a 5, como no estado.
- **Olhar paralelo ao `up`:** continua quebrando o programa. Nenhuma cena faz isso. Limite escrito, para recontar no passo 6, quando a pessoa puder girar a câmera.
- **Espelhamento:** nesta câmera, olhando para +z, o +x fica à direita. No three.js fica à esquerda [leitura]. É a convenção do livro, não um erro; vai para o passo 6.
- Velocidade: passo 3.

## 10. Decisões que dependem da pessoa
Uma por vez, na conversa. As recomendações são do agente.

1. **Qual conta usar.** (a) Só R1, a fórmula do livro. (b) R1 e abertura, em dois commits, no mesmo passo. (c) Só R1 agora, e a abertura em "Para acompanhar", no passo 6. **Recomendo (b).**
2. **Os dois testes de hash.** (a) Trocar o hash, com a origem de fora escrita no teste, e somar os testes feitos à mão. (b) Apagar e ficar só com a régua. **Recomendo (a):** custa um comentário e preserva o aviso rápido no `cargo test`.
3. **As imagens da raiz.** `cap12.png` a `cap15.png`, que hoje batem com o código, deixam de bater; `cap12` a `cap14` aparecem no README. (a) Deixar e anotar. (b) Regravar, num commit próprio. **Recomendo (a):** as imagens certas já ficam em `tools/ruler/refs/`. O custo é o README mostrar a câmera antiga.
4. **O aviso ao Librarian.** (a) A pessoa atualiza o hash lá depois do push; a spec só registra. (b) Esperar o Librarian antes do push. **Recomendo (a).**

## 11. Esboço da spec
- **Tamanho:** completo, porque muda imagens.
- **Muda:** `src/transformations.rs`, os 3 testes da seção 4, os testes novos, 9 referências, a linha de base e documentos.
- **Não muda:** `cap4`, `cap5`, `cap6`, congelados, assinatura de `view_transform`, arquivos de `caps/`.
- **Paradas:** P1, R1 e testes; P2, abertura, se escolhida; P3, fechamento em 3a (imagens e contorno) e 3b (referências).
- **Pronto quando:** testes passam; as 9 mudam e as 3 não; os hashes batem com a seção 5; o contorno bate com até 1 pixel; portão com saída 0; CI verde em Linux e Windows.

## 12. Limites e onde adivinhei
- **Só Windows.** O Linux só aparece no CI.
- **Não tenho o livro.** O valor vem de uma cópia pública, confirmado pelos ângulos e pelo OpenGL.
- **Adivinhei:** que a diferença do `cap12` e do `cap13` é arredondamento; que o Librarian guarda o hash fora daqui.
- **Medi posição só no `cap14`.** Nas outras, a prova é o hash; no `cap13`, também o olho.
- **Não houve revisor separado:** não há mudança de código para revisar.
- **Errei uma vez no ensaio:** a primeira previsão listava 12 cenas, e o portão reprovou. A regra está na seção 5.
- **Tempo:** cerca de 11 minutos, das 23h18 às 23h29. As medições levaram perto de 6.
