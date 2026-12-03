# Execução nativa de PE/Win32 no Aceris OS

## Estado e objetivo

O Aceris OS tem um primeiro inspetor PE escrito em Rust e um backend opcional baseado em Wine. **Ainda não existe um loader PE próprio nem uma implementação Aceris da ABI Win32.** Este documento define o caminho para executar programas Windows x86/x86-64 sem converter ou regravar os arquivos.

O primeiro alvo será **x86-64 em hardware x86-64**. Nesse cenário, o código de máquina do PE poderá ser executado diretamente pela CPU. O trabalho do Aceris será carregar a imagem e implementar, em espaço de usuário, os serviços e APIs Windows que o programa importar. Isso não significa executar o kernel Windows: drivers `.sys`, serviços que dependam do kernel Windows e programas que exijam componentes ausentes continuarão fora do escopo inicial.

### O que “nativo” significa neste projeto

- Preservar o arquivo PE original: sem recompilação, conversão para ELF ou reescrita do executável.
- Executar instruções x86-64 diretamente na CPU, sem emulador de CPU na primeira plataforma.
- Não depender de Wine no backend nativo.
- Implementar as partes necessárias do carregador e das APIs Win32 em componentes próprios do Aceris OS.
- Manter Wine como backend opcional de compatibilidade durante o desenvolvimento, claramente identificado e separado do backend nativo.

Um PE original pode ser executado sem conversão e ainda assim depender de uma camada de compatibilidade. Portanto, o comando atual `aceris-exe run`, que encaminha o arquivo ao Wine, **não é o runtime nativo descrito aqui**.

A pesquisa e as regras de clean-room estão em [REVERSE_ENGINEERING_METHOD.md](REVERSE_ENGINEERING_METHOD.md). A análise de formatos e comportamentos deve resultar em código Aceris original; não copiamos implementações nem assets proprietários.

## Arquitetura proposta

### 1. Parser e validador PE

Responsabilidades:

- Validar a assinatura DOS `MZ`, o offset `e_lfanew`, a assinatura PE, o cabeçalho COFF e o cabeçalho opcional.
- Distinguir PE32 e PE32+ e validar a coerência entre máquina e formato.
- Ler a tabela de seções e conferir limites, alinhamentos, tamanhos e intervalos do arquivo.
- Interpretar diretórios de dados usando `NumberOfRvaAndSizes` e `SizeOfOptionalHeader`, nunca assumindo que uma diretiva ou diretório existe.
- Mapear RVAs para offsets de arquivo de forma verificada, sem confiar em nomes de seção. A primeira função `rva_to_file_offset` já cobre cabeçalhos e seções file-backed e rejeita intervalos que só existem na memória virtual.
- Rejeitar truncamentos, overflow aritmético, tabelas sobrepostas inválidas e estruturas fora do arquivo.

