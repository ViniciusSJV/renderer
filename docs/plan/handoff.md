# Passagem de sessão

**Atualizada em:** 2027-01-02. Só o estado atual; ao atualizar, substitua.

- **Passo e parada:** o passo 3 está fechado. O passo 4, a sombra do vidro, tem a [spec](spec-04-glass-shadow.md) validada em 2027-01-02. O próximo trabalho é a **P1**, a R2. Nenhuma linha de `src/` mudou.
- **Commitado:** tudo, no ramo `enki`, com o push pedido pela pessoa. **Primeira coisa a fazer:** conferir com `ci-green.js` que o CI do commit da spec está verde.
- **Esperando a pessoa:** a autorização para começar a P1.
- **Na caixa:** nada; próximo número livre, D-68.
- **O que a P1 faz:** os itens de "P1. R2" da spec, com a D-57, a D-62 e a D-65. Previsão: `cap15` muda 217.928 pixels e `cena_video`, 8.602; as outras 10 cenas, idênticas; 269 testes; os 13 erros plantados da P1, pegos. Relatório em `docs/reports/step-04/stop-1.md`.
- **Na P2,** a primeira tarefa do revisor é reler o último conserto dos números inválidos, em `src/shadow.rs`, e tentar passar por ele.
- **Entre a P2 e o "pode gravar" da P3,** o Linux é conferido num ramo temporário do GitHub (D-67). O push e a exclusão dele pedem autorização.
- **A trava** pergunta antes do commit e do push. Ela recusa também `git checkout .`, até numa cópia: restaure copiando os arquivos.
- **Para a P1 e a P2:**
  - o código ensaiado está em `documentation-04/prototype/`: `p1-r2.diff`, `p2-r3.diff`, `glass.rs`, `plants.js` e `livro.js`. O `glass.rs` é o final: a P1 usa só os sete primeiros testes, que estão no `p1-r2.diff`;
  - o `prototype.diff` da pasta de cima é o da parada 1, descartável;
  - gravar a previsão da parada antes de mudar o código;
  - o portão roda com previsão, e referência só se grava na P3, com o "pode gravar";
  - **push do `enki` só depois da P3:** antes dela, o CI ficaria vermelho com a referência antiga.
- **Como medir o tempo:** só na P3, com a gravação pausada. O ponto de partida é `02a3d0b`: `cena_video` 663 ms em 1920x1080 e 2544 ms em 4K; `librarian_measure` 464 ms em 4K. O rodízio está na spec.
- **Ao plantar erros em cópias:** rode antes a cópia sem erro; cada cópia com a sua pasta `target`; exija a linha `Compiling renderer` em cada rodada.
- **`cargo test` não testa a compilação da P8:** para isso, `cargo test --release --locked`. No CI, só a `regua` e o `sistemas` a veem.
- **Em qualquer parada:**
  - nenhuma cena nova da régua pode olhar na direção do `up`: limite conhecido, sem passo (D-26, D-38);
  - antes do push, varrer caminho de máquina, e-mail em arquivo, chave, token e dado de pessoa; link de página pública citada como fonte não para o push (a pessoa, 2026-12-31);
  - os programas de `caps/` sobrescrevem imagens versionadas: rodar de uma pasta fora do repositório.
- **Sem investigar:** o GitHub avisou de 1 vulnerabilidade alta no ramo padrão (alerta 1 do Dependabot).
- **Pode afirmar:** nesta máquina, no Windows, o passo 3 deixou a `cena_video` 11,2 vezes mais rápida em 1920x1080 e 11,8 em 4K, e a `librarian_measure` 9,0 vezes em 4K, com as imagens idênticas. **Não pode afirmar:** o tempo no Linux, sem medida; nem o ganho depois do passo 4, que só a P3 mede.
