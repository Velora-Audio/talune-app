# Talune

Player desktop para assinantes do TIDAL, com saída de áudio nativa e bit-perfect
(WASAPI exclusivo no Windows, CoreAudio no macOS, ALSA no Linux).

> **Talune não é afiliado, associado nem endossado pelo TIDAL.** "TIDAL" é marca
> de seus respectivos donos. É preciso uma assinatura TIDAL ativa. O Talune não
> contorna DRM: conteúdo protegido é recusado, nunca decifrado.

## Funcionalidades

- Login oficial da conta TIDAL (OAuth), sem guardar senha.
- Home, busca, álbuns, artistas, playlists, mixes e rádio.
- Biblioteca, favoritos, pastas e playlists editáveis.
- Letras sincronizadas, histórico e scrobble no Last.fm.
- Qualidade até Hi-Res Lossless, com escolha por faixa.
- Saída exclusiva e bit-perfect quando o dispositivo permite.
- Atualização automática.

## Instalar

Baixe a versão mais recente em
[Releases](https://github.com/Velora-Audio/talune-app/releases/latest).

### macOS (Apple Silicon, Sonoma ou mais novo)

```sh
brew tap velora-audio/talune-app https://github.com/Velora-Audio/talune-app
brew install --cask talune
```

Ou baixe o `.dmg` do release e arraste o app para Aplicativos.

O app ainda não é assinado pela Apple. O cask remove a quarentena na
instalação. Se você usou o `.dmg` e o macOS bloquear a primeira abertura, vá em
**Ajustes → Privacidade e Segurança → Abrir mesmo assim**.

### Windows 10/11 (x64)

Baixe o instalador `.exe` ou o `.msi` do release e execute.

### Linux

Baixe o `.tar.gz` do release e execute o binário. Há também receitas de
[Flatpak](packaging/flatpak) e [Nix](docs/nix.md) (`nix build .#talune`).

## Verificar o download

Cada release publica os instaladores com assinatura do updater (`.sig`). Para
conferir a integridade, compare o SHA-256 do arquivo baixado com o informado nas
notas do release:

```sh
shasum -a 256 Talune_*.dmg        # macOS
Get-FileHash Talune_*.msi         # Windows (PowerShell)
```

## Atualizar e desinstalar

O app avisa quando há versão nova. Pelo Homebrew:

```sh
brew upgrade --cask talune
brew uninstall --cask talune         # mantém seus dados
brew uninstall --cask --zap talune   # remove também os dados do app
```

## Problemas e segurança

Bugs e sugestões: [Issues](https://github.com/Velora-Audio/talune-app/issues).
Vulnerabilidades: siga o [SECURITY.md](SECURITY.md), não abra issue pública.

## Licença

Código sob a [Functional Source License 1.1, ALv2 Future License](LICENSE)
(FSL-1.1-ALv2): source-available, e cada versão vira Apache 2.0 dois anos após
ser publicada. Componentes de terceiros e fontes (Geist, SIL OFL 1.1) estão no
[NOTICE](NOTICE).

O nome "Talune", "Velora Audio", os logos e os ícones não estão licenciados. Não
os use para sugerir origem oficial ou endosso sem autorização escrita.

## Para desenvolvedores

Parte do núcleo vive em repositórios privados, então o build completo exige
acesso a eles. Arquitetura, build e fluxo de contribuição estão em
[CONTRIBUTING.md](CONTRIBUTING.md) e [docs/](docs/).
