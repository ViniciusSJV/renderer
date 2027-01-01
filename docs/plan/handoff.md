# Passagem de sessão

**Atualizada em:** 2027-01-01. Só o estado atual; ao atualizar, substitua.

- **Passo e parada:** passo 3, com a P5b validada em 2027-01-01. A seguir, **os testes que faltam (D-46)**, num commit só deles, em sessão nova; depois, a P6. Nenhum dos dois começou.
- **Pronto, sem commit:** nada.
- **Commitado:** a P5b, no topo do ramo `enki`, com push pedido pela pessoa em 2027-01-01.
- **Esperando a pessoa:** a autorização dos testes da D-46.
- **A trava** pergunta antes do commit e do push. Ela recusa também `git checkout .`, até numa cópia: restaure copiando os arquivos.
- **Na caixa:** nada; próximo número livre, D-47.
- **Para os testes da D-46:**
  - confira antes: ramo `enki`, árvore limpa, e o CI do topo verde com `ci-green.js`. Só o topo do push tem CI;
  - só `tests/speed_guard.rs`, `CLAUDE.md` (a contagem) e `docs/`. Nenhuma linha de `src/` muda;
  - o que falta, com as linhas, está no [relatório da P5b](../reports/step-03/stop-5.md), seção 7:
    - **A1:** tampas do cilindro e do cone com o raio subindo, por `each_t`. Hoje todo caso de tampa desce;
    - **A2:** cone, raio paralelo à lateral que toque uma tampa; e um com `b > 0`;
    - **A3:** triângulo visto pela outra face, com `t` fixo;
    - **A4:** limites do cone (`<`, e não `<=`) e a borda da tampa;
    - **R7:** `n1` e `n2` de dois vidros com o mesmo `t`. O render só pergunta pelo primeiro acerto com aquele `t`, então a cor não mostra o erro: pergunte pelo segundo, com `Hit::prepare_computations`, que é público;
    - **R8 e R9:** grupo com filhos e subgrupos juntos; no empate, ganha o filho;
  - cada teste falha com o erro dele plantado, e pelo motivo certo. Plante os sete, com a cópia sem erro antes;
  - **não grave defeito conhecido como certo:** a tampa do cone fora da altura 1 e o `t` do raio paralelo à lateral estão errados hoje, e são do passo 5;
  - a contagem nova muda em `CLAUDE.md` e na spec: eram 245, e 247 da P6 em diante.
- **Para a P6, depois:**
  - confira que o commit dos testes está no topo, com CI verde;
  - as atenções do revisor estão na spec, em "Paradas" (D-37): R9 de novo, luz e ponto exatamente na malha, caixa pulada sem folga, e o NaN contado como "atrás" (D-42);
  - a caça da sombra, `shadow_hunt.rs`, com outra semente. O [comparador da P5b](../reports/step-03/p5b-compare.rs) também confere sombra, com a luz exatamente na superfície; mas a P6 muda de propósito a resposta do `t` NaN (tabela da spec), e nesses raios ele vai acusar diferença;
  - piso: 17% na `cena_video` e 10% na `librarian_measure`, contra a P5b.
- **O rodízio da medida, consertado (da P6 em diante):** na P5b, a mesma versão rodou duas vezes seguidas em duas trocas de rodada. Com A, a anterior; B, o controle; C, a nova, use `ABC BCA CAB ACB CBA BAC`, em 6 rodadas: cada uma fica 2 vezes em cada posição, e nenhuma se repete na troca. O roteiro confere isso antes de medir e **para** se houver repetição, em vez de só avisar. Uma medida jogada fora antes de cada cena. Mais na spec, em "Como medir o tempo".
- **Ao plantar erros em cópias:** rode antes a cópia sem erro. Copiar arquivos no Windows mantém a data, e o cargo pode reaproveitar o programa anterior.
- **Para a P7:** a conta da inversa é "exatamente assim": outra ordem muda o `cap12`. O caso 18 compara com uma cópia congelada; se falhar, é parada, e não motivo para mudar o teste.
- **Em qualquer parada:**
  - o portão roda sem previsão: qualquer `diferente` reprova;
  - nenhuma cena nova da régua pode olhar na direção do `up`: limite conhecido, sem passo (D-26, D-38);
  - antes do push, varrer caminho de máquina, e-mail em arquivo, chave, token e dado de pessoa; link de página pública citada como fonte não para o push (a pessoa, 2026-12-31);
  - os programas de `caps/` sobrescrevem imagens versionadas: rodar de uma pasta fora do repositório.
- **Sem investigar:** o GitHub avisou de 1 vulnerabilidade alta no ramo padrão (alerta 1 do Dependabot).
- **Pode afirmar:** nesta máquina, no Windows, a P5b leva a `cena_video` em 1920x1080 de 1693 para 1034 ms e a `librarian_measure` em 4K de 1638 para 830 ms, contra a P4, com as 12 imagens idênticas. Em cópias, as sete mudanças juntas dão de 9 a 12 vezes. **Não pode afirmar:** o mesmo no Linux.
