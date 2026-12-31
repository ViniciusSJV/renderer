# Passo 2, Parada 2: o zoom da câmera

**Data:** 2026-12-31. **Estado:** validada em 2026-12-31, com a D-26.
**Escopo:** só a P2 da [spec](../../plan/spec-02-camera.md). Não começou: a P3 (referências). Nenhuma referência foi gravada.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Resumo
- **A spec tinha um erro, achado antes de mudar o código:** o teste do raio do centro (D-24) não falhava com a parte x do olhar estragada. A pessoa decidiu completar o teste (D-25). Detalhe na seção 6.
- **Um risco novo, achado pelo revisor:** com o olhar paralelo ao `up`, a P1 sempre quebrava nos casos testados; a P2 às vezes grava uma imagem torta, sem aviso. Nenhuma cena faz isso. É a decisão 1, na seção 9.
- **O que bateu:** 221 testes; as 9 cenas `diferente`; `cap4`, `cap5` e `cap6` com 0 pixel; os 12 hashes e as 24 porcentagens iguais ao previsto.

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Ramo e commit | `enki`, `17c65a4` | iguais |
| Árvore | limpa | limpa |
| Remoto | sem commit novo | nada novo depois do `git fetch`; ponta em `7c84b7f` |
| Ferramentas | Rust 1.98.1 | Rust 1.98.1, Node 24.19.0 |
| Imagens da P1 | os 12 hashes da P1 | iguais, com os 64 caracteres; guardadas em `out/p1/`, fora do Git |

## 3. O que mudou

| Onde | O que mudou |
|---|---|
| `src/transformations.rs:14` | `.normalize()` no eixo lateral, com o comentário da D-20. É a única linha de código que muda |
| `src/transformations.rs:77-84` | o teste da matriz mantém os números do livro e divide as duas primeiras linhas por √(34/35) |
| `src/camera.rs:294`, `:313-325` | três testes novos do ângulo: câmera reta, inclinada 45 graus, e inclinada e girada |
| `src/camera.rs:332` | teste novo do raio do centro e da distância (D-24, D-25) |
| `src/camera.rs:413`, `:453` | os dois hashes da coluna P2 da spec |
| `docs/plan/` | D-25, no índice e no texto; caso 8 da spec; D-26, depois da validação, também no plano e no estado; próximo número livre, D-27 |

## 4. Previsão e resultado
- **Previsão:** [forecast-p2.json](forecast-p2.json), sha256 `74a6b2cff12ea846a7952e45f988586f5d13794c92d25a7a9c9a75dbdf8d3eeb`, escrita à 00:03, antes de mudar o código do projeto. Os hashes e as porcentagens são os da spec. A cópia do ensaio da seção 6 já tinha rodado: dela saíram só ângulos e distâncias, nenhuma imagem.
- **Fora da previsão:** nada.

Porcentagem de pixels que mudam:

| Cena | Contra a P1, prevista | Obtida | Contra a referência, prevista | Obtida | Hash previsto | Hash obtido |
|---|---:|---:|---:|---:|---|---|
| `cap4` | 0,00 | 0,00 | 0,00 | 0,00 | `1a0d9527d7c5` | `1a0d9527d7c5` |
| `cap5` | 0,00 | 0,00 | 0,00 | 0,00 | `532139b29cd3` | `532139b29cd3` |
| `cap6` | 0,00 | 0,00 | 0,00 | 0,00 | `b5c787b01ea4` | `b5c787b01ea4` |
| `cap7` | 17,97 | 17,97 | 32,47 | 32,47 | `dd5c03306b40` | `dd5c03306b40` |
| `cap9` | 15,64 | 15,64 | 20,85 | 20,85 | `a757e66d59aa` | `a757e66d59aa` |
| `cap10` | 20,72 | 20,72 | 28,67 | 28,67 | `f49d767047db` | `f49d767047db` |
| `cap11` | 14,64 | 14,64 | 27,30 | 27,30 | `6034bed8fb9a` | `6034bed8fb9a` |
| `cap12` | 11,21 | 11,21 | 18,57 | 18,57 | `12585325ee53` | `12585325ee53` |
| `cap13` | 17,85 | 17,85 | 29,51 | 29,51 | `864eb33515f5` | `864eb33515f5` |
| `cap14` | 50,66 | 50,66 | 53,63 | 53,63 | `d9e7919307cd` | `d9e7919307cd` |
| `cap15` | 9,46 | 9,46 | 15,96 | 15,96 | `1e7ab00d10a1` | `1e7ab00d10a1` |
| `cena_video` | 63,94 | 63,94 | 63,25 | 63,25 | `14705debc35b` | `14705debc35b` |

