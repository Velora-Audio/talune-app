# Artist header

Cabeçalho da tela de artista.

## Anatomia

Imagem do artista em banner; nome; contagem de seguidores; biografia
resumida com fonte; ações play, shuffle, seguir e menu de contexto.
Abaixo: top tracks, discografia e artistas relacionados.

## Medidas

Altura total `size.artistHero` 440. Nome em `sizeDisplay` 48–60.
Coluna de conteúdo 248 em layout estreito. Card de artista em fileira
160; selo de atividade 52.

## Tokens

`size.artistHero`, `type.sizeDisplay`, `type.sizeCaption` para
seguidores, `color.textSecondary` na biografia, `motion.cover` 300 ms
na troca de imagem.

## Estados

- Com imagem: banner com máscara lateral e escurecimento para legibilidade.
- Sem imagem: bloco neutro em `surface` com inicial do nome.
- Perfil vazio: texto explicativo com ação de seguir para notificar.
- Bloqueado: selo de bloqueio com ação de desbloquear.
- Não encontrado: estado de erro com voltar.
- Seguir: alterna seguir/deixar de seguir com confirmação por toast.

## Comportamento

Play toca top tracks; shuffle embaralha o catálogo do artista. Seguir
adiciona à coleção. Menu abre rádio do artista, compartilhar, copiar
link e bloquear. Biografia expande com "mostrar mais" e exibe a fonte.

## Acessibilidade

Nome como título de nível 1; seguidores em texto secundário vinculado.
Botões de play, shuffle e seguir com rótulo. Foco visível de 3 px em
todas as ações.