O inspetor lê as estruturas por I/O posicionado, sem carregar o payload inteiro em memória. A etapa atual valida os cabeçalhos DOS/COFF/opcional, a coerência entre máquina e formato, os limites e alinhamentos da tabela de seções, `SizeOfHeaders`, `SizeOfImage`, o ponto de entrada e os diretórios de dados. O diretório de certificado é tratado como offset de arquivo, não como RVA. **A tabela regular de imports já é interpretada estaticamente:** o inspetor enumera DLLs, imports por nome (incluindo hint) e por ordinal, usa `OriginalFirstThunk` ou o fallback `FirstThunk` e impõe limites defensivos. **A tabela regular de exports também é interpretada estaticamente:** são listados exports por nome, ordinal e aliases; endereços são conferidos contra a imagem mapeável; forwarders são identificados e limitados ao próprio diretório de exports. **O diretório de delay imports é interpretado estaticamente** nos formatos baseado em RVA e legado baseado em VA, incluindo símbolos por nome/ordinal e validação das tabelas IAT, bound e unload. **A tabela de base relocations também é lida estaticamente:** os blocos e RVAs de destino são validados; `IMAGE_REL_BASED_DIR64` é reconhecido em PE32+ x86-64, `IMAGE_REL_BASED_HIGHLOW` em PE32 x86 e `IMAGE_REL_BASED_ABSOLUTE` como preenchimento. O parser impõe limites de diretório, blocos e entradas e rejeita tipos incompatíveis ou destinos fora da imagem mapeável. O mapper Linux x86-64 aplica agora `IMAGE_REL_BASED_DIR64` ao mapeamento PE32+ usando o delta entre a base preferencial e o endereço efetivo retornado por `mmap`. O cálculo suporta delta positivo e negativo com operações verificadas; todos os destinos, limites e valores ajustados são validados antes da escrita, e alvos sobrepostos, overflow/underflow, tipos incompatíveis ou ausência de relocations utilizáveis quando a imagem foi deslocada são rejeitados. O comando opt-in `aceris-exe map <arquivo.exe>` reserva, no Linux x86-64, uma região anônima de memória virtual no próprio processo do Aceris PE Runtime, copia os dados validados e aplica os ajustes `DIR64`. Em seguida, constrói e aplica proteções reais por página via `mprotect`: cabeçalhos ficam somente leitura (`R`), código recebe leitura/execução (`RX`), dados recebem leitura/escrita (`RW`) e lacunas ficam sem acesso. As permissões de seções que compartilham uma página são combinadas; uma página que resultaria em `W+X` é rejeitada. A reserva é limitada a 512 MiB e é liberada automaticamente com `munmap` ao final do comando. Isso valida mapeamento, relocação e proteção de memória no processo atual, mas não cria um processo Windows nem executa a imagem. A política inicial de imports agora classifica, sem diferenciar maiúsculas/minúsculas, somente os basenames `kernel32.dll`, `kernelbase.dll`, `ntdll.dll`, `user32.dll`, `gdi32.dll`, `advapi32.dll` e `ws2_32.dll`; rejeita nomes com caminhos, espaços periféricos, `:` ou NUL. Essa lista é apenas uma allowlist de famílias candidatas: **nenhum export Win32 é considerado implementado ou resolvido por ela**. O próximo passo é adicionar bindings reais e testados por símbolo, mantendo rejeição explícita para imports desconhecidos. Resolução efetiva de imports/forwarders, TLS, recursos e load configuration ainda exige etapas próprias. O **planejador estático de layout de imagem** já calcula base preferencial, RVA do entry point, tamanho da imagem/cabeçalhos, offset e comprimento de cópia de cada seção, extensão virtual, cauda zerada e padding de alinhamento. Ele trata `VirtualSize` como extensão virtual carregada (com fallback para `SizeOfRawData` quando zero) e não copia bytes de preenchimento bruto além dessa extensão. Também registra as permissões solicitadas por seção e rejeita uma seção individual marcada simultaneamente como gravável e executável. Um comando opt-in `aceris-exe materialize <arquivo.exe>` agora materializa esse plano em um `Vec<u8>` comum e não executável com tamanho `SizeOfImage`, limitado a 512 MiB. O buffer começa zerado; o comando copia `SizeOfHeaders` para RVA 0 e somente `copy_size` bytes de cada seção para o respectivo RVA. Assim, a cauda virtual sem backing, as seções não inicializadas e o padding de alinhamento permanecem zerados, e bytes brutos além de `VirtualSize` não são copiados. O materializador verifica o limite do buffer e valida os intervalos de origem/destino antes de cada cópia. O comando `map` usa esse mesmo preenchimento diretamente em uma região `mmap` do processo atual. Após as relocations, o mapper constrói um plano por página e chama `mprotect` em grupos contíguos: `R` para cabeçalhos, `RX` para código, `RW` para dados e `PROT_NONE` para lacunas. A combinação de permissões é validada depois de considerar seções que compartilham páginas; qualquer página gravável e executável é rejeitada. `munmap` libera a região automaticamente. Ainda não há mapeamento por processo Windows, resolução de imports, TLS, recursos, load configuration ou execução do entry point.

### 2. Loader de imagem

O loader deverá:

1. Reservar uma região de memória para `SizeOfImage`, inicialmente sem permissão de execução.
2. Copiar os cabeçalhos e as seções para seus RVAs, respeitando `VirtualSize`, `SizeOfRawData`, `PointerToRawData` e os alinhamentos.
3. Inicializar em zero as regiões virtuais sem dados no arquivo.
4. Aplicar relocations suportadas, começando por `IMAGE_REL_BASED_DIR64` para PE32+ x86-64 (aplicação inicial no mapper Linux já implementada e testada).
5. Resolver imports por DLL e nome/ordinal através de bibliotecas de compatibilidade controladas pelo runtime.
6. Preparar TLS, estado inicial de processo/thread, ambiente e parâmetros de inicialização necessários ao CRT.
7. Aplicar proteção de páginas por seção e a política W^X: nenhuma página deve permanecer gravável e executável sem necessidade estritamente justificada (planejador e aplicação inicial no Linux implementados e testados).
8. Transferir o controle para o entry point somente depois que todas as validações e dependências obrigatórias tiverem sido concluídas.

Não executar diretamente o entry point de um arquivo apenas porque os cabeçalhos foram aceitos.

### 3. Camada ABI Win32