Os 12 hashes foram comparados com os 64 caracteres. No portão, a categoria é contra a referência: `identica` nas três primeiras, `diferente` nas outras 9. Tudo [verificado].

**Portão:** `node tools/enki/gate-run.js --forecast docs/reports/step-02/forecast-p2.json`, saída 0, APROVADO, medida nova, feita com o código do commit proposto. [verificado]
- Fontes: sha256 `2ad254a5f907ffb7389b9cb51e5229670a91df5aa3e3e1e07633d789e6101dfa`.
- Dois avisos, esperados: nenhuma cena `quebrou` nem `instavel`.
- Duas medidas nesta sessão, antes do revisor e no portão final, com os mesmos 12 hashes.

## 5. Testes
- `cargo test --locked`: 221 passam, 0 falham. Eram 217. [verificado]
- `node --test tools/ruler/measure.test.js`: 22 passam, 0 falham. [verificado]
- **Com a fórmula do livro** e os testes já trocados: 5 falham e 216 passam, os mesmos 5 da previsão. [verificado]

| Teste | Com a fórmula do livro | Com o zoom |
|---|---|---|
| ângulo, câmera reta (guarda) | passa | passa |
| ângulo, inclinada 45 graus | falha: 78,18 na horizontal e 44,22 na vertical, no lugar de 59,75 e 32,05 | passa |
| ângulo, inclinada e girada | falha: 64,78 e 35,20, no lugar de 59,75 e 32,05 | passa |
| raio do centro e distância (guarda) | passa | passa |
| matriz do livro | falha: lateral `-0,50709`, no lugar de `-0,51449` | passa |
| `render_preserves_complete_reflective_scene` | falha: `3a245800d8a3` no lugar de `23c712469635` | passa |
| `external_scene_render_is_visually_stable` | falha: `f95d2f3a78cf` no lugar de `04a01563ed88` | passa |

59,75 é o ângulo entre os centros do primeiro e do último pixel de uma imagem que pede 60.

**Com a parte x do olhar estragada, numa cópia,** já com o zoom. O alvo está a 7,07 da câmera. [verificado]

| x do olhar | Testes que falham | Distância que o teste novo recebe |
|---|---:|---:|
| zerado (previsto: 3) | 3 | 4,81 |
| sinal trocado | 3 | 2,55 |
| dobrado | 3 | 9,33 |
| trocado por y | 7 | 3,11 |
| trocado por z | 10 | 1,98 |

O teste novo falha nos cinco, sempre pela distância. Nos três primeiros falham também o da matriz do livro e o do ângulo com a câmera girada: três testes vigiam essa parte, e não mais um só.

**Testes antigos que mudaram de expectativa:** três, o da matriz e os dois de hash, aprovados pela pessoa em 2026-12-30 na spec, na D-20 e na D-21.

## 6. Achados fora da spec
**O caso 8 da spec estava errado.** Ela dizia que o raio do centro erraria o alvo com a parte x do olhar estragada. Medido numa cópia, com o alvo em (-1, 4, 3) e a câmera em (3, 1, -2), o raio passou pelo alvo nos cinco estragos.
- **Por quê:** a direção do raio do centro vem só dos eixos lateral e vertical. O olhar decide a distância. [verificado] nos números; a explicação é [leitura].
- **O que foi feito:** a sessão parou e perguntou antes de mudar o código. A pessoa escolheu manter o raio e conferir também a distância (D-25).
- **Vale também para trás:** o relatório da P1 cita 200 mil câmeras em que o raio central passa pelo alvo. Essa conferência não provava o R1. Quem o prova são os outros testes e os hashes.

