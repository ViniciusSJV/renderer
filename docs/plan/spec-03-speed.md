# Spec do passo 3: performance

**Estado:** validada em 2026-12-31, com os dois contadores movidos, os ganhos mínimos e dois ajustes: a P5 dividida (D-35) e a ressalva da sombra para o passo 4 (D-36). Ajustada na P1 pela D-37: mais 9 testes e as atenções do revisor. Ajustada na P2 pela D-39, um teste a mais, e pela D-41, duas rodadas em grupo. Ajustada depois da P4 pela D-42, um limite a mais, e pela D-43, três testes a mais. Ajustada na P5a pela D-44, a reserva da lista e quatro testes, e pela D-45, a exceção de tempo. Ajustada na P6 pela D-47, o limite da malha mudada, pela D-48, a terceira exceção, e pela D-49, os testes da sombra. Ajustada depois da P6 pela D-50, o teste do limite de 10. Ajustada na P7 e na P8 pela D-51, o teste do limite da inversa, pela D-52, o portão mais lento, e pela D-53, a quarta exceção. P9 feita em 2027-01-02: linha de base gravada, tempos no [relatório](../reports/step-03/stop-11.md). O passo fechou com o CI verde do commit da P9, `02a3d0b`.
**Tamanho:** completo, porque toca o caminho de toda imagem.

**Lê junto:** `CLAUDE.md`, `status.md`. Medidas: [relatório](../reports/documentation-03/stop-1.md), seções 3 a 9 e 13. Decisões: [step-03](decisions/step-03.md). Protótipo medido, etapa por etapa: [prototype/](../reports/documentation-03/prototype/).

## Objetivo
Renderizar mais rápido, com a imagem idêntica.

**Não faz:** não corrige vidro, formas, caixas nem o granulado do `cap12`; não grava referência; não muda `caps/`; não acelera a leitura das malhas nem o PNG.

## Decisões que cumpre
- **D-4, D-7:** a imagem não muda para ganhar velocidade; tolerância zero.
- **D-16, D-23:** a medida anota o Rust; nenhum número de antes da câmera entra.
- **D-27:** as sete mudanças, uma por commit, com os erros plantados pegos antes.
- **D-28:** a compilação por último, com tempo com e sem ela.
- **D-29:** a regra do que é ganho.
- **D-30:** contadores: a mesma coisa, contada do mesmo jeito.
- **D-31, D-34:** defeitos antigos ficam; a sombra só reage ao NaN que aparecer.
- **D-33:** as inversas que sobram ficam de fora.
- **D-35:** a P5 em duas paradas, P5a e P5b.
- **D-36:** a regra da sombra supõe objeto opaco; o passo 4 a revê e mede o tempo de novo.
- **D-37:** 9 conferências a mais na P1; o que ninguém pega vira atenção do revisor.
- **D-39:** imagem grande demais quebra com mensagem clara; largura e altura 0 têm teste.
- **D-41:** P3 com P4 e P7 com P8, em duas rodadas.
- **D-42:** NaN ou infinito no raio, com transform identidade, pode deixar de quebrar; é limite aceito.
- **D-43:** três testes a mais, antes da P5a.
- **D-44:** cada forma reserva na lista só os lugares que usa; quatro testes de `each_t` e do objeto do acerto, na P5a.
- **D-45:** a P5a pode piorar cerca de 5% na `librarian_measure`; a P5b responde pelas duas.
- **D-46:** os testes que faltam, A1 a A4, R7, R8 e R9, num commit só deles, antes da P6.
- **D-47:** malha mudada depois de montada é limite aceito; coordenada acima de 10 perde parte do ganho.
- **D-48:** transform sem inversa pode deixar de quebrar na sombra.
- **D-49:** os testes da sombra que faltam, num commit só deles, antes da P7.
- **D-50:** o teste do limite de 10 compara a malha com o triângulo solto.
- **D-51:** o teste do limite da inversa, num commit só dele, antes da P9.
- **D-52:** o portão mais lento, com a P8, é aceito.
- **D-53:** o sinal de um NaN pode mudar na inversa.
- **D-54:** os onze erros que passam pelos testes ficam anotados, ligados aos passos 4 e 5.

## Dependências
Depende dos passos 1 e 2. O passo 4 mexe na sombra e o 5, nas formas e nos grupos: os dois passam a trabalhar no caminho novo. O passo 4 pode desfazer parte do ganho da P6 (D-36).

## O que muda
Cada item é um commit. **As contas marcadas "exatamente assim" não podem ser reescritas:** outra conta pode mudar os últimos bits e, com eles, a imagem. Trocar a divisão da inversa por `1/determinant` muda 8635 pixels do `cap12`; três ordens diferentes da soma, plantadas na P7, não mudaram nenhuma das 12 cenas.

### P1. Os testes que faltam
`tests/speed_guard.rs`, com 16 testes: os 7 da medição e os 9 da D-37. Nenhuma linha de `src/` muda.

### P2. Pintar sem trava
Hoje cada pixel trava a tela inteira. `src/camera.rs:96-107`, `src/canvas.rs`
Cada thread recebe linhas da tela e pinta nelas. Sem `with_max_len` (é a F, recusada). `Canvas::new` quebra com mensagem clara se largura x altura estoura (D-39).

### P3. Não inverter a identidade
`src/object.rs:31`, `:36`, `:38`; `src/groups.rs:88`; `src/patterns.rs`, `color_at_object`; `src/ray.rs`; `src/matrix.rs`
Quando o transform é a identidade, o raio, o ponto e a normal passam direto, sem inverter nem multiplicar.

