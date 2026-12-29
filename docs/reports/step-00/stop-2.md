# Preparação, Parada 2: a base

**Data:** 2026-12-29. **Estado:** validada em 2026-12-29, com ajustes (seção 8).
**Escopo:** os documentos da base e, depois do "validado", as ferramentas, o `enki.json` e o `.gitattributes`. Não começaram: CI e passo 1.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Riscos

1. **Os passos 2 e 4 devem mudar as imagens que o Librarian mede.** Nenhum arquivo dele muda, mas a câmera e a sombra são do render que ele usa, e ele guarda o hash da imagem. [previsão] `src/bin/librarian_measure.rs:1-3`, `src/bin/librarian_measure.rs:67`. Decide-se na spec do passo 2.
2. **O passo 2 deve quebrar três testes que hoje passam:** o que espera a matriz errada e os dois hashes de cena, cujas câmeras olham para baixo. [previsão] `src/transformations.rs:78`, `src/camera.rs:354`, `src/camera.rs:391`
3. **O portão do Enki vê só se a cena mudou, não quanto.** Uma cena prevista como "diferente" passa com qualquer diferença. Por isso a régua proposta põe no relatório o hash, os pixels diferentes e a maior diferença, e a pessoa olha o antes e o depois. [leitura]

## 2. O que mudou

| Arquivo | Conteúdo |
|---|---|
| `CLAUDE.md` | objetivo, regras, comandos, congelado, vocabulário |
| `docs/plan/plan.md` | seis passos, dependências, o que está em aberto |
| `docs/plan/status.md` | próximo trabalho e 16 itens para acompanhar |
| `docs/plan/decisions.md`, `decisions/step-00.md` | D-1 a D-5 |
| `docs/plan/inbox.md`, `handoff.md` | caixa vazia e passagem |

Nenhum código mudou. O mapa ficou como foi validado, com a numeração antiga; a troca está no plano.

## 3. Propostas

Texto como foi proposto. O que vale está em D-6 a D-11.

### Proposta 1. O que é erro grave
**Recomendo** quatro casos:
1. numa cena da régua, o render quebra ou não grava uma imagem válida (falta o arquivo, tamanho errado, cor NaN);
2. a mesma cena, no mesmo commit, dá pixels diferentes entre duas execuções, números de threads ou sistemas do CI;
3. uma imagem muda sem estar na previsão, ou muda em passo que prometeu imagem idêntica;
4. uma referência é regravada sem o seu "pode gravar".

- **Por quê:** são as formas de a imagem ficar errada sem ninguém ver. O caso 1 fala só das cenas da régua porque já se sabe que o programa quebra olhando reto para baixo (R1) e com escala 0.02.
- **Fora da lista:** ficar mais lento. É ruim, mas aparece na medida e não estraga imagem.
- **Limite:** a cor NaN não aparece no PNG, onde vira 255; detectá-la exige olhar a cor antes de gravar. [verificado] `src/color.rs:26`

### Proposta 2. A régua das imagens
**Recomendo** comparar os pixels depois de abrir a imagem, com tolerância zero.

| Opção | A favor | Contra |
|---|---|---|
| **(a) pixels, tolerância zero** | não depende do compactador do PNG nem do fim de linha do PPM; diz onde mudou | exige um comparador |
| (b) SHA256 do arquivo | simples | acusa mudança se só a compactação ou o fim de linha mudar; não diz onde |
| (c) pixels com tolerância | aguenta diferença entre sistemas | deixa passar mudança pequena, e o passo 3 promete imagem idêntica |

- **Base:** você mediu três cenas com o mesmo SHA256 em Linux e Windows. Não conferi. As outras cenas são [previsão].
- **Se uma cena diferir entre sistemas:** é erro grave, caso 2; paro e trago a você. Não ponho tolerância por conta própria.
- **Quais referências:** renderizadas de novo pelo código de hoje, não as imagens versionadas, porque 5 das 11 já não batem. As versionadas ficam como estão.
- **Quais cenas:** a lista fecha na spec do passo 1. Candidatas: `cap4`, `cap5`, `cap6`, `cap7`, `cap9` a `cap15` e `cena_video`, que têm todas as formas, vidro, malha e grupos.
- **Tamanho:** pequeno onde o programa aceita tamanho. Com 4 threads, `cena_video` em 960x540 levou 11 s nesta máquina. [verificado] Os programas de `caps/` têm tamanho fixo.

