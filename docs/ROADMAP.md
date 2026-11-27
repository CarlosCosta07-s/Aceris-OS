# Aceris OS — Roadmap

Este roteiro organiza o desenvolvimento em etapas verificáveis. Uma etapa só é considerada concluída quando seus critérios de aceitação forem atendidos.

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
- [x] Configurar idioma (pt_BR.UTF-8 com inglês disponível), teclado ABNT2 e fuso America/Sao_Paulo na imagem Live.
- [ ] Configurar e validar opções de acessibilidade.
- [ ] Definir seleção de aplicativos padrão.
- [x] Criar a tela de boas-vindas `aceris-welcome` (Xfce, autostart até ser dispensada) com diagnóstico, relatório e perfis opcionais.
- [ ] Validar a tela de boas-vindas em sessão Live real.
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
- [x] Executar os testes do parser PE com as novas regressões (14 testes, fmt e Clippy) e unificar os workflows duplicados do PE Runtime.
- [ ] Implementar mapeamento seguro de PE32+ x86-64, proteções de páginas e relocations suportadas.
- [ ] Resolver imports por uma lista controlada de bibliotecas Win32 implementadas pelo Aceris.
- [ ] Criar runtime mínimo de console x86-64 sem Wine, com processos, arquivos, memória, threads e sincronização.
- [ ] Evoluir um runtime Win32 próprio em módulos compatíveis e testáveis, conforme [NATIVE_WINDOWS_RUNTIME.md](NATIVE_WINDOWS_RUNTIME.md).

## Fase 3B — Substituição do Windows

Mapa completo em [WINDOWS_REPLACEMENT.md](WINDOWS_REPLACEMENT.md).

- [x] Ativar o firewall `ufw` por padrão (bloquear entrada, liberar saída) e incluir `gufw`.
- [x] Ativar as atualizações automáticas de segurança (`unattended-upgrades`).
- [x] Incluir suporte a NTFS, exFAT, FAT e BitLocker (somente leitura via `cryptsetup`), além de fontes métricas compatíveis com o Office.
- [x] Incluir Gerenciador de Tarefas, Gerenciamento de Disco e compactador de arquivos.
- [x] Criar os perfis `office`, `multimedia`, `flathub`, `backup`, `phone-link`, `remote-desktop` e `fingerprint`, com passos pós-instalação revisados (remoto Flathub, portas do KDE Connect).
- [x] Criar o `aceris-migrate` (somente leitura, sem sobrescrever, com detecção de BitLocker e hibernação) e seus testes automatizados.
- [ ] Criar o `aceris-update`: atualização única de APT, Flatpak e firmware, com snapshot Timeshift antes.
- [ ] Migrar favoritos e senhas exportadas dos navegadores (Edge/Chrome/Firefox) com consentimento.
- [ ] Integrar ao instalador a criptografia LUKS2 (equivalente ao BitLocker) e o dual boot seguro com o Windows.
- [ ] Validar no hardware real: KDE Connect, leitor de digital, Steam/Proton, impressão e migração a partir de um Windows 11 real.

## Base Ubuntu

- [x] Parametrizar o build por base (`build/live/BASE`, `ACERIS_BASE`) com `os-release` gerado por template.
- [x] Declarar o Ubuntu 28.04 LTS como base planejada; o build recusa bases sem codinome.
- [ ] Preencher o codinome do 28.04 quando a Canonical anunciar e validar os pacotes no CI.
- [ ] Decidir até março de 2028 qual base será usada na instalação de testes de 01/01/2029.

## Fase 4 — Drivers e perfis de uso

- [ ] Validar módulos e firmwares para as variantes físicas de Aspire 3 testadas.
- [ ] Criar um mecanismo de diagnóstico antes de qualquer recomendação de driver.
- [ ] Implementar fluxo NVIDIA opcional usando ubuntu-drivers e pacotes assinados do Ubuntu.
- [ ] Não instalar drivers externos/DKMS sem revisão de licença, manutenção e Secure Boot.
- [x] Criar o perfil `development` (C/C++, Rust, Python, Git, GDB), sem IDEs ou SDKs pesados.
- [x] Criar os perfis `gaming` (GameMode, MangoHud, Vulkan) e `gaming-steam` (Steam do multiverse, licença exibida ao usuário, i386 ativado automaticamente).
- [ ] Validar Steam/Proton em hardware real.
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
