# Decisões do passo 1

Onde uma decisão diz `refs/`, a pasta é `tools/ruler/refs/`; o motivo está na [spec](../spec-01-gate.md).

## D-12
**A régua tem 12 cenas: `cap4`, `cap5`, `cap6`, `cap7`, `cap9` a `cap15` e `cena_video` em 480x270 (a pessoa, 2026-12-29; proposta e recomendação do agente).**
- **Condição (da pessoa):** cenas novas entram na régua quando um passo criar algo que nenhuma das 12 cobre, como o CSG.
- **Medido:** 28,3 s com 4 threads; pixels idênticos com 1, 2, 4 e 24 threads; [relatório](../../reports/documentation-01/stop-1.md), seção 3.
- **Recusadas:** sem o `cap15`, que perde a única malha com transform no grupo; `cena_video` em 960x540, que soma 7,7 s na primeira execução.
- **Onde entra:** spec do passo 1, lista de cenas; a condição vale também para as specs dos passos seguintes.

## D-13
**O `cap6` é corrigido numa parada própria, antes de gravar as referências; é exceção à D-7, que manda gerá-las pelo código de hoje (a pessoa, 2026-12-29; proposta e recomendação do agente).**
- **O que muda:** em `caps/cap6.rs:53`, `true` vira `false`.
- **Medido:** corrigido, sai igual ao `cap6.ppm` versionado, com zero pixel diferente; [relatório](../../reports/documentation-01/stop-1.md), decisão 2. No Linux, a pessoa mediu o mesmo, fora daqui.
- **Na mesma parada:** corrigir o teste do fim de linha do PPM, `src/canvas.rs:232`. **Condição (da pessoa):** o teste corrigido precisa falhar se o PPM não terminar com fim de linha, e o relatório da parada mostra isso.
- **O `cap7` fica como está, anotado:** grava `cap8.ppm`, mas a régua usa o nome do programa; mudar o nome sobrescreveria o `cap7.ppm` versionado.
- **Recusada:** gravar a referência com o defeito, porque a cena quase não testaria a iluminação e corrigir depois exigiria trocar a referência.
- **Onde entra:** spec do passo 1, primeira parada, e "Limites que ficam" (`cap7`).

## D-14
**A referência é trocada na ordem do relatório, com PNG no Git, registro, commit próprio e conferência no CI; a entrada na `master` é por pull request, com commit de merge, sem squash (a pessoa, 2026-12-29; sequência e travas, proposta e recomendação do agente; as condições, da pessoa).**
- **Ordem:** portão aprova contra a previsão; "pode gravar"; troca só das cenas previstas; portão de novo, sem previsão, tudo `identica`; só então grava a linha de base. [Relatório](../../reports/documentation-01/stop-1.md), seção 5.
- **Condições a incluir na spec:**
  - a conferência do histórico olha cada commit do ramo e não reprova o commit de merge, nem o merge temporário que o GitHub cria para testar o pull request;
  - o CI baixa o histórico necessário;
  - três testes: commit misto reprova, commits separados passam, merge passa;
  - o commit do código e o da troca de referência sobem no mesmo push, para o CI não ficar vermelho no meio;
  - limite escrito: a trava não prova quem aprovou;
  - dois casos a mais (proposta do agente, aceita pela pessoa em 2026-12-29): merge que altera `refs/` por conta própria, diferente dos dois lados, reprova; com histórico incompleto, a conferência para com erro.
- **Recusadas:** guardar só o hash, sem antes, depois nem mapa; a mesma troca sem a conferência no CI.
- **Onde entra:** spec do passo 1: medidor, CI, testes, "Limites que ficam" e fechamento.