### P4. Não lançar raio de sombra com a luz atrás da superfície
`src/world.rs:49`. Exatamente assim, porque é a conta de `src/materials.rs:56` e `:64`:
```rust
let behind = (light.position - comps.over_point).normalize().dot(comps.normal_v) < 0.;
let shadowed = behind || self.is_shadowed(comps.over_point, light);
```

### P5a. As formas entregam cada `t`, sem mudar o resultado
As seis formas e `src/object.rs`. O render só passa por `each_t` dentro de `local_intersect`.
- Cada forma ganha `each_t`, que entrega cada `t` sem criar lista nem copiar o objeto. A conta sai de `local_intersect` sem mudar, e `local_intersect` passa a usá-la.
- **`local_intersect` devolve a mesma lista de hoje, na mesma ordem.** No cone e no cilindro fechados, as tampas entram depois de a lateral ser ordenada, e só quando a conta da lateral chega ao fim. Por isso a lateral fica em `each_side`, que diz se as tampas ainda devem ser testadas.
- **A lista reserva só os lugares que a forma usa, e só no primeiro acerto** (D-44): 2 na esfera e no cubo, 1 no plano e no triângulo. Cone e cilindro reservam 4, como antes.
- **O plano entrega o NaN, como hoje:** `if !(direcao.abs() < EPSILON)`, e não `>= EPSILON`.

### P5b. Uma lista só por raio, apontando para o objeto
`src/object.rs`, `src/groups.rs`, `src/intersection.rs`, `src/world.rs`
- Um acerto novo, `Hit`, guarda `t` e a referência ao objeto. O mundo junta todos na ordem dos objetos e dos grupos, e ordena **uma vez, com ordenação estável** (`sort_by`).
- **A ordem no empate:** ganha o primeiro do mundo, como hoje.
- O caminho antigo (`intersect_world`, `Groups::intersect`) fica: os testes do livro o usam, e ele é o gabarito do novo.

### P6. A sombra para no primeiro acerto
`src/world.rs:92-107`, `src/groups.rs`, `src/bounds.rs`
- Basta um acerto válido entre o ponto e a luz, em qualquer ordem.
- `t` NaN antes de um acerto válido quebra, com a mensagem `t NaN no raio de sombra`.
- **Caixa inteira depois da luz ou atrás do ponto é pulada, com folga de `1e-6 * (1 + distância)`, só quando a malha é de triângulos com números válidos.** Isso é conferido uma vez, quando a malha é montada. Nas outras, vale só o teste de caixa de hoje.
- **O que a conferência exige, na P6 feita (D-47):** só triângulos; coordenadas até 10; triângulos e subgrupos sem transform próprio; lados que batem com os vértices. No raio, o grupo não pode estar reduzido a menos de um centésimo. `src/groups.rs`
- **Malha com coordenada acima de 10 perde parte do ganho, sem mudar a resposta:** a caixa não é pulada pela distância, mas a sombra ainda para no primeiro acerto. As malhas do repositório vão até 4,96.

**Por que a conferência das malhas fica (D-34):** sem ela, pular a caixa
1. calaria um vértice NaN, porque a caixa pode ficar no lugar errado;
2. apagaria, com números válidos, a sombra de um plano em grupo, porque a caixa dele já é errada (R6).

### P7. Inversa sem conta repetida
`src/matrix.rs:193-206`. As mesmas contas de `cofactor()` e `determinant()`, na mesma ordem, cada uma feita uma vez. O corpo é o de [p7.diff](../reports/documentation-03/prototype/p7.diff), exatamente assim. **A divisão por `determinant` não vira multiplicação por `1/determinant`:** isso muda 8635 pixels do `cap12`.

### P8. Compilação
```toml
[profile.release]
lto = "fat"
codegen-units = 1
```
Vale também para quem compila os programas do Librarian num commit que tenha isto.

**Comentários no código** (D-11): em P3, P4, P5a, P5b, P6 e P7, o que é, o porquê e a origem, como `Passo 3 (D-34): ...`. O protótipo ainda não os tem com a origem.

## O que não muda
- As 12 imagens, as referências e `tools/ruler-baseline.json`, salvo a impressão das fontes no fechamento, se a pessoa autorizar.
- O resultado das funções públicas de hoje, com **quatro exceções**:
  1. `t` NaN na sombra (D-34), na tabela abaixo;
  2. NaN ou infinito no raio, desde a P3 (D-42), em "Limites que ficam";
  3. transform sem inversa, desde a P6 (D-48): o objeto quebrava o programa no raio de sombra; agora não quebra se outro, visto antes, já tapa a luz. A resposta é "sombra". Com a luz livre, continua quebrando;
  4. o sinal e os bits de dentro de um NaN na inversa, desde a P7 (D-53). O NaN fica no mesmo lugar.
- **Malha mudada depois de montada** pode mudar de resposta (D-47): os casos estão em "Limites que ficam".
- `caps/`, `README.md`, imagens da raiz, `.obj`, `Cargo.lock`, `.github/`, `tools/`.
- **Congelados:** `ai/`, `librarian.json`, `src/bin/librarian_measure*.rs`, `src/count.rs`, as três regras do `.gitattributes`, `src/scene.rs`, `.idea/`, `renderer.iml`. Os `count!()` só mudam como na D-30.

| `t` NaN no raio de sombra | Hoje | Depois da P6 |
|---|---|---|
| há outro acerto na lista e nada tapa a luz | quebra | quebra |
| é o único acerto do raio | "sem sombra", calado | **quebra** |
| um objeto válido, visto antes, tapa a luz | quebra | **sombra** |

## Previsão das imagens
**As 12 cenas saem `identica` em todas as paradas.** Os hashes são os de `refs.json`. O portão roda **sem previsão**: qualquer `diferente` reprova e é erro grave 3.

