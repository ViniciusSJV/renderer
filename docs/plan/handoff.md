# Passagem de sessão

**Atualizada em:** 2026-12-31. Só o estado atual; ao atualizar, substitua.

- **Passo e parada:** passo 3, com a P2 validada em 2026-12-31. A próxima é a rodada da P3 com a P4 (D-41), que não começou e pede sessão nova.
- **Pronto, sem commit:** nada.
- **Commitado:** até a P1, `3a33412`, com push e CI verde nos 6 jobs. A P2, com as decisões D-38 a D-41, no ramo `enki`, sem push.
- **Esperando a pessoa:** o pedido do push da P2 e a autorização da P3 com a P4.
- **A trava** pergunta antes do commit e do push. Ela recusa também `git checkout .`, até numa cópia: restaure copiando os arquivos.
- **Na caixa:** nada; próximo número livre, D-42.
- **Para a P3 com a P4:**
  - confira antes: a P2 commitada, árvore limpa. O CI da P2 só existe depois do push; se não houve, mostre à pessoa antes de começar;
  - uma rodada, um relatório, um "validado", **dois commits**. Faça e confira a P3 inteira antes da P4, e guarde cada estado, para cada commit levar só a sua mudança;
  - ensaios: `docs/reports/documentation-03/prototype/p3.diff` e `p4.diff`. As duas linhas da P4 são "exatamente assim", na spec;
  - 238 testes nas duas. Portão sem previsão, erros replantados e contagem por mudança: a P3 baixa as inversas para 26870, e a P4 baixa quase todas; os números estão na spec;
  - replantar: na P3, os da identidade e do transform de grupo; na P4, luz atrás com o limite errado, luz rente e as duas luzes. As trocas estão no [relatório da P1](../reports/step-03/stop-1.md), seções 5, 8 e 9;
  - atenção do revisor: transform de subgrupo ignorado (P3); transform quase identidade, -0 e NaN (P3); superfície vista por dentro e luz rente (P4);
  - tempo, em rodízio: P2, P2 repetida, P3 e P4, com "PAUSE A GRAVAÇÃO" e "PODE GRAVAR". Pisos na `cena_video`: P3 -70% contra a P2; P4 -13% contra a P3. Nenhuma cena piora mais de 3%.
- **Para as paradas seguintes:**
  - as atenções do revisor de cada uma estão na spec, em "Paradas" (D-37);
  - a P5 são duas paradas (D-35); na P5a, comparar `local_intersect` com `local_same.rs` é obrigatório;
  - a conta da inversa é "exatamente assim": outra ordem muda o `cap12`. O caso 18 compara com uma cópia congelada; se falhar, é parada, e não motivo para mudar o teste.
- **Em qualquer parada:**
  - o portão roda sem previsão: qualquer `diferente` reprova;
  - nenhuma cena nova da régua pode olhar na direção do `up`: limite conhecido, sem passo (D-26, D-38);
  - antes do push, varrer caminho de máquina, e-mail em arquivo, chave, token e dado de pessoa; link de página pública citada como fonte não para o push (a pessoa, 2026-12-31);
  - os programas de `caps/` sobrescrevem imagens versionadas: rodar de uma pasta fora do repositório.
- **Sem investigar:** o GitHub avisou de 1 vulnerabilidade alta no ramo padrão (alerta 1 do Dependabot).
- **Pode afirmar:** a P2 deixou a `librarian_measure` 46% mais rápida nesta máquina, no Windows, com as 12 imagens idênticas. Em cópias, as sete mudanças juntas dão de 9 a 12 vezes. **Não pode afirmar:** o mesmo no Linux.