**Olhar paralelo ao `up`: o que era quebra pode virar imagem torta.** A spec dizia "quebra o programa, como hoje". Achado pelo revisor e repetido por mim em cópias, com o alvo na origem. [verificado]

| Câmera (`from`) | `up` | P1 | P2 |
|---|---|---|---|
| (0, 5, 0) | (0, 1, 0) | quebra | quebra |
| (0,1, 0,7, 0,3) | (0,3, 2,1, 0,9) | quebra | segue: lateral (0, 0,24, -0,97), que não veio da cena |
| (-0,3, 9,3, -0,2) | 3,7 vezes `from` | quebra | segue: 3,80 graus na horizontal, no lugar de 59,75 |

- **Por quê:** o produto dos dois vetores deveria dar zero, mas sobra um resto de arredondamento. O `.normalize()` estica esse resto até 1. [leitura]
- **Frequência, medida pelo revisor e não repetida por mim:** em 100 mil câmeras paralelas sorteadas, 66.393 seguiram sem quebrar, e 55.829 delas com a lateral fora de esquadro.
- **O que foi feito:** o limite da spec foi corrigido. O código não mudou, porque a spec fixa a linha exata.
- **A mensagem da quebra também mudou:** era `Its is not invertible`; agora é `Invalid args. to Ray`.

## 7. Limites
- Esta sessão mediu só no Windows. A prova do Linux é o CI, depois do push.
- O portão não separa a P1 da P2. Quem separa são os hashes e a comparação com as imagens da P1.
- O portão vê que as 9 imagens mudaram, não que ficaram certas. A posição se confere na P3.
- `cap12` e `cap13` têm prova mais fraca (spec, "Previsão das 12 cenas").
- **Olhar paralelo ao `up`:** às vezes quebra, às vezes sai uma imagem torta (seção 6). Nenhum teste vigia isso.
- Com este commit sozinho, a régua do CI ficaria vermelha. Os commits sobem no mesmo push.

## 8. Revisão separada
Feita por outro agente, que não participou da mudança e trabalhou em cópias. **Nenhum achado grave; um médio.**

| Achado | Gravidade | O que fiz |
|---|---|---|
| Olhar paralelo ao `up` pode gravar imagem torta, e a spec e este relatório diziam que quebrava | média | repeti, corrigi os dois textos; o código espera a decisão 1 |
| A mensagem da quebra mudou | baixa | registrada na seção 6 |
| A spec e o estado citam linhas de antes da P2 | texto | a spec descreve o código de antes e fica; o estado muda depois do "validado" |
| O comentário do ângulo chamava 32,05 de "um pouco menor" que 60 | texto | corrigido em `src/camera.rs:292-293` |
| O comentário do raio do centro não trazia a exceção da D-25 | texto | corrigido em `src/camera.rs:328-330` |

**Casos que ele montou**

| Caso | Esperado | Obtido |
|---|---|---|
| Imagem em pé, 101x201, 4 câmeras, com `up` inclinado e de tamanho 50 | 32,05 e 59,75 | igual nas 4 |
| 199.985 câmeras sorteadas, contra uma conta própria, em 5 formatos de imagem e `up` de 0,001 a 1000 | os mesmos raios | maior erro 1,8e-14 |
| Olhar de 0,18 a 0,000001 grau do `up` (0, 1, 0) | câmera válida | a P1 quebrava; a P2 funciona |
| `up` paralelo com arredondamento | quebra | **não quebra** |
| Os dois hashes de teste, pela matriz por ângulos | os da spec | iguais |
| As 12 cenas, medidas de novo numa cópia | os 12 hashes | iguais |
| 12 erros postos na conta | algum teste falha | 11 pegos; o outro, tirar o `normalize` do `up`, não muda mais o resultado |

