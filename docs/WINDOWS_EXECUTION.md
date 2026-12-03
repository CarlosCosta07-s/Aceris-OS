# Aceris PE Runtime — Windows executable support

## Objetivo

A primeira etapa de compatibilidade Windows do Aceris OS deve permitir identificar e abrir executáveis Windows PE originais sem modificar ou converter os arquivos.

**Importante:** executar um PE original sem conversão não significa que o Linux esteja executando o programa com a ABI do Windows nativamente. O primeiro backend será Wine, uma camada de compatibilidade que implementa APIs Windows e traduz chamadas para o sistema POSIX/Linux. O arquivo PE permanece intacto.

O Ubuntu 26.04 publica Wine 10, `wine64`, `wine32`, `wine-binfmt` e `winetricks`. O pacote `wine-binfmt` registra Wine no mecanismo Linux `binfmt_misc`, tornando possível associar executáveis PE ao interpretador Wine.

## O que foi iniciado no repositório

- `tools/aceris-pe`: ferramenta CLI escrita em Rust.
- `aceris-exe inspect arquivo.exe`: lê e valida cabeçalhos, seções e diretórios PE sem executar o arquivo; lista imports regulares e delay imports, exports e entradas de base relocations compatíveis, com símbolos por nome/ordinal e RVAs de destino.
- `aceris-exe materialize arquivo.exe`: constrói sob demanda um buffer PE não executável, limitado a 512 MiB, copiando os cabeçalhos e os bytes file-backed das seções para seus RVAs.
- `aceris-exe map arquivo.exe`: no Linux x86-64, reserva memória virtual anônima via `mmap`, preenche a imagem, aplica relocations `DIR64` com delta verificado e depois aplica permissões reais por página com `mprotect` (`R` nos cabeçalhos, `RX` no código, `RW` nos dados e sem acesso nas lacunas), rejeitando páginas `W+X`; libera a região com `munmap` ao terminar.
- `aceris-exe run arquivo.exe [argumentos...]`: valida o PE e chama Wine com o caminho do arquivo original, sem shell intermediário e sem conversão.
- O launcher de desktop associa arquivos PE ao Aceris PE Runtime.
- Os testes verificam PE32, PE32+, arquitetura x86/x86-64, subsistema, DLL, assinatura inválida e arquivos truncados.

## Leitura segura do arquivo PE

A inspeção usa leitura posicionada, sem carregar o payload inteiro do executável. Além dos cabeçalhos DOS/COFF/opcional, o parser valida a tabela de seções, contagem, alinhamentos, intervalos brutos/virtuais, limites de `SizeOfHeaders` e `SizeOfImage`, o ponto de entrada e a localização dos diretórios de dados em conteúdo file-backed. O diretório de certificado é interpretado como offset de arquivo, conforme o formato PE. O helper `rva_to_file_offset` converte referências RVA de cabeçalhos/seções em offsets de arquivo e rejeita intervalos sem backing no arquivo.

A inspeção interpreta os descritores da tabela regular de imports e as tabelas de lookup, incluindo nomes, hints e ordinais. Também interpreta a tabela regular de exports, incluindo aliases, exports apenas por ordinal e forwarders. O diretório de delay imports é interpretado estaticamente nos formatos baseado em RVA e legado baseado em VA, com validação de IAT, identificador de módulo e tabelas auxiliares bound/unload. O diretório de base relocations é percorrido por blocos: são reconhecidos `ABSOLUTE`, `DIR64` para PE32+ x86-64 e `HIGHLOW` para PE32 x86; os destinos são validados contra as regiões mapeáveis, e limites defensivos impedem diretórios, blocos ou tabelas excessivos. O comando `map` aplica `DIR64` somente em PE32+ x86-64. O cálculo trata deltas positivos e negativos e valida todos os alvos e valores antes de escrever; alvos fora da imagem, sobreposições, overflow/underflow e imagens deslocadas sem relocations utilizáveis são rejeitados. Imports/forwarders ainda não são resolvidos, e o payload nunca é executado. TLS, recursos e load configuration ainda precisam de etapas próprias antes que um loader Aceris possa executar o arquivo. O inspetor também gera um plano estático de layout: tamanho da imagem e cabeçalhos, RVA do entry point, intervalo de origem e tamanho efetivamente copiado de cada seção, extensão virtual, bytes zerados e padding de alinhamento. Bytes de `SizeOfRawData` que excedem `VirtualSize` não são tratados como dados carregados. As flags de leitura/escrita/execução são exibidas e uma seção individual W+X é rejeitada. O comando `materialize` usa esse plano para criar um `Vec<u8>` zerado de `SizeOfImage`, com limite de 512 MiB. Ele copia os cabeçalhos para RVA 0 e apenas os bytes de cada seção que pertencem à sua extensão virtual; zero-fill e padding permanecem zerados, sem copiar o excesso bruto além de `VirtualSize`. As verificações de limites e offsets são feitas antes de cada cópia. O comando `map` também materializa o plano diretamente em uma região de memória virtual Linux (`mmap`) do processo atual, limitada a 512 MiB e liberada por `munmap`. Depois de aplicar `DIR64`, o runtime usa `mprotect` para atribuir permissões por página e verifica a política W^X, combinando flags de seções que compartilham páginas; páginas combinadas como graváveis e executáveis são rejeitadas. O teste Linux consulta `/proc/self/maps` e confirma páginas `r--`, `r-x` e `rw-`. Isso ainda não é um processo Windows nem um loader executável: resolução de imports, TLS, recursos, load configuration e execução do entry point continuam pendentes.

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