Nas cópias, cada etapa deu os 12 hashes, e também os mesmos bits de cor antes do arredondamento, em 15 cenas. O conjunto final passou no portão oficial, num clone. [verificado] No projeto, isso é [previsão].

## Previsão do ganho
[previsão], medida em cópias: mediana da diferença contra a parada anterior, 5 rodadas em rodízio. Entre parênteses, a pior e a melhor rodada. Valores brutos: [times.json](../reports/documentation-03/times.json), blocos 3 (P2 a P5) e 4 (P6 a P8). A P5 foi medida inteira, antes da divisão.

| Parada | `cena_video` 1920x1080 | `librarian_measure` 3840x2160 | Abaixo disto, parar e mostrar |
|---|---:|---:|---|
| P2 | **+1,5%** (+1,9 a +0,8) | -48% (-42 a -50) | `librarian_measure` -40%; `cena_video` até +3% |
| P3 | -73% (-73 a -74) | -19% (-8 a -24) | `cena_video` -70% |
| P4 | -16% (-15 a -18) | -3% (+3 a -8), dentro da variação | `cena_video` -13% |
| P5a | não medida | não medida | piorar mais de 3% em qualquer uma; aceitos +5,8% e +5,3% na `librarian_measure` (D-45) |
| P5b, contra a **P4** | -39% (-36 a -40) | -53% (-52 a -55) | -34% e -48% |
| P6 | -21% (-12 a -21) | -13% (-13 a -14) | -17% e -10% |
| P7 | -6% (-6 a -16) | -24% (-22 a -25) | `librarian_measure` -20% |
| P8 | -14% (-14 a -15) | -14% (-13 a -15) | -11% e -11% |

A última coluna cumpre a D-27: um piso um pouco abaixo do previsto, porque o ganho exato varia. Proposta do agente, validada pela pessoa. Vale também a regra da D-29, menos na P5a, que não precisa trazer ganho (D-35). **Se a P5b não der -48% na `librarian_measure` contra a P4, parar: a P5a volta para decisão junto com ela (D-45).** **A P2 piora um pouco a `cena_video`;** está dentro da regra.

**No fechamento (P9):**

| Cena | `e2309d3` | Só o código (até a P7) | Com a compilação (P8) | Vezes |
|---|---:|---:|---:|---:|
| `cena_video` 1920x1080 | 7324 ms | 763 ms | 652 ms | 11 |
| `cena_video` 3840x2160 | 29386 ms | 2942 ms | 2508 ms | 12 |
| `librarian_measure` 3840x2160 | 4201 ms | 540 ms | 467 ms | 9 |

**Medido na P9,** mediana de 5 ([relatório](../reports/step-03/stop-11.md), seção 4):

| Cena | `e2309d3` | Só o código (até a P7) | Com a compilação (P8) | Vezes |
|---|---:|---:|---:|---:|
| `cena_video` 1920x1080 | 7455 ms | 771 ms | 663 ms | 11,2 |
| `cena_video` 3840x2160 | 29927 ms | 2978 ms | 2544 ms | 11,8 |
| `librarian_measure` 3840x2160 | 4157 ms | 543 ms | 464 ms | 9,0 |

## Como medir o tempo
- Máquina e Rust da medição: Ryzen 9 9900X, 24 threads, Windows 11, Rust 1.98.1. Em outra, os números não se comparam.
- Em cada parada de P2 a P8: a parada anterior, ela mesma repetida (controle) e a nova, em rodízio com a ordem invertida a cada rodada; 5 rodadas; as duas cenas da tabela. Uma medida por vez, sem outra coisa rodando.
- **Na P5b,** o antigo do rodízio é a P4, porque o piso vale para a P5 inteira. A P5a entra junto, só para mostrar a parte de cada uma.
- **Na P5a,** a `librarian_measure` antiga já variou até 9,9% contra ela mesma. Se a mediana dela passar de +3% e o controle variar mais que isso, repetir o bloco antes de concluir; se continuar, parar e mostrar.
- Conta o `render_ms` que o programa imprime; o tempo total vai ao lado. O PNG de cada rodada tem de ser igual ao da parada anterior.
- **Com gravação de vídeo:** o agente escreve "PAUSE A GRAVAÇÃO" e espera "pausada"; ao fim, "PODE GRAVAR".
- O roteiro é descartável e fica fora do repositório.
- **Da P6 em diante, o rodízio é o de "Como evitar", abaixo** (a pessoa, 2027-01-01; era "antes da P7"). Na `librarian_measure`, o controle saiu mais lento que o original nos cinco blocos de 2027-01-01, de 2,2% a 3,9%, com o mesmo código.
  - **A posição pode explicar, mas não está provado** [leitura do roteiro da P5a]: a ordem só alterna entre P4, controle, nova e o inverso. O controle roda **sempre no meio**; a P4, sempre numa ponta. Em 2 das 4 passagens de uma rodada para a outra, a P4 roda logo depois dela mesma; o controle, nunca. E, com 5 rodadas, a P4 abre 3 e fecha 2. Inverter a ordem só compensa o que cresce aos poucos, como o calor; não compensa estar no meio ou na ponta. O roteiro do bloco da P3 e P4 não foi guardado: dele só se sabe que também invertia.
  - **Como evitar:** com três versões, usar as 6 ordens possíveis, uma por rodada, em 6 rodadas: cada versão fica 2 vezes em cada posição. Sortear a sequência das ordens, sem a mesma versão duas vezes seguidas na troca de rodada. Antes de cada cena, uma medida jogada fora. Anotar a posição ao lado de cada tempo.
  - **O que falhou na P5b:** com 4 versões em 8 rodadas, a mesma versão rodou duas vezes seguidas em duas trocas de rodada, e o roteiro só avisou. O controle e a parada anterior são o mesmo programa, mas contam como versões diferentes. **O roteiro confere as trocas antes de medir e para se houver repetição.**
  - **Ordens que servem,** com A, a parada anterior; B, o controle; C, a nova: `ABC BCA CAB ACB CBA BAC`. Com uma quarta, D, em 8 rodadas: `ABDC BCAD CDBA DACB`, duas vezes nessa sequência.
  - **Como saber se resolveu:** o controle deve sair ora mais lento, ora mais rápido. Se continuar sempre para o mesmo lado, a causa é outra: parar e mostrar antes de concluir sobre um ganho pequeno.

