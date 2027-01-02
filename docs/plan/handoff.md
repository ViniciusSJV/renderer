# Passagem de sessão

**Atualizada em:** 2027-01-02. Só o estado atual; ao atualizar, substitua.

- **Passo e parada:** o passo 3 foi todo validado, com a P9 em 2027-01-02. O próximo trabalho é **documentar o passo 4**, a sombra do vidro: medir e escrever a spec, em sessão nova. Nenhuma linha de código antes da spec validada.
- **Primeira coisa a fazer:** conferir o CI do commit da P9 com `ci-green.js`. Verde nos 6 jobs: anote o run na tabela "Fechados" do estado e no [relatório da P9](../reports/step-03/stop-11.md), e o passo 3 fecha. Se não estiver verde, pare e mostre.
- **Commitado:** tudo, no ramo `enki`. A pessoa pediu o push junto com a P9.
- **Esperando a pessoa:** a autorização para começar a documentar o passo 4.
- **A trava** pergunta antes do commit e do push. Ela recusa também `git checkout .`, até numa cópia: restaure copiando os arquivos.
- **Na caixa:** nada; próximo número livre, D-55.
- **Para a spec do passo 4:**
  - **o que o passo corrige:** R3, o vidro faz sombra de objeto opaco, e R2, em malha a luz não sai do vidro. As linhas estão no [estado](status.md), "Para acompanhar";
  - **em aberto, da pessoa:** o tipo de sombra do vidro (plano, "Em aberto"). Nada foi recomendado antes;
  - **a sombra de hoje para no primeiro acerto e supõe que todo objeto tapa a luz por inteiro** (D-36). Se o vidro deixar passar luz, a regra muda em `src/world.rs`, `is_shadowed`, e em `src/groups.rs`, `any`. Com isso muda também o que foi decidido para o `t` NaN na sombra (D-34) e para o transform sem inversa (D-48): reler as duas;
  - **oito erros da sombra passam pelos testes** (D-54): a spec diz o que fazer com cada um;
  - **as imagens vão mudar,** ao contrário do passo 3: o portão roda com previsão, e referência só se grava no fechamento, com o "pode gravar". As imagens de `librarian_measure*` também devem mudar [previsão];
  - **a pessoa aprovou nas referências a posição e o tamanho das coisas, não a luz nem a sombra** (2026-12-31);
  - **o tempo final é medido de novo** (D-36). O ponto de partida é a P8, `425e122`: `cena_video` 663 ms em 1920x1080 e 2544 ms em 4K; `librarian_measure` 464 ms em 4K.
- **Como medir o tempo:** rodízio conferido pelo roteiro antes de medir, que para se a mesma versão rodar duas vezes seguidas; uma medida jogada fora por cena; gravação pausada. Com três versões e 6 rodadas: `ABC BCA CAB ACB CBA BAC`. Mais na spec do passo 3, "Como medir o tempo".
- **Ao plantar erros em cópias:** rode antes a cópia sem erro; cada cópia com a sua pasta `target`; exija a linha `Compiling renderer` em cada rodada.
- **`cargo test` não testa a compilação da P8:** para isso, `cargo test --release --locked`. No CI, só a `regua` e o `sistemas` a veem.
- **Em qualquer parada:**
  - nenhuma cena nova da régua pode olhar na direção do `up`: limite conhecido, sem passo (D-26, D-38);
  - antes do push, varrer caminho de máquina, e-mail em arquivo, chave, token e dado de pessoa; link de página pública citada como fonte não para o push (a pessoa, 2026-12-31);
  - os programas de `caps/` sobrescrevem imagens versionadas: rodar de uma pasta fora do repositório.
- **Sem investigar:** o GitHub avisou de 1 vulnerabilidade alta no ramo padrão (alerta 1 do Dependabot).
- **Pode afirmar:** nesta máquina, no Windows, o passo 3 deixou a `cena_video` 11,2 vezes mais rápida em 1920x1080 e 11,8 em 4K, e a `librarian_measure` 9,0 vezes em 4K, com as imagens idênticas. **Não pode afirmar:** o tempo no Linux, sem medida; nem que o ganho fica depois do passo 4.
