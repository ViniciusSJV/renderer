# Passo 3, Parada 1: os testes que faltam

**Data:** 2026-12-31. **Estado:** validada em 2026-12-31.
**Escopo:** só a P1 da [spec](../../plan/spec-03-speed.md): `tests/speed_guard.rs`. A P2 não começou.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Resumo
- **Nove erros continuam passando pelos testes e pela régua.** Nenhum muda pixel nas 12 cenas nem na `cena_video` em 1920x1080. Cada um virou atenção do revisor na parada certa, escrita na spec (seção 9). [verificado]
- **Corrijo o que eu disse na primeira rodada.** O 13º erro só foi pego porque o plantei de outra forma. Na forma do revisor, ele passava pelos 228 testes (seção 8).
- **As 9 conferências não passaram por um segundo revisor.** A prova delas é cada erro plantado que as faz falhar.
- **O que bateu:** 237 testes no código de hoje; os 10 e os 13 erros pegos com o arquivo final; protótipo com 237 até a P5b e 239 da P6 à P8; portão com saída 0 e 12 `identica`; `src/` sem mudança.

A parada teve duas rodadas: os 7 testes da spec e, depois da D-37, mais 9 conferências.

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Ramo e commit | `enki`, `387e27a` | iguais |
| Árvore | limpa | limpa |
| Remoto, depois do `git fetch` | sem commit novo | `origin/enki` em `e2309d3` |
| Ferramentas | Rust 1.98.1 | Rust 1.98.1, Node 24.19.0 |

Tudo [verificado].

## 3. O que mudou

| Arquivo | O que mudou |
|---|---|
| `tests/speed_guard.rs` | novo, com 16 testes: os 7 da spec e os 9 da D-37 |
| `docs/plan/` | D-37, contagem da spec em 237 e 239, casos 10 a 18 e atenções do revisor |
| `CLAUDE.md` | a linha dos testes, autorizada pela pessoa |

Diferenças para o arquivo ensaiado, em `documentation-03/prototype/`:
- **O teste do NaN confere a causa.** O do ensaio aceitava qualquer quebra. Agora cada mundo é montado duas vezes e só um número muda: com NaN tem de quebrar, com -5 não pode; e a mensagem tem de ser a da ordenação, de hoje, ou a da P6.
- O teste da inversa exige mais de 450 matrizes conferidas; antes, pular todas passaria.
- Linhas quebradas, nomes por extenso e comentários com a origem (D-11).

## 4. Previsão e resultado
- **Previsões,** escritas antes de rodar e fora do portão:
  - [forecast-p1.json](forecast-p1.json), 17:53, sha256 `a25cb9988457bf450ba71b64ce0ae2209097169de31f53c23788645675d3be00`;
  - [forecast-p1b.json](forecast-p1b.json), 18:29, sha256 `95306b3df33429ce57c8eb428005de5e0e2aab1244dd2320f498dc3dc3104d61`.
- **Testes:** `cargo test --locked`: 237 passam, 0 falham, 0 ignorados, sem avisos. Eram 221. Também passam em `--release`, em cópia. `node --test tools/ruler/measure.test.js`: 22 passam. [verificado]
- **Portão:** `node tools/enki/gate-run.js --again`, sem previsão: saída 0, APROVADO, 12 `identica`, medida nova. Fontes: sha256 `2ad254a5f907...`, o mesmo do passo 2. [verificado]
- **Protótipo, em cópias** [verificado]:

| Etapa | Passam | Falham |
|---|---:|---:|
| P2, P3, P4, P5a, P5b | 237 em cada | 0 |
| P6, P7 (com os 2 testes da P6) | 239 em cada | 0 |
| P8, em `--release`, com a compilação nova | 239 | 0 |

- **Onde as previsões erraram:** na primeira, a contagem de testes antigos dos erros 4 e 8 (seção 5). Na segunda, nada: os 17 erros saíram como previsto, menos a dúvida de o R7 mudar o `cap12`, que não muda.

## 5. Os 10 erros replantados
Um por vez, numa cópia de `387e27a`, no código de hoje, replantados nas duas rodadas; a última, com o arquivo final (sha256 `208c37a7ff10...`). Nada foi reaproveitado de ontem. O roteiro confere que cada troca aconteceu, que todos os testes rodaram e que a cópia voltou ao original. [verificado]

"Falham" conta os 7 testes e os antigos; as mensagens são da primeira rodada. A última coluna é o que as 9 conferências somam.

