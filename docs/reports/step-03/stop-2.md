# Passo 3, Parada 2: pintar sem trava

**Data:** 2026-12-31. **Estado:** validada em 2026-12-31.
**Escopo:** só a P2 da [spec](../../plan/spec-03-speed.md). A P3 não começou.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Resumo
**O que preocupa**
**As decisões da seção 9 foram tomadas, todas (a), e o que elas mudaram está na seção 13.** Os dois primeiros pontos abaixo foram corrigidos lá.
- **Um caso piorou na primeira rodada:** se largura x altura estoura 64 bits, a P1 quebrava; a P2 terminava calada e gravava uma imagem errada.
- **Tirar o `max(1)` da largura 0 não é pego** por nenhum dos 237 testes nem pela régua. O código estava certo; faltava a proteção (decisão 2).
- **A `cena_video` ficou cerca de 1% mais lenta** (mediana +1,1%), dentro do piso de 3% e do previsto. A variação da máquina é quase do mesmo tamanho.
- **Só Windows.** O Linux aparece no CI, depois do push.

**O que está bom:** `librarian_measure` 46% mais rápida; 12 `identica`; 237 testes; contagem igual à da spec; largura 0 e altura 0 como antes.

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Ramo e commit | `enki`, `3a33412` | iguais |
| Árvore | limpa | limpa |
| CI de `3a33412` | verde | verde nos 6 jobs, run 53043055459, conferido com `ci-green.js` |
| Ferramentas | Rust 1.98.1 | Rust 1.98.1, Node 24.19.0 |

Tudo [verificado].

## 3. O que mudou

| Arquivo | O que mudou |
|---|---|
| `src/camera.rs` | `render` pinta por linhas, em paralelo; saíram o `Mutex` e o `cartesian_product` |
| `src/canvas.rs` | função nova `par_rows_mut`, só para dentro do projeto, que entrega as linhas da tela |

Diferenças para o protótipo: `par_rows_mut` é `pub(crate)`, e não `pub`; os comentários levam a origem (D-11). Sem `with_max_len`.

## 4. Previsão e resultado
- **Previsão:** [forecast-p2.json](forecast-p2.json), 18:52, sha256 `e1918784cfdc150cd34f65efc83067a01a880368c826aed8aea4f31af7a587a5`, escrita antes de mudar `src/`.
- **Testes:** `cargo test --locked`: 237 passam, 0 falham, 0 ignorados, sem avisos. [verificado]
- **Portão:** `node tools/enki/gate-run.js`, sem previsão, depois da revisão: saída 0, APROVADO, 12 `identica`, medida nova. Fontes: sha256 `6d85ac2ba622...`. Dois avisos esperados: nenhuma cena `quebrou` nem `instavel`. Antes da revisão, numa cópia, o mesmo resultado. [verificado]
- **Fora da previsão:** nada nas imagens, nos testes, na contagem e no tempo. O caso acima de 64 bits não estava previsto.
- **Contagem da malha 64x64,** com o contador do Librarian, P1 e P2 lado a lado: os 8 números iguais entre si e aos da spec. As duas imagens têm o mesmo sha256 `640dc34ef3e5...`. [verificado]

| Inversas | Grupos | Caixas | Objetos em grupo | Triângulos | `is_shadowed` | `shade_hit` | `color_at` |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 527966 | 321274 | 321274 | 186522 | 186522 | 5694 | 5694 | 5853 |

## 5. Erros replantados
Um por vez, em cópias da P2, com os 237 testes. [verificado]

| Erro | Troca | Falham | Quem pega: mensagem |
|---|---|---:|---|
| Sobra de linhas não pintada, em blocos de 8 | `camera.rs`: `.take(self.vertical_size / 8 * 8)` nas linhas | 1 | tamanhos: `1x1, pixel 0,0` |
| Último pixel de cada linha não pintado | `camera.rs`: `.take(self.horizontal_size - 1)` nos pixels | 3 | tamanhos: `1x1, pixel 0,0`; os 2 hashes de `camera.rs` |
| `x` e `y` trocados | `camera.rs`: `ray_from_pixel(y, x)` | 3 | tamanhos: `1x7, pixel 0,1`; os 2 hashes |
| Linhas de baixo para cima | `camera.rs`: `self.vertical_size - 1 - y` | 3 | tamanhos: `1x7, pixel 0,2`; os 2 hashes |
| Pedaços do tamanho da altura | `canvas.rs`: `self.height.max(1)` | 3 | tamanhos: `1x7, pixel 0,1`; os 2 hashes |
| Largura 0 sem o `max(1)` | `canvas.rs`: `self.width` | **0** | **ninguém;** só a conferência da seção 6 |

