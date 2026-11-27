# Identidade visual — Aceris OS

## Relação com o emulador Aceris

Aceris OS e o emulador Aceris pertencem à mesma família visual, mas possuem assinaturas diferentes. O emulador mantém sua acerola vermelha com folha verde. A distribuição usa um **monograma A** de linhas largas e movimento diagonal: o A representa Aceris, o controle no recorte central comunica jogos e a faixa verde faz referência à folha do símbolo original. O vermelho, o violeta e o fundo roxo mantêm a identidade Aceris.

A linguagem visual aproxima o sistema de marcas de tecnologia e gaming sem transformar o ícone em uma ilustração de mascote. O símbolo foi desenhado como vetor, para permanecer nítido em tamanhos pequenos e em materiais de divulgação.

## Fonte da verdade

- Gerador Rust: tools/branding/src/main.rs
- Projeto Cargo: tools/branding/Cargo.toml
- SVG vetorial do ícone gerado: assets/branding/aceris-os.svg
- SVG vetorial do banner da página gerado: assets/branding/aceris-os-banner.svg

O gerador não usa bibliotecas externas nem baixa imagens, fontes, scripts ou recursos remotos. A arte do ícone e do banner é descrita no código Rust, compartilhando os mesmos gradientes e os mesmos caminhos vetoriais do monograma.

Gerar o ícone e o banner:

    cargo run --manifest-path tools/branding/Cargo.toml

Verificar que o asset versionado corresponde ao código:

    cargo test --manifest-path tools/branding/Cargo.toml --locked
    cargo run --manifest-path tools/branding/Cargo.toml --locked -- --check

## Paleta

| Papel | Cor |
|---|---|
| Fundo roxo profundo | #1A0B2E |
| Fundo roxo secundário | #4A1D5E |
| Vermelho claro | #FF6B6B |
| Vermelho principal | #E5173F |
| Violeta complementar | #71358F |
| Vermelho profundo | #8E0A2B |
| Violeta complementar | #71358F |
| Folha verde | #2E8B3E |
| Folha clara | #86D95F |
| Controle / contraste | #1A0B2E |
| Texto claro | #F5EEF8 |

O vermelho, o verde e o roxo preservam a ligação com o emulador Aceris. O violeta aprofunda o gradiente do monograma; o verde conduz o movimento visual da folha.

## Integração Linux

O nome de ícone reservado é **aceris-os**. O banner horizontal é usado na página inicial do repositório, não como ícone de aplicativo. Para a integração desktop, o pacote deverá instalar o SVG em:

    /usr/share/icons/hicolor/scalable/apps/aceris-os.svg

Os arquivos .desktop deverão referenciar Icon=aceris-os, sem caminho absoluto. A integração será validada com as ferramentas do ambiente de desktop antes da primeira ISO.

A especificação de tema de ícones Freedesktop prevê diretórios scalable/apps para ícones vetoriais. Uma versão PNG de fallback poderá ser gerada posteriormente caso os ambientes suportados exijam fallback bitmap.

## Regras

- Não incorporar o logotipo do Ubuntu no ícone do Aceris OS.
- Não rasterizar o SVG manualmente nem editar a cópia gerada; alterar o gerador e regenerar.
- Não buscar fontes, imagens ou filtros externos.
- Preservar legibilidade em ícones pequenos; simplificar detalhes se o teste visual revelar perda de leitura.
- Manter descrições acessíveis title e desc no SVG.