| Erro | Troca | Falham | Quem pega: mensagem | Conferências que também pegam |
|---|---|---:|---|---|
| 1. Empate com a ordem trocada | `intersection.rs:115`: inverte os empatados | 1 | empate: `Color { red: 0.0, green: 0.0, blue: 1.0 } is not equivalent to Color { red: 1.0, ...` | objeto e grupo |
| 2. Transform do grupo ignorado | `groups.rs:88`: usa o raio sem transformar | 3 | malha no mundo: cor preta em vez de vermelha; 2000 raios: `raio 2, left: true, right: false`; NaN: `malha com transform: o NaN foi calado` | quase identidade; escala |
| 3. Grupos não fazem sombra | `world.rs:99`: mundo sem grupos | 4 | malha no mundo: `malha entre o ponto e a luz`; 2000 raios: `raio 6, left: false, right: true`; NaN: `malha com transform: o NaN foi calado`; plano em grupo: `assertion failed: world.is_shadowed(...)` | escala; todo `t` na sombra |
| 4. Malha atrás da lâmpada faz sombra | `world.rs:102`: nos grupos, não olha a distância | 2 | malha no mundo: `malha depois da luz`; 2000 raios: `raio 2, left: true, right: false` | escala |
| 5. Luz atrás da superfície, limite errado | `world.rs:49`: limite 0,5 em vez de 0 | 2 | só testes antigos, os dois hashes de imagem de `camera.rs`: `left: "77be884f..." right: "23c71246..."` e `left: "585c9325..." right: "04a01563..."` | luz rente |
| 6. Normal suave trocada | `triangle.rs:79`: `v` e `w` trocados | 1 | triângulo suave: `Tuple { x: 0.0, y: 1.0, ... } is not equivalent to Tuple { x: 1.0, y: 0.0, ...` | nenhuma |
| 7. Inversa diferente no último bit | `matrix.rs`, `inverse`: multiplica por `1/determinant` | 1 | inversa: `matriz 0, linha 1, coluna 0, left: ...141865, right: ...141864` | conta congelada |
| 8. Inversa guardada fora de hora | `world.rs:30`: sempre usa a guardada | 7 | só testes antigos, 1 de `camera.rs` e 6 de `world.rs`: `index out of bounds: the len is 2 but the index is 2` | nenhuma |
| 9. Sombra cortada pela metade | `world.rs:102`: `distance / 2.` | 3 | malha no mundo: `malha quase na luz`; 2000 raios: `raio 6, left: false, right: true`; plano em grupo: `assertion failed: world.is_shadowed(...)` | escala; todo `t` na sombra |
| 10. Grupos do mundo ignorados | `world.rs:40`: não junta os grupos | 4 | malha no mundo: cor preta em vez de vermelha; 2000 raios: `raio 6, left: false, right: true`; NaN: `malha com transform: o NaN foi calado`; plano em grupo: `assertion failed: world.is_shadowed(...)` | escala; objeto e grupo; todo `t` na sombra |

**Onde a previsão errou:**

| Erro | Previsto | Obtido | Por quê |
|---|---|---|---|
| 4 | casos 1 e 2, e 3 testes antigos | casos 1 e 2, nenhum antigo | plantei só nas malhas. Se qualquer objeto atrás da lâmpada fizer sombra, dá a contagem prevista: 5 falham, 3 antigos |
| 8 | 6 testes antigos | 7 | a minha forma quebra o programa. Com a identidade no lugar da inversa que falta, dá 6 |

- A spec não guardou a troca exata de cada erro; por isso a tabela acima guarda.
- As duas formas alternativas rodaram só na primeira rodada.
- **O erro 8 não é pego por nenhum teste novo,** só pelos antigos, como a spec previa. O 5 agora é.

## 6. O NaN quebra por causa do NaN
Numa cópia, a ordenação passou a imprimir os dois números quando um deles é NaN. [verificado]

| Caso | O que a ordenação viu | Onde quebrou |
|---|---|---|
| esfera com transform NaN | NaN e NaN | `src/intersection.rs:115` |
| plano com transform NaN | 19 e NaN | `src/intersection.rs:115` |
| malha com transform NaN | NaN e NaN | `src/intersection.rs:115` |
| vértice NaN | NaN e NaN | `src/intersection.rs:115` |
| vértice NaN em caixa depois da luz | NaN e NaN | `src/intersection.rs:115` |

Os mesmos cinco mundos, com -5 no lugar do NaN, não quebram.

