# Passagem de sessão

**Atualizada em:** 2026-12-31. Só o estado atual; ao atualizar, substitua.

- **Passo e parada:** passo 3, com a spec validada em 2026-12-31. A próxima é a P1, que não começou.
- **Pronto, sem commit:** nada.
- **Commitado, sem push:** a spec do passo 3, com os relatórios e o protótipo: `Spec do passo 3: performance, com as decisoes D-27 a D-34`. O commit leva também a D-35 e a D-36, tomadas na validação.
- **Commitado, com push:** tudo até `e2309d3`, no ramo `enki`, com o [CI verde](https://github.com/ViniciusSJV/renderer/actions/runs/52895935407) nos 6 jobs. O repositório é público.
- **Autorizado pela pessoa:** nada em aberto. Não autorizado: a P1 e o push.
- **Esperando a pessoa:** a autorização para começar a P1.
- **A trava** pergunta antes do commit e do push.
- **Na caixa:** nada; próximo número livre, D-37.
- **Para a próxima sessão:**
  - a P1 só cria `tests/speed_guard.rs`; o arquivo ensaiado está em `docs/reports/documentation-03/prototype/`, com os diffs de cada parada, sem os comentários de origem que a D-11 pede;
  - a P1 fica pronta quando 228 testes passam no código de hoje e os 10 erros plantados, um por vez em cópia, são pegos; a tabela está na spec;
  - a P5 são duas paradas (D-35); na P5a, comparar `local_intersect` com `local_same.rs`, porque os testes sozinhos deixaram passar um erro no ensaio;
  - ganho abaixo do piso da spec é parada, antes do commit (D-27);
  - medida de tempo com gravação de vídeo: escrever "PAUSE A GRAVAÇÃO", esperar "pausada" e, no fim, escrever "PODE GRAVAR";
  - o portão roda sem previsão: qualquer `diferente` reprova;
  - a conta da inversa é "exatamente assim": outra ordem muda o `cap12`;
  - nenhuma cena nova da régua pode olhar na direção do `up` até o passo 6 (D-26);
  - antes do push, varrer caminho de máquina, e-mail em arquivo, chave, token e dado de pessoa; link de página pública citada como fonte não para o push (a pessoa, 2026-12-31);
  - versão do Node no CI: está no log do run, que pede login no GitHub; a pessoa pode dizer qual é;
  - o GitHub avisou de 1 vulnerabilidade alta no ramo padrão (alerta 1 do Dependabot). Não foi investigada;
  - os programas de `caps/` sobrescrevem imagens versionadas: rodar de uma pasta fora do repositório.
- **Pode afirmar:** em cópias, no Windows, as sete mudanças dão as 12 imagens idênticas e um render de 9 a 12 vezes mais rápido nesta máquina. **Não pode afirmar:** o mesmo no Linux, nem que o projeto já está mais rápido.
