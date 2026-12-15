# AstroLens

Leia README.md, docs/architecture.md, docs/astrolens.md e .agents/skills/software-engineering/SKILL.md antes de alterar o projeto.

- Aplicativo desktop Go para macOS e Windows. Mantenha o Fyne na entrada e em internal/ui.
- Preserve os originais e a precisão dos pixels. Teste com dados sintéticos independentes de arquivos pessoais.
- Use construtores explícitos, pacotes pequenos e testes junto ao código.
- Prefira funções multilinha. Separe blocos lógicos com linha em branco e mantenha o erro junto à operação.
- Trabalhe no comportamento solicitado pelo usuário. Evite camadas sem responsabilidade concreta.
- Abra toda tela extra em uma janela modal sobre o visualizador. Preserve o contexto da sessão, bloqueie a interação com o fundo e ofereça Fechar e Esc.
- Não faça commit ou push sem solicitação explícita.