## 7. A inversa: de onde sai o esperado
- **Usei a cópia congelada da conta,** a de `387e27a`, escrita dentro do teste (`frozen_inverse`). Ela não chama nada de `src/matrix.rs`: recebe 16 números e devolve 16. O teste compara os bits em 500 matrizes, metade com a última linha 0 0 0 1.
- **Por que não valores fixos:** um hash só diria que mudou. A cópia diz a matriz, a linha e a coluna.
- **Bate com o código de hoje e com a P7 e a P8 do protótipo;** pega a troca do último bit, a soma em outra ordem e a expansão pela última linha. [verificado]
- **No Linux, os bits devem ser os mesmos** [leitura]: só há soma, subtração, multiplicação e divisão de `f64`, que têm resultado exato definido pelo padrão, e o Rust não junta contas por conta própria. O sorteio usa só inteiros e as mesmas contas. O CI prova.
- **O teste antigo, contra `cofactor()` e `determinant()`, fica:** confere que as funções públicas concordam entre si. Sozinho não bastava.

## 8. Os 13 erros, com o arquivo final
Doze são do revisor e um é meu, o da luz rente. As imagens não dependem dos testes, então a coluna da régua vale da primeira rodada. [verificado]

| Erro | Pelos 228 | Régua | Conferência que pega: mensagem |
|---|---|---|---|
| Identidade "quase igual" | passava | **não pega** | quase identidade: `left: 1.0` |
| Identidade conferida só na diagonal e na translação | passava | **não pega** | quase identidade: `5.0 is not equivalent to 3.0` |
| Normal sem normalizar na identidade | passava | **não pega** | quase identidade: `1.3038... is not equivalent to 1.0` |
| Raio normalizado em grupo com escala | passava | **não pega** | escala: `16.0 is not equivalent to 4.0` |
| Soma do determinante 3x3 em outra ordem | passava | **não pega** | conta congelada: `matriz 0, linha 1, coluna 3` |
| Sobra de linhas não pintada, em blocos de 8 | passava | 5 cenas | tamanhos: `1x1, pixel 0,0` |
| Sombra só da primeira luz | passava | 3 cenas | duas luzes: `red: 1.6049...` contra `1.0426...` |
| Para de olhar as luzes quando uma está atrás | passava | 3 cenas | duas luzes: `red: 0.1` contra `1.0426...` |
| Luz rente cortada, limite 0,001 | passava | 7 cenas | luz rente: `0` |
| `n1` e `n2` só com o acerto | passava | 4 cenas | vidro: vermelho no lugar de preto |
| Grupo ignorado se um objeto já foi acertado | passava | 2 cenas | objeto e grupo; todo `t` na sombra |
| Sombra decidida no primeiro acerto, mesmo depois da luz | passava | `cap13` | todo `t` na sombra: `vec![far, near]` |
| Sombra olha só o primeiro `t` | **pego** | 6 cenas | todo `t` na sombra: `vec![shape]` |

**O que tinha sido pego: "a sombra olha só o primeiro `t`".**
- **Quem pegou:** o teste dos 2000 raios.
- **Por que o revisor disse que escapava:** eram dois erros com o mesmo nome. Eu guardei só o primeiro `t` da **malha inteira**; se ele está atrás do ponto, a sombra some, e o teste vê. Ele guardou o primeiro `t` de **cada objeto**; um triângulo só tem um, então na malha nada muda.
- **Ele estava certo.** Plantei a forma dele: dos 237, só falha a conferência nova, ou seja, os 228 deixavam passar. A régua também pega, em `cap11`, `cap12`, `cap13` e `cap14`.

## 9. Os 17 erros que faltava refazer
Rodei todos: os 237 testes, as 12 cenas e a `cena_video` em 1920x1080. Cada cena rodou uma vez e foi comparada com a saída do código sem erro. O R13 foi plantado na P6 do protótipo, porque a caixa pulada só existe lá; os outros, no código de hoje. [verificado]