## Contadores (D-30)
**O que muda de lugar**
- `Bounds::intersects`: vai para a função que faz a mesma conta e também devolve o trecho do raio (P6).
- `Triangle::local_intersect`: acompanha a conta para `each_t` (P5a). **É um segundo contador movido; a D-30 falava em um.** A pessoa autorizou os dois ao validar esta spec.

**O que entra:** `Groups::collect` e `Intersectable::intersect_t` (P5b), `Groups::any` (P6). Nenhum é retirado.

**Como comparar:** "grupo" é a soma de `Groups::intersect`, `collect` e `any`; "objeto em grupo", a de `intersect` e `intersect_t`. Cada raio passa por um só deles, então a soma conta o mesmo que hoje.

**Malha 64x64 do `librarian.json`** [previsão, medida em cópia]

| | Hoje | P2 | P3 | P4 | P5a, P5b | P6 | P7, P8 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Inversas | 527966 | 527966 | 26870 | 25856 | 25856 | 25276 | 25276 |
| Grupos | 321274 | 321274 | 321274 | 280884 | 280884 | 236693 | 236693 |
| Caixas | 321274 | 321274 | 321274 | 280884 | 280884 | 236693 | 236693 |
| Objetos em grupo | 186522 | 186522 | 186522 | 160085 | 160085 | 127230 | 127230 |
| Triângulos | 186522 | 186522 | 186522 | 160085 | 160085 | 127230 | 127230 |
| `is_shadowed` | 5694 | 5694 | 5694 | 5187 | 5187 | 5187 | 5187 |
| `shade_hit` | 5694 | 5694 | 5694 | 5694 | 5694 | 5694 | 5694 |
| `color_at` | 5853 | 5853 | 5853 | 5853 | 5853 | 5853 | 5853 |

- **Nenhuma queda da tabela vem de contador movido ou retirado.** A P5a move um, a P5b cria dois, e nenhuma muda número nenhum: é a prova.
- **A P7 não reduz a contagem:** cada inversa fica mais barata, e o ganho aparece só no tempo.
- **Em 4K, no fim:** inversas de 2810 para 24 milhões na `cena_video` e de 87 para 24 na `librarian_measure`; triângulos de 980 para 512 milhões na `cena_video`.

## Casos perigosos e testes
Arquivos ensaiados: [speed_guard.rs](../reports/documentation-03/prototype/speed_guard.rs) (P1, só os casos 1 a 7) e [shadow_nan.rs](../reports/documentation-03/prototype/shadow_nan.rs) (P6).

