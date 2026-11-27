# Aceris PE Runtime — Windows executable support

## Objetivo

A primeira etapa de compatibilidade Windows do Aceris OS deve permitir identificar e abrir executáveis Windows PE originais sem modificar ou converter os arquivos.

**Importante:** executar um PE original sem conversão não significa que o Linux esteja executando o programa com a ABI do Windows nativamente. O primeiro backend será Wine, uma camada de compatibilidade que implementa APIs Windows e traduz chamadas para o sistema POSIX/Linux. O arquivo PE permanece intacto.

O Ubuntu 26.04 publica Wine 10, `wine64`, `wine32`, `wine-binfmt` e `winetricks`. O pacote `wine-binfmt` registra Wine no mecanismo Linux `binfmt_misc`, tornando possível associar executáveis PE ao interpretador Wine.

## O que foi iniciado no repositório

- `tools/aceris-pe`: ferramenta CLI escrita em Rust.
- `aceris-exe inspect arquivo.exe`: lê e valida cabeçalhos PE sem executar o arquivo.
- `aceris-exe run arquivo.exe [argumentos...]`: valida o PE e chama Wine com o caminho do arquivo original, sem shell intermediário e sem conversão.
- O launcher de desktop associa arquivos PE ao Aceris PE Runtime.
- Os testes verificam PE32, PE32+, arquitetura x86/x86-64, subsistema, DLL, assinatura inválida e arquivos truncados.

## Leitura segura do arquivo PE

A inspeção de arquivos agora usa leitura posicionada: o runtime consulta o cabeçalho DOS, a assinatura PE, o cabeçalho COFF e o cabeçalho opcional. Ele não carrega todo o payload do executável para descobrir arquitetura e subsistema. Isso reduz o consumo de memória diante de arquivos muito grandes e permite rejeitar offsets fora dos limites do arquivo antes de ler as estruturas.

Essa melhoria não equivale a validar toda a imagem PE. A tabela de seções, os diretórios de importação, as relocations, TLS e demais estruturas ainda precisam de validação própria antes que um loader Aceris possa mapear ou executar a imagem.

O runtime recusa DLLs, drivers de kernel Windows e binários EFI. Eles não são aplicativos Windows de usuário que possam ser tratados como um EXE comum.

## Instalar suporte a programas Windows

A compatibilidade é opcional para evitar aumentar desnecessariamente a imagem base:

```bash
aceris-features windows-compat
```

Esse perfil instala Wine, `wine-binfmt`, fontes e Winetricks. Ao abrir um EXE pelo gerenciador de arquivos, o sistema chama `aceris-exe`, que verifica o arquivo e solicita a execução via Wine.

Para aplicativos antigos de 32 bits, há um perfil separado:

```bash
aceris-features windows-compat-32bit
```

Esse perfil habilita a arquitetura i386 do APT e instala o loader Wine de 32 bits. A ferramenta `aceris-exe` continua entregando o PE original ao Wine, sem converter ou regravar o arquivo.

## Integração no desktop

Os tipos MIME PE são associados ao arquivo `aceris-exe.desktop`, que chama `aceris-exe run %f`. O binário é inspecionado antes de o backend ser iniciado. A associação só terá efeito quando o perfil `windows-compat` estiver instalado e o comando `aceris-exe` puder localizar Wine.

## Limitações esperadas

- Aplicativos Windows dependentes de drivers de kernel `.sys`, anti-cheat em kernel, serviços proprietários, DRM ou APIs não implementadas podem não funcionar.
- Aplicativos GUI dependem de cobertura das APIs Win32, .NET, DirectX e componentes usados pelo próprio programa.
- Arquiteturas ARM/ARM64 e executáveis Windows ARM não são alvo do primeiro protótipo x86-64.
- O launcher PE não verifica se um arquivo baixado é confiável. Nunca execute EXEs de origem desconhecida; Wine não é uma sandbox.
- Winetricks pode instalar componentes adicionais; o usuário deve revisar o que cada aplicativo exige.

## Caminho para um runtime nativo próprio

A arquitetura, os critérios de aceitação e a sequência dos marcos estão em [NATIVE_WINDOWS_RUNTIME.md](NATIVE_WINDOWS_RUNTIME.md). O trabalho começa com um validador PE completo para x86-64, depois mapeamento e relocations, um runtime de console com APIs controladas e, somente então, GUI, multimídia e gráficos. Nenhuma etapa deverá chamar o entry point antes de verificar a imagem e resolver suas dependências.

O backend Wine permanece opcional e separado. Ele não será apresentado como execução nativa do Aceris.

A etapa inicial do repositório **não implementa uma ABI Windows própria**. Ela cria uma ferramenta Aceris nativa em Rust para inspecionar PE e integrar o Wine sem conversão. Um runtime Win32 completo próprio é um projeto de longo prazo, de grande dimensão.

## Segurança

- Não executar PE durante a inspeção.
- Não carregar DLLs nem drivers de terceiros no kernel Linux.
- Não fazer download de DLLs de origem não verificada.
- Não executar comandos por `sh -c`; argumentos devem ser passados diretamente ao processo.
- Rejeitar subsistemas EFI e Native no launcher de aplicativos.
- Manter Wine opcional e atualizado a partir dos repositórios Ubuntu.

## Referências

- [Wine — o que é e como funciona](https://www.winehq.org/about/)
- [Ubuntu 26.04 — pacote Wine](https://packages.ubuntu.com/resolute/wine)
- [Ubuntu 26.04 — wine-binfmt](https://packages.ubuntu.com/resolute/wine-binfmt)
- [Linux kernel — binfmt_misc](https://docs.kernel.org/admin-guide/binfmt-misc.html)
