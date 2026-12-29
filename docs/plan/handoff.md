# Passagem de sessão

**Atualizada em:** 2026-12-29. Só o estado atual; ao atualizar, substitua.

- **Passo e parada:** passo 1, P2 validada. A próxima é a P3, a régua e o CI.
- **Pronto, sem commit:** nada, depois do commit da P2.
- **Commitado, sem push:** `897a821` (mapa), `49b18d0` (base), `26dff0b` (spec), `52583b5` (P1) e o commit da P2, no ramo `enki`.
- **Remoto e CI:** não há CI. Depois do `git fetch` de 2026-12-29, o ramo `enki` não existe no remoto. O repositório é público.
- **Autorizado pela pessoa:** o commit da P2. Não autorizados ainda: a P3 e qualquer push.
- **Esperando a pessoa:** a autorização para a P3.
- **A trava** pergunta antes do commit; a pessoa confirmou que funciona.
- **Na caixa:** nada; próximo número livre, D-18.
- **Para a próxima sessão:**
  - ler o `CLAUDE.md`, o estado e a [spec](spec-01-gate.md), itens "A régua", "O CI" e P3;
  - escrever a previsão antes do código: as 12 cenas `sem_referencia` e o portão com saída 3. Os hashes de hoje estão em [forecast-p2.json](../reports/step-01/forecast-p2.json);
  - o medidor nasce na P3, e o protótipo pode não existir mais. A fórmula que reproduz os hashes está no [relatório da P2](../reports/step-01/stop-2.md), seção 4;
  - o medidor lê o aviso `AVISO cor invalida: N pixels` na saída de erro de cada programa e marca `quebrou`;
  - os programas de `caps/` sobrescrevem imagens versionadas: rodar de uma pasta fora do repositório.
- **Pode afirmar:** no Windows, as 12 cenas saem idênticas com 1, 2, 4 e 24 threads, e o `cap6` sai igual ao versionado. **Não pode afirmar ainda:** que as 12 saem iguais no Linux; a `cena_video` em 480x270 não foi comparada.
