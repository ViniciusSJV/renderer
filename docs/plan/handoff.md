# Passagem de sessão

**Atualizada em:** 2026-12-30. Só o estado atual; ao atualizar, substitua.

- **Passo e parada:** passo 1, P4, o fechamento. Referências e linha de base gravadas; espera o "validado".
- **Pronto, sem commit:** `.github/workflows/ci.yml`; `tools/ruler/refs/`, `tools/ruler-baseline.json`, `CLAUDE.md` e `docs/`.
- **Commitado, com push:** até `165ff90` (P3), no ramo `enki`.
- **Remoto e CI:** o ramo `enki` está no remoto, em `165ff90`. O [run da D-17](https://github.com/ViniciusSJV/renderer/actions/runs/52626961125) deu o aceito: tudo verde, menos `regua`, por falta de referência. O repositório é público.
- **Autorizado pela pessoa:** gravar as 12 referências e a linha de base ("pode gravar", ViniciusSJV, 2026-12-30). Não autorizados ainda: os commits da P4 e o push.
- **Esperando a pessoa:** o "validado" da P4.
- **A trava** pergunta antes do commit.
- **Na caixa:** nada; próximo número livre, D-19.
- **Para a próxima sessão:**
  - são dois commits, nesta ordem: o `ci.yml` sozinho; depois referências, linha de base e documentos. Juntos, o `historico` reprova;
  - os dois sobem no mesmo push, só a pedido. O CI roda na ponta do push;
  - depois do push: `ci-green.js` com todos os jobs verdes. **A `regua` verde nos dois sistemas é a prova de que as referências batem com o GitHub** (a pessoa, 2026-12-30). Qualquer vermelho é parada;
  - ler no log do CI a versão do Node e anotar no estado. O log pede login no GitHub;
  - com o CI verde, o passo 1 vai para "Fechados" e começa a spec do passo 2;
  - os programas de `caps/` sobrescrevem imagens versionadas: rodar de uma pasta fora do repositório.
- **Pode afirmar:** no Windows, as 12 cenas saem idênticas às referências. **Não pode afirmar:** que as referências batem com as imagens do GitHub, antes do push; qual versão do Node rodou no CI; que as imagens estão certas, porque nove têm defeito conhecido.
