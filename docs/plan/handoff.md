# Passagem de sessão

**Atualizada em:** 2026-12-31. Só o estado atual; ao atualizar, substitua.

- **Passo e parada:** passo 2, com a [spec](spec-02-camera.md) validada em 2026-12-30. A P1 foi validada e commitada em 2026-12-30; a P2, em 2026-12-31. A P3 foi validada em 2026-12-31.
- **Pronto, sem commit:** nada. O fechamento está no [relatório](../reports/step-02/stop-3.md). A página das 9 imagens está em `out/p3a/index.html`, fora do Git.
- **Commitado, com push:** tudo até `7c84b7f`, no ramo `enki`. **Sem push:** os commits da spec do passo 2, da P1, da P2 e da P3, até o push autorizado em 2026-12-31.
- **Remoto e CI:** o ramo `enki` está no remoto, em `7c84b7f`, com o [CI verde](https://github.com/ViniciusSJV/renderer/actions/runs/52884185894). O repositório é público.
- **Autorizado pela pessoa:** a P2 e o commit dela; a P3, com o "pode gravar" de 2026-12-31. O commit da P3 e o push do ramo `enki`, em 2026-12-31. Não autorizado: o passo 3.
- **Esperando:** o CI verde.
- **A trava** pergunta antes do commit e do push.
- **Na caixa:** nada; próximo número livre, D-27.
- **Para a próxima sessão:**
  - o passo 2 só fecha com o CI verde;
  - nenhuma cena nova da régua pode olhar na direção do `up` até o passo 6, que não fecha sem resolver isso (D-26);
  - hash diferente do previsto é parada: não trocar o esperado pelo obtido (D-21);
  - as imagens da P1 estão em `out/p1`, fora do Git; as da P2 são as referências de agora;
  - o portão agora roda sem previsão: qualquer `diferente` reprova;
  - todos os commits do passo 2 sobem no mesmo push (D-14, D-19);
  - versão do Node: está no log do run, que pede login no GitHub; a pessoa pode dizer qual é, para anotar no estado;
  - o GitHub avisou de 1 vulnerabilidade alta no ramo padrão (alerta 1 do Dependabot). Não foi investigada;
  - os programas de `caps/` sobrescrevem imagens versionadas: rodar de uma pasta fora do repositório.
- **Pode afirmar:** o R1 e o zoom corrigidos dão, no Windows, os 12 hashes da spec; a pessoa mediu o mesmo no Linux, fora daqui. **Não pode afirmar:** que o CI do Linux dá os mesmos, porque ele ainda não rodou; que as referências, de hoje ou novas, estão certas: elas mostram o que o código desenha.
