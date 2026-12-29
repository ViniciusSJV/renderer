# Passagem de sessão

**Atualizada em:** 2026-12-29. Só o estado atual; ao atualizar, substitua.

- **Passo e parada:** passo 1, P3 validada. Falta o push da D-17; depois dele, a P4.
- **Pronto, sem commit:** nada, depois do commit da P3.
- **Commitado, sem push:** `897a821` (mapa), `49b18d0` (base), `26dff0b` (spec), `52583b5` (P1), `b58fb0b` (P2) e o commit da P3, no ramo `enki`.
- **Remoto e CI:** o CI existe e nunca rodou. Depois do `git fetch` de 2026-12-29, o ramo `enki` não existe no remoto. O repositório é público.
- **Autorizado pela pessoa:** o commit da P3. Não autorizados ainda: qualquer push e a P4.
- **Esperando a pessoa:** o pedido de push da D-17.
- **A trava** pergunta antes do commit; a pessoa confirmou que funciona.
- **Na caixa:** nada; próximo número livre, D-19.
- **Para a próxima sessão:**
  - ler o `CLAUDE.md`, o estado e a [spec](spec-01-gate.md), itens "Push da D-17" e P4;
  - no push da D-17, o único vermelho aceito é o job `regua`, por saída 3, com as 12 cenas `sem_referencia`. Qualquer outro é parada;
  - na P4, a ordem é: "pode gravar", `--accept`, portão, linha de base. Gravar a linha de base antes trava o `--accept` (D-18);
  - o `--accept` grava a imagem que está em `out/`: rodar o portão antes;
  - os programas de `caps/` sobrescrevem imagens versionadas: rodar de uma pasta fora do repositório.
- **Pode afirmar:** no Windows, as 12 cenas saem idênticas com 1, 2, 4 e 24 threads, e o `cap6` sai igual ao versionado. **Não pode afirmar ainda:** que as 12 saem iguais no Linux; a `cena_video` em 480x270 não foi comparada.