## D-15
**Ao gerar PNG ou PPM, o programa conta os pixels de cor inválida e avisa; o medidor marca `quebrou`. Amplia a D-6: cor infinita também é erro grave, como a NaN (a pessoa, 2026-12-29; proposta e recomendação do agente).**
- **Por quê:** na imagem, a cor inválida vira 0 ou 255 e parece normal (`src/color.rs:26`).
- **Medido:** nenhuma cor NaN ou infinita nas 12 cenas; [relatório](../../reports/documentation-01/stop-1.md), decisão 4.
- **Condições (da pessoa):** o aviso sai uma vez por imagem, com a contagem; a imagem não muda; um teste com NaN e um com infinito.
- **Recusadas:** parar o programa com erro, porque um render longo se perde por um pixel; não detectar, porque deixa um caso da D-6 sem vigia.
- **Onde entra:** spec do passo 1, `src/canvas.rs` e medidor; `CLAUDE.md`, "Regras fixas", erro grave 1; `status.md`, linha "Cor NaN vira 1.0 sem aviso".

## D-16
**O Rust 1.98.1 é fixado no arquivo do CI, e o medidor recusa outra versão (a pessoa, 2026-12-29; proposta e recomendação do agente). Completa a D-8.**
- **Por quê:** o Rust local é o canal `stable`, que avança; sem a recusa, uma diferença de compilador pareceria mudança de imagem.
- **Condições (da pessoa):**
  - a mensagem de recusa diz a versão esperada, a encontrada e o que fazer;
  - nada é instalado sem pedir à pessoa;
  - as medidas de tempo do passo 3 anotam a versão do Rust;
  - no CI, poucas ações, de fonte oficial, com versão fixa.
- **Sistemas:** `ubuntu-24.04` e `windows-2025`, **a confirmar**. Se um nome não servir, a troca vai à pessoa.
- **Autorizado para a Parada 2:** consultar só as páginas oficiais do GitHub, para conferir esses nomes, até quando são oferecidos e as versões atuais das ações. Registrar o link e a data de cada consulta.
- **Recusadas:** `rust-toolchain.toml` na raiz, porque deve baixar o 1.98.1 aqui e vale também para os comandos do Librarian; fixar só no CI, sem conferir aqui.
- **Onde entra:** spec do passo 1, CI e medidor; spec do passo 3, medidas de tempo.

## D-17
**Um push a mais, só quando a pessoa pedir, na hora, depois da parada da régua: o CI compara Linux e Windows antes do "pode gravar" (a pessoa, 2026-12-29; proposta e recomendação do agente).**
- **Por quê:** as referências nascem no Windows; se os sistemas discordarem, é melhor saber antes de elas entrarem no histórico.
- **Condições (da pessoa):**
  - o único vermelho aceito nesse run é a régua sem referência; qualquer outra falha é parada;
  - antes do push, listar tudo o que vai subir e procurar, nos arquivos e nas mensagens de commit: caminho da máquina da pessoa, e-mail, nome de outra pessoa, chave ou token.
- **Relação com a D-14:** subir código e referência no mesmo push vale para trocar uma referência que já existe; esta é a primeira gravação.
- **Recusadas:** um push só, no fechamento; a pessoa rodar o medidor no Linux dela, porque não testa o CI nem o Linux do GitHub.
- **Onde entra:** spec do passo 1, entre a P3 e a P4.

## D-18
**O `--accept` recusa cena sem referência que já está na linha de base; completa a D-14 (a pessoa, 2026-12-29; proposta e recomendação do agente).**
- **Por quê:** apagar a referência antiga fazia a cena mudada parecer nova, e cena nova não precisa de previsão.
- **Aceitos na mesma resposta, além da spec:** o medidor recompila o pacote do zero; o job `regua` exige todas as cenas idênticas; PNG com transparência ou bloco extra é `quebrou`; no merge, o `refs.json` é conferido registro por registro.
- **Recusada:** deixar como limite escrito, com a pessoa olhando o commit da troca.
- **Limite:** quem também apagar a linha de base passa; a mudança aparece no commit.
- **Onde entra:** `tools/ruler/measure.js`, na troca de referência.
