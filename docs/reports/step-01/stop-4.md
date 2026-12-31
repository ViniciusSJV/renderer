# Passo 1, Parada 4: fechamento

**Data:** 2026-12-30. **Estado:** validada em 2026-12-30. O passo fechou com o [CI verde](https://github.com/ViniciusSJV/renderer/actions/runs/52884185894) nos 6 jobs, em `7c84b7f`, registrado depois.
**Escopo:** só a P4 da [spec](../../plan/spec-01-gate.md). Referências e linha de base gravadas depois do "pode gravar".

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Resumo
- **O passo ainda não está fechado.** Falta o CI verde, que só vem depois do push.
- **A pessoa aprovou as 12 imagens como o que o código desenha hoje, não como corretas** (ViniciusSJV, 2026-12-30). Nove têm defeito conhecido: `cap7`, `cap9`, `cap10`, `cap11`, `cap12`, `cap13`, `cap14`, `cap15` e `cena_video`. Qual defeito, e quanto, está na seção 4. Só `cap4`, `cap5` e `cap6` não têm.
- **Os hashes não foram comparados direto com os do GitHub** (seção 3). A prova será a `regua` verde nos dois sistemas depois do push.
- **Achado novo:** granulado no vidro do `cap12` (seção 5).
- **O que bateu:** a previsão inteira. Portão com saída 0 e 12 cenas `identica`. Nenhum erro grave.

## 2. Ponto de partida
No começo da 3a.

| O quê | Achado |
|---|---|
| Commit | `165ff90`, aqui e no remoto, depois do `git fetch` [verificado] |
| Árvore | só `status.md` e `handoff.md` alterados, como avisado [verificado] |
| Referências e linha de base | não existiam [verificado] |
| Rust | 1.98.1 [verificado] |
| Run 52626961125 | `testes`, `sistemas` e `historico` verdes; `regua` vermelha nos dois sistemas, pela API do GitHub [verificado] |

## 3. Previsão e hashes da 3a
**Previsão:** [forecast-p4.json](forecast-p4.json), sha256 `8dc8ed7a9039c82c2317e54f697442455c7fea810810fc84966cf72143b17053`, escrita antes de gerar as imagens. Vale para a 3a e a 3b.

| O quê | Previsto | Obtido |
|---|---|---|
| Portão | saída 3, 12 `sem_referencia` | igual, em medida nova (`--again`) |
| Hashes, com 64 caracteres, contra a medida local da P3 | 12 iguais | 12 de 12 |
| Hashes, com os 12 caracteres escritos nos documentos | 12 iguais | 12 de 12 |
| `cargo test --locked` | 215 passam | 215 passam |
| `node --test tools/ruler/measure.test.js` | 22 passam | 22 passam |

**O que falta para provar contra o run:** os documentos guardam só os 12 primeiros caracteres, de medidas locais. O estado afirma que os 64 bateram com o Linux e o Windows do GitHub, mas não os lista. Os artefatos do run pedem login, e não foram abertos nesta sessão. Os 64 caracteres da medida local estão na previsão.

**Decidido pela pessoa (2026-12-30):** não passar os artefatos. A prova contra o GitHub será a `regua` verde nos dois sistemas depois do push: ela compara o que cada sistema gera com estas referências, com tolerância zero.

## 4. Defeitos conhecidos em cada cena
Medido em cópias descartáveis, cada uma com um defeito desligado, contra as imagens de hoje. O número é a parte dos pixels que mudaria. A cópia sem alteração saiu idêntica nas 12. [verificado]

| Cena | Câmera (R1) | Vidro em malha (R2) | Sombra do vidro (R3) | Tampa do cone |
|---|---:|---:|---:|---:|
| `cap4`, `cap5`, `cap6` | | | | |
| `cap7` | 33,66% | | | |
| `cap9` | 22,74% | | | |
| `cap10` | 33,13% | | | |
| `cap11` | 28,57% | | 17,30% | |
| `cap12` | 20,18% | | 23,60% | |
| `cap13` | 31,67% | | 1,47% | ver nota |
| `cap14` | 61,76% | | | 0,37% |
| `cap15` | 19,94% | 10,54% | 16,83% | |
| `cena_video` | 67,94% | 7,63% | 10,51% | |

- **As sondas não são a correção.** R2 e R3 usaram o ajuste mais simples possível, com o vidro sem sombra nenhuma. Os passos 2, 4 e 5 podem dar outros números.
- **Nota do `cap13`:** a sonda da tampa muda 1 pixel, mas os cones dele não têm tampa. É efeito da sonda: o revisor viu que ela dá normal de tampa a um cone aberto, que não tem tampa.
- **Fora da tabela:** cone e cilindro abertos recebem a normal de tampa junto da borda. Muda 6 pixels do `cap13`, com diferença máxima de 148, e nenhuma outra cena. [verificado] O revisor achou depois da aprovação; o `cap13` já estava entre as nove. Foi para "Para acompanhar". `src/cone.rs:108`, `:110`; `src/cylinder.rs:104`, `:106`
- **R5, R6 e o raio da esfera** não atingem as 12: o grupo do `cap15` só tem translação, a `cena_video` leva o transform aos vértices, só há triângulos em grupo e as esferas têm raio 1. [leitura]
- O defeito do raio paralelo à lateral do cone não muda nenhuma das 12.
- **R4:** as referências de `cap7`, `cap9`, `cap10` e `cap11` não são iguais às imagens versionadas na raiz.

## 5. Achado fora da spec
**Granulado na base do cubo de vidro do `cap12`,** em duas áreas: x 150 a 390, y 720 a 800; e x 780 a 963, y 690 a 750. A base do cubo fica em y=0, a mesma altura do chão (`caps/cap12.rs:56`) [verificado], e o arredondamento decide qual dos dois o raio acerta primeiro. [leitura] O revisor ergueu o cubo 0,0005 numa cópia: o granulado quase some à direita e cai à esquerda, onde sobra uma parte sem explicação. A imagem é estável: mesmos pixels nas duas execuções. Não estava na lista de defeitos. Por decisão da pessoa (2026-12-30), foi para "Para acompanhar", com o aviso sobre o passo 3, sem correção agora. Um passo que mude a ordem das contas, como o 3, pode mudar esses pixels. [previsão]

## 6. A gravação (3b)
"Pode gravar" da pessoa em 2026-12-30, aprovador ViniciusSJV. Na ordem: [verificado]

| Etapa | Previsto | Obtido |
|---|---|---|
| `--accept` das 12 cenas | 12 referências | 12; cada PNG tem os mesmos bytes do que a pessoa viu |
| Portão, em medida nova | saída 3, 12 `identica` | igual |
| Linha de base | 12 `identica` | igual, sha256 `6de7eb696c8d...` |
| Portão, em outra medida nova | saída 0, 12 `identica`, nenhuma mudança | igual: `APROVADO` |
| Hashes | nenhum muda | 12 de 12 iguais aos da 3a |

O portão deu dois avisos, esperados: nenhuma cena `quebrou` nem `instavel`. As 12 referências somam cerca de 1,1 MB.

## 7. O que mudou

| Arquivo | O que é | Commit |
|---|---|---|
| `.github/workflows/ci.yml` | `node --version` nos quatro jobs, e um comentário | 1 |
| `tools/ruler/refs/` | 12 PNG e `refs.json` | 2 |
| `tools/ruler-baseline.json` | a linha de base | 2 |
| `CLAUDE.md` | os últimos resultados; a linha do CI não diz mais "nunca rodou" | 2 |
| `docs/plan/` | estado, passagem e spec | 2 |
| `docs/reports/step-01/` | este relatório e a previsão | 2 |

O `plan.md` não precisou mudar. Nada mudou em `src/`, `caps/` nem `tests/` nesta parada.

## 8. Critério de pronto

| Critério da spec | Situação |
|---|---|
| Testes nos dois sistemas | passam no Windows, 215 e 22 (seção 3); no Linux, **falta o CI** deste commit |
| Portão com saída 0 e 12 `identica` | cumprido (seção 6) |
| Teste do portão: testes passam, saída 1 | cumprido na [P3](stop-3.md), seção 5, com 215 testes |
| Os 15 casos com teste ou prova | cumprido: [P1](stop-1.md) e [P2](stop-2.md), seção 5; [P3](stop-3.md), seção 6 |
| Caminhos congelados do Librarian sem mudança desde `49b18d0` | cumprido; também os `count!()`, os `.obj`, as imagens versionadas e o `Cargo.lock` [verificado] |
| CI verde em todos os jobs | **falta:** só depois do push |

## 9. Limites
- **"Idêntica" quer dizer igual a hoje, não certa.** Quem corrigir um defeito da seção 4 vai ver o portão acusar a mudança, e ela terá de estar na previsão.
- O `ci.yml` novo não rodou: não há programa aqui para validá-lo.
- O Node do CI continua sem versão fixa; agora só aparece no log, que pede login no GitHub.
- Os limites da spec e da P3 continuam.

## 10. Revisão separada
Feita por outro agente, que não participou da mudança e trabalhou em cópias. **Nenhum achado grave ou médio**, então não houve releitura. Depois dela só mudaram documentos.

| Achado | Gravidade | O que fiz |
|---|---|---|
| O granulado do `cap12` tem uma segunda área, à direita, que eu não citei | baixa | corrigi aqui e no estado |
| Cone e cilindro abertos com normal de tampa junto da borda | baixa | repeti a medida, nas 12 cenas; foi para "Para acompanhar" |
| O estado afirmava a igualdade com o GitHub sem dizer que não foi reconferida | baixa | anotei no estado |
| Faltavam aqui as mensagens dos commits, a prova da ordem, o tempo e a lista do que validar | texto | seções 11 a 14 |
| A nota do `cap13` e a ausência de R5, R6 e do raio na seção 4 | texto | escrevi |
| O R4 no estado ainda dizia 5 imagens | texto | corrigi: são 4 desde a P1 |
| Linhas do `ci.yml` citadas na P3 mudaram de lugar | texto | nada: é relatório antigo |

**O que ele tentou e não quebrou:** trocar um PNG de referência (o medidor parou, saída 2); achar arquivo a mais nos commits; ver o Git mudar os bytes das referências num clone novo; repetir o portão num clone com os dois commits (saída 0, mesmos 12 hashes).

**Alarmes falsos, descartados por ele:**
- linha de base gravada com medida reaproveitada: a medida era de instantes antes, e o portão seguinte mediu de novo;
- PPM versionados recusados pelo medidor: no disco eles têm CRLF, e não são referência;
- a fórmula do raio paralelo na sonda: está certa;
- os avisos de `quebrou` e `instavel`: são esperados.

**Ele não conferiu:** o CI novo rodando, o Linux e os hashes do run.

## 11. A ordem dos commits
Ensaiada num clone descartável, com o `history.js` do projeto: [verificado]

| Ensaio | Resultado |
|---|---|
| `ci.yml` primeiro, referências depois | saída 0; 161 commits, 0 misturados |
| tudo num commit só | saída 1; aponta o `ci.yml` |

## 12. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `tools/ruler/refs/refs.json` | 12 cenas, com ViniciusSJV e 2026-12-30 | o registro é o da sua aprovação |
| `tools/ruler-baseline.json` | 12 `identica` e `erros_conhecidos` vazio | nenhum erro grave foi aceito |
| `git diff .github` | quatro `node --version` e um comentário, mais nada | o CI só ganhou o log |
| `CLAUDE.md:43` | a linha do CI sem "nunca rodou" | a correção pedida |
| seções 1 e 4 | as nove cenas com defeito | sua ressalva está escrita |

## 13. Tempo
3a: cerca de 5 minutos. 3b: cerca de 10 minutos, com 5 da revisão separada.

## 14. Commits propostos
Nesta ordem, no mesmo push, só quando a pessoa pedir.

**1.** `.github/workflows/ci.yml`
```
Passo 1, P4: versao do Node no log do CI
```

**2.** `tools/ruler/refs/`, `tools/ruler-baseline.json`, `CLAUDE.md`, `docs/`
```
Passo 1, P4: 12 referencias e linha de base, aprovadas como o que o codigo desenha hoje

Nove das 12 guardam defeito conhecido: camera (R1), vidro em malha (R2),
sombra do vidro (R3) e tampa do cone no cap14.
```