O runtime deverá fornecer contratos compatíveis em módulos pequenos e testáveis. A ordem inicial será:

- **Base/NT:** tipos, status, handles, objetos, memória virtual, carregador de DLL e serviços de baixo nível necessários à inicialização.
- **Kernel32 / KernelBase:** arquivos, diretórios, ambiente, processos, threads, relógio, console e sincronização.
- **Ntdll:** funções de baixo nível usadas por bibliotecas do sistema e pelo runtime C/C++.
- **Registry:** armazenamento por usuário e uma estrutura de chaves/valores documentada.
- **User32 / GDI32:** janelas, eventos, teclado, mouse, desenho e fontes; somente depois de a base de console estar estável.
- **Bibliotecas avançadas:** COM, codecs, áudio, Direct3D e componentes .NET em etapas independentes.

Uma API só será considerada implementada quando possuir testes de comportamento e erros, não apenas uma função com o mesmo nome.

### 4. Integração com Linux

- Usar processos e permissões Linux sem executar aplicações Windows como root.
- Manter as chamadas Win32 dentro de uma camada de compatibilidade; não expor syscalls Linux como se fossem APIs Windows.
- Integrar arquivos e diretórios com o sistema de arquivos do usuário, respeitando permissões e diferenças de semântica.
- Desenvolver primeiro para x86-64. ARM/ARM64 e execução cruzada exigem uma etapa separada, potencialmente com tradução/emulação de instruções.
- Considerar `binfmt_misc` somente depois de o loader conseguir receber um PE de forma segura e preservar corretamente argumentos, ambiente e descritores.

## Marcos de implementação

| Marco | Entrega | Critério de aceitação |
| --- | --- | --- |
| M0 — inspeção | Parser de cabeçalhos com leitura limitada | Fixtures válidas, truncadas e malformadas; consumo de memória independente do tamanho do payload |
| M1 — validação | PE32+ x86-64, seções, diretórios e metadados de imports/exports (incluindo delay imports) | Offsets/RVAs validados, descritores RVA/VA reconhecidos e estruturas inválidas rejeitadas |
| M2 — mapeamento | Imagem em memória, alinhamento e relocations | Testes de mapeamento e relocations sem executar código externo |
| M3 — console mínimo | Imports controlados, processo, arquivos e console | Pequenos programas de teste compilados para Windows x86-64 passam na suíte definida |
| M4 — runtime de usuário | Threads, sincronização, memória, registry e DLLs | Testes de conformidade por API, com resultados e limitações publicados |
| M5 — GUI | User32/GDI32 e integração com o desktop | Aplicações de janela de referência funcionam sem backend Wine |
| M6 — compatibilidade ampla | Bibliotecas, multimídia e gráficos | Matriz de compatibilidade por aplicação e por recurso |

Os marcos são sequenciais. Não prometer compatibilidade geral de EXE após concluir apenas o parser ou o primeiro programa de console.

## Segurança obrigatória

- Nunca executar executáveis durante `inspect`.
- Nunca carregar drivers Windows `.sys` no kernel Linux.
- Não executar aplicações como root nem desativar Secure Boot.
- Validar cada offset, tamanho, multiplicação e soma antes de acessar arquivos ou memória.
- Separar páginas graváveis e executáveis e rejeitar permissões inesperadas.
- Não baixar DLLs, runtimes ou redistribuíveis automaticamente de fontes não verificadas.
- Exibir aviso antes da primeira execução de um arquivo externo. Wine e um runtime próprio não são, por si só, sandboxes.
- Planejar isolamento por usuário, limites de recursos e políticas de acesso a arquivos antes de oferecer execução de programas não confiáveis.

## Testes

Os primeiros testes usarão fixtures PE sintéticas e executáveis de demonstração criados para o próprio projeto. Não armazenar ROMs, executáveis proprietários, DLLs de terceiros ou imagens de sistema no repositório.

Cada marco deve incluir testes positivos, entradas truncadas, offsets fora do arquivo, integer overflow, imports ausentes e tentativas de acessar memória fora da imagem. A execução de código deve ser testada em ambiente descartável e sem privilégios elevados.

## Referências técnicas

- [Microsoft — PE Format](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format): formato de arquivo, cabeçalhos, seções, diretórios, imports e relocations.
- [Linux Kernel — binfmt_misc](https://docs.kernel.org/admin-guide/binfmt-misc.html): associação de formatos binários a um interpretador no Linux.
- [ReactOS — Architecture](https://reactos.org/architecture/): visão arquitetural das famílias de APIs Win32 e de seus componentes.

As referências servem para estudar formatos e contratos públicos. O código do runtime Aceris será implementado no próprio projeto e não copiará código de outros sistemas.
