# Decisões da preparação

"Por quê" só traz razão que a pessoa disse ou que o mapa mostra; quando ela não disse, está escrito.

## D-1
**O erro da câmera (R1) vira um passo próprio, logo depois do portão (a pessoa, 2026-12-29).**
- **Por quê:** a pessoa não disse. O mapa mostra que as referências gravariam o erro como certo.
- **Medido:** a matriz usa `-forward.x` onde devia usar `-forward.y`, e um teste espera o valor errado; [mapa](../../reports/mapping/01-render-flow.md), R1.
- **Condições:** o passo 1 guarda as referências como são hoje, com o erro anotado. A correção muda as imagens com previsão.
- **Onde entra:** [plan.md](../plan.md), passos 1 e 2.

## D-2
**A ordem é: 1 CI, referências e portão; 2 câmera; 3 performance; 4 sombra do vidro; 5 capítulo 16; 6 página web (a pessoa, 2026-12-29).**
- **Por quê:** consequência de D-1; o resto mantém a ordem original.
- **Condições:** nenhum passo começa sem spec validada e autorização.
- **Onde entra:** [plan.md](../plan.md), "Os passos".

## D-3
**Os outros defeitos do mapa entram em "para acompanhar", cada um ligado ao passo que o tocar (a pessoa, 2026-12-29).**
- **Por quê:** a pessoa não disse.
- **Condições:** R2 fica no passo 4; R5 e R6, no 5. Nenhum é corrigido fora de um passo.
- **Onde entra:** [status.md](../status.md), "Para acompanhar". Os passos dos defeitos que a pessoa não citou são proposta do agente, validada com a base.

## D-4
**O objetivo e o que o projeto não faz (a pessoa, 2026-12-29; os dois primeiros limites, proposta do agente).**
- **Objetivo:** "Evoluir este ray tracer em Rust, feito com o livro The Ray Tracer Challenge: mais rápido, com a sombra do vidro certa, o capítulo 16 e uma página simples para montar a cena."
- **Não faz:** não muda nem usa como processo o que é do Librarian; não troca a imagem para ganhar velocidade; a página não renderiza na tela: monta a cena e gera a imagem.
- **Onde entra:** [CLAUDE.md](../../../CLAUDE.md).

## D-5
**O prefixo das decisões é `D-`; os commits são em português, sem acentos e sem coautoria (a pessoa, 2026-12-29).**
- **Condições:** o `enki.json`, quando for criado, leva `"asciiCommits": true`.
- **Onde entra:** [CLAUDE.md](../../../CLAUDE.md), "Regras fixas".

## D-6
**Erro grave são quatro casos; no portão, `serious` só recebe os que nunca podem passar (a pessoa, 2026-12-29; os quatro casos, proposta do agente; o ajuste do `serious`, da pessoa).**
- **Os quatro casos:** (1) numa cena da régua, o render quebra ou não grava uma imagem válida; (2) a mesma cena, no mesmo commit, dá pixels diferentes entre execuções, números de threads ou sistemas do CI; (3) uma imagem muda fora da previsão, ou em passo que prometeu imagem idêntica; (4) uma referência é regravada sem a pessoa dizer "pode gravar".
- **No `serious` do `enki.json`:** a cena quebrou ou gerou imagem inválida; a cena saiu instável entre execuções ou threads. "Diferente" não entra.
- **Por quê:** o portão reprova categoria grave mesmo prevista, e os passos 2 e 4 mudam imagens de propósito. Mudança fora da previsão o portão já reprova sozinho.
- **Onde entra:** [CLAUDE.md](../../../CLAUDE.md), "Regras fixas"; a seção `gate` do `enki.json`, no passo 1.

## D-7
**A régua compara os pixels depois de abrir a imagem, com tolerância zero (a pessoa, 2026-12-29; proposta do agente).**
- **Por quê:** não depende do compactador do PNG nem do fim de linha do PPM, e mostra onde mudou.
- **Medido:** 5 das 11 imagens que os capítulos regravam não batem com o código de hoje; [mapa](../../reports/mapping/01-render-flow.md), seção 4.
- **Condições:** as referências são geradas pelo código de hoje; as imagens versionadas ficam como estão. O relatório mostra o hash, os pixels diferentes e a maior diferença. Diferença entre sistemas para o trabalho e vai à pessoa. A lista de cenas fecha na spec do passo 1.
- **Recusadas:** SHA256 do arquivo, porque acusa mudança só de compactação; tolerância maior que zero, porque deixa passar mudança pequena.
- **Onde entra:** passo 1.

## D-8
**O CI roda em Linux e Windows x86-64, com o Rust fixo em 1.98.1 (a pessoa, 2026-12-29; proposta do agente).**
- **Por quê:** versão nova do compilador ou do sistema pode mudar o arredondamento [previsão].
- **Condições:** `cargo test --locked` e a régua em release, a cada push e pull request; a falha de um sistema não cancela o outro; sistema com versão fixa, a fechar na spec do passo 1.
- **Recusadas:** macOS, porque ninguém mediu o projeto nele; testes com `librarian-count`, porque são do Librarian e dependem de tempo.
- **Onde entra:** passo 1.

## D-9
**O vocabulário é a tabela do CLAUDE.md (a pessoa, 2026-12-29; proposta do agente).**
- **Por quê:** uma palavra para cada coisa; "passo" nunca é capítulo do livro.
- **Onde entra:** [CLAUDE.md](../../../CLAUDE.md), "Vocabulário".

## D-10
**A primeira linha do `.gitattributes` é `* text=auto eol=lf`, acima das regras do Librarian (a pessoa, 2026-12-29; proposta do agente).**
- **Por quê:** o fim de linha do Windows muda o hash dos arquivos.
- **Medido:** em clones descartáveis, as três regras do Librarian mantiveram o efeito; [relatório](../../reports/step-00/stop-2.md), proposta 5.
- **Condições:** o efeito das linhas do Librarian não muda. Aceito: `src`, `tests` e `ai/acervo/` passam a LF em checkouts novos no Windows.
- **Onde entra:** `.gitattributes`.

## D-11
**Comentários no código são em português sem acentos, com o passo e a decisão, como `Passo 4 (D-n): ...` (a pessoa, 2026-12-29).**
- **Por quê:** a pessoa não disse. O código tem hoje comentários em português e em inglês.
- **Onde entra:** [CLAUDE.md](../../../CLAUDE.md), "Regras fixas".