| Erro | Parada em risco | 9 conferências | Imagens |
|---|---|---|---|
| R1. Imagem de largura 0 quebra | P2 | **não** | iguais |
| R2. Transform do filho ignorado no grupo | P3, P5b, P6 | escala | iguais |
| R3. Transform do subgrupo ignorado | P3, P5b, P6 | **não** | iguais |
| R4. Tampas do cone testadas com o raio sobre a lateral | P5a | **não**; o `local_same.rs` pega | iguais |
| R5. Grupos antes dos objetos | P5b | objeto e grupo | iguais |
| R6. Ordenar antes de juntar os grupos | P5b | objeto e grupo; todo `t` na sombra | mudam `cap15` e `cena_video` |
| R7. `n1` e `n2` comparando só o `t` | P5b | **não** | iguais |
| R8. Subgrupos antes dos filhos | P5b | **não** | iguais |
| R9. Filhos ignorados se há subgrupos | P5b, P6 | **não** | iguais |
| R10. Objeto acertado dispensa os grupos na sombra | P6 | todo `t` na sombra | iguais |
| R11. Luz exatamente na malha faz sombra | P6 | **não** | iguais |
| R12. Ponto exatamente na malha faz sombra | P6 | **não** | iguais |
| R13. Caixa pulada sem folga | P6 | **não** | iguais |
| R14. Distância local contra a do mundo | P6 | escala | iguais |
| R15. Acertos negativos jogados fora | P5b | vidro | mudam `cap11`, `cap12`, `cap15` e `cena_video` |
| R16. Determinante pela última linha | P7 | conta congelada | iguais |
| R17. Inversa só quebra com determinante zero | P7 | **não** | iguais |

- **7 são pegos pelas conferências e 10 não.** Dos 10, o `local_same.rs`, obrigatório na P5a, pega o R4: o hash do cone fechado muda. Restam 9.
- **O R1 foi plantado como uma quebra direta com largura 0,** que é o efeito de fatiar a tela em pedaços de tamanho 0.
- **O R7 não tem como mudar imagem hoje** [leitura]: o render sempre pergunta pelo primeiro acerto com aquele `t`. O revisor deve olhar se a P5b mantém isso.

## 10. Revisão separada
Feita na primeira rodada, por outro agente, em cópia: 44 erros plantados, 15 pegos e 29 não. Doze dos 29 estão na seção 8 e 17 na seção 9.

**O que ele levantou e não procede, conferido por ele:**
- NaN quebrando por outro motivo: não; os cinco casos batem com a seção 6;
- teste dos 2000 raios dependendo da semente: passou com outras 150;
- seno e cosseno do Linux derrubando esse teste: passou com o ângulo variado no último bit;
- inversa pulando matrizes: confere as 500;
- arquivo temporário colidindo ou sobrando: não;
- resultado que varia: 40 execuções iguais, de 1 a 8 threads.

**Onde discordou do texto:** o comentário do topo dizia "8 passavam pelos 221 testes", número que depende da forma do erro 4. Tirei o número.

**Não conferiu:** Linux, portão, nove dos 10 erros, as 9 conferências no arquivo final e este relatório completo.

## 11. Limites
- **Só Windows.** O Linux aparece no CI, depois do push.
- **Os erros foram plantados no código de hoje.** O mesmo engano no código novo pode ter outra forma; por isso cada parada replanta os que tocam o lugar dela.
- **Não houve medida de tempo de render.**

**Executado por mim:** tudo das seções 4 a 9, menos o que está marcado [leitura]. **Só pelo revisor:** a lista do que não procede e os 15 erros que ele viu serem pegos.

## 12. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `git status` | `tests/speed_guard.rs`, `docs/` e `CLAUDE.md` | `src/`, `caps/`, referências e congelados não mudaram |
| `tests/speed_guard.rs`, `frozen_inverse` | só números; nenhuma chamada a `Matrix` | o esperado não sai do código testado |
| [D-37](../../plan/decisions/step-03.md#d-37) | o seu motivo e as suas condições | a decisão está escrita como você deu |
| [spec](../../plan/spec-03-speed.md), "Paradas" | 9 atenções do revisor, por parada | o que ninguém pega tem dono |

## 13. Tempo
Primeira rodada: cerca de 36 minutos, das 17:51 às 18:27, 11 deles do revisor. Segunda: das 18:28 às 18:40.

## 14. Depois do "validado"
`status.md` e `handoff.md` atualizados. Em "Para acompanhar", a pedido da pessoa, entraram os erros R3, R7, R8 e R9 da seção 9, ligados aos passos 5 e 6.

## 15. Commit proposto
Arquivos: `tests/speed_guard.rs`, `docs/` e `CLAUDE.md`.
```
Passo 3, P1: testes de malha, sombra, empate, inversa e NaN antes de acelerar (D-37)
```
Validado pela pessoa em 2026-12-31, que pediu também o push do ramo `enki`.
