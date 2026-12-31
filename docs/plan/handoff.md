# Passagem de sessão

**Atualizada em:** 2026-12-31. Só o estado atual; ao atualizar, substitua.

- **Passo e parada:** passo 3, com a P1 validada em 2026-12-31. A próxima é a P2, que não começou e pede sessão nova.
- **Pronto, sem commit:** nada.
- **Commitado:** a spec do passo 3 (`387e27a`) e a P1, `Passo 3, P1: testes de malha, sombra, empate, inversa e NaN antes de acelerar (D-37)`, no ramo `enki`. A pessoa pediu o push dos dois.
- **CI:** o último resultado escrito aqui é o de `e2309d3`, verde nos 6 jobs. O da P1 só sai depois do push, então confira antes de começar: `node tools/enki/ci-green.js --repo ViniciusSJV/renderer --sha <commit inteiro>`. Se não estiver verde, pare e mostre.
- **Autorizado pela pessoa:** nada em aberto. Não autorizado: a P2.
- **Esperando a pessoa:** a autorização para começar a P2.
- **A trava** pergunta antes do commit e do push. Ela recusa também `git checkout .`, até numa cópia: restaure copiando os arquivos.
- **Na caixa:** nada; próximo número livre, D-38.
- **Para a P2:**
  - cada thread recebe linhas da tela e pinta nelas, sem `Mutex`; sem `with_max_len`, que é a F, recusada. Só `src/camera.rs` e `src/canvas.rs` mudam; o ensaio está em `docs/reports/documentation-03/prototype/p2.diff`;
  - passam 237 testes. O caso 10, tamanhos estranhos, é o desta parada;
  - replantar o erro que toca este lugar: a sobra de linhas não pintada, em blocos de 8. A troca está no [relatório da P1](../reports/step-03/stop-1.md), seções 8 e 9;
  - **atenção do revisor:** imagem de largura 0. Hoje sai vazia; fatiar a tela em pedaços de tamanho 0 quebra o programa, e nem os testes nem a régua pegam;
  - medida de tempo: a P1 (antiga), ela mesma repetida (controle) e a P2, em rodízio, 5 rodadas, nas duas cenas da spec. Escrever "PAUSE A GRAVAÇÃO", esperar "pausada" e, no fim, "PODE GRAVAR";
  - piso: `librarian_measure` com -40% ou mais; `cena_video` pode piorar até 3%. Fora disso, parar e mostrar antes do commit (D-27);
  - a contagem da malha 64x64 não muda na P2.
- **Para as paradas seguintes:**
  - as atenções do revisor de cada uma estão na spec, em "Paradas" (D-37);
  - a P5 são duas paradas (D-35); na P5a, comparar `local_intersect` com `local_same.rs` é obrigatório;
  - a conta da inversa é "exatamente assim": outra ordem muda o `cap12`. O caso 18 compara com uma cópia congelada; se falhar, é parada, e não motivo para mudar o teste.
- **Em qualquer parada:**
  - o portão roda sem previsão: qualquer `diferente` reprova;
  - nenhuma cena nova da régua pode olhar na direção do `up` até o passo 6 (D-26);
  - antes do push, varrer caminho de máquina, e-mail em arquivo, chave, token e dado de pessoa; link de página pública citada como fonte não para o push (a pessoa, 2026-12-31);
  - os programas de `caps/` sobrescrevem imagens versionadas: rodar de uma pasta fora do repositório.
- **Sem investigar:** o GitHub avisou de 1 vulnerabilidade alta no ramo padrão (alerta 1 do Dependabot).
- **Pode afirmar:** em cópias, no Windows, as sete mudanças dão as 12 imagens idênticas e um render de 9 a 12 vezes mais rápido nesta máquina, e passam nos 239 testes. **Não pode afirmar:** o mesmo no Linux, nem que o projeto já está mais rápido.