| # | Caso | O que o teste confere | Commit |
|---|---|---|---|
| 1 | Malha no mundo, com transform | cor; sombra com a malha antes da luz, quase nela, depois dela e atrás do ponto | P1 |
| 2 | Sombra de malha com vários níveis de caixa | 2000 raios contra testar cada um dos 150 triângulos | P1 |
| 3 | Dois objetos com o mesmo `t` | ganha o primeiro do mundo, nas duas ordens | P1 |
| 4 | Inversa no último bit | bits iguais a `cofactor()` dividido por `determinant()`, em até 500 matrizes | P1 |
| 5 | Triângulo suave e `load_bvh_smooth` | a normal nos vértices e no meio de um lado, e com transform | P1 |
| 6 | `t` NaN sem nada tapando a luz | quebra: esfera, plano, malha com transform NaN, vértice NaN, e vértice NaN numa caixa depois da luz | P1 |
| 7 | Plano em grupo (R6) | faz sombra mesmo cortado antes da caixa dele | P1 |
| 8 | `t` NaN sozinho no caminho da luz | quebra: plano e triângulo; e os NaN que pular a caixa calaria: malha gigante, lado do triângulo, `w` infinito, escala extrema e subgrupo posto depois | P6 |
| 9 | `t` NaN atrás de quem tapa a luz | sombra: objeto solto, malha, e na mesma malha | P6 |
| 10 | Imagem de tamanho estranho | cada pixel pintado, em 6 tamanhos, de 1x1 a 17x3; largura ou altura 0 não quebra o `render` | P1 (D-37); o zero, P2 (D-39) |
| 11 | Quase identidade | deslocamento de 0,000004 e inclinação não são ignorados; a normal sai com comprimento 1 | P1 (D-37) |
| 12 | Duas luzes | a cor é a soma das cores com cada luz: livre, tapada e atrás | P1 (D-37) |
| 13 | Sombra com mais de um `t` | de dentro da forma; e paredes antes e depois da luz, soltas e em grupo | P1 (D-37) |
| 14 | Objeto e grupo no mesmo mundo | ganha o mais perto; no empate, o objeto | P1 (D-37) |
| 15 | Grupo com escala | distância e sombra nas medidas do mundo | P1 (D-37) |
| 16 | Olho dentro do vidro | reflexão total no raio inclinado | P1 (D-37) |
| 17 | Luz quase rente | a superfície ainda recebe luz | P1 (D-37) |
| 18 | Inversa contra a conta congelada | bits iguais em 500 matrizes; a conta esperada está escrita no teste e não chama `src/matrix.rs` | P1 (D-37) |
| 19 | Largura x altura que estoura 64 bits | quebra com a mensagem `imagem grande demais` | P2 (D-39) |
| 20 | Subgrupo com transform próprio, dentro de um grupo com transform | `t`, cor e sombra pelo lugar certo | depois da P4 (D-43) |
| 21 | Só a última linha da matriz é diferente | não é identidade: `t` com a conta do `w` | depois da P4 (D-43) |
| 22 | Luz na altura exata da superfície: a conta dá 0 | o brilho continua | depois da P4 (D-43) |
| 23 | Os `t` de cada forma, com números fixos | a ordem da lista, as tampas, as arestas do triângulo, o limite do plano e o NaN, por `each_t` da forma, de `Object` e por `local_intersect` | P5a (D-44) |
| 24 | Cone: raio sobre a lateral, e raio que a erra | nenhum acerto: as tampas não entram | P5a (D-44) |
| 25 | Cilindro: raio na quina da tampa que erra a lateral | nenhum acerto | P5a (D-44) |
| 26 | O objeto do acerto | é o da forma, com material, transform, limites e normais suaves | P5a (D-44) |
| 27 | Tampas do cilindro e do cone com o raio subindo | os `t`, inclinado para x e para z, em duas velocidades (A1) | depois da P5b (D-46) |
| 28 | Cone: raio paralelo à lateral | o raio que nasce sobre ela e toca a tampa; longe dela, só quantos acertos e o sinal (A2) | depois da P5b (D-46) |
| 29 | Triângulo pelas duas faces | dentro, nas arestas e fora; comum e suave (A3) | depois da P5b (D-46) |
| 30 | Cone: o limite da lateral e a borda da tampa | a lateral não inclui o limite; a tampa inclui a borda, sem folga (A4) | depois da P5b (D-46) |
| 31 | Dois vidros: encostados, um dentro do outro e cruzados | `n1` e `n2` de todo acerto, pelos dois caminhos (R7) | depois da P5b (D-46) |
| 32 | Filho e subgrupo na mesma distância | ganha o filho: lista e cor (R8) | depois da P5b (D-46) |
| 33 | Grupo com filhos e subgrupos, com transform | os dois contam: lista, cor e sombra (R9) | depois da P5b (D-46) |
| 34 | Superfície exatamente na luz | sem sombra; um fio antes da luz, sombra | depois da P6 (D-49) |
| 35 | Superfície exatamente no ponto | sem sombra; um fio depois do ponto, sombra | depois da P6 (D-49) |
| 36 | Luz dentro da forma | sombra: a saída, depois da luz, não desfaz a entrada | depois da P6 (D-49) |
| 37 | Malha um fio antes da luz | sombra, mesmo com a caixa arredondada para depois dela | depois da P6 (D-49) |
| 38 | Luz em NaN ou no infinito | quebra; não conta como "atrás" | depois da P6 (D-49) |
| 39 | Peça achatada, triângulo ou subgrupo, numa malha depois da luz | quebra (D-48) | depois da P6 (D-49) |
| 40 | Malha com coordenadas de milhares | a mesma resposta do triângulo solto; não diz qual é a certa | depois da P6 (D-49, D-50) |
| 41 | Determinante perto do limite da inversa, com os dois sinais | abaixo de 0,00001, sem inversa; em cima e acima, com inversa; NaN e infinito, com inversa; em `is_invertible` e em `inverse` | depois da P8 (D-51) |

**Contagem:** antes da P1, 221; na P1, 237; da P2 à P4, 238; com a D-43, 241; da P5a à P5b, 245 (D-44); com a D-46, 252; na P6, 254; com a D-49, 261; com a D-51, 262.

**O caso 18 não acompanha mudança em `src/matrix.rs`.** Se ele falhar, a conta mudou: é parada, e não motivo para mudar o teste.

**Os 10 erros plantados, no código de hoje com os testes da P1** [verificado, em cópias]

| Erro | Quem pega |
|---|---|
| Empate com a ordem trocada | casos 3 e 14 |
| Transform do grupo ignorado | casos 1, 2, 6, 11 e 15 |
| Grupos não fazem sombra | casos 1, 2, 6, 7, 13 e 15 |
| Malha atrás da lâmpada faz sombra | casos 1, 2 e 15; se valer para qualquer objeto, também 3 testes antigos |
| Luz atrás da superfície com o limite errado | caso 17 e 2 testes antigos |
| Normal suave trocada | caso 5 |
| Inversa diferente no último bit | casos 4 e 18 |
| Inversa guardada usada fora de hora | 6 ou 7 testes antigos, conforme a forma do erro |
| Sombra cortada pela metade | casos 1, 2, 7, 13 e 15 |
| Grupos do mundo ignorados | casos 1, 2, 6, 7, 13, 14 e 15 |

No código final do protótipo, os mesmos 10 e mais 3 (NaN calado, plano calando o NaN, pular qualquer caixa) também são pegos.

**Os erros da revisão da P1 (D-37):** mais 30 erros foram plantados no código de hoje ou na P6 do protótipo, e 20 são pegos pelos testes. Dos 10 que sobram, um é pego pelo `local_same.rs`, na P5a. Os outros 9 estão em "Paradas", como atenção do revisor. Nenhum dos 10 muda pixel nas 12 cenas nem na `cena_video` em 1920x1080. A troca exata de cada um está no [relatório da P1](../reports/step-03/stop-1.md), seções 5, 8 e 9. [verificado, em cópias]

