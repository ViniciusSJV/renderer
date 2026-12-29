# Passo 1, Parada 3: a régua e o CI

**Data:** 2026-12-29. **Estado:** validada em 2026-12-29, com a D-18.
**Escopo:** só a P3 da [spec](../../plan/spec-01-gate.md). Não começou: P4. Nenhuma referência nem linha de base foi gravada neste projeto.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Resumo
- **O CI nunca rodou.** Só o push mostra se o arquivo dele funciona.
- **O revisor achou um defeito médio:** um merge limpo era reprovado. Corrigi, ele releu e confirmou.
- **O atalho na troca de referência foi fechado,** por decisão sua (D-18, seção 10).
- **O que bateu:** tudo o que a previsão dizia. Aqui, portão com saída 3, 12 cenas `sem_referencia` e os 12 hashes da P2. Na cópia com o erro, 215 testes passam e o portão reprova só a `cena_video`. Nenhum erro grave.

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Commit | o da P2, `b58fb0b`, no ramo `enki` | igual |
| Árvore | limpa | limpa |
| Remoto | sem commit novo | nada novo depois do `git fetch`; não há ramo `enki` lá |
| Linha de base e referências | não existem | não existem |
| Rust | 1.98.1 | 1.98.1 |

## 3. O que mudou

| Arquivo | O que é |
|---|---|
| `tools/ruler/scenes.json` | as 12 cenas |
| `tools/ruler/measure.js` | o medidor e o `--accept` |
| `tools/ruler/history.js` | a conferência do histórico |
| `tools/ruler/measure.test.js` | 22 testes, com imagens, programas e repositórios fabricados |
| `.github/workflows/ci.yml` | os quatro jobs |
| `enki.json` | a seção `gate`, com os valores da spec |
| `.gitignore` | `/out/` |

**Seus pedidos além da spec:**
- `regua` guarda `out/` mesmo com o portão reprovado: `.github/workflows/ci.yml:47`;
- `historico` baixa o histórico completo: `.github/workflows/ci.yml:79`.

**O que pus além da spec, para você aceitar ou recusar:**
1. **O medidor recompila o pacote do zero antes de medir.** O cargo decide pela data do arquivo; uma fonte trocada por outra de data antiga não recompila, e a medida seria de um programa velho. Custa cerca de 1 s.
2. **Um passo a mais no job `regua`, "todas identicas",** que só roda com o portão aprovado. Sem ele, uma linha de base gravada com `sem_referencia` ou `diferente` deixaria o CI verde, e a spec manda ficar vermelho sem referência.
3. **PNG com pixel transparente, ou com bloco que o renderer não grava, é `quebrou`.** O hash cobre só as três cores; o resto mudaria sem ninguém ver.
4. **No merge, o `refs.json` é conferido registro por registro** (`tools/ruler/history.js:14`). Veio do defeito médio da seção 9.

## 4. Previsão e resultado
- **Previsão:** [forecast-p3.json](forecast-p3.json), sha256 `e82e0540...`, escrita às 18:47:34, antes do código.

| O quê | Previsto | Obtido |
|---|---|---|
| Este projeto: portão | saída 3, 12 `sem_referencia` | igual |
| Este projeto: hashes | os 12 da P2 | 12 de 12 |
| As duas execuções, com todos os threads e com 2 | iguais | iguais nas 12 |
| Cópia certa, com referências | saída 0, 12 `identica` | igual |
| Cópia com o erro: testes | 215 passam, 0 falham | igual |
| Cópia com o erro: portão | saída 1, só a `cena_video` | igual |
| Cópia com o erro: tamanho da mudança | 13.487 pixels, máxima 250, de 65,97 a 404,248 | igual |

Tudo [verificado]. **Portão final deste projeto:** medida nova, às 19:21, com o código do commit. Dois avisos, esperados: nenhuma cena `quebrou` nem `instavel`. A spec fala em 212 testes; são 215 desde a P2.

## 5. O teste do portão
Numa cópia descartável, com referências gravadas só nela. Fiz duas vezes, a segunda com o medidor final; o resultado foi o mesmo. O erro: em `src/triangle.rs:79`, `n2 * v + n3 * w` virou `n2 * w + n3 * v`.

```
=== 1. TESTES
215 passam, 0 falham
=== 2. PORTAO
MUDOU  cena_video: identica -> diferente
Casos: 12  {"identica":11,"diferente":1}
REPROVA  cena_video: identica -> diferente, fora da previsao; perdeu uma certa
REPROVADO
saida 1
=== 3. MAPA
| cena_video | diferente | `3d3ee0b65bd3` | 13487 (10.41%) | 250 | 65,97 a 404,248 |
```

O mapa mostra a mudança nos dois bules, na Suzanne, que são as malhas suaves, e nos reflexos deles. O fundo e as esferas longe deles ficam em cinza.

## 6. Testes
- `cargo test --locked`: 215 passam, 0 falham. Nenhum teste antigo mudou. [verificado]
- `node --test tools/ruler/measure.test.js`: 22 passam, 0 falham. [verificado]

