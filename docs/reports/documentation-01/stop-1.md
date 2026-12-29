# Passo 1, documentação, Parada 1: medir e propor

**Data:** 2026-12-29. **Estado:** aguarda as decisões da seção 9.
**Escopo:** medição e esboço da spec. Nenhum código mudou, nada foi instalado, sem commit nem push. Não começaram: a spec e o passo 1.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.
O protótipo do medidor e as cópias com erro ficaram numa pasta temporária, fora do repositório.

## 1. O que está errado ou arriscado

1. **O Linux não foi medido.** Tudo aqui é de um Windows. A primeira prova é o primeiro push com o CI.
2. **O portão sozinho não vê uma segunda mudança na mesma cena.** Se a parada 1 de um passo muda o `cap12` e a parada 2 muda de novo, a categoria é "diferente" nas duas. Simulado: sai APROVADO. [verificado] Pesa no passo 4, que tem R3 e R2. A proposta cobre isso com o hash dos pixels (seção 4).
3. **Gravar a linha de base antes de trocar as referências faz o passo seguinte reprovar sem ter mudado nada.** Simulado com o `tools/enki/gate.js`. [verificado] A ordem certa está na seção 5.
4. **Fixar o Rust com um arquivo `rust-toolchain.toml` faria o rustup baixar o 1.98.1 nesta máquina.** Só existe aqui a versão `stable`, que hoje é a 1.98.1. [verificado] a lista de versões; [leitura] o efeito. Ver decisão 5.
5. **O `cap6` tem um defeito que a referência congelaria.** Ver decisão 2.

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Ramo e commit | `enki`, com a base commitada | `enki`, `49b18d0` |
| Árvore | limpa | limpa |
| Testes | 212 passam | 212 passam, numa cópia do commit |
| Linha de base | não existe | não existe |
| Ferramentas | Rust 1.98.1 | Rust 1.98.1, Node 24.19.0, 24 threads |

Tudo [verificado].

## 3. Pergunta 1: as cenas, o tamanho e o tempo

Tempo com 4 threads, uma cena por vez, com a leitura dos arquivos e a gravação da imagem. Uma medida por cena. [verificado]

| Cena | Tamanho | Tempo | Só ela cobre, ou cobre melhor |
|---|---|---:|---|
| `cap4` | 1000x1000 | 0,28 s | matriz e tela, sem raio |
| `cap5` | 500x500 | 0,14 s | esfera, sem câmera |
| `cap6` | 500x500 | 0,13 s | iluminação, sem câmera |
| `cap7` | 1000x500 | 0,27 s | mundo, câmera e sombra |
| `cap9` | 1000x500 | 0,22 s | plano |
| `cap10` | 1000x500 | 0,24 s | padrões |
| `cap11` | 2048x1080 | 1,82 s | vidro com reflexo (Fresnel) |
| `cap12` | 2048x1080 | 2,22 s | cubo |
| `cap13` | 2048x1800 | 2,49 s | cilindro |
| `cap14` | 1000x700 | 0,18 s | cone |
| `cap15` | 1920x1080 | 17,50 s | malha simples de vidro, com transform no grupo |
| `cena_video` | **480x270** | 2,77 s | malha suave, várias malhas, duas luzes |
| **Total** | | **28,3 s** | |

- `cena_video` em 640x360 leva 4,73 s; em 960x540, 10,42 s.
- **Estabilidade:** as 12 cenas deram pixels idênticos com 1, 2, 4 e 24 threads. [verificado]
- **Tamanho em disco:** as 12 referências em PNG somam 1,05 MB. [verificado]
- **Fora:** `cap1` e `cap3` (um grava um PPM sem versão no Git, o outro só escreve texto); `librarian_measure*`, que são do Librarian; `bench_*`, que só medem tempo.
- Os programas de `caps/` têm tamanho fixo. Uso o tamanho deles, para não mexer no código.

## 4. Pergunta 2: o que o medidor grava

O medidor seria um programa em Node, `tools/ruler/measure.js`, sem dependência. Ele roda cada programa numa pasta vazia, com cópia dos `.obj`, abre o PNG ou PPM e compara os pixels. Em Node porque o portão já é, e porque assim a conferência não usa o código que ela confere.

**Uma categoria por cena:**

| Categoria | Quando | No portão |
|---|---|---|
| `identica` | mesmo tamanho e zero pixel diferente | `right` |
| `diferente` | qualquer outro caso com imagem válida | nem grave nem certa: passa só se prevista |
| `quebrou` | saiu com erro, passou do tempo, imagem ausente ou inválida, ou cor NaN (decisão 4) | `serious` |
| `instavel` | duas execuções, com números de threads diferentes, não batem | `serious` |