## 6. Largura 0 e altura 0
Programa descartável, o mesmo na P1 e na P2: 20 tamanhos, com 1, 2, 24 e 64 threads, comparando os bits das cores, o PPM e o PNG. [verificado]

| Imagem | Hoje (P1) | Depois (P2) |
|---|---|---|
| largura 0 ou altura 0, `render` | termina, com a tela vazia | igual |
| a mesma, em PPM | só o cabeçalho, 11 bytes | igual |
| a mesma, em PNG | quebra: `Zero width not allowed` ou `Zero height not allowed` | igual; muda só o número da linha na mensagem, de `canvas.rs:132` para `:139` |

- Os outros 15 tamanhos, de 1x1 a 1000x1 e 1x1000, saem com os mesmos bits, PPM e PNG.
- Sem o `max(1)`, a largura 0 passa a quebrar já no `render`: `chunk_size must not be zero`.

**O que piora, fora do zero** (achado do revisor, reproduzido por mim): se largura x altura estoura 64 bits, a P1 quebrava no `render`; a P2 termina calada. `cena_video saida.png 4611686018427387906 4611686018427387906` dá erro na P1 e, na P2, saída 0 e um PNG de 2x2. A conta dá a volta em `src/canvas.rs:17`, que não mudou; o código antigo esbarrava nisso por acaso. [verificado]

## 7. Revisão separada
Outro agente, em cópias, sem ter participado da mudança. O que segue foi executado **por ele**, menos o achado A, que também reproduzi.

**Procede**

| | Achado | O que fazer |
|---|---|---|
| A | Largura x altura que estoura 64 bits: antes quebrava, agora termina com imagem errada, sem aviso | decisão 1, seção 9 |
| B | Imagem com menos linhas que threads não usa todas: 20000x1 usava 24 e passa a usar 1; 4000x5 usa 5 | limite do desenho validado; imagem igual |
| C | Quando o render quebra, a mensagem e o lugar são os mesmos, mas ela se repete mais (1 thread, tudo NaN em 40x40: de 2 para 16 vezes) e o programa demora mais a desistir com poucas threads | limite; o resultado não muda |
| D | Largura 0 sem o `max(1)` continua sem teste. Pôr (0,0), (0,5) e (5,0) no teste dos tamanhos pega, e a contagem segue 237 | decisão 2, seção 9 |

**Tentou e não procede**
- 1666 tamanhos (todos de 1x1 a 40x40, sorteados até 300x300, e tiras como 1x20000, 20000x1 e 65537x1), pixel a pixel contra a conta em série: 0 errados, com 24 threads e com uma só.
- Pools de 1 a 300 threads, render dentro de render, 16 ao mesmo tempo: 716 renders por versão, um só hash, sem travar.
- 0 com número enorme: o `render` e o PNG se comportam como antes. O PPM de 0 por um número enorme passa de 10 s nas duas versões: defeito antigo.
- 1 por um número enorme: `capacity overflow` nas duas.
- Campos públicos da câmera e da tela alterados depois de criados; cor NaN; profundidade de reflexo 0 e 1: iguais nas duas.

**Erros que ele plantou:** seis. Quatro passam pelos 237 testes, e outra conferência os pega: profundidade fixa em 4, só as 64 primeiras linhas e `y % 256` mudam o `cap15` na régua; pixel calculado duas vezes dobra o `color_at` da malha. O `max(2)` cai no teste dos tamanhos. `par_chunks_exact_mut` também passa, mas não é erro: a tela é sempre múltiplo da largura.

