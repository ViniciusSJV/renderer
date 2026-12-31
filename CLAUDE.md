# Renderer

**Comece por [docs/plan/status.md](docs/plan/status.md).** O plano é [plan.md](docs/plan/plan.md); as decisões, [decisions.md](docs/plan/decisions.md).

## O que é e o que não faz
Evoluir este ray tracer em Rust, feito com o livro The Ray Tracer Challenge: mais rápido, com a sombra do vidro certa, o capítulo 16 e uma página simples para montar a cena.

Ele não faz:
- não muda nem usa como processo o que é do Librarian;
- não troca a imagem para ganhar velocidade;
- a página não renderiza na tela: monta a cena e gera a imagem.

## Regras fixas
- O agente propõe; a pessoa valida. Sem "validado", não há commit. O "validado" de uma parada não vale para a seguinte. Push só a pedido, nunca forçado.
- Nenhum passo começa sem spec validada e autorização para aquele passo.
- O portão decide se um passo passa. **Erro grave** (D-6, D-15), sempre parada obrigatória:
  1. numa cena da régua, o render quebra ou não grava uma imagem válida (falta o arquivo, tamanho errado, cor NaN ou infinita);
  2. a mesma cena, no mesmo commit, dá pixels diferentes entre duas execuções, números de threads ou sistemas do CI;
  3. uma imagem muda sem estar na previsão, ou muda em passo que prometeu imagem idêntica;
  4. uma referência é regravada sem a pessoa dizer "pode gravar".
- As imagens de referência só mudam no fechamento de um passo que previu a mudança.
- Afirmação sobre o código leva `ARQUIVO:linha` e a etiqueta [verificado], [leitura] ou [previsão].
- Campo, regra ou limite que nasceu de uma decisão leva no código um comentário curto, em português sem acentos: o que é, o porquê e a origem (`Passo 4 (D-n): ...`). Decisão trocada, comentário trocado no mesmo commit.
- Commits em português, sem acentos, sem coautoria.
- Um passo só fecha com o CI verde em Linux e Windows (D-8).
- Defeito achado fora do passo atual vai para "Para acompanhar", no estado. Não é corrigido ali.
- Documentos não levam caminho de máquina nem dado pessoal.

## Como trabalha uma sessão
Lê só este arquivo, o estado e a spec do passo. Uma parada por vez. Relatório em `docs/reports/step-NN/`. O mapa do código está em [01-render-flow.md](docs/reports/mapping/01-render-flow.md).

## Comandos
Só o de hoje. O resultado de rodadas antigas fica nos relatórios.

| Para quê | Comando | Último resultado |
|---|---|---|
| Testes | `cargo test --locked` | 215 passam (2026-12-30, Windows) |
| Testes da régua | `node --test tools/ruler/measure.test.js` | 22 passam (2026-12-30, Windows) |
| Compilar tudo | `cargo build --release --locked --bins` | passa (2026-12-29, Windows) |
| Cena do vídeo | `cena_video <saida.png> [largura] [altura]` | 960x540 com 4 threads: 11 s |
| Portão | `node tools/enki/gate-run.js` | saída 0, 12 `identica` (2026-12-30, Windows); cerca de 54 s |
| Histórico das referências | `node tools/ruler/history.js` | 0 misturados (2026-12-30) |
| CI depois do push | `node tools/enki/ci-green.js --repo <dono/nome> --sha <commit>` | `165ff90`: verde, menos `regua`, que ainda não tinha referência (D-17). O commit das referências espera o push |

**Cuidado:** os programas de `caps/` gravam na pasta atual e sobrescrevem imagens versionadas. Compile aqui e rode o executável de uma pasta fora do repositório. `cap15` e `cena_video` precisam dos `.obj` copiados para lá.

## Congelado
- Do Librarian, não mudar: `ai/`, `librarian.json`, `src/bin/librarian_measure*.rs`, `src/count.rs`, os `count!()` no código e as três regras dele no `.gitattributes`. Regra nova ali entra acima delas.
- `src/scene.rs` até o passo 6; `.idea/` e `renderer.iml`; as imagens que nenhum programa grava.

## Vocabulário
| Palavra | O que quer dizer aqui |
|---|---|
| Passo | item do plano, de 1 a 6. Nunca é um capítulo |
| Capítulo | capítulo do livro; o programa dele é `caps/capN.rs` |
| Cena | objetos, luzes, câmera e tamanho que geram uma imagem |
| Referência | imagem aprovada pela pessoa, contra a qual se compara |
| Régua | o conjunto de cenas com referência |
| Portão | o comando que compara a régua com a previsão e aprova ou reprova |
| Idêntica | mesmo tamanho e zero pixel diferente, depois de abrir a imagem |
| Malha | forma feita de triângulos, lida de um `.obj` |
| Grupo | formas reunidas numa caixa (`Groups`); numa malha, forma a árvore de caixas (BVH) |
| Vidro | material com `transparency` maior que zero |
| Sombra | o que `is_shadowed` responde; não é o lado escuro do objeto |
| Dado original | os `.obj` |
