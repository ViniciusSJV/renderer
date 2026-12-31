# Passagem de sessão

**Atualizada em:** 2026-12-31. Só o estado atual; ao atualizar, substitua.

- **Passo e parada:** passo 2, com a [spec](spec-02-camera.md) validada em 2026-12-30. A P1 foi validada e commitada em 2026-12-30; a P2, em 2026-12-31. A P3 não começou.
- **Pronto, sem commit:** nada.
- **Commitado, com push:** tudo até `7c84b7f`, no ramo `enki`. **Sem push:** os commits da spec do passo 2, da P1 e da P2.
- **Remoto e CI:** o ramo `enki` está no remoto, em `7c84b7f`, com o [CI verde](https://github.com/ViniciusSJV/renderer/actions/runs/52884185894). O repositório é público.
- **Autorizado pela pessoa:** a P2 e o commit dela. Não autorizados ainda: a P3, gravar referências e o push.
- **Esperando a pessoa:** a autorização para começar a P3.
- **A trava** pergunta antes do commit e do push.
- **Na caixa:** nada; próximo número livre, D-27.
- **Para a próxima sessão:**
  - a P3 começa pela 3a: mostrar as 9 imagens, os quatro desenhos por ângulos, os 12 hashes e a tabela do Librarian, e parar;
  - nenhuma cena nova da régua pode olhar na direção do `up` até o passo 6, que não fecha sem resolver isso (D-26);
  - hash diferente do previsto é parada: não trocar o esperado pelo obtido (D-21);
  - as imagens da P1 estão em `out/p1` e as da P2, em `out/images`, fora do Git; a próxima medida apaga `out/images`;
  - na previsão do portão, listar só as 9 cenas que mudam;
  - nenhuma referência é gravada antes da P3 e do "pode gravar"; todos os commits sobem no mesmo push (D-14, D-19);
  - versão do Node: está no log do run, que pede login no GitHub; a pessoa pode dizer qual é, para anotar no estado;
  - o GitHub avisou de 1 vulnerabilidade alta no ramo padrão (alerta 1 do Dependabot). Não foi investigada;
  - os programas de `caps/` sobrescrevem imagens versionadas: rodar de uma pasta fora do repositório.
- **Pode afirmar:** o R1 e o zoom corrigidos dão, no Windows, os 12 hashes da spec; a pessoa mediu o mesmo no Linux, fora daqui. **Não pode afirmar:** que o CI do Linux dá os mesmos, porque ele ainda não rodou; que as referências, de hoje ou novas, estão certas: elas mostram o que o código desenha.
