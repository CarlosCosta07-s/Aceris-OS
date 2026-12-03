# Aceris OS — Roadmap

Este roteiro organiza o desenvolvimento em etapas verificáveis. Uma etapa só é considerada concluída quando seus critérios de aceitação forem atendidos.

## Data do primeiro teste integrado

**O primeiro teste integrado do Aceris OS está marcado para 01/01/2029.** Até essa data, não realizar o primeiro boot/ensaio operacional da distribuição completa em máquina virtual ou hardware físico. Revisões de código, testes unitários de componentes, fixtures sintéticas, análise estática, CI, validação de pacotes e preparação de builds continuam permitidos e necessários. A data de 2029 é o marco do primeiro teste do sistema integrado, não uma suspensão da verificação contínua do código.

## Fase 0 — Definição e inventário

- [x] Definir Ubuntu 26.04.1 LTS como base inicial.
- [x] Definir o alvo inicial amd64 / x86-64.
- [x] Criar o ícone monograma Aceris OS e o banner vetorial da página com fonte Rust compartilhada e testes de sincronização.
- [x] Documentar a direção visual do monograma e a integração futura no tema hicolor.
- [x] Documentar estratégia inicial de drivers e compatibilidade Aspire 3.
- [x] Criar script de relatório de hardware sem coleta intencional de serial, UUID ou MAC.
- [ ] Registrar o modelo completo do Acer Aspire 3 de referência.
- [ ] Identificar processador, GPU, Wi-Fi/Bluetooth, áudio e touchpad.
- [ ] Identificar tipo, capacidade e saúde do armazenamento.
- [ ] Confirmar UEFI, Secure Boot e possibilidade de inicialização por USB.
- [ ] Aprovar o ambiente gráfico após comparação e protótipo.
- [ ] Registrar decisões finais de arquitetura e política de suporte.

**Critério de saída:** hardware de referência documentado e composição da primeira imagem decidida.

## Fase 1 — Prova de conceito Ubuntu

- [x] Selecionar `live-build` em modo Ubuntu para a primeira prova de conceito.
- [x] Criar manifesto inicial com Xubuntu Desktop Minimal, kernel genérico, `casper`, `linux-firmware`, firmware SOF e ferramentas de diagnóstico.
- [x] Criar scripts para preparar o host, configurar o live-build e gerar a ISO.
- [x] Adicionar CI para validar nomes de pacotes, scripts, lançador de diagnóstico e configuração de imagem.
- [x] Adicionar workflow manual para gerar a ISO e publicar ISO/checksum/build-info como artefatos temporários.
- [ ] Construir a primeira imagem Live baseada no Ubuntu 26.04 LTS.
- [ ] Inicializar em UEFI a partir de USB.
- [ ] Confirmar que a sessão Live não altera o disco e ainda não possui instalador.
- [ ] Executar o relatório de hardware e preencher a matriz do Aspire 3.
- [ ] Verificar vídeo, rede sem fio, áudio, touchpad, teclado, webcam e suspensão.
- [ ] Verificar módulos vinculados, firmware carregado e logs relevantes.
- [ ] Medir memória em repouso, tempo de inicialização e espaço ocupado.
- [ ] Validar atualização de pacotes e recuperação após uma atualização interrompida.

**Critério de saída:** ISO Live construída, boot UEFI verificado, sessão desktop iniciando e resultados de hardware/limitações documentados. A ISO inicial não será distribuída como instalador.

## Fase 2 — Aceris OS Alpha

- [ ] Integrar o novo monograma em hicolor/scalable/apps e validar menus e gerenciadores de arquivos.
- [ ] Gerar fallback PNG e tamanhos de ícone se necessário para ambientes sem suporte SVG.
- [ ] Aplicar identidade visual própria sem reutilizar marcas de terceiros indevidamente.
- [ ] Configurar idioma, teclado, fuso horário e acessibilidade.
- [ ] Definir seleção de aplicativos padrão.
- [ ] Criar uma experiência inicial de boas-vindas e configuração.
- [ ] Documentar instalação, atualização, recuperação e solução de problemas.

