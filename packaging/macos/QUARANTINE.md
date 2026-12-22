# Quarentena do macOS (build ad-hoc, sem identidade Apple)

O bundle `Talune.app` deste run usa assinatura ad-hoc (`codesign -s -`).
O Gatekeeper vai bloquear a primeira abertura ("não foi possível verificar").

Para abrir:

1. Tente abrir o app (duplo clique) e confirme o bloqueio.
2. Vá em Ajustes do Sistema > Privacidade e Segurança.
3. Clique em "Abrir Mesmo Assim" ao lado do aviso do Talune.
4. Confirme na caixa de diálogo seguinte.

Alternativa via terminal (remove o atributo de quarentena do arquivo
baixado — só faça isso com um `.dmg` baixado do release oficial):

```sh
xattr -d com.apple.quarantine Talune-0.1.0-aarch64.dmg
```

Um release com identidade Apple (Developer ID) elimina este passo;
até lá, todo `.dmg` ad-hoc exige a aprovação manual acima.