**Onde discordou do relatório:** faltavam A, B e C; a etiqueta [verificado] juntava lido e executado (separados na seção 10); "11 bytes" vale para tamanhos de um dígito; a passagem ainda citava o passo 6 (corrigida).
**Não conferiu:** tempo, o portão oficial, 11 das 12 cenas, o CI e o Linux.
**Corrigido depois dele:** só documentos. `src/` é o mesmo que ele leu.

## 8. Tempo
Ryzen 9 9900X, 24 threads, Windows 11, Rust 1.98.1. Gravação pausada, revisor encerrado, uma medida por vez, 5 rodadas em rodízio com a ordem invertida a cada rodada. `render_ms`, em ms. [verificado]

| Cena | Versão | As 5 rodadas | Mediana | Total: mediana | Diferença contra a P1: mediana (menor a maior) |
|---|---|---|---:|---:|---:|
| `cena_video` 1920x1080 | P1 | 7493 7477 7458 7506 7481 | 7481 | 7688 | |
| | P1, controle | 7512 7467 7517 7493 7452 | 7493 | 7699 | -0,1% (-0,4 a +0,8) |
| | **P2** | 7524 7577 7436 7586 7647 | 7577 | 7783 | **+1,1%** (-0,3 a +2,2) |
| `librarian_measure` 3840x2160 | P1 | 4147 3968 4201 4149 4226 | 4149 | 4292 | |
| | P1, controle | 4182 4180 4140 4245 4158 | 4180 | 4296 | +0,8% (-1,6 a +5,3) |
| | **P2** | 2326 2209 2241 2240 2192 | 2240 | 2353 | **-46,0%** (-48,1 a -43,9) |

- **Pisos:** `librarian_measure` -46,0%, contra -40%: passa. `cena_video` +1,1%, contra +3%: passa.
- **Regra da D-29:** a `librarian_measure` foi mais rápida nas 5 rodadas.
- Previsto: -48% e +1,5%. Os PNG das três versões são iguais em todas as rodadas.

## 9. Decisões (respondidas: (a) em todas)

### Decisão 1. Tamanho que estoura 64 bits
- **O que é:** com lados absurdos, a conta do total de pixels dá a volta, como um hodômetro que passa do máximo e volta ao zero. Antes o programa quebrava por acaso; agora grava uma imagem de 2x2 sem avisar.
- **Opções:** (a) conferir a conta em `Canvas::new`, uma linha que quebra com mensagem clara; pede testes, revisão dessa linha e portão de novo. (b) Aceitar como limite conhecido.
- **Recomendo (a),** ainda na P2: o erro calado nasceu aqui, e nenhuma imagem deve mudar [previsão].

### Decisão 2. Teste da largura 0
- **O que é:** pôr (0,0), (0,5) e (5,0) no teste dos tamanhos, em `tests/speed_guard.rs`. Em cópia, o revisor viu passar hoje e falhar sem o `max(1)`. Continuam 237 testes.
- **Opções:** (a) entra na P2, com sua autorização, porque `tests/` está fora do combinado. (b) Fica de fora.
- **Recomendo (a).**

### Decisão 3. O `CLAUDE.md`
- **O que é:** ele ainda cita a página no objetivo (`CLAUDE.md:6`) e nos limites (`:11`), congela `src/scene.rs` "até o passo 6" (`:49`) e fala em passos "de 1 a 6" (`:54`). Não mexi: não estava na sua lista de arquivos.
- **Opções:** (a) tirar a página, trocar para "de 1 a 5" e deixar `src/scene.rs` congelado sem prazo. (b) Deixar como está.
- **Recomendo (a),** no mesmo commit.

### Decisão 4. Os defeitos que eram só do passo 6
- **O que é:** objeto muito pequeno (escala 0.02) quebra o programa; e a conta que gera cor NaN ou infinita. Você só falou dos que eram "5 e 6". No estado, estão como "a pessoa decide".
- **Opções:** (a) sem passo, como limite conhecido. (b) No passo 5.
- **Recomendo (a).** A câmera espelhada em relação ao three.js só pesava na página; anotei "nenhum".

