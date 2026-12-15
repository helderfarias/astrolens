---
name: software-engineering
description: Implementar e validar comportamentos observáveis do AstroLens no workspace Cargo com GPUI.
---

# Engenharia do AstroLens

Leia AGENTS.md e identifique o comportamento solicitado e os limites da alteração.

1. Comece pela ação observável e por um teste que exponha a falha. Documentação exige revisão de consistência.
2. Implemente de fora para dentro. Reaproveite os componentes existentes.
3. Teste orientação, precisão e limites quando alterar imagens. Verifique publicação obsoleta ao mudar a concorrência.
4. Na raiz, execute make fmt e make test para verificar formatação, Clippy e testes do workspace. Para mudanças no pacote macOS, execute make macos e verifique o app gerado.
5. Registre o que mudou, as evidências, decisões e os limites de plataforma. Diferencie simulação da janela de validação nativa.

Preserve o trabalho local. Peça esclarecimento quando uma decisão essencial de produto não puder ser inferida do pedido.
