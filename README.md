# AstroLens

Aplicativo desktop para inspecionar exposições FITS, comparar a qualidade das estrelas e exportar os arquivos selecionados. O processamento é local e preserva os originais.

[Guia em Markdown](docs/tutorial.md) · [Guia em PDF](docs/tutorial.pdf) · [Formatos e limites](docs/astrolens.md) · [Arquitetura](docs/architecture.md)

## Desenvolvimento no macOS

Instale o toolchain estável do Rust com Cargo, rustfmt e Clippy, além das ferramentas de linha de comando do Xcode e do Homebrew. Na raiz do projeto, execute

```sh
brew install pkg-config cfitsio
make run
```

Para abrir um arquivo ou uma pasta diretamente, use `cargo run --locked -p astrolens -- "/caminho/da/sessão"`.

| Comando | Resultado |
| --- | --- |
| `make build` | Compila o workspace em modo de desenvolvimento |
| `make fmt` | Formata os dois pacotes |
| `make test` | Verifica formatação, Clippy e testes |
| `cargo test --locked -p astrolens-core` | Testa o núcleo sem abrir a interface |
| `make macos` | Gera `bin/AstroLens.app` em modo release com assinatura local ad hoc |
| `make macos PROFILE=dev` | Gera o mesmo pacote em modo de desenvolvimento |

O aplicativo macOS usa a CFITSIO instalada no computador. A assinatura local não equivale à distribuição notarizada.

## Windows

O alvo é `x86_64-pc-windows-msvc`. Para compilar em uma máquina Windows, use MSVC, Windows SDK com FXC, CFITSIO acessível via pkg-config e Cargo. Execute `cargo build --locked --release -p astrolens --target x86_64-pc-windows-msvc`. Em um shell compatível com Make e utilitários Unix, `make windows` copia o executável para `bin/AstroLens.exe`. A compilação nativa ainda precisa de validação.

## Estrutura

- [apps/desktop](apps/desktop) contém a janela GPUI, os painéis, as ações da sessão e os diálogos modais.
- [crates/astrolens-core](crates/astrolens-core) contém a leitura FITS, renderização, métricas, cache, triagem e exportação.
- [assets](assets) contém os ícones do produto. [packaging](packaging) reúne os modelos de metadados por plataforma.
- [Cargo.toml](Cargo.toml) centraliza versão, autoria e dependências compartilhadas. Os dois pacotes usam o mesmo Cargo.lock.

A edição Go 1.0.1 foi preservada na branch `release-golang`. O [manual anterior em PDF](docs/archive/1.0.1/tutorial.pdf) descreve aquela interface. As versões compartilham classificações. Evite classificar a mesma pasta nos dois aplicativos simultaneamente.

## Releases

Baixe o ZIP para [macOS Apple Silicon ou Windows x64](https://github.com/helderfarias/astrolens/releases/latest) e extraia a pasta inteira. Os pacotes incluem a CFITSIO. O aplicativo macOS tem assinatura ad hoc e não é notarizado. O executável Windows não tem assinatura digital.

Para publicar, atualize a versão em `workspace.package` e o `Cargo.lock`, registre as alterações na main e envie uma tag correspondente, como `v0.1.0`. O [workflow](.github/workflows/release.yml) testa e compila nas duas plataformas. Quando ambos os builds passam, publica os dois ZIPs e `SHA256SUMS.txt` no GitHub Releases.

## Licenças

O código do AstroLens usa a [licença MIT](LICENSE). Consulte [os avisos de terceiros](THIRD_PARTY_NOTICES.md) ou abra **Sobre → Licenças de terceiros**. O início do documento contém os links para o código-fonte dos componentes MPL-2.0. As bibliotecas nativas têm avisos próprios nos pacotes.

Depois de alterar dependências, execute `make licenses` com Python 3, cargo-deny 0.22.3 e cargo-about 0.9.3. Revise as mudanças em `THIRD_PARTY_NOTICES.md` e registre o arquivo com o Cargo.lock. A auditoria verifica as licenças das dependências Cargo nas duas plataformas e bloqueia releases com avisos desatualizados. Confira separadamente as licenças das bibliotecas nativas e os créditos complementares em `packaging/attributions`.