**A P5a não muda o resultado:** [local_same.rs](../reports/documentation-03/prototype/local_same.rs) resume num hash tudo o que `local_intersect` devolve, na ordem, em 1 milhão de raios por caso: as seis formas, com cone e cilindro abertos e fechados, números enormes e NaN. O hash da P5a tem de ser o da P4. No ensaio, foi. [verificado, em cópias] **Os testes não bastam:** os 228 do ensaio deixaram passar uma versão da P5a que testava as tampas do cone fora de hora, e esta comparação a pegou. Roda na P5a, em cópia, e não entra no repositório como teste.

**A caça da sombra errada:** [shadow_hunt.rs](../reports/documentation-03/prototype/shadow_hunt.rs) compara a sombra nova com a lista antiga em mundos sorteados, com números inválidos e escalas enormes. Em 660 mil mundos e 24 milhões de raios: 0 resposta diferente, 0 NaN calado, 0 quebra nova sem NaN. Roda de novo na P6, em cópia, e não entra no repositório como teste.

## Limites que ficam
- **A sombra que para no primeiro acerto supõe que todo objeto tapa a luz por inteiro** (D-36). Se o vidro deixar passar luz, no passo 4, essa regra muda, e o tempo final é medido de novo.
- **Cubo ampliado cerca de 58 mil vezes ou mais, e esfera na escala 1e200, podem gerar `t` NaN** com números válidos. `src/cube.rs:33` "Para acompanhar", sem passo.
- **Transform mudado depois de `World::new` continua ignorado** (D-31).
- **Malha mudada depois de montada pode perder a sombra, ou calar um NaN** (D-47). A conferência é feita uma vez. Plano ou NaN posto direto no grupo é percebido, e a resposta é a da P5b. **Não são percebidos,** com a malha toda depois da luz ou atrás do ponto:

  | O que muda depois | Antes da P6 | Desde a P6 |
  |---|---|---|
  | vértices trocados por NaN | quebra | sem sombra, calado |
  | triângulo trocado ou movido para antes da luz | sombra | sem sombra |
  | entra um plano num grupo de dentro | sombra | sem sombra |
  | entra um NaN num grupo de dentro | quebra | sem sombra, calado |
  | `local_bounds` mudado à mão | sombra | sem sombra |
  | filho trocado, e só o grupo de fora remontado | sombra; com NaN, quebra | sem sombra, calado |

  **O jeito certo:** montar de novo o grupo mexido e todos os que o contêm, de dentro para fora. Nenhum programa do repositório muda a malha depois de montada.
- **`t` NaN fora da sombra** continua quebrando na ordenação (D-31).
- **NaN ou infinito no raio, com transform identidade, pode deixar de quebrar** (D-42, desde a P3). Antes, multiplicar pela identidade espalhava o número estragado pelas quatro componentes; agora ele fica só na dele. Dois casos medidos:
  - **luz no infinito e malha de triângulos:** quebrava; agora o render termina com cor NaN. **Quem avisa** é a gravação da imagem, `to_png` e `to_ppm`, em `src/canvas.rs:96-106`: `AVISO cor invalida: N pixels`. Por isso avisam `cap1`, `cap4` a `cap7`, `cap9` a `cap15`, `cena_video`, `librarian_measure` e `librarian_measure_mesh`; na régua, o aviso vira `quebrou`. **Não avisam** `bench_render` e `bench_external_render`, que pintam e não gravam, `cap3`, que não pinta, e quem chama `render` ou `color_at` e lê a cor direto;
  - **cubo num grupo ampliado 100 mil vezes ou mais, sem nenhuma luz:** quebrava, mesmo com números finitos; agora sai preto, **e nenhum programa avisa,** porque preto é cor válida. **O preto é a cor certa:** toda cor nasce de uma luz, até o ambiente. Com o cubo ampliado mil vezes, a P2 também dava preto. Se o cubo for espelho ou vidro, ou se houver uma luz, continua quebrando.
  - **Câmera no infinito** também pode sair preta, sem aviso. Aí a entrada é inválida, e a cor não quer dizer nada.
- **Com a luz atrás da superfície, o raio de sombra não é lançado,** e um NaN no caminho dele não aparece. A cor é a mesma: só o ambiente.
- **Mais de 20 acertos num raio, com empate:** hoje a ordem não é garantida; passa a ser. Nenhuma cena medida chega a isso.
- **O sinal de um NaN pode mudar na inversa** (D-53), só quando a conta já tem NaN. Nada em `src/` olha para ele.
- **O portão compila duas vezes, e a P8 deixa cada uma mais lenta** (D-52): de 15,5 para 24,4 s com 24 threads.
- **Dois erros no limite da inversa ainda passam pelos testes** (D-51), sem mudar imagem: limite que diminui em objeto pequeno, e inclinação acima de 1e6 recusada. `status.md`, atenção do revisor no passo 5.
- **Onze erros plantados ainda passam pelos 262 testes** (D-54). O código não tem nenhum. Lista em `status.md`, "Para acompanhar", ligada aos passos 4 e 5.
- **Cerca de 24 milhões de inversas continuam em 4K** (D-33).

## Decisão → onde entrou

