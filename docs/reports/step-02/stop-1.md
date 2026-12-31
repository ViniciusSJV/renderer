# Passo 2, Parada 1: o R1 da câmera

**Data:** 2026-12-30. **Estado:** validada em 2026-12-30, com a D-24.
**Escopo:** só a P1 da [spec](../../plan/spec-02-camera.md). Não começaram: a P2 (zoom) e a P3 (referências). Nenhuma referência foi gravada.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Resumo
- **Nada grave nem médio.** O portão e o revisor não acharam nada fora do previsto.
- **O que ainda está errado, de propósito:** o zoom, que é a P2. As imagens desta parada são intermediárias.
- **Um ponto fraco:** uma câmera girada para o lado só é coberta pelo teste da matriz do livro. É a decisão 1, na seção 9.
- **O que bateu:** 217 testes; portão com saída 0; as 9 cenas `diferente`; `cap4`, `cap5` e `cap6` com 0 pixel; os 12 hashes e as 12 porcentagens iguais ao previsto.

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Ramo e commit | `enki`, `37b561d` | iguais |
| Árvore | limpa | limpa |
| Remoto | sem commit novo | nada novo depois do `git fetch` |
| Ferramentas | Rust 1.98.1 | Rust 1.98.1, Node 24.19.0 |
| Linha de base | 12 `identica` | 12 `identica` |

## 3. O que mudou

| Onde | O que mudou |
|---|---|
| `src/transformations.rs:18` | `-forward.x` virou `-forward.y` na segunda posição. É a única linha de código que muda |
| `src/transformations.rs:68` | o teste da matriz espera os valores do livro, com as 5 casas publicadas |
| `src/transformations.rs:90` | teste novo: profundidade com a câmera inclinada |
| `src/transformations.rs:105` | teste novo: câmera reta para baixo |
| `src/camera.rs:357`, `:397` | os dois hashes da spec, com o comentário da origem, do que provam e do que não provam |

## 4. Previsão e resultado
- **Previsão:** [forecast-p1.json](forecast-p1.json), sha256 `36d3f417fdb9aed199ed4251dc2643f222b581f30fdb6ca3559b26ee9486ac14`, escrita às 23:46:59, antes de mudar o código. Os hashes são os da spec.
- **Fora da previsão:** nada.

| Cena | Categoria | % prevista | % obtida | Hash previsto | Hash obtido |
|---|---|---:|---:|---|---|
| `cap4` | identica | 0 | 0,00 | `1a0d9527d7c5` | `1a0d9527d7c5` |
| `cap5` | identica | 0 | 0,00 | `532139b29cd3` | `532139b29cd3` |
| `cap6` | identica | 0 | 0,00 | `b5c787b01ea4` | `b5c787b01ea4` |
| `cap7` | diferente | 33,66 | 33,66 | `9dda5eca745e` | `9dda5eca745e` |
| `cap9` | diferente | 22,74 | 22,74 | `e703d7c66342` | `e703d7c66342` |
| `cap10` | diferente | 33,13 | 33,13 | `e272da9fa23e` | `e272da9fa23e` |
| `cap11` | diferente | 28,57 | 28,57 | `4869601bde74` | `4869601bde74` |
| `cap12` | diferente | 20,18 | 20,18 | `fe2e28b61240` | `fe2e28b61240` |
| `cap13` | diferente | 31,67 | 31,67 | `6c532c2d29a2` | `6c532c2d29a2` |
| `cap14` | diferente | 61,76 | 61,76 | `7059defbb30c` | `7059defbb30c` |
| `cap15` | diferente | 19,94 | 19,94 | `33edc3073a26` | `33edc3073a26` |
| `cena_video` | diferente | 67,94 | 67,94 | `1d89358f589f` | `1d89358f589f` |

Os 12 hashes foram comparados com os 64 caracteres. Tudo [verificado].

**Portão:** `node tools/enki/gate-run.js --forecast docs/reports/step-02/forecast-p1.json`, saída 0, APROVADO, medida nova, feita com o código do commit proposto. [verificado]
- Fontes: sha256 `1eb993e222c728af7e2513b13411393f23cb680c0e18fbe259a3748c20185179`.
- Dois avisos, esperados: nenhuma cena `quebrou` nem `instavel`.
- As cenas foram medidas duas vezes nesta sessão, antes do revisor e no portão final, com os mesmos 12 hashes.

## 5. Testes
- `cargo test --locked`: 217 passam, 0 falham. Eram 215. [verificado]
- `node --test tools/ruler/measure.test.js`: 22 passam, 0 falham. [verificado]
- **Sem a correção,** com os testes já trocados: 5 falham e 212 passam, os mesmos 5 da previsão. [verificado]

| Teste | Sem a correção | Com a correção |
|---|---|---|
| matriz do livro | falha: terceira linha `-0,35857 -0,35857 -0,71714 2,86855`, no lugar de `-0,35857 0,59761 -0,71714 0` | passa |
| profundidade inclinada | falha: -1,8 no lugar de -5 | passa |
| reto para baixo | falha: a matriz não tem inversa | passa |
| `render_preserves_complete_reflective_scene` | falha: `5be617744dc1` no lugar de `3a245800d8a3` | passa |
| `external_scene_render_is_visually_stable` | falha: `f8f450596cf9` no lugar de `f95d2f3a78cf` | passa |

**Testes antigos que mudaram de expectativa:** três, o da matriz e os dois de hash, aprovados pela pessoa em 2026-12-30 na spec, na D-19 e na D-21.

## 6. Achados fora da spec
Nenhum defeito novo no código. O estado ainda aponta `src/transformations.rs:78` como o teste que protege o R1; isso sai do estado depois do "validado".

