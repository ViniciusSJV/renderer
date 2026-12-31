# Passagem de sessão

**Atualizada em:** 2026-12-30. Só o estado atual; ao atualizar, substitua.

- **Passo e parada:** passo 2, com a [spec](spec-02-camera.md) validada em 2026-12-30. A P1 foi validada e commitada em 2026-12-30. A P2 não começou.
- **Pronto, sem commit:** nada.
- **Commitado, com push:** tudo até `7c84b7f`, no ramo `enki`. **Sem push:** o commit da spec do passo 2 e o da P1.
- **Remoto e CI:** o ramo `enki` está no remoto, em `7c84b7f`, com o [CI verde](https://github.com/ViniciusSJV/renderer/actions/runs/52884185894). O repositório é público.
- **Autorizado pela pessoa:** a P1 e o commit dela. Não autorizados ainda: a P2 e o push.
- **Esperando a pessoa:** a autorização para começar a P2.
- **A trava** pergunta antes do commit e do push.
- **Na caixa:** nada; próximo número livre, D-25.
- **Para a próxima sessão:**
  - a P2 tem 221 testes, com o do raio do centro (D-24);
  - escrever a linha do zoom exatamente como na spec; outra ordem de contas muda o hash do `cap12`;
  - hash diferente do previsto é parada: não trocar o esperado pelo obtido (D-21);
  - **antes de mudar o código,** guardar fora de `out/` as 12 imagens da P1, que estão em `out/images`: a próxima medida apaga a pasta;
  - na previsão do portão, listar só as 9 cenas que mudam;
  - nenhuma referência é gravada antes da P3 e do "pode gravar"; todos os commits sobem no mesmo push (D-14, D-19);
  - versão do Node: está no log do run, que pede login no GitHub; a pessoa pode dizer qual é, para anotar no estado;
  - o GitHub avisou de 1 vulnerabilidade alta no ramo padrão (alerta 1 do Dependabot). Não foi investigada;
  - os programas de `caps/` sobrescrevem imagens versionadas: rodar de uma pasta fora do repositório.
- **Pode afirmar:** o R1 corrigido dá, no Windows, os 12 hashes da spec; a pessoa mediu o mesmo no Linux, fora daqui. **Não pode afirmar:** que o CI do Linux dá os mesmos, porque ele ainda não rodou; que as referências, de hoje ou novas, estão certas: elas mostram o que o código desenha.