**Com a regra desligada**, uma por vez, em cópias. Cada linha fez falhar o teste do seu caso: [verificado]

| Caso | Regras desligadas |
|---|---|
| 5 | tolerância de 1 nível; ignorar o azul |
| 6 | saída com erro; tamanho; PNG corrompido; olhar só a 1ª execução |
| 7 | aviso de cor inválida |
| 8 | execuções diferentes |
| 9 | hash da referência; PNG sem registro |
| 10 | versão do Rust |
| 11 | fora da previsão; cena que quebrou; imagem que não é a medida |
| 12, 14, 15 | commit misto; merge que altera; histórico raso |
| Depois da revisão | referência de outro tamanho; `--accept` de cena `instavel`; transparência; ordem das cores; bloco extra no PNG; cópia dos `.obj`; número de threads (duas regras); programa que falta; data impossível; merge (cinco regras) |
| D-18 | cena sem referência que já está na linha de base |

São 17 regras antes da revisão e 15 depois, mais a da D-18. Outra, a do fim de linha do PPM, não derrubou nenhum teste: era redundante, e a removi. O PPM cortado continua recusado pela contagem.

**Pelo programa real, em cópias:** [verificado]

| Caso | Obtido |
|---|---|
| 9, PNG trocado | `PAROU  referencias: cap6.png nao bate com o hash do refs.json; nada foi medido`; portão com saída 2 |
| 10, um `rustc` falso que diz 1.99.0 | `PAROU  versao do Rust: esperada 1.98.1, encontrada 1.99.0. O que fazer: peca autorizacao para instalar o 1.98.1; nada foi instalado`; saída 2 |
| `sistemas`, hashes iguais | saída 0 |
| `sistemas`, uma cena difere | saída 1 |
| `sistemas`, `quebrou` nos dois | saída 1 |
| `sistemas`, falta um arquivo | saída 2 |
| `history.js` neste projeto | 158 commits, 0 misturados |

## 7. Achados fora da spec
- Um PPM sem o fim de linha final passa a sair `quebrou`. A spec e o estado dizem que a régua não vê essa falta; agora vê no fim do arquivo. No meio, continua sem ver.

## 8. Limites
- **O CI nunca rodou.** Só o push mostra se o arquivo está certo; aqui não havia programa para validá-lo.
- Só Windows. O Node do CI é o que vier na máquina do GitHub; sem `zlib.crc32`, que só versões mais novas têm, os jobs `testes` e `regua` ficam vermelhos.
- **Sem teste automático:** recompilar do zero, apagar a saída velha, chamar a conferência do Rust ao medir, duas cenas por vez e o valor de 5 minutos. As três primeiras foram conferidas à mão ou pelo revisor.
- **O merge pode voltar uma referência ao valor velho de um dos lados** sem o `historico` reprovar. Se o código novo ficou, a régua acusa. [leitura]
- **Merge de três ramos de uma vez,** com um deles sem `refs.json`, é reprovado mesmo sendo certo. Pull request junta só dois.
- Um `build.rs` ou um `.cargo/config.toml` novo muda a compilação e não obriga a medir de novo aqui. Hoje não existem; na dúvida, `--again`.
- O portão reaproveita a medida se nada mudou, e aí não confere de novo a versão do Rust. No CI a medida é sempre nova.
- A medida leva cerca de 54 s aqui, com 24 threads.
- **Quem apagar a referência e também a linha de base** ainda passa pelo `--accept`; a mudança aparece no commit.
- **Linha de base gravada antes das referências** trava o `--accept` das cenas `sem_referencia`. A ordem da spec evita isso.
- **A mensagem final do `--accept` manda rodar o portão sem previsão.** Para cena nova, com linha de base, é preciso prever `identica`. [leitura]
- Os limites da spec continuam.

## 9. Revisão separada
Feita por outro agente, que não participou da mudança e trabalhou em cópias próprias. Fez três leituras: a mudança inteira, a correção e, depois da sua decisão, o fechamento do atalho com os dois ajustes que faltavam.

**Primeira leitura**

| Achado | Gravidade | O que fiz |
|---|---|---|
| Merge limpo de dois ramos que trocaram cenas diferentes era reprovado, porque toda troca reescreve o `refs.json`; na `master`, o `historico` ficaria vermelho para sempre | **média** | teste falhando, correção, teste passando; **ele releu** |
| Várias regras podiam ser desligadas sem teste falhar | baixa | testes novos para a maioria; o resto está nos limites |
| O `out/` era de antes da última edição do medidor | baixa | portão rodado de novo no fim |
| `--accept` aceita cena mudada, sem previsão, se a referência for apagada antes | baixa | corrigi depois da sua decisão (D-18) |
| Um PNG com bloco extra de transparência saía `identica` | baixa | teste e correção |
| A medida reaproveitada ignora `build.rs`, `.cargo/config.toml` e a versão do Rust | baixa | limite |
| Comentários sem a origem; data impossível aceita; `--step 999` aceito; Node sem versão fixa | texto | corrigi os comentários e a data; o Node está nos limites; o passo 999 ficou |

