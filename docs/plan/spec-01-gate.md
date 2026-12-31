# Spec do passo 1: CI, referências e portão

**Estado:** validada em 2026-12-29. Fechada em 2026-12-30: `7c84b7f`, [CI verde](https://github.com/ViniciusSJV/renderer/actions/runs/52884185894).
**Tamanho:** completo, porque cria a linha de base que todos os outros passos usam.

**Lê junto:** `CLAUDE.md`, `status.md`. Detalhe das medidas: [relatório](../reports/documentation-01/stop-1.md), seções 3 a 8. Decisões: [step-01](decisions/step-01.md).

## Objetivo
Guardar as 12 imagens como o código as gera hoje e avisar, no computador e no CI, quando uma mudar.

**Não faz:** não corrige a câmera, o vidro nem outro defeito; não acelera nada; não muda as imagens versionadas nem os programas do Librarian.

## Decisões que cumpre
- **D-1:** as referências guardam o erro da câmera, anotado.
- **D-6 e D-15:** o que é erro grave, com a cor infinita.
- **D-7 e D-8:** pixels com tolerância zero; CI em Linux e Windows.
- **D-12 a D-17:** cenas, `cap6`, troca de referência, cor inválida, versões e o push antes de gravar.

## Dependências
Não depende de nenhum passo. Os passos 2 a 6 dependem deste.

## O que muda

### 1. Correções (P1)
- `caps/cap6.rs:53`: o último argumento passa de `true` para `false`.
- `src/canvas.rs:225-233`: o teste passa a conferir que o PPM gerado termina com fim de linha.

### 2. Aviso de cor inválida (P2)
- Em `src/canvas.rs`, `to_ppm` (`:84`) e `to_png` (`:111`) contam os pixels com algum canal NaN ou infinito.
- Se houver, sai **uma linha** na saída de erro, por imagem gerada: `AVISO cor invalida: N pixels`.
- Os bytes da imagem não mudam.

### 3. A régua (P3)
Tudo em `tools/ruler/`, em Node, sem dependência.

| Arquivo | O que é |
|---|---|
| `scenes.json` | as 12 cenas: programa, argumentos, arquivo de saída, tamanho esperado |
| `measure.js` | o medidor |
| `measure.test.js` | os testes dele e do `history.js`, com `node --test` |
| `history.js` | a conferência do histórico |
| `refs/` | nasce na P4: um PNG por cena e `refs.json` |

**O medidor:**
1. Confere `rustc --version`. Se não for 1.98.1, para com a versão esperada, a encontrada e o que fazer: *"peça autorização para instalar o 1.98.1; nada foi instalado"*.
2. Confere que cada PNG bate com o hash em `refs.json`. Se não bater, para.
3. Roda cada programa numa pasta vazia, com cópia dos `.obj`, duas vezes: com todos os threads, uma cena por vez; e com 2 threads, duas cenas por vez.
4. Abre o PNG ou PPM, compara os pixels e dá a categoria.

| Categoria | Quando |
|---|---|
| `identica` | mesmo tamanho e zero pixel diferente da referência |
| `diferente` | imagem válida que não é idêntica |
| `sem_referencia` | imagem válida de cena sem referência |
| `quebrou` (grave) | saiu com erro, passou de 5 minutos, imagem ausente, inválida ou de tamanho errado, ou aviso de cor inválida |
| `instavel` (grave) | as duas execuções não batem |

**Saídas**, em `out/`, fora do Git:
- `measure.json`: a categoria de cada cena, para o portão;
- `hashes.json`: o hash dos pixels de cada cena. Para `quebrou` e `instavel`, a própria palavra;
- `ruler.md`: por cena, categoria, hash, pixels diferentes, maior diferença de 0 a 255 e a região. Para cada `diferente`, a referência, a imagem nova e o mapa;
- as imagens e os mapas.

**Troca de referência:** `measure.js --accept <cenas> --step <n> --approved-by "Nome, data" [--forecast <arquivo>]`. Só aceita cena `diferente` que esteja na previsão, ou `sem_referencia`. Recusa as demais, e também `sem_referencia` de cena que já está na linha de base (D-18). O `refs.json` guarda hash, passo, data e quem aprovou.

**`enki.json`, seção `gate`:**

| Campo | Valor |
|---|---|
| `compile` | `cargo build --release --locked --bins` |
| `measure` | `node tools/ruler/measure.js` |
| `output`, `report` | `out/measure.json`, `out/gate.md` |
| `sources` | `src`, `caps`, `Cargo.toml`, `Cargo.lock` |
| `cases` | `tools/ruler` |
| `originals` | os três `.obj` |
| `serious`, `right` | `quebrou` e `instavel`; `identica` |
| `baseline` | `tools/ruler-baseline.json` |

As referências ficam dentro de `tools/ruler/` porque o portão para com erro se uma pasta de `cases` não existe, e elas só nascem na P4. A linha de base fica fora, para que gravá-la não mude a régua. O `out/` entra no `.gitignore`.

### 4. O CI (P3)
Um arquivo, `.github/workflows/ci.yml`, a cada push e pull request, só com permissão de leitura.

| Job | Onde | O que faz | Fica vermelho se |
|---|---|---|---|
| `testes` | os dois | `cargo test --locked` e `node --test` do medidor | um teste falha |
| `regua` | os dois | o portão inteiro; guarda a pasta `out/` | reprova, não mede ou não há referência |
| `sistemas` | Linux | compara os dois `hashes.json` com o `gate.js` | um pixel difere, ou há cena `quebrou` ou `instavel` |
| `historico` | Linux | `history.js`, com o histórico completo | há troca de referência misturada |

- `sistemas` roda mesmo se `regua` falhar. A falha de um sistema não cancela o outro.
- `testes` e `regua` são separados para o run da D-17 mostrar, pelo nome do job, qual falhou.
- **Node:** o que vem na máquina do GitHub, sem versão fixa. Cada job escreve no log qual rodou (pedido da pessoa, feito na P4, em commit separado).
- **Rust:** o CI instala o 1.98.1 na máquina do GitHub, porque a imagem dela traz outro. Nada muda na máquina da pessoa.

**A conferência do histórico** olha cada commit alcançável:
- commit que toca `tools/ruler/refs/` só pode tocar também `tools/ruler-baseline.json`, `docs/` e `CLAUDE.md`. Qualquer outro arquivo reprova;
- commit de merge passa, inclusive o temporário do pull request, a menos que ele mesmo altere referência de forma diferente dos dois lados;
- com histórico incompleto, para com erro.

### Versões consultadas
Em 2026-12-29, só em páginas oficiais do GitHub.

| O quê | Achado | Fonte |
|---|---|---|
| `ubuntu-24.04` | oferecido; `ubuntu-latest` já é o 26.04 | [runner-images](https://github.com/actions/runner-images/blob/main/README.md), [documentação](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) |
| `windows-2025` | oferecido; é o `windows-latest` | as mesmas |
| Até quando | **sem data publicada nessas páginas.** A regra é manter no máximo duas versões estáveis e começar a retirar a mais antiga quando sai uma nova | [runner-images](https://github.com/actions/runner-images/blob/main/README.md), "Image Deprecation Policy" |
| Rust das duas imagens | 1.100.1 | [Ubuntu](https://github.com/actions/runner-images/blob/main/images/ubuntu/Ubuntu2404-Readme.md), [Windows](https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-VS2026-Readme.md) |
| Máquina | 4 núcleos: o repositório é público (a pessoa, 2026-12-29) | [documentação](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) |

| Ação oficial | Versão | Commit a fixar |
|---|---|---|
| [`actions/checkout`](https://github.com/actions/checkout/releases/tag/v7.0.1) | v7.0.1 | `3d3c42e5aac5ba805825da76410c181273ba90b1` |
| [`actions/upload-artifact`](https://github.com/actions/upload-artifact/releases/tag/v7.0.2) | v7.0.2 | `cf430e030ddbb5b0abf93d22962f4752f3646cd9` |
| [`actions/download-artifact`](https://github.com/actions/download-artifact/releases/tag/v8.0.2) | v8.0.2 | `9000827ccba6bdab643e8b6fd33ac0654aef8333` |

As ações são fixadas pelo commit, com a versão num comentário: uma etiqueta pode ser movida, um commit não.

## O que não muda
- A imagem de 11 das 12 cenas. Só o `cap6` muda, na P1.
- As imagens versionadas, os `.obj`, `src/scene.rs` e o que é do Librarian: `ai/`, `librarian.json`, `src/bin/librarian_measure*.rs`, `src/count.rs`, os `count!()` e as três regras do `.gitattributes`.
- As dependências: `Cargo.toml` e `Cargo.lock`.
- As ferramentas copiadas do Enki, em `tools/enki/`.

**Efeito no Librarian:** ele lê `src/`, e verá `src/canvas.rs` mudado na P1 e na P2. As imagens que ele mede não mudam. [previsão]

## Casos perigosos e testes

| # | Caso | O que o teste confere | Falha com a regra desligada? |
|---|---|---|---|
| 1 | PPM sem fim de linha | o teste corrigido falha quando ele é tirado | sim |
| 2 | Cor NaN | conta 1 pixel, avisa uma vez, bytes iguais aos de antes | sim |
| 3 | Cor infinita | idem | sim |
| 4 | Imagem sem cor inválida | nenhum aviso | não (guarda) |
| 5 | Um pixel mudado em 1 nível | `diferente`, 1 pixel, máxima 1 | sim |
| 6 | Tamanho errado, arquivo ausente ou cortado, programa que sai com erro | `quebrou` | sim |
| 7 | Aviso de cor inválida | `quebrou` | sim |
| 8 | Duas execuções diferentes | `instavel` | sim |
| 9 | PNG de referência trocado sem o registro | o medidor para; o portão dá saída 2 | sim |
| 10 | Outra versão do Rust | para, com esperada, encontrada e o que fazer | sim |
| 11 | `--accept` de cena fora da previsão | recusa e não grava nada | sim |
| 12 | Commit misto | `historico` reprova | sim |
| 13 | Commits separados; merge comum | `historico` passa | não (guarda) |
| 14 | Merge que altera referência por conta própria | reprova | sim |
| 15 | Histórico incompleto | para com erro | sim |

Os casos 12 a 15 já foram ensaiados num repositório descartável. [verificado]

## O teste do próprio portão
**O erro de propósito:** em `src/triangle.rs:79`, trocar os pesos de dois vértices.

```
certo:   n1 * (1. - v - w) + n2 * v + n3 * w
errado:  n1 * (1. - v - w) + n2 * w + n3 * v
```

**Por que os testes não pegam:** nenhum usa triângulo com normal por vértice, nem renderiza uma malha.

**Ensaio já feito**, numa cópia, com o `gate-run.js` real e um protótipo do medidor (uma execução por cena, só o hash). [verificado]

| Momento | `cargo test` | Portão |
|---|---|---|
| Código certo | 212 passam | `APROVADO`, saída 0 |
| Com o erro | **212 passam, 0 falham** | **`REPROVADO`, saída 1**: `cena_video: identica -> diferente, fora da previsao` |
| Com o erro, tentando gravar a base | | recusa: "a linha de base NAO foi gravada" |

A mudança atinge 13.487 pixels (10,41%), com diferença máxima de 250, e só na `cena_video`.

**Na P3** o teste se repete numa cópia, com o medidor definitivo. Como ainda não há referência, a cópia grava as dela.

## Limites que ficam
- **A trava não prova quem aprovou.** Quem trocar o PNG e o registro juntos, num commit separado, passa no CI. A última trava é a pessoa olhar esse commit.
- **As referências nascem com erros conhecidos:** câmera (R1), saída do vidro em malha (R2), sombra do vidro (R3) e tampa do cone, no `cap14`. Atingem nove das 12 cenas ([P4](../reports/step-01/stop-4.md), seção 4). "Idêntica" quer dizer igual à referência, não certa.
- **O `cap7` grava `cap8.ppm`** (`caps/cap7.rs:72`). A régua usa o nome do programa.
- **R4:** 4 imagens versionadas continuam sem bater com o código: `cap8.ppm`, `cap9.ppm`, `cap10.ppm` e `cap11-final-fresnel-effect.png`. Elas não são referência.
- **Segunda mudança na mesma cena, dentro de um passo:** a categoria não vê. Cada relatório de parada guarda os hashes e os compara com os da parada anterior.
- **Fim de linha do PPM em imagem larga:** nenhum teste confere. Desde a P3, a régua recusa um PPM sem o fim de linha final; no meio do arquivo, continua sem ver ([P1](../reports/step-01/stop-1.md), seção 6).
- **Squash e rebase** no pull request podem reprovar o `historico`.

## Decisão → onde entrou

| Decisão | Item da spec | Teste ou conferência |
|---|---|---|
| D-1 | "Limites que ficam" | `status.md` e o commit da P4 citam R1 a R3 |
| D-6 | categorias; `serious` | casos 6 a 8 |
| D-7 | medidor | caso 5 |
| D-8 | CI | jobs `testes` e `regua` nos dois sistemas |
| D-12 | `scenes.json` | contagem: 12 |
| D-13 | item 1, P1; `cap7` nos limites | caso 1; `cap6` igual ao versionado |
| D-14 | troca de referência; `historico`; P4 | casos 9 e 11 a 15 |
| D-15 | item 2, P2 | casos 2 a 4 e 7 |
| D-16 | medidor; versões consultadas | caso 10 |
| D-17 | push entre P3 e P4 | tabela do push |
| D-18 | troca de referência | caso 11 |

## Paradas

### P1, correções, num commit próprio
- **Previsão:** só o `cap6` muda, e fica igual ao `cap6.ppm` versionado. As outras 11 saem com os mesmos bytes. Os 212 testes passam.
- **Conferências:** caso 1; bytes das 12 imagens antes e depois.
- **Você confere no olho:** `caps/cap6.rs:53` com `false`; a esfera do `cap6` com luz e brilho; no relatório, o teste do PPM falhando sem o fim de linha.
- **O revisor tenta quebrar:** o teste do PPM ainda passaria com um PPM errado? Alguma outra imagem mudou?
- **Pare.**

### P2, aviso de cor inválida, num commit próprio
- **Previsão:** nenhuma das 12 imagens muda, e nenhuma dá aviso.
- **Conferências:** casos 2 a 4, desligando a regra; bytes das 12 imagens antes e depois.
- **Você confere no olho:** o texto do aviso, com a contagem, uma vez só; nenhum `count!()` tocado.
- **O revisor tenta quebrar:** um canal inválido só no azul; infinito negativo; o aviso saindo duas vezes; a imagem mudando.
- **Pare.**

### P3, régua e CI, num commit próprio
- **Previsão:** as 12 cenas `sem_referencia`, portão com saída 3. Com o erro de propósito, numa cópia com referências: 212 testes passam, portão com saída 1, só a `cena_video` muda.
- **Conferências:** casos 5 a 15; o teste do portão; os hashes iguais entre as duas execuções.
- **Você confere no olho:** as 12 linhas de `scenes.json`; o mapa da `cena_video` com o erro; a mensagem da versão do Rust; `permissions` só de leitura e ações fixadas por commit em `ci.yml`.
- **O revisor tenta quebrar:** trocar uma referência sem ser visto; fazer o medidor dizer `identica` com um pixel diferente; esconder uma cena que quebrou; usar um executável velho.
- **Pare.**

### Push da D-17, só quando a pessoa pedir
Antes, o agente mostra a lista de commits e arquivos que vão subir e o resultado da busca por caminho de máquina, e-mail, nome de outra pessoa, chave e token, nos arquivos e nas mensagens. O e-mail do autor, que o Git grava em todo commit, é mostrado à parte.

| Job | Resultado aceito |
|---|---|
| `testes`, nos dois sistemas | verde |
| `regua`, nos dois sistemas | vermelho **só** por saída 3, com as 12 cenas `sem_referencia` |
| `sistemas` | verde |
| `historico` | verde |

Qualquer outro resultado é **parada**.

### P4, fechamento
- **Previsão:** gravadas as referências, as 12 cenas saem `identica`.
- **3a:** mostra as 12 imagens, os hashes e o run do CI. **Pare e espere o "pode gravar".**
- **3b:** `--accept` das 12 cenas; portão; grava a linha de base; portão de novo, com saída 0. Atualiza `CLAUDE.md`, estado e plano. **Pare antes do commit.**
- **Você confere no olho:** as 12 imagens; em `refs.json`, o seu nome e a data; o commit só com referências, linha de base e documentos.
- **O revisor tenta quebrar:** uma referência que não é a imagem que o CI gerou; arquivo a mais no commit.
- **Depois:** commit, push quando a pessoa pedir, e todos os jobs verdes.

**Parada obrigatória:** qualquer erro grave (D-6, D-15), em qualquer parada.

**Nos passos seguintes** que mudarem imagem, o commit do código e o da troca de referência sobem no mesmo push.

## Critério de pronto
- `cargo test --locked` e `node --test tools/ruler/measure.test.js` passam nos dois sistemas.
- `node tools/enki/gate-run.js` dá saída 0, com 12 cenas `identica`.
- O teste do portão deu 212 testes passando e saída 1.
- Os 15 casos da tabela têm teste ou prova no relatório.
- `git diff --stat 49b18d0 --` com os caminhos congelados do Librarian sai vazio.
- CI verde em todos os jobs, conferido com `ci-green.js`.

## O que o portão mede
As 12 cenas da D-12, contra referências geradas neste passo. Não há linha de base antes da P4.

**Não enxerga:** erro que já estava na referência; o que nenhuma cena usa, como cilindro ou cone em grupo (R6); se uma mudança prevista ficou certa; mudança menor que um nível de cor; lentidão; outros sistemas.

## Riscos

| Risco | Como aparece | O que se faz |
|---|---|---|
| Linux e Windows discordam | job `sistemas` vermelho no push da D-17 | erro grave: para e vai à pessoa |
| O CI fica lento | tempo do job; o limite é 30 minutos | relatar o tempo real; hoje é palpite |
| O GitHub retira um dos sistemas | aviso no repositório `runner-images` | troca decidida pela pessoa, com a régua antes e depois |
| O `stable` local avança | o medidor recusa | a pessoa autoriza instalar o 1.98.1 |

## O menor tamanho
**Já ficou de fora:** uma parada só para o CI, que entrou na P3; um programa permanente para o teste do portão, que é feito e mostrado na P3; `cap1` e `cap3`; mudanças no README.

**Fica, por decisão da pessoa (2026-12-29):** a região da mudança em números, no `ruler.md`, e as imagens guardadas no run do CI.