### Proposta 3. A matriz do CI
**Recomendo** Linux e Windows, ambos x86-64, sem que a falha de um cancele o outro. Em cada um: `cargo test --locked` e a régua, em modo release.

- **Rust fixo em 1.98.1**, a versão que mediu tudo até aqui. Versão nova do compilador pode mudar o arredondamento. [previsão]
- **Sistema com versão fixa** em vez de `latest`, porque a biblioteca matemática vem do sistema. A versão exata fecha na spec do passo 1.
- **Fora:** macOS, porque os atuais são ARM e ninguém mediu este projeto neles; e os testes com `librarian-count`, que são do Librarian e dependem de tempo (um exige ficar entre 4 e 8 ms). [verificado] `src/count.rs:153`
- **Quando roda:** a cada push e pull request. O push continua dependendo do seu pedido.

### Proposta 4. O vocabulário
**Recomendo** as 12 palavras do `CLAUDE.md`. As que mais evitam confusão: "passo" nunca é capítulo do livro, e "idêntica" quer dizer zero pixel diferente.

### Proposta 5. A regra do `.gitattributes`
**Recomendo** pôr `* text=auto eol=lf` na primeira linha, acima das regras do Librarian. Ainda não apliquei.

Testei em dois clones descartáveis, antes e depois da regra, com `core.autocrlf=true` [verificado]:

| O quê | Antes | Depois |
|---|---|---|
| `librarian.json`, `ai/librarian/`, `ai/consultas/`: bytes gravados | preservados, até com CRLF | iguais |
| Conteúdo já versionado | — | nenhum arquivo aparece como mudado, além do próprio `.gitattributes` |
| PNG (conferido em `cap14.png`) | intacto | intacto |
| Outros textos, na pasta do Windows | CRLF | LF |

**Efeito a aceitar:** a última linha inclui `src`, `tests` e `ai/acervo/`, que o Librarian lê e não têm regra própria. Num checkout novo no Windows, esses arquivos passam a ter LF. Não sei se o Librarian calcula hash deles pelos bytes; não procurei fora desta pasta.

## 4. Testes
Não rodei de novo: nenhum código mudou desde os 212 que passaram na Parada 1.

## 5. Revisão separada
Não houve: a parada só tem documentos.

## 6. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `CLAUDE.md`, "O que é e o que não faz" | a sua frase e os três limites | o objetivo está certo |
| `docs/plan/decisions/step-00.md` | D-1 a D-5 | as suas decisões foram registradas como você disse |
| `docs/plan/status.md`, segunda tabela de "Para acompanhar" | o passo de cada defeito que você não citou | você aceita a ligação que propus |
| Seção 3 deste relatório | cinco propostas | você aceita ou muda cada uma |

## 7. Depois do "validado"
1. Registrar as propostas aceitas a partir de D-6 e tirar as marcas de proposta.
2. Copiar `scripts/` do Enki para `tools/enki/`, criar o `enki.json` com `{ "asciiCommits": true }` e pôr a regra do `.gitattributes`.
3. Commit, sem push:

```
Base do metodo Enki: objetivo, plano, decisoes, estado e ferramentas
```

## 8. Depois da validação
As cinco propostas foram aceitas, com estes ajustes da pessoa:
- no portão, `serious` não recebe "diferente" (D-6);
- a troca das referências depois de uma mudança aprovada fica registrada, sem solução, para a spec do passo 1 ([estado](../../plan/status.md));
- comentários no código em português sem acentos, com passo e decisão (D-11).

Entraram as ferramentas do Enki 0.3.0, copiadas sem mudança para `tools/enki/`, o `enki.json` só com `asciiCommits` e a regra do `.gitattributes`. A seção `gate` nasce no passo 1.