**Critério de saída:** edição Alpha instalável em máquina de teste, com instalação e atualização repetíveis.

## Fase 3 — Drivers, periféricos e compatibilidade de programas

- [x] Ampliar o manifesto base com microcode Intel/AMD, NetworkManager, BlueZ e perfis de energia.
- [x] Criar perfis opcionais para impressão, digitalização, aceleração de vídeo e gestão térmica.
- [x] Criar instalador de perfis com allowlist, sem instalar drivers aleatórios.
- [x] Criar o comando `aceris-drivers` para diagnóstico e instalação NVIDIA com confirmação explícita.
- [x] Integrar o diagnóstico de drivers ao menu de aplicativos do Xfce.
- [x] Ampliar o perfil VA-API com Intel, Mesa Gallium e `vainfo` para testes locais.
- [x] Criar o Aceris PE Runtime em Rust para validar cabeçalhos PE e inspecionar executáveis sem executá-los.
- [x] Integrar o comando `aceris-exe run` com Wine para executar o PE original sem conversão de arquivo.
- [ ] Testar executáveis Windows GUI e console reais, x86 e x86-64, em ambientes limpos.
- [x] Alterar a inspeção PE para ler apenas os cabeçalhos com I/O posicionado, sem carregar o payload inteiro; adicionar teste com arquivo esparso grande e offset truncado.
- [x] Validar a tabela de seções PE, contagem, alinhamentos, intervalos brutos/virtuais, SizeOfHeaders, SizeOfImage, ponto de entrada e localização file-backed dos diretórios de dados.
- [x] Tratar o diretório de certificado como offset de arquivo, não como RVA, e adicionar regressões de limites/overlap.
- [x] Implementar conversão RVA→offset de arquivo para cabeçalhos e seções file-backed, com rejeição de intervalos não respaldados.
- [x] Executar e validar no CI os testes do parser PE com as novas regressões de imports (18 testes aprovados; Clippy e build aprovados).
- [x] Implementar validação da tabela de seções, alinhamentos, diretórios de dados e mapeamento RVA/offset.
- [x] Interpretar estaticamente a tabela regular de imports: DLLs, nomes, hints, ordinais e fallback de FirstThunk, com limites defensivos.
- [x] Interpretar estaticamente a tabela regular de exports: nomes, aliases, ordinais e forwarders, com limites defensivos e validação de RVA.
- [x] Validar a etapa de exports no CI: 23 testes, formatação, Clippy, build do executável e configuração Live aprovados.
- [x] Interpretar estaticamente o diretório de delay imports, reconhecendo descritores RVA-based e o formato legado VA-based, símbolos por nome/ordinal, IAT, identificador de módulo, tabelas bound/unload e timestamp, com limites defensivos.
- [x] Validar a etapa de delay imports no CI: 27 testes, formatação, Clippy, build do executável e configuração Live aprovados.
- [x] Interpretar estaticamente blocos de base relocations: `ABSOLUTE`, `DIR64` para PE32+ x86-64 e `HIGHLOW` para PE32 x86, com validação dos alvos, alinhamento e limites de diretório/blocos/entradas.
- [x] Validar a etapa de base relocations no CI: 33 testes, formatação, Clippy, build do executável e configuração Live aprovados.
- [x] Criar plano estático de layout PE: base preferencial, entry point, cabeçalhos, RVA e cópias de seção, limites de VirtualSize, zero-fill, padding e permissões solicitadas.
- [x] Rejeitar seções individualmente W+X no plano e distinguir SizeOfRawData de bytes efetivamente copiados quando o padding bruto excede VirtualSize.
- [x] Validar o planejador no CI: 39 testes, formatação, Clippy, build do executável e configuração Live aprovados.
- [x] Materializar sob demanda o plano em um `Vec<u8>` não executável, limitado a 512 MiB; copiar cabeçalhos/seções para os RVAs e manter zero-fill/padding zerados.
- [x] Validar o materializador no CI: 43 testes, formatação, Clippy, build do inspetor e configuração Live aprovados.
- [x] Mapear a imagem em memória virtual Linux do processo atual via `mmap`, com permissões `rw-` e sem execução; liberar com `munmap`.
- [x] Validar o mapeamento no CI: 45 testes, formatação, Clippy, build do inspetor e configuração Live aprovados.
- [x] Construir o plano de proteções por página: cabeçalhos somente leitura, seções RX/RW conforme flags, lacunas sem acesso e rejeição de páginas W+X após combinar seções compartilhadas.
- [x] Aplicar o delta `DIR64` durante o mapeamento PE32+ x86-64, com deltas positivos/negativos verificados, rejeição de overflow/underflow, destinos fora da imagem e sobreposições, sem escrita parcial em caso de erro.
- [x] Validar a aplicação de relocations no CI: 51 testes, formatação, Clippy, build do inspetor e configuração Live aprovados.
- [x] Aplicar permissões reais por página via `mprotect` no mapper PE32+ x86-64 após as relocations `DIR64`; confirmar `R`, `RX`, `RW` e rejeição de `W+X` em testes Linux.
- [x] Validar proteções por página no CI: 54 testes, formatação, Clippy, build do inspetor e configuração Live aprovados.
- [x] Criar a primeira política fail-closed de classificação de DLLs Win32 (Kernel32, KernelBase, Ntdll, User32, Gdi32, Advapi32 e Ws2_32), normalizando nomes sem aceitar caminhos; isso não declara exports implementados.
- [ ] Implementar bindings de símbolos Win32 reais e resolver imports por DLL/nome/ordinal, rejeitando qualquer símbolo sem implementação.
- [ ] Criar runtime mínimo de console x86-64 sem Wine, com processos, arquivos, memória, threads e sincronização.
- [ ] Evoluir um runtime Win32 próprio em módulos compatíveis e testáveis, conforme [NATIVE_WINDOWS_RUNTIME.md](NATIVE_WINDOWS_RUNTIME.md).