**Segunda leitura, só da correção:** nenhum grave ou médio.

| Achado | Gravidade | O que fiz |
|---|---|---|
| Merge pode voltar uma referência ao valor velho | baixa | limite |
| Merge de três ramos com um sem `refs.json` | baixa | limite |
| Datas como 2026-02-30 ainda passavam | baixa | teste e correção; relida na terceira |
| Faltava teste para PNG inventado num merge que junta o `refs.json` direito; o código já reprovava | baixa | teste; relido na terceira |
| Chave repetida no `refs.json`: vale a última, no medidor e no histórico | texto | nada; só engana quem lê o arquivo no olho |

**Terceira leitura, do atalho e dos dois ajustes:** nenhum grave ou médio. Ele conferiu, pelo programa real, que a primeira gravação das 12 cenas e uma cena nova continuam possíveis, e que a recusa não grava nada.

| Achado | Gravidade | O que fiz |
|---|---|---|
| Cena gravada na linha de base como `sem_referencia` não pode mais ser aceita | baixa | limite; erra para o lado seguro |
| O atalho continua para quem também apaga a linha de base | baixa | limite |
| A mensagem final não serve para cena nova | texto | limite |

Depois dela só mudou um comentário, que passou a citar a D-18; os testes e o portão rodaram de novo.

**O que ele tentou e não quebrou:** referência trocada por outra cena; executável velho, com o erro numa fonte de data de 2020 (o cargo não recompilou, o medidor sim); cena que grava imagem boa e depois falha; código mudado depois do `--accept`; registro inventado, apagado ou estragado num merge.

**Alarmes falsos, descartados por ele:**
- registro de um lado com o PNG do outro passa no `historico`, mas o medidor para;
- `refs.json` virando um número, sem cena em comum entre os lados: passa no `historico`, mas o medidor para;
- pasta `Refs/`, com outra caixa, passa no `historico`, mas no Linux o medidor não a acharia;
- aviso de cor na saída padrão não é visto, mas o programa só o escreve na saída de erro;
- espaço ou ordem trocados no `refs.json` passam, e devem passar;
- `enki.json` com BOM para o medidor, mas o arquivo não tem BOM;
- o ano 0000 é aceito como data.

**Ele não conferiu:** o CI rodando, o Linux e o tempo com 4 núcleos.

## 10. Decisões que dependem de você
### Decisão 1. Fechar o atalho do `--accept`
- **O que é:** uma cena mudada só entra se estava na previsão. Mas quem apagar a referência antiga faz a cena parecer nova, e cena nova não precisa de previsão.
- **Analogia:** o porteiro barra quem troca o crachá, mas não quem joga o velho fora e pede o primeiro.
- **Opções:**
  - (a) recusar cena sem referência se ela já está na linha de base. Custo: poucas linhas e um teste, mais uma volta do portão.
  - (b) deixar como limite escrito. Custo: a trava é você olhar o commit da troca.
- **Recomendo (a),** antes do commit da P3. Não afeta a P4, que ainda não tem linha de base.
- **Decidido:** (a), pela pessoa, em 2026-12-29 (D-18). Os quatro itens além da spec foram aceitos.

## 11. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `tools/ruler/scenes.json:2-13` | 12 linhas, sem `cap8`; o `cap7` grava `cap8.ppm`; a `cena_video` em 480 e 270 | a régua é a da D-12 |
| `.github/workflows/ci.yml:4-5` | só `contents: read` | o CI não pode escrever no repositório |
| `.github/workflows/ci.yml`, linhas com `uses:` | um commit de 40 letras e a versão no comentário | as ações são as da spec |
| `.github/workflows/ci.yml:47` e `:79` | `!cancelled()` e `fetch-depth: 0` | seus dois pedidos |
| seção 5, e o mapa que mostrei na conversa | bules, Suzanne e reflexos coloridos; o resto cinza | o portão viu o erro que os testes não viram |
| seção 6 | a mensagem com a versão esperada, a encontrada e "nada foi instalado" | a recusa do Rust é a da D-16 |
| `git status` | nenhum `refs/` nem `ruler-baseline.json` | nada da P4 foi gravado |

## 12. Para o fechamento
Feito com o commit: estado, passagem, plano, decisões, spec e a tabela de comandos do `CLAUDE.md`.

## 13. Tempo
Cerca de 27 minutos, das 18:46 às 19:13, com 11 da revisão separada. Depois da sua decisão, mais cerca de 6 minutos.

## 14. Commit proposto
Arquivos: `tools/ruler/`, `.github/workflows/ci.yml`, `enki.json`, `.gitignore`, `docs/reports/step-01/`, `docs/plan/`, `CLAUDE.md`.
```
Passo 1, P3: regua com 12 cenas, portao e CI em Linux e Windows
```
Validada pela pessoa. O push espera o seu pedido.
