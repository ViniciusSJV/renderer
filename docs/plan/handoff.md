# Passagem de sessão

**Atualizada em:** 2027-01-01. Só o estado atual; ao atualizar, substitua.

- **Passo e parada:** passo 3, com a P6 e os testes da sombra (D-49, D-50) validados em 2027-01-01. A seguir, a **P7 com a P8**, em sessão nova: uma parada, um relatório, dois commits (D-41).
- **Commitado e com push:** tudo, no ramo `enki`. O push leva a P6 e os testes juntos. **Antes de começar,** confira o CI do último commit com `ci-green.js`: os testes novos só tinham rodado no Windows.
- **Esperando a pessoa:** a autorização da P7 com a P8.
- **A trava** pergunta antes do commit e do push. Ela recusa também `git checkout .`, até numa cópia: restaure copiando os arquivos.
- **Na caixa:** nada; próximo número livre, D-51.
- **O rodízio da medida, consertado (da P6 em diante):** na P5b, a mesma versão rodou duas vezes seguidas em duas trocas de rodada. Com A, a anterior; B, o controle; C, a nova, use `ABC BCA CAB ACB CBA BAC`, em 6 rodadas: cada uma fica 2 vezes em cada posição, e nenhuma se repete na troca. O roteiro confere isso antes de medir e **para** se houver repetição, em vez de só avisar. Uma medida jogada fora antes de cada cena. Mais na spec, em "Como medir o tempo".
- **Ao plantar erros em cópias:** rode antes a cópia sem erro. Copiar arquivos no Windows mantém a data, e o cargo pode reaproveitar o programa anterior. Cada cópia leva a sua própria pasta `target`: com uma só para todas, a cópia limpa rodou com o erro da anterior (D-46). Exija a linha `Compiling renderer` em cada rodada.
- **Para a P7:** a conta da inversa é "exatamente assim": outra ordem muda o `cap12`. O caso 18 compara com uma cópia congelada; se falhar, é parada, e não motivo para mudar o teste. Na medida da P6, o controle saiu mais lento em 11 de 12 rodadas, +0,6% e +0,4%, sendo o mesmo programa: leve isso em conta se o ganho da P7 for pequeno.
- **Ponto de partida da P7:** 261 testes, 22 da régua, portão com 12 `identica`. Tempo da P6: `cena_video` em 1920x1080, 818 ms; `librarian_measure` em 4K, 712 ms.
- **Em qualquer parada:**
  - o portão roda sem previsão: qualquer `diferente` reprova;
  - nenhuma cena nova da régua pode olhar na direção do `up`: limite conhecido, sem passo (D-26, D-38);
  - antes do push, varrer caminho de máquina, e-mail em arquivo, chave, token e dado de pessoa; link de página pública citada como fonte não para o push (a pessoa, 2026-12-31);
  - os programas de `caps/` sobrescrevem imagens versionadas: rodar de uma pasta fora do repositório.
- **Sem investigar:** o GitHub avisou de 1 vulnerabilidade alta no ramo padrão (alerta 1 do Dependabot).
- **Pode afirmar:** nesta máquina, no Windows, a P6 leva a `cena_video` em 1920x1080 de 1040 para 818 ms e a `librarian_measure` em 4K de 831 para 712 ms, contra a P5b, com as 12 imagens idênticas. Em cópias, as sete mudanças juntas dão de 9 a 12 vezes. No Linux, o CI do `1c8b17a`, antes da P6, passou: testes e as 12 imagens. **Não pode afirmar:** o tempo no Linux, que continua sem medida.
