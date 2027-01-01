# Passagem de sessão

**Atualizada em:** 2027-01-01. Só o estado atual; ao atualizar, substitua.

- **Passo e parada:** passo 3, com a P5a validada em 2027-01-01. A próxima é a P5b, sozinha, que não começou e pede sessão nova.
- **Pronto, sem commit:** nada.
- **Commitado:** a P5a, no topo do ramo `enki`, com push pedido pela pessoa em 2027-01-01.
- **Esperando a pessoa:** a autorização da P5b.
- **A trava** pergunta antes do commit e do push. Ela recusa também `git checkout .`, até numa cópia: restaure copiando os arquivos.
- **Na caixa:** nada; próximo número livre, D-46.
- **Para a P5b:**
  - confira antes: ramo `enki`, árvore limpa, e o CI do topo verde com `ci-green.js`. Só o topo do push tem CI;
  - **a primeira tarefa do revisor é reler os testes corrigidos da P5a, que ele não viu depois da correção, e tentar passar código errado por eles.** São os quatro do fim de `tests/speed_guard.rs`, do comentário "Passo 3 (D-44): daqui ao fim" em diante. O que ele achou antes está no [relatório da P5a](../reports/step-03/stop-4.md), seção 19;
  - **condição da pessoa (D-45): se a `librarian_measure` não ganhar pelo menos 48% contra a P4, pare. A P5a volta para decisão junto com a P5b.** Na `cena_video`, o piso é 34%, também contra a P4;
  - só `src/object.rs`, `src/groups.rs`, `src/intersection.rs` e `src/world.rs`. O caminho antigo (`intersect_world`, `Groups::intersect`) fica: é o gabarito do novo;
  - ensaio: `docs/reports/documentation-03/prototype/p5b.diff`. Ele não tem os comentários com a origem;
  - ordenar uma vez, com `sort_by`, estável; no empate, ganha o primeiro do mundo. `each_t` entrega os `t` sem ordenar, os negativos também, e o vidro precisa deles;
  - 245 testes; portão sem previsão, 12 `identica`; contagem igual à da P4, com dois contadores novos, `Groups::collect` e `Intersectable::intersect_t` (D-30);
  - replantar os que tocam o lugar: R3, R5 a R9 e R15 da [P1](../reports/step-03/stop-1.md), seções 5, 8 e 9. R7, R8 e R9 não são pegos por teste nem pela régua: o revisor os procura no código;
  - tempo, em rodízio: P4, P4 repetida, P5a e P5b, com "PAUSE A GRAVAÇÃO" e "PODE GRAVAR". A P4 é o commit `00b742e`; a P5a entra só para mostrar a parte de cada uma.
- **Ao plantar erros em cópias:** rode antes a cópia sem erro. Copiar arquivos no Windows mantém a data, e o cargo pode reaproveitar o programa anterior.
- **Para as paradas seguintes:**
  - antes da P7, mudar o rodízio da medida: na `librarian_measure`, o controle saiu mais lento nos cinco blocos de 2027-01-01. Como fazer está na spec, em "Como medir o tempo";
  - as atenções do revisor de cada uma estão na spec, em "Paradas" (D-37). Na P6 entrou o NaN contado como "atrás" (D-42);
  - a conta da inversa é "exatamente assim": outra ordem muda o `cap12`. O caso 18 compara com uma cópia congelada; se falhar, é parada, e não motivo para mudar o teste.
- **Em qualquer parada:**
  - o portão roda sem previsão: qualquer `diferente` reprova;
  - nenhuma cena nova da régua pode olhar na direção do `up`: limite conhecido, sem passo (D-26, D-38);
  - antes do push, varrer caminho de máquina, e-mail em arquivo, chave, token e dado de pessoa; link de página pública citada como fonte não para o push (a pessoa, 2026-12-31);
  - os programas de `caps/` sobrescrevem imagens versionadas: rodar de uma pasta fora do repositório.
- **Sem investigar:** o GitHub avisou de 1 vulnerabilidade alta no ramo padrão (alerta 1 do Dependabot).
- **Pode afirmar:** nesta máquina, no Windows, a `cena_video` em 1920x1080 caiu de 7562 para 1699 ms com a P3 e a P4, com as 12 imagens idênticas; a P5a não muda esse tempo. Em cópias, as sete mudanças juntas dão de 9 a 12 vezes. **Não pode afirmar:** o mesmo no Linux.