| Decisão | Item da spec | Teste ou conferência |
|---|---|---|
| D-4, D-7 | "Previsão das imagens" | portão sem previsão em cada parada |
| D-16, D-23 | "Como medir o tempo"; "Previsão do ganho" | versão do Rust e `e2309d3` em cada relatório |
| D-27 | P1 a P8; pisos do ganho | casos 1 a 7; os 10 erros plantados |
| D-28 | P8; P9 | tabela do fechamento, com e sem |
| D-29 | "Como medir o tempo" | rodízio com controle |
| D-30 | "Contadores" | tabela da malha, parada a parada |
| D-31 | "Limites que ficam" | `status.md` |
| D-32 | substituída pela D-34 | "Limites que ficam", cubo e esfera |
| D-33 | "Limites que ficam" | contagem de inversas |
| D-34 | P5a, P6; "O que não muda" | casos 6 a 9; a caça |
| D-35 | P5a, P5b; pisos do ganho | hash de `local_intersect`; rodízio da P5b contra a P4 |
| D-36 | "Limites que ficam" | `status.md`, ligado ao passo 4 |
| D-37 | P1; "Casos perigosos e testes"; "Paradas" | casos 10 a 18; atenções do revisor |
| D-39 | P2; "Casos perigosos e testes" | casos 10 e 19 |
| D-41 | "Paradas"; "Commits" | um commit por mudança |
| D-42 | "O que não muda"; "Limites que ficam"; "Paradas", atenção da P6 | `status.md`, "Para acompanhar" |
| D-43 | "Casos perigosos e testes" | casos 20 a 22 |
| D-44 | P5a; "Casos perigosos e testes" | casos 23 a 26 |
| D-45 | "Previsão do ganho"; "Critério de pronto" | rodízio da P5b contra a P4 |
| D-46 | "Casos perigosos e testes"; "Commits" | casos 27 a 33 |
| D-47 | P6; "O que não muda"; "Limites que ficam" | `status.md`, pergunta do passo 5; caso 8 |
| D-48 | "O que não muda" | a caça da P6 |
| D-49 | "Casos perigosos e testes"; "Commits" | casos 34 a 40 |
| D-50 | "Casos perigosos e testes" | caso 40; `status.md`, "Onze erros", ligados ao passo 4 pela D-54 |
| D-51 | "Casos perigosos e testes"; "Commits" | caso 41; `status.md`, atenção do revisor no passo 5 |
| D-52 | "Limites que ficam" | tempo do portão, no relatório da P8 |
| D-53 | "O que não muda"; "Limites que ficam" | comparação da P7, classe com NaN e infinito |
| D-54 | "Limites que ficam" | `status.md`, "Para acompanhar"; erros plantados na P9 |

## Paradas
**Em toda parada de P2 a P8:** testes; os erros plantados (os 10 e os da D-37) de novo quando a parada mexer no lugar deles; portão sem previsão, com 12 `identica`; contagem da malha 64x64 igual à tabela; ganho pela tabela; revisor separado. **Nenhuma referência é gravada. Pare.**

**Rodadas em grupo (D-41):** P3 com P4, e P7 com P8. As conferências acima e o piso de ganho continuam por mudança; a parada, o relatório e o "validado" são um por grupo. P5a, P5b, P6 e P9 continuam sozinhas.

| Parada | O que a pessoa confere no olho | O que o revisor tenta quebrar |
|---|---|---|
| P1 | os 16 testes passam no código de hoje, e a lista de quem pega cada erro | um teste que passa com o código errado |
| P2 | não há mais `Mutex` em `src/camera.rs` | imagem de tamanho estranho, 1 thread, largura ou altura 1 |
| P3 | `inverse()` só depois de testar a identidade | transform quase identidade; -0; NaN |
| P4 | as duas linhas iguais às da spec | superfície vista por dentro; luz rente |
| P5a | o plano com `!(... < EPSILON)`; as contas das formas, iguais; nada muda em `world.rs` nem em `groups.rs` | cone e cilindro fechados: ordem da lista, tampas, raio paralelo |
| P5b | `sort_by`, estável | empate entre objeto e grupo; vidro dentro de vidro |
| P6 | a mensagem do NaN; a condição para pular caixa | a caça, com outra semente; malha rente à luz |
| P7 | a divisão por `determinant` continua divisão | bits em matrizes quase sem inversa |
| P8 | só as 3 linhas do `Cargo.toml` | hashes com 1, 2 e 24 threads |

**Atenção do revisor (D-37): erros que nem os testes nem a régua pegam.** Na parada indicada, ele procura cada um no código novo e escreve no relatório o que achou. As tampas do cone testadas fora de hora também passam pelos dois, mas o `local_same.rs` pega na P5a: rodar é obrigatório.

| Parada | Erro que passaria |
|---|---|
| P2 | imagem de largura 0 quebra o programa, por fatiar a tela em pedaços de tamanho 0; hoje sai vazia. **Desde a P2, o caso 10 pega** (D-39) |
| P3, P5b e P6 | transform de um subgrupo ignorado. **Desde a D-43, o caso 20 pega,** pelo caminho da cor e pelo da sombra |
| P5b | `n1` e `n2` comparando só o `t`, sem o objeto. **Desde a D-46, o caso 31 pega** |
| P5b | subgrupos antes dos filhos: no empate, ganha outro. **Desde a D-46, o caso 32 pega** |
| P5b e P6 | filhos ignorados num grupo que também tem subgrupos. **Desde a D-46, o caso 33 pega,** pela lista, pela cor e pela sombra |
| P6 | luz exatamente na malha: `<` virar `<=`. **Desde a D-49, o caso 34 pega** |
| P6 | ponto exatamente na malha: `>` virar `>=`. **Desde a D-49, o caso 35 pega** |
| P6 | caixa pulada sem a folga. **Desde a D-49, o caso 37 pega** |
| P6 | NaN contado como "atrás", na conta da P4: `!(x >= 0.)` no lugar de `x < 0.`. O raio de sombra não sai, e o NaN não quebra (D-42). **Desde a D-49, o caso 38 pega** |
| P7 | matriz quase sem inversa: hoje quebra perto de zero, e deixaria de quebrar se só o zero exato contasse. **Desde a D-51, o caso 41 pega** |