Nenhum virou teste: a spec fixa 221. Ficam como candidatos para o passo 6 a imagem em pé e o `up` paralelo.

**Alarmes falsos, descartados por ele:**
- o paralelo exato geraria imagem preta calada: não, o `Ray` quebra antes;
- algum valor esperado teria vindo do código: não achou nenhum;
- fim de linha do Windows em `src/camera.rs`: o Git iguala no commit.

**O que ele não conseguiu quebrar:** fora do paralelo, nenhuma câmera que funcionava passou a quebrar.

**Onde ele discorda:** só da frase sobre o olhar paralelo, já corrigida.

**Ele não conferiu:** o portão, o Linux, o CI, a posição dos objetos, a página pública do livro e a tabela do Librarian.

**Segunda leitura, só das correções:** o defeito médio está resolvido como texto; nenhum achado novo grave ou médio.
- Ele rodou a P1 nas mesmas 100 mil câmeras paralelas: quebrou em todas.
- Corrigiu um número dele: no segundo caso da tabela da seção 6, a lateral certa é a deste relatório.
- Pediu trocar uma frase da spec, que podia ser lida como defeito corrigido. Trocada.

## 9. Decisões que dependem de você
### Decisão 1. O olhar paralelo ao `up`
- **O que é:** se a câmera olha na mesma direção do `up`, não há "lado de cima" para a imagem. Antes o programa quebrava; agora às vezes grava uma imagem torta, sem aviso. Nenhuma cena de hoje faz isso.
- **Analogia:** é perguntar para que lado fica o norte estando em cima do polo. Antes a bússola travava; agora às vezes ela aponta para qualquer lado.
- **Opções:**
  - (a) aceitar agora e tratar no passo 6, com mensagem de erro clara, quando a página deixar girar a câmera. Custo: até lá, quem montar uma cena assim pode receber imagem errada sem aviso.
  - (b) pôr a trava já na P2. Custo: muda a spec, soma um teste (222) e pede revisão e portão de novo.
- **Recomendo (a),** com o defeito escrito no estado e ligado ao passo 6.
- **Decidido:** (a), pela pessoa, em 2026-12-31, com condições (D-26): o passo 6 não fecha sem resolver, do jeito que a pessoa decidir; até lá, nenhuma cena nova da régua, nem do passo 5, olha na direção do `up`.

## 10. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `src/transformations.rs:12-14` | `forward.cross(upn).normalize()` e o comentário da D-20 | a linha é a da spec |
| `src/transformations.rs:77-84` | os números do livro, a conta de k e as divisões por `k` | o esperado vem do livro e da conta, não do código |
| a tabela da seção 5 | 78,18 com a fórmula do livro, câmera a 45 graus | o teste pega o zoom errado |
| `src/camera.rs:332-346` | o raio passa pelo alvo, e o alvo fica em (0, 0, -distância) | é o teste da D-25 |
| `src/camera.rs:413` e `:453` | os dois hashes da coluna P2 da spec | o esperado não foi trocado pelo obtido |
| a tabela da seção 4 | previsto e obtido iguais nas 12 linhas | só mudou o que se esperava |

**Conferido, não precisa refazer:** `.obj`, referências, `caps/`, README, `CLAUDE.md` e `tools/` sem mudança; `history.js` com 163 commits e 0 misturados. [verificado]

## 11. Para o fechamento
- O estado e a passagem foram atualizados depois do "validado".
- O último resultado dos testes no `CLAUDE.md` ainda diz 215; a spec deixa esse arquivo para a P3.

## 12. Tempo
Cerca de 13 minutos, da 00:00 à 00:13, com a sua resposta sobre a D-25 no meio. A revisão separada levou pouco mais de 4, nas duas leituras.

## 13. Commit proposto
Arquivos: `src/transformations.rs`, `src/camera.rs`, `docs/reports/step-02/` e `docs/plan/`.
```
Passo 2, P2: camera entrega o angulo de visao pedido, reta ou inclinada (D-20)
```
Validada pela pessoa. O push espera o seu pedido.