Cena sem referência sai como `sem_referencia`; só acontece antes da primeira gravação e ao incluir cena nova. Referência que não bate com o seu registro **não é categoria**: o medidor para com erro, o portão dá saída 2 e nada é aprovado.

**Tamanho errado:** a lista de cenas diz o tamanho esperado. Outro tamanho é `quebrou`, como manda a D-6.

**Arquivos de saída**, fora do Git:
- `measure.json`, com as categorias, para o portão;
- `hashes.json`, com o hash dos pixels de cada cena;
- `ruler.md`, o relatório, e um mapa por cena diferente.

**Exemplo real do relatório**, com o erro A da seção 8:

| Cena | Categoria | Pixels diferentes | Maior diferença | Região |
|---|---|---|---:|---|
| `cena_video` | diferente | 13.487 (10,41%) | 250 de 255 | de 65,97 a 404,248 |

- **Maior diferença** é a do canal (vermelho, verde ou azul) que mais mudou, de 0 a 255.
- **Mapa:** a referência em cinza escuro, com o que mudou em amarelo (menos de 8), laranja (menos de 64) ou vermelho. Um pixel sozinho some no olho, por isso a região vai em números.
- O relatório põe lado a lado a referência, a imagem nova e o mapa.

**Mudança sobre mudança (risco 2):** da segunda parada em diante, comparar o `hashes.json` com o da parada anterior. O `tools/enki/gate.js` já faz essa conta sem alteração. [verificado, na simulação] O relatório de cada parada guarda a tabela de hashes.

## 5. Pergunta 3: como as referências são trocadas

**A regra que resolve o ponto em aberto:** a linha de base nunca guarda "diferente". Primeiro troca a referência, depois mede, depois grava a base.

1. O portão aprova a mudança contra a previsão.
2. A pessoa vê o antes, o depois e o mapa de cada cena, e diz **"pode gravar"**.
3. Um comando troca só as cenas pedidas: `measure.js --accept cap11,cap12 --forecast ... --approved-by "Nome, data"`. Ele recusa cena fora da previsão, ou que esteja `identica`, `quebrou` ou `instavel`.
4. O portão roda de novo, **sem previsão**: tudo tem de sair `identica`. O passo seguinte começa limpo. Simulado: APROVADO. [verificado]
5. `gate-run.js --record` grava a base.

**Contra troca escondida:**

| Trava | O que pega |
|---|---|
| `refs/refs.json` guarda, por cena, o hash dos pixels, o passo, a data e quem aprovou; o medidor confere | alguém troca só o PNG |
| O CI lê o histórico de `refs/` e reprova commit que mude `refs/` junto com `src/`, `caps/`, `.obj`, `Cargo.*` ou `tools/` | referência trocada no meio de uma mudança de código |
| A troca é um commit próprio, que a pessoa valida | o resto |

**O que nenhuma delas prova:** que foi mesmo a pessoa quem aprovou. Quem troca o PNG e o registro num commit separado passa no CI. Aí a trava é a pessoa olhar o commit. Juntar commits num só (squash) também faz a segunda trava reprovar.

## 6. Pergunta 4: diferença entre Linux e Windows

Duas conferências:
1. **Cada sistema contra a mesma referência**, tolerância zero. Se um sair diferente, o job dele fica vermelho.
2. **Um terceiro job compara o `hashes.json` dos dois sistemas**, com o `gate.js`, e roda mesmo se os outros falharem. Ele cobre o que a primeira não vê: uma cena que mudou nos dois, mas não igual. E separa "a imagem mudou" de "os sistemas discordam".

As imagens dos dois sistemas ficam guardadas no run, para gerar o mapa.

**Onde a diferença pode nascer:** só `sin`, `cos` e `tan` vêm da biblioteca do sistema. Eles entram na câmera e nas rotações, não na conta de cada raio. `src/camera.rs:39`, `src/matrix.rs:145-166` [verificado] os lugares; [leitura] o resto. A pessoa já mediu três cenas iguais nos dois; espero as 12 iguais. [previsão]

Se diferirem, é erro grave: paro e trago a você, sem pôr tolerância.

## 7. Pergunta 5: o que roda onde

Medido nesta máquina, limitado a 4 núcleos ou threads. [verificado]