## 7. Limites
- Esta sessão mediu só no Windows. A pessoa mediu no Linux, fora daqui, com os hashes previstos (está no estado). A prova é o CI, depois do push.
- **O zoom continua errado** quando a câmera inclina: é a P2.
- O portão vê que as 9 imagens mudaram, não que ficaram certas. A posição se confere na P3.
- `cap12` e `cap13` têm prova mais fraca: o hash previsto veio da correção numa cópia, não da matriz por ângulos (spec, "Previsão das 12 cenas").
- Com este commit sozinho, a régua do CI ficaria vermelha, porque as referências só mudam na P3. Por isso os commits sobem no mesmo push.

## 8. Revisão separada
Feita por outro agente, que não participou da mudança e trabalhou em cópias. **Nenhum achado grave ou médio,** então não houve segunda leitura.

| Achado | Gravidade | O que fiz |
|---|---|---|
| O comentário em `src/transformations.rs:88` dizia que o erro não aparecia "com a câmera reta"; isso só vale olhando ao longo de z | baixa | corrigi o comentário; depois, testes e portão rodaram de novo |
| `src/camera.rs` está com fim de linha do Windows na pasta de trabalho | baixa | nada: já estava assim antes da mudança, e o Git iguala no commit |
| O estado ainda cita a linha `:78` como o teste que protege o erro | texto | fica para depois do "validado" |
| A prova do `cap12` é mais forte do que o relatório diz | texto | registrado abaixo |
| O `out/gate.md` era da rodada antiga quando ele olhou | texto | resolvido: o portão rodou depois |

**Casos que ele montou**

| Caso | Esperado | Obtido |
|---|---|---|
| Os dois hashes de teste, refeitos pela conta por ângulos | os da spec | iguais, com os 64 caracteres |
| 200 mil câmeras sorteadas, contra uma conta própria | o raio central passa pelo alvo | maior erro 7,1e-15 |
| Para baixo com `up` z ou x; para cima com `up` z | não quebra | certo; os três quebravam antes |
| Para os dois lados em x; inclinada para cima e para baixo; `up` de tamanho 1000 ou invertido | olhar certo | certo |
| Sete erros postos de propósito na conta | algum teste falha | os sete foram pegos |
| Olhar paralelo ao `up`, `from` igual a `to`, `up` zero | quebra, limite da spec | quebra, antes e depois |
| Portão com a previsão, numa cópia | saída 0 | saída 0 |

Nenhum virou teste nesta parada: todos passaram, e a spec fixa 217. A decisão 1 trata disso.

**Alarmes falsos, descartados por ele:**
- a matriz nova deixa de ter inversa em dois ângulos muito perto do `up` (0,17 e 0,175 grau) em que a antiga tinha; cabe no limite "olhar paralelo ao `up`", e nenhuma cena chega perto;
- o hash do `cap13` pela conta por ângulos difere em 1 pixel, como a spec já diz;
- a tolerância do teste do livro: o arredondamento erra até 5e-6, e o limite é 1e-5;
- medida velha em `out/`: a data e os hashes mostram que era a nova.

**Onde ele discorda:** a spec registra 2380 pixels de diferença no `cap12` pela conta por ângulos. Na versão dele deu 0 pixel e o hash previsto. O `cap12` da P1 teria, então, prova independente. Conferido por ele, não repetido por mim.

**Ele não conferiu:** o Linux e o CI, se as imagens estão certas no olho e a página pública com os valores do livro.

## 9. Decisões que dependem de você
### Decisão 1. Um teste a mais na P2, com a câmera girada
- **O que é:** nas 9 cenas da régua que usam a câmera, ela fica em x = 0 e olha para x = 0. Se alguém estragar a parte x do olhar, só o teste da matriz do livro avisa, e a P2 vai mexer nesse teste.
- **Analogia:** a porta tem uma fechadura só, e vamos trocá-la. Vale pôr a segunda antes.
- **Opções:**
  - (a) um teste na P2: numa câmera girada e inclinada, o raio do centro passa pelo alvo. Custo: a spec passa de 220 para 221 testes.
  - (b) deixar como está. Custo: só um teste vigia essa parte.
- **Recomendo (a).** Não impede validar a P1.
- **Decidido:** (a), pela pessoa, em 2026-12-30 (D-24).

## 10. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `src/transformations.rs:18` | `-forward.x, -forward.y, -forward.z` | a câmera usa as três partes do olhar |
| `src/transformations.rs:78-80` | os 12 números iguais aos da tabela do livro, na spec | o teste vem do livro, não do código |
| `src/camera.rs:353-355` e `:394-396` | a origem do valor, o que prova e o que não prova | é o comentário pedido na D-21 |
| `src/camera.rs:357` e `:397` | os dois hashes da coluna P1 da spec | o esperado não foi trocado pelo obtido |
| a tabela da seção 4 | previsto e obtido iguais nas 12 linhas | só mudou o que se esperava |

**Conferido, não precisa refazer:** referências, linha de base e `.obj` com o mesmo hash de antes; congelados, `caps/`, README e ferramentas sem mudança; `history.js` com 162 commits e 0 misturados. [verificado]

## 11. Para o fechamento
- O último resultado dos testes no `CLAUDE.md` ainda diz 215; a spec deixa esse arquivo para a P3.
- **Antes da P2:** guardar as 12 imagens desta medida, para comparar uma parada com a outra.

## 12. Tempo
Cerca de 10 minutos, das 23:46 às 23:56, com pouco mais de 5 da revisão separada.

## 13. Commit proposto
Arquivos: `src/transformations.rs`, `src/camera.rs`, `docs/reports/step-02/` e `docs/plan/`.
```
Passo 2, P1: camera usa a direcao certa do olhar (R1), com o teste igual ao livro
```
Validada pela pessoa. O push espera o seu pedido.