## 10. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `src/camera.rs:93-103` | nenhum `Mutex`; `par_rows_mut` | a tela não é mais travada |
| `src/canvas.rs:33-37` | `self.width.max(1)` | a largura 0 continua vazia, sem quebrar |
| `git status` | só `src/camera.rs`, `src/canvas.rs`, `tests/speed_guard.rs`, `CLAUDE.md` e `docs/` | nada fora do combinado mudou |
| [D-38](../../plan/decisions/step-03.md#d-38), [plano](../../plan/plan.md) e [estado](../../plan/status.md) | a página fora, a câmera como limite, os quatro erros só no 5 | a sua decisão está escrita como você deu |

**Executado por mim:** testes, os seis erros replantados, os tamanhos da seção 6, o caso de 64 bits, a contagem, o portão, o tempo e o CI de `3a33412` (consulta).
**Executado só pelo revisor:** o resto da seção 7.
**Só lido:** o protótipo e quem usa `Canvas` e `render`. **Ninguém conferiu:** o Linux.

## 11. Tempo gasto
Das 18:52 às 19:08, cerca de 16 minutos, com 5 do revisor, 3 de medida e a espera pela pausa.

## 12. Commit proposto
Arquivos: `src/camera.rs`, `src/canvas.rs`, `tests/speed_guard.rs`, `CLAUDE.md` e `docs/`.
```
Passo 3, P2: cada thread pinta as proprias linhas, sem trava; pagina web sai do plano (D-38)
```
Validado pela pessoa em 2026-12-31. O push espera o pedido dela.

## 13. Segunda rodada: a imagem grande demais e a largura 0
Pedida pela pessoa em 2026-12-31 ([D-39 a D-41](../../plan/decisions/step-03.md#d-39)). As linhas citadas nas seções 2 a 8 são as da primeira rodada; `src/canvas.rs` desceu 3 linhas.

**O que mudou**
- `src/canvas.rs:14-16`: `Canvas::new` quebra com `imagem grande demais: L x A pixels` quando a conta estoura 64 bits.
- `tests/speed_guard.rs`: um teste novo para isso, e (0,0), (0,5) e (5,0) no teste dos tamanhos. São 238 testes; a spec passa a 238 e, da P6 em diante, 240.
- `CLAUDE.md`: a página saiu, "de 1 a 5", `src/scene.rs` sem prazo, e a linha dos testes com 238.

**A prova,** em cópias, em debug e em release [verificado]

| Proteção tirada | Passam | Falha | Mensagem |
|---|---:|---|---|
| a conferência da conta | 237 | só o teste novo | debug: `attempt to multiply with overflow`; release: `test did not panic as expected` |
| o `max(1)` | 237 | só o dos tamanhos | `chunk_size must not be zero` |
| nenhuma | 238 | nenhum | |

- **Testes:** 238 passam, 0 falham, no projeto e em release, em cópia. Os da régua: 22 passam. [verificado]
- **Portão,** sem previsão: saída 0, APROVADO, 12 `identica`, medida nova. Fontes: sha256 `e4ba4d193900...`. [verificado]
- **Tempo:** não medido de novo, por decisão da pessoa: a conta roda uma vez por imagem.

**Revisor separado,** só nessas linhas: nenhum defeito nelas. Três pontos que procedem, todos antigos:
1. a mensagem clara só cobre a conta que estoura. Se a conta cabe em 64 bits mas a memória não, a mensagem continua a genérica do Rust, `capacity overflow` ou `memory allocation ... failed`;
2. com lado 0, o `render` sai vazio, mas o PNG quebra. O comentário do teste dizia "a imagem sai vazia" e podia enganar: **corrigi o comentário** e rodei os 238 testes de novo;
3. o PPM de 0 por um número enorme não termina em 10 s.

**Não procede, tentado por ele:** 7 pares que estouram, todos com a mensagem certa; zero com número enorme; tamanho normal alterado; teste que passa sem a correção. **Não conferiu:** Linux e sistema de 32 bits.

A pessoa condicionou o "validado" a o revisor não achar nada que proceda. Como achou, a sessão parou antes do commit. Em 2026-12-31 a pessoa aceitou os três pontos como estão e deu o "validado".