| O quê | CI | Local | Tempo aqui |
|---|---|---|---:|
| `cargo test --locked`, do zero | sim | sim | 7,7 s |
| Compilar em release, do zero | sim | sim | 5,9 s |
| Régua, 1ª execução, 4 threads | sim | sim | 28,3 s |
| Régua, 2ª execução, 2 threads e 2 cenas por vez | sim | sim | 44,3 s |
| **Soma, por sistema** | | | **cerca de 1 min 26 s** |
| Comparar Linux com Windows | sim | não | não medido; compara dois arquivos pequenos |
| Conferir o histórico de `refs/` | sim | sim | não medido |
| Teste do medidor com imagens fabricadas | sim | sim | não medido |
| Teste do portão com erro de propósito (seção 8) | não | sim, ao criar ou mudar o portão | cerca de 45 s [previsão] |
| Trocar referência e gravar a base | **nunca** | sim, com "pode gravar" | |
| `cena_video` em 2048x1080 | não | quando a pessoa quiser | 9,5 s com 24 threads (medida anterior) |
| Testes com `librarian-count` | não (D-8) | não | |

No GitHub, espero de 3 a 6 minutos por sistema, com os dois em paralelo. [previsão] É chute: não sei a velocidade da máquina deles, e lá ainda há o download das dependências, que aqui já estavam baixadas.

## 8. O teste do próprio portão

Fiz duas mudanças erradas, cada uma numa cópia. **Nas duas, os 212 testes passam e a régua acusa a mudança.** [verificado] O medidor era o protótipo; no passo 1 o teste se repete com o definitivo e com o `gate-run.js`, que deve dar saída 1.

| | Erro A (o proposto) | Erro B |
|---|---|---|
| **Mudança** | em `src/triangle.rs:79`, trocar os pesos de dois vértices: `n2 * w + n3 * v` | em `src/world.rs:99`, a sombra olha só os objetos e esquece os grupos |
| **Parece** | erro de digitação ao acelerar o triângulo | otimização da sombra, do tipo que o passo 3 fará |
| **Testes** | 212 passam | 212 passam |
| **Régua** | `cena_video`: 10,41% dos pixels, máxima 250 | `cap15`: 16,83%, máxima 237; `cena_video`: 14,98%, máxima 189 |
| **Outras cenas** | 11 idênticas | 10 idênticas |

**Por que os testes não pegam:**
- **A:** nenhum teste usa triângulo com normal por vértice. Os testes de cena de `src/camera.rs` não têm malha.
- **B:** os testes de sombra (`src/world.rs:292-316`) usam um mundo sem grupos.

**Recomendo o A como teste oficial:** só uma das 12 cenas o vê. Se alguém tirar a `cena_video` da régua, esse teste falha e avisa. O B fica como segundo caso.

No CI entra uma versão barata: uma imagem fabricada com **um pixel mudado em 1 nível** tem de sair `diferente`.

## 9. Decisões que dependem de você

Uma por vez. Os números a partir de D-12 são dados quando você decidir.

### Decisão 1. Quais cenas entram na régua
- **O que é:** o portão só vê o que está na lista.
- **Analogia:** são as câmeras de segurança de um prédio. Cada uma cobre um corredor; o corredor sem câmera fica sem vigia.
- **Opções:**
  - (a) as 12 da seção 3, com `cena_video` em 480x270. Custo: cerca de 73 s por sistema, nas duas execuções.
  - (b) as 12 sem o `cap15`. Tira 17,5 dos 28,3 s da primeira execução. Perde a única malha com transform no grupo, que é o caso do R5, do passo 5.
  - (c) as 12 com `cena_video` em 960x540. Soma 7,7 s na primeira execução e vê detalhes menores.
- **Recomendo (a).** Os dois erros de propósito já aparecem em 480x270, em mais de 10% dos pixels.

### Decisão 2. Corrigir o `cap6` antes de gravar as referências
- **O que é:** o programa diz que a esfera está sempre na sombra (`caps/cap6.rs:53`), e ela sai chapada. Trocar `true` por `false` devolve **exatamente** o `cap6.ppm` versionado, com zero pixel diferente. [verificado]
- **Analogia:** tirar a foto do documento antes ou depois de limpar a mancha.
- **Opções:**
  - (a) corrigir numa parada própria, antes das referências. Custo: uma palavra e um commit. A D-7 diz "código de hoje"; esta seria uma exceção escrita.
  - (b) gravar como está. Custo: a cena quase não testa a iluminação, e corrigir depois exige trocar a referência.
