# Passagem de sessão

**Atualizada em:** 2026-12-29. Só o estado atual; ao atualizar, substitua.

- **Passo e parada:** passo 1, P1 validada. A próxima é a P2, o aviso de cor inválida (D-15).
- **Pronto, sem commit:** nada, depois do commit da P1.
- **Commitado, sem push:** `897a821` (mapa), `49b18d0` (base), `26dff0b` (spec) e o commit da P1, no ramo `enki`.
- **Remoto e CI:** não há CI. Depois do `git fetch` de 2026-12-29, o ramo `enki` não existe no remoto. O repositório é público.
- **Autorizado pela pessoa:** o commit da P1. Não autorizados ainda: a P2 e qualquer push.
- **Esperando a pessoa:** a autorização para a P2.
- **A trava** pergunta antes do commit; a pessoa confirmou que funciona.
- **Na caixa:** nada; próximo número livre, D-18.
- **Para a próxima sessão:**
  - ler o `CLAUDE.md`, o estado e a [spec](spec-01-gate.md), itens "Aviso de cor inválida" e P2;
  - escrever a previsão antes do código: nenhuma das 12 imagens muda e nenhuma dá aviso. Os hashes de hoje estão em [forecast-p1.json](../reports/step-01/forecast-p1.json);
  - o medidor só nasce na P3, e o protótipo pode não existir mais. Para a P2 basta comparar os arquivos das 12 cenas, byte a byte, antes e depois;
  - os programas de `caps/` sobrescrevem imagens versionadas: rodar de uma pasta fora do repositório.
- **Pode afirmar:** no Windows, as 12 cenas saem idênticas com 1, 2, 4 e 24 threads, e o `cap6` sai igual ao versionado. **Não pode afirmar ainda:** que as 12 saem iguais no Linux; a `cena_video` em 480x270 não foi comparada.
