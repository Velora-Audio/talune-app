# Publicar uma versão

Só o dono publica.

1. Atualize a versão e o `CHANGELOG.md`.
2. Crie e envie a tag: `git tag vX.Y.Z && git push origin vX.Y.Z`.
   O workflow `release.yml` gera os instaladores, as assinaturas e o `latest.json`.
3. Confira os assets do release e anote o SHA-256 de cada instalador nas notas.
4. Atualize `version` e `sha256` em `Casks/talune.rb`.
5. Valide numa máquina limpa: `brew tap` pela URL do README e
   `brew install --cask talune`.
