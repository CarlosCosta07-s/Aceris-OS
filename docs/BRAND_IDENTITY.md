# Identidade visual — Aceris OS

## Relação com o emulador Aceris

Aceris OS e o emulador Aceris pertencem à mesma família visual. O símbolo compartilhado é a **acerola vermelha com folha verde**, referência à identidade original do emulador.

O ícone do sistema não é uma cópia literal do ícone do emulador: incorpora um mascote pinguim inspirado na tradição visual do Linux, mantendo a acerola vermelha e a folha verde como emblema no peito. O fundo indigo e os detalhes orbitais ciano/violeta diferenciam a distribuição sem romper o reconhecimento da família Aceris.

## Fonte da verdade

- Gerador Rust: tools/branding/src/main.rs
- Projeto Cargo: tools/branding/Cargo.toml
- SVG vetorial gerado: assets/branding/aceris-os.svg

O gerador não usa bibliotecas externas nem baixa imagens, fontes, scripts ou recursos remotos. A arte é descrita no código e exportada como SVG autossuficiente.

Gerar o ícone:

    cargo run --manifest-path tools/branding/Cargo.toml

Verificar que o asset versionado corresponde ao código:

    cargo test --manifest-path tools/branding/Cargo.toml --locked
    cargo run --manifest-path tools/branding/Cargo.toml --locked -- --check

## Paleta

| Papel | Cor |
|---|---|
| Fundo indigo | #17162F |
| Fundo violeta | #26143F |
| Azul ciano | #25C5F4 |
| Violeta elétrico | #8B5CF6 |
| Acerola clara | #FF7775 |
| Acerola principal | #E5173F |
| Acerola sombra | #8E0A2B |
| Folha verde | #2E8B3E |
| Folha clara | #86D95F |

As cores vermelha e verde mantêm a ligação com o emulador; o ciano e o violeta representam a identidade de sistema e os circuitos.

## Integração Linux

O nome de ícone reservado é **aceris-os**. Para a integração desktop, o pacote deverá instalar o SVG em:

    /usr/share/icons/hicolor/scalable/apps/aceris-os.svg

Os arquivos .desktop deverão referenciar Icon=aceris-os, sem caminho absoluto. A integração será validada com as ferramentas do ambiente de desktop antes da primeira ISO.

A especificação de tema de ícones Freedesktop prevê diretórios scalable/apps para ícones vetoriais. Uma versão PNG de fallback poderá ser gerada posteriormente caso os ambientes suportados exijam fallback bitmap.

## Regras

- Não incorporar o logotipo do Ubuntu no ícone do Aceris OS.
- Não rasterizar o SVG manualmente nem editar a cópia gerada; alterar o gerador e regenerar.
- Não buscar fontes, imagens ou filtros externos.
- Preservar legibilidade em ícones pequenos; simplificar detalhes se o teste visual revelar perda de leitura.
- Manter descrições acessíveis title e desc no SVG.