- **Recomendo (a).** Na mesma parada, o teste do fim de linha do PPM (`src/canvas.rs:232`), que hoje nunca falha; corrigido, ele passa. [verificado]
- **O teste corrigido falha quando deve.** Numa cópia temporária, tirei o fim de linha do final do PPM: o teste corrigido falhou, e o de hoje passou. Outros dois testes do PPM (`src/canvas.rs:193` e `:221`) também falharam, então o caso já tinha alguma proteção. [verificado] A P1 repete isso com o código definitivo.
- **O `cap7` fica como está.** Ele grava `cap8.ppm`, mas a régua usa o nome do programa, e mudar o nome faria o programa sobrescrever outra imagem versionada, `cap7.ppm`.

### Decisão 3. Como a referência é trocada
- **O que é:** a sequência e as travas da seção 5.
- **Analogia:** trocar o padrão de peso de uma balança: só com a balança parada, com registro de quem trocou, e nunca junto com um conserto.
- **Opções:**
  - (a) referência em PNG no Git, registro com hash, commit próprio e conferência no CI. Custo: até 1 MB a mais no histórico por troca completa, e um commit a mais por passo que muda imagem.
  - (b) guardar só o hash. Custo: leve, mas sem antes, depois nem mapa, e a D-7 pede os pixels diferentes.
  - (c) a opção (a) sem a conferência do CI. Custo: menos código, mas a troca no meio de outra mudança só aparece se alguém olhar.
- **Recomendo (a).**

- **Protótipo da conferência do histórico**, num repositório descartável, depois da decisão da pessoa [verificado]: commit misto reprova, inclusive já dentro de um merge; commits separados passam; merge passa. O merge temporário do GitHub só foi simulado como um merge comum. Dois casos a mais: um merge que muda `refs/` por conta própria, diferente dos dois lados, reprova; com o histórico incompleto, a conferência para com saída 2, em vez de aprovar sem olhar.

### Decisão 4. Detectar cor inválida (NaN)
- **O que é:** a D-6 chama cor NaN de erro grave, mas na imagem ela vira 255, uma cor normal (`src/color.rs:26`). De fora, não dá para ver.
- **Analogia:** um termômetro quebrado que mostra 36,5: só abrindo se descobre.
- **Medido:** zero cor NaN ou infinita nas 12 cenas. O detector funciona: com uma cor NaN posta de propósito, ele acusou. [verificado]
- **Opções:**
  - (a) ao gravar PNG ou PPM, contar as cores inválidas e avisar na saída de erro; o medidor lê e marca `quebrou`. Custo: poucas linhas em `src/canvas.rs`; a imagem não muda.
  - (b) o mesmo, mas o programa para com erro. Custo: um render longo se perde por um pixel.
  - (c) não detectar, e escrever o limite. Custo: um dos casos da D-6 fica sem vigia.
- **Recomendo (a).** `src/` está entre as fontes do Librarian (`ai/acervo/renderer-sources.json:3`); nenhum arquivo congelado muda.

### Decisão 5. Como fixar as versões do CI
- **O que é:** a D-8 pede o Rust em 1.98.1 e sistemas com versão fixa.
- **Analogia:** fazer a receita sempre no mesmo forno.
- **Opções para o Rust:**
  - (a) fixar no arquivo do CI, e o medidor recusa outra versão. Custo: quando o seu `stable` avançar, a régua para aqui até você instalar o 1.98.1.
  - (b) `rust-toolchain.toml` na raiz. Custo: baixa o 1.98.1 nesta máquina já no primeiro `cargo`, e vale também para os comandos do Librarian.
- **Recomendo (a)**, com `ubuntu-24.04` e `windows-2025`. Não conferi se são as versões oferecidas hoje, porque fiquei só nesta pasta; confiro na Parada 2, se você deixar consultar a página do GitHub.

### Decisão 6. Um push antes de gravar as referências
- **O que é:** as referências nascem no Windows. Se o Linux der outra imagem, é melhor saber antes.
- **Analogia:** provar a massa antes de assar todos os pães.
- **Opções:**
  - (a) push, a seu pedido, depois da P3; o terceiro job compara os sistemas, e só então vem o "pode gravar". Custo: esse run fica vermelho, porque ainda não há referência.
  - (b) um push só, no fim. Custo: se os sistemas discordarem, as referências já estarão no histórico.
- **Recomendo (a).**

## 10. Pergunta 6: o que o portão não enxerga

