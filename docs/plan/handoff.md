# Passagem de sessão

**Atualizada em:** 2027-01-02. Só o estado atual; ao atualizar, substitua.

- **Passo e parada:** passo 3, com a P7, a P8 e o teste do limite da inversa (D-51) validados em 2027-01-02. Falta só a **P9**, o fechamento, em sessão nova: spec, "Paradas", 3a e 3b.
- **Commitado e com push:** tudo, no ramo `enki`. O push leva a P7, a P8 e o teste juntos. **Antes de começar,** confira o CI do último commit com `ci-green.js`: é a primeira vez que a P8 roda no Linux.
- **Esperando a pessoa:** a autorização da P9.
- **A trava** pergunta antes do commit e do push. Ela recusa também `git checkout .`, até numa cópia: restaure copiando os arquivos.
- **Na caixa:** nada; próximo número livre, D-54.
- **O rodízio da medida, consertado (da P6 em diante):** na P5b, a mesma versão rodou duas vezes seguidas em duas trocas de rodada. Com A, a anterior; B, o controle; C, a nova, use `ABC BCA CAB ACB CBA BAC`, em 6 rodadas: cada uma fica 2 vezes em cada posição, e nenhuma se repete na troca. O roteiro confere isso antes de medir e **para** se houver repetição, em vez de só avisar. Uma medida jogada fora antes de cada cena. Mais na spec, em "Como medir o tempo".
- **Ao plantar erros em cópias:** rode antes a cópia sem erro. Copiar arquivos no Windows mantém a data, e o cargo pode reaproveitar o programa anterior. Cada cópia leva a sua própria pasta `target`: com uma só para todas, a cópia limpa rodou com o erro da anterior (D-46). Exija a linha `Compiling renderer` em cada rodada.
- **Para a P9, 3a:** três medidas no mesmo bloco, 5 vezes cada: `cena_video` em 1920x1080 e 4K, e `librarian_measure` em 4K, em `e2309d3`, na P7 (`8c5bdc4`) e na P8 (`425e122`). `e2309d3` é lento: cerca de 7, 29 e 4 s por medida. Contagens finais e portão. **Pare antes de gravar a linha de base.**
- **Para a P9, 3b:** acertar no `CLAUDE.md` o tempo do portão, que ainda diz 57 s e hoje é de cerca de 15 a 27 s, e o da `cena_video`, de antes do passo 3. Na spec, "outra ordem muda o `cap12`" não se confirmou em três ordens da soma plantadas na P7: mudam os últimos bits, e as 12 imagens não. Trocar a divisão por `1/determinant` muda, sim, 8635 pixels.
- **Ponto de partida da P9:** 262 testes, 22 da régua, portão com 12 `identica`. `cena_video` em 1920x1080: 771 ms na P7, 662 na P8. `librarian_measure` em 4K: 545 e 467 ms. O controle não pende mais para um lado.
- **`cargo test` não testa a compilação da P8:** para isso, `cargo test --release --locked`. No CI, só a `regua` e o `sistemas` a veem.
- **Em qualquer parada:**
  - o portão roda sem previsão: qualquer `diferente` reprova;
  - nenhuma cena nova da régua pode olhar na direção do `up`: limite conhecido, sem passo (D-26, D-38);
  - antes do push, varrer caminho de máquina, e-mail em arquivo, chave, token e dado de pessoa; link de página pública citada como fonte não para o push (a pessoa, 2026-12-31);
  - os programas de `caps/` sobrescrevem imagens versionadas: rodar de uma pasta fora do repositório.
- **Sem investigar:** o GitHub avisou de 1 vulnerabilidade alta no ramo padrão (alerta 1 do Dependabot).
- **Pode afirmar:** nesta máquina, no Windows, contra a P6, a P7 com a P8 levam a `cena_video` em 1920x1080 de 806 para 662 ms e a `librarian_measure` em 4K de 710 para 467 ms, com as 12 imagens idênticas. **Não pode afirmar:** o tempo no Linux, sem medida; nem o ganho total do passo, que sai da P9.