## Fase 4 — Drivers e perfis de uso

- [ ] Validar módulos e firmwares para as variantes físicas de Aspire 3 testadas.
- [ ] Criar um mecanismo de diagnóstico antes de qualquer recomendação de driver.
- [ ] Implementar fluxo NVIDIA opcional usando ubuntu-drivers e pacotes assinados do Ubuntu.
- [ ] Não instalar drivers externos/DKMS sem revisão de licença, manutenção e Secure Boot.
- [ ] Criar um perfil de desenvolvimento com ferramentas selecionáveis.
- [ ] Criar um perfil de jogos com Steam/Proton e componentes opcionais.
- [ ] Avaliar Vulkan e Mesa conforme a GPU detectada.
- [ ] Evitar instalar IDEs, SDKs e ferramentas pesadas por padrão.
- [ ] Medir o consumo de recursos de cada perfil.

**Critério de saída:** perfis opcionais documentados e matriz de drivers validada, sem comprometer a instalação básica.

## Fase 5 — Qualidade e primeira versão pública

- [ ] Testar instalação limpa e atualização em mais de um computador.
- [ ] Verificar integridade e assinatura/checksum dos artefatos publicados.
- [ ] Publicar notas de versão, limitações conhecidas e requisitos mínimos medidos.
- [ ] Definir processo de atualização de segurança e ciclo de suporte.
- [ ] Criar procedimento de rollback ou recuperação documentado.
- [ ] Publicar a ISO somente após aprovação dos critérios de qualidade.

**Critério de saída:** versão pública reproduzível, documentada e com processo de manutenção definido.

## Regras de qualidade

- Não anunciar suporte a um dispositivo sem teste ou evidência técnica.
- Não anunciar compatibilidade universal com jogos ou com toda a família Aspire 3.
- Não incluir firmware, drivers ou software proprietário sem revisar sua licença e forma de distribuição.
- Não substituir o kernel upstream por um kernel customizado sem necessidade demonstrada.
- Não instalar drivers baseados apenas no nome comercial do notebook.
- Não publicar imagens de instalação enquanto atualizações, integridade e recuperação não tiverem sido testadas.