| O que não vê | Exemplo |
|---|---|
| **Erro que já existia quando a referência nasceu** | a câmera (R1, `src/transformations.rs:18`), a saída do vidro em malha (R2), a sombra do vidro (R3). "Idêntica" quer dizer igual a ontem, não certa |
| **O que nenhuma cena usa** | cilindro ou cone dentro de grupo (R6); câmera reta para baixo; esfera de raio diferente de 1; escala 0.02 |
| **Se uma mudança prevista ficou bonita ou certa** | `diferente` prevista passa com qualquer diferença; por isso a pessoa olha o mapa |
| **Mudança menor que um nível de cor** | a conta muda, o arredondamento para 8 bits esconde |
| **Detalhe menor que um pixel em 480x270** | aparece só em 2048x1080 |
| **Lentidão** | o relatório mostra o tempo, mas não reprova |
| **Instabilidade rara** | duas execuções podem coincidir por sorte |
| **Outros sistemas e processadores** | macOS, ARM |
| **Previsão escrita depois de ver o resultado** | o hash da previsão registra o conteúdo, não a hora |

No `status.md` e no `refs.json`, R1, R2 e R3 ficam anotados como erros conhecidos dentro das referências (D-1).

## 11. Esboço da spec

**Tamanho:** completo, porque cria a linha de base.
**Não muda:** a imagem de nenhuma cena, fora o `cap6` (decisão 2); os arquivos do Librarian; as imagens versionadas.

| Parada | O quê | Como se confere |
|---|---|---|
| P1, limpeza | `cap6` e o teste do PPM | `cap6` igual ao `cap6.ppm` versionado; as outras 11 com o hash da seção 13 |
| P2, CI | testes em Linux e Windows | o arquivo do CI; ele só roda no push |
| P3, régua | medidor, lista de cenas, aviso de cor inválida, seção `gate` do `enki.json`, job que compara os sistemas | erros A e B reprovados; 1 pixel em 1 nível dá `diferente`; NaN dá `quebrou`; PNG trocado dá saída 2 |
| Push, a seu pedido | | os dois sistemas com os mesmos hashes |
| P4, fechamento | 3a: referências, depois do "pode gravar"; 3b: base e documentos | tudo `identica`; CI verde nos dois |

A conferência do histórico de `refs/` entra na P3 e começa a valer na P4.

## 12. Limites e onde tive de adivinhar

- **Tempo gasto:** cerca de 7 minutos medindo, das 17h46 às 17h53, mais a escrita deste relatório.
- **Adivinhei:** o tempo no GitHub; que os sistemas vão concordar; os nomes `ubuntu-24.04` e `windows-2025`; quantos núcleos a máquina do GitHub tem (supus 4).
- **Tempos com uma medida só.** Servem para escolher cenas, não para comparar velocidade no passo 3.
- **Simulei a troca de referências com `gate.js` e dados fabricados**, não com o `gate-run.js` e imagens reais. O `gate-run.js` usa a mesma função de comparação. [verificado] `tools/enki/gate-run.js:86`
- **Um tropeço:** a primeira rodada das cópias com erro não valeu, porque as edições não tinham entrado. Refiz e conferi as duas pelo `diff`.
- **Revisão separada:** não houve; não há mudança de código.

## 13. Hashes de hoje

Primeiros 12 caracteres do SHA256 do tamanho e dos pixels, no protótipo. Servem para conferir a P1; o cálculo definitivo nasce na P3. [verificado]

| Cena | Hash | Cena | Hash |
|---|---|---|---|
| `cap4` | `1a0d9527d7c5` | `cap11` | `80832ba5d43b` |
| `cap5` | `532139b29cd3` | `cap12` | `95577c72ae8a` |
| `cap6` | `bb7ff1a9d811`; corrigido, `b5c787b01ea4` | `cap13` | `8ce703b4d506` |
| `cap7` | `b208ed3bdd3f` | `cap14` | `7082ae902dcb` |
| `cap9` | `8ec6e585702f` | `cap15` | `3c928d7aa128` |
| `cap10` | `67d0cdcb6d89` | `cena_video` 480x270 | `d07032c21675` |

## 14. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `caps/cap6.rs:53` | `true` no fim da chamada | a esfera está fixa na sombra (decisão 2) |
| `src/triangle.rs:79` | `n2 * v + n3 * w` | é a linha do erro A |
| `src/world.rs:39` e `:99` | grupos dentro de `intersect_world`; a sombra chama essa função | o erro B é possível |
| Seção 5 | trocar, medir, gravar, nesta ordem | o ponto em aberto do estado está resolvido |

## 15. Commit proposto
Nenhum agora. Este relatório entra no commit da spec, na Parada 2, depois do "validado".