**P9, fechamento**
- **3a:** as três medidas da tabela do fechamento, 5 vezes cada, em `e2309d3`, na P7 e na P8, no mesmo bloco; contagens finais; portão com 12 `identica`. **Pare antes de gravar a linha de base.** As categorias não mudam; muda a impressão das fontes.
- **3b:** `CLAUDE.md`, estado, plano e esta spec. **Pare antes do commit.**
- **Depois:** push quando a pessoa pedir; todos os jobs verdes em Linux e Windows.

**Parada obrigatória,** em qualquer hora: erro grave (D-6, D-15); hash diferente; ganho abaixo do piso; contagem diferente da tabela sem explicação.

## Commits
Um por mudança, só depois do "validado", que nas rodadas em grupo vale para os commits do grupo (D-41). Sem push até a pessoa pedir.

| Quando | Arquivos | Mensagem |
|---|---|---|
| antes da P1 | `docs/`, `CLAUDE.md` | `Spec do passo 3: performance, com as decisoes D-27 a D-34` |
| P1 | `tests/speed_guard.rs`, `docs/`, `CLAUDE.md` | `Passo 3, P1: testes de malha, sombra, empate, inversa e NaN antes de acelerar (D-37)` |
| P2 | `src/camera.rs`, `src/canvas.rs`, `tests/speed_guard.rs`, `docs/`, `CLAUDE.md` | `Passo 3, P2: cada thread pinta as proprias linhas, sem trava; pagina web sai do plano (D-38)` |
| P3 | `matrix.rs`, `ray.rs`, `groups.rs`, `object.rs`, `patterns.rs`, `docs/` | `Passo 3, P3: nao inverte a matriz identidade` |
| P4 | `world.rs`, `docs/` | `Passo 3, P4: sem raio de sombra quando a luz esta atras da superficie` |
| depois da P4 | `tests/speed_guard.rs`, `docs/`, `CLAUDE.md` | `Passo 3: testes de subgrupo, ultima linha da matriz e luz na altura exata (D-43)` |
| P5a | as seis formas, `object.rs`, `tests/speed_guard.rs`, `docs/`, `CLAUDE.md` | `Passo 3, P5a: as formas entregam cada t sem lista, com o mesmo resultado (D-35)` |
| P5b | `object.rs`, `groups.rs`, `intersection.rs`, `world.rs`, `docs/` | `Passo 3, P5b: uma lista de acertos por raio, sem copiar o objeto` |
| depois da P5b | `tests/speed_guard.rs`, `docs/`, `CLAUDE.md` | `Passo 3: testes das tampas, do triangulo pelas duas faces, do vidro no mesmo t e do grupo misto (D-46)` |
| P6 | `bounds.rs`, `groups.rs`, `intersection.rs`, `world.rs`, `tests/shadow_nan.rs`, `docs/` | `Passo 3, P6: a sombra para no primeiro acerto valido (D-34)` |
| depois da P6 | `tests/speed_guard.rs`, `docs/`, `CLAUDE.md` | `Passo 3: testes da sombra na luz, no ponto, na folga, no NaN e na conferencia da malha (D-49)` |
| P7 | `matrix.rs`, `docs/` | `Passo 3, P7: inversa com as mesmas contas, sem repetir` |
| P8 | `Cargo.toml`, `docs/` | `Passo 3, P8: compilacao com LTO e uma unidade so (D-28)` |
| depois da P8 | `tests/speed_guard.rs`, `docs/`, `CLAUDE.md` | `Passo 3: teste do limite perto de zero da inversa, nos dois lugares (D-51)` |
| P9 | `tools/ruler-baseline.json`, `CLAUDE.md`, `docs/` | `Passo 3, P9: fechamento, com o tempo do codigo e o do compilador` |

## Critério de pronto
- `cargo test --locked`: 262 passam. `node --test tools/ruler/measure.test.js`: 22 passam.
- `node tools/enki/gate-run.js`: saída 0, com 12 `identica`, em cada parada.
- `git diff --stat e2309d3 --` com os congelados, `caps/`, `README.md`, `Cargo.lock`, os `.obj` e `tools/ruler/` sai vazio.
- Cada parada de P2 a P8 tem o ganho acima do piso, medido em rodízio; a P5a só não pode piorar mais de 3%, com a exceção da D-45.
- A contagem da malha bate com a tabela.
- O fechamento mostra o tempo com e sem a compilação.
- `node tools/ruler/history.js`: 0 misturados.
- CI verde em todos os jobs, em Linux e Windows, conferido com `ci-green.js`.

## O que o portão mede
As 12 cenas, em pixels, contra as referências do passo 2.

**Não enxerga:** tempo; a cor antes de virar 0 a 255; sombra de malha atrás da lâmpada (casos 1 e 2); `t` NaN (casos 6, 8 e 9); formas em grupo (caso 7); o Linux, antes do CI.

## Riscos

| Risco | Como aparece | O que se faz |
|---|---|---|
| A compilação muda um pixel no Linux: seno, tangente e potência [leitura] | jobs `regua` ou `sistemas` vermelhos | erro grave: para; a P8 está sozinha num commit e pode ser desfeita |
| A P5a, sozinha, fica mais lenta: a lista das formas cresce de outro jeito, e o tempo não foi medido | rodízio | acima de 3%, para e mostra |
| O passo 4 muda a sombra e desfaz parte do ganho da P6 (D-36) | a medida nova, no passo 4 | o passo 4 mede o tempo final de novo |
| O ganho de uma parada sai abaixo do piso | rodízio | para e mostra, antes do commit |
| Outro programa na máquina atrapalha a medida | o controle varia mais que o normal | repetir o bloco |

## O menor tamanho
**Ficou de fora:** as mudanças A a G do relatório; as inversas que sobram (D-33); acelerar o PNG e a leitura das malhas; apagar o caminho antigo; um medidor de tempo no repositório.
