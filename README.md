# Aceris OS

**Uma distribuição Linux brasileira para trabalhar, desenvolver e jogar.**

O **Aceris OS** é um projeto comunitário independente em desenvolvimento. Seu objetivo é oferecer uma experiência Linux acessível, eficiente e bem integrada para uso diário, criação de software e jogos.

![Aceris OS — Liberdade para criar, jogar e evoluir](assets/branding/aceris-os-banner.svg)

A primeira edição terá como alvo computadores **x86-64**. O Acer Aspire 3 com 8 GB de RAM será uma das máquinas de referência, mas a compatibilidade ainda precisa ser validada na prática.

> **Estado do projeto:** planejamento e prototipagem. Ainda não existe uma imagem ISO pronta para instalação. Não use este repositório como fonte de uma instalação de sistema operacional.

> **Primeiro teste integrado:** 01/01/2029. Até lá, o desenvolvimento seguirá com validação de código, testes unitários e CI; o primeiro ensaio operacional do sistema completo fica reservado para essa data.

## Objetivos

- Oferecer uma experiência de desktop simples, consistente e em português do Brasil.
- Manter consumo de recursos adequado para computadores com memória limitada.
- Preparar caminhos opcionais para desenvolvimento com Rust, C/C++, Android e criação de jogos.
- Facilitar a instalação e configuração de jogos e tecnologias como Steam, Proton e Vulkan, respeitando as limitações de compatibilidade de cada jogo.
- Priorizar atualizações de segurança, documentação clara e processos de build reproduzíveis.
- Preservar a compatibilidade com componentes e ferramentas upstream sempre que possível.
- Cobrir a maior variedade possível de hardware Acer Aspire 3 por detecção de componentes e IDs PCI/USB, sem assumir que todos os modelos são idênticos.

## Base e direção técnica

**Decisão aprovada:** Ubuntu 26.04.1 LTS (Resolute Raccoon), arquitetura amd64/x86-64, como base da primeira edição.

O Ubuntu 26.04 LTS recebe manutenção de segurança padrão até abril de 2031. O Aceris OS acompanhará a base Ubuntu e documentará separadamente o suporte dos componentes próprios e adicionais que distribuir.

| Área | Estado |
| --- | --- |
| Sistema-base | **Ubuntu 26.04.1 LTS — aprovado** |
| Arquitetura inicial | amd64 / x86-64 |
| Ambiente gráfico | Xfce via Xubuntu Desktop Minimal — selecionado para o primeiro protótipo Live |
| Gerenciamento de pacotes | APT / pacotes Ubuntu |
| Kernel | Kernel Ubuntu, sem modificações próprias na primeira fase |
| Firmware | Metapacote oficial `linux-firmware` no protótipo para ampliar cobertura inicial |
| Drivers NVIDIA | Ferramentas e pacotes oficiais Ubuntu, apenas quando detectados e autorizados |
| Idioma principal | Português do Brasil |
| Idioma adicional | Inglês |
| Construção da ISO | `live-build` em modo Ubuntu — configuração inicial validada por CI |

O Aceris OS não pretende manter um kernel próprio nesta fase. Xfce foi selecionado para o primeiro protótipo Live por meio do metapacote oficial `xubuntu-desktop-minimal`; a composição definitiva do desktop e o instalador ainda dependem de testes.

## Primeiro protótipo Live

A configuração inicial da imagem Live está em `build/live/`, com manifesto de pacotes, identidade de sistema e ferramentas de build em `scripts/`. A primeira imagem usa `live-build` no modo Ubuntu, `casper`, Xfce minimal e o metapacote `linux-firmware` para ampliar a cobertura de hardware. **Ainda não há ISO publicada nem instalador**. Consulte [docs/LIVE_IMAGE.md](docs/LIVE_IMAGE.md) para preparar o host, validar a configuração e construir a imagem de desenvolvimento.

## Identidade visual

O símbolo do Aceris OS usa um monograma **A** de linguagem tecnológica, com uma silhueta de controle integrada ao espaço interno. O traço verde em movimento remete à folha do ícone original do emulador; o vermelho, o violeta e o fundo roxo preservam a família visual Aceris.

A arte é descrita em Rust e exportada como SVG vetorial autossuficiente:

- Gerador: [tools/branding](tools/branding/)
- Ícone vetorial: [assets/branding/aceris-os.svg](assets/branding/aceris-os.svg)
- Banner da página: [assets/branding/aceris-os-banner.svg](assets/branding/aceris-os-banner.svg)
- Guia da marca: [docs/BRAND_IDENTITY.md](docs/BRAND_IDENTITY.md)

## Migração de hardware e drivers

A estratégia de compatibilidade com componentes Linux está em [docs/HARDWARE_SUPPORT.md](docs/HARDWARE_SUPPORT.md). O sistema-base inclui kernel Ubuntu, firmware amplo, microcode Intel/AMD, NetworkManager, BlueZ, gerenciamento de energia e descoberta de drivers NVIDIA. Perfis opcionais cobrem a interface Bluetooth, impressoras, scanners, aceleração de mídia e gerenciamento térmico específico de Intel. O comando `aceris-drivers status` ajuda a identificar componentes sem driver vinculado; `sudo aceris-drivers install-nvidia` mostra a recomendação do Ubuntu e só instala após confirmação.

O relatório de inventário ajuda a identificar hardware por IDs PCI/USB e drivers vinculados. O comando `aceris-drivers status` mostra funções PCI sem driver, conectividade, alertas de firmware e VA-API quando disponível. Não instalamos drivers Windows `.inf`/`.sys`: eles não são módulos Linux e não podem ser simplesmente copiados para o Aceris OS.

## Execução de programas Windows

O Aceris OS inclui o [Aceris PE Runtime](tools/aceris-pe/), uma ferramenta Rust que valida cabeçalhos, seções e diretórios PE e enumera estaticamente imports regulares, delay imports, exports e base relocations. Os descritores de delay imports baseados em RVA e no formato legado baseado em VA são validados junto com suas tabelas auxiliares. Nas relocations, são reconhecidos `DIR64` em PE32+ x86-64, `HIGHLOW` em PE32 x86 e `ABSOLUTE` como preenchimento; os blocos e destinos são validados com limites defensivos. O inspetor também produz um plano estático de layout da imagem, com cópias de cabeçalhos/seções, zero-fill, padding e flags de proteção; não inclui bytes brutos excedentes a `VirtualSize` no conteúdo carregado planejado e rejeita seções individualmente W+X. A inspeção (`inspect`) não carrega o payload inteiro em memória. O comando opt-in `aceris-exe materialize <arquivo.exe>` monta um `Vec<u8>` não executável, com limite de 512 MiB, copiando cabeçalhos e bytes file-backed de cada seção para os respectivos RVAs; regiões virtuais sem dados e padding permanecem zerados. O comando `aceris-exe map <arquivo.exe>`, no Linux x86-64, reserva uma região anônima via `mmap`, preenche cabeçalhos e seções e aplica relocations `DIR64` usando a diferença entre a base preferencial e a base real. Todos os destinos são validados e os valores são calculados antes de qualquer escrita; overflow, underflow, sobreposição ou ausência de relocations utilizáveis quando a imagem foi deslocada fazem o comando falhar. Depois das relocations, aplica proteções reais por página: cabeçalhos `R`, código `RX`, dados `RW` e lacunas sem acesso. Seções que compartilham uma página têm permissões combinadas e qualquer combinação `W+X` é rejeitada. A região é liberada com `munmap`. Isso ainda não é um loader PE executável: imports, TLS, recursos, load configuration e execução do entry point continuam pendentes.

A execução atual usa Wine e **não é execução nativa pela ABI Windows**. O objetivo de longo prazo é um loader PE e um runtime Win32 próprios, começando por programas de console x86-64 e evoluindo por APIs verificadas. O plano técnico e seus critérios de aceitação estão em [docs/NATIVE_WINDOWS_RUNTIME.md](docs/NATIVE_WINDOWS_RUNTIME.md); os limites do backend atual estão em [docs/WINDOWS_EXECUTION.md](docs/WINDOWS_EXECUTION.md).

O runtime nunca tentará carregar drivers Windows `.sys` no kernel Linux. Executáveis desconhecidos não devem ser tratados como confiáveis: Wine, por si só, não é uma sandbox.

## Inventário do Acer Aspire 3

A estratégia de compatibilidade também está detalhada em [docs/DRIVER_SUPPORT.md](docs/DRIVER_SUPPORT.md), com uma matriz específica para a família Aspire 3 em [docs/ASPIRE_3_COMPATIBILITY.md](docs/ASPIRE_3_COMPATIBILITY.md).

O script [tools/collect-hardware-report.sh](tools/collect-hardware-report.sh) coleta DMI, PCI/USB IDs, modalias, drivers vinculados e armazenamento a partir de uma sessão Linux Live. Ele não instala drivers e não coleta intencionalmente serial, UUID ou endereço MAC.

A meta é ampliar a cobertura por componente. Compatibilidade de cada variante só será declarada depois de testes reais.

## Princípios do projeto

1. **Upstream primeiro:** reutilizar pacotes e componentes existentes em vez de criar substitutos sem necessidade.
2. **Leveza mensurável:** otimizações precisam ser demonstradas por testes de memória, inicialização e desempenho.
3. **Segurança e manutenção:** atualizações não podem depender de procedimentos manuais obscuros.
4. **Transparência:** documentar dependências, licenças, limitações e componentes de terceiros.
5. **Instalação segura:** nenhuma ISO será considerada pronta sem testes de inicialização, instalação, atualização e recuperação.
6. **Sem promessas irreais:** compatibilidade de jogos e hardware será documentada com base em testes.

## Roteiro

Consulte [docs/ROADMAP.md](docs/ROADMAP.md) e [docs/TECHNICAL_DIRECTION.md](docs/TECHNICAL_DIRECTION.md).

## Público e plataformas

A primeira meta é uma edição desktop de 64 bits para PCs e notebooks. O Acer Aspire 3 com 8 GB de RAM será uma máquina de referência, mas seu modelo exato de processador, GPU e armazenamento ainda precisa ser registrado antes de definir requisitos mínimos.

## Licença

O código e os materiais originais deste repositório são disponibilizados sob a licença **GNU General Public License v3.0 (GPL-3.0)**, conforme o arquivo [LICENSE](LICENSE).

Pacotes, firmwares, drivers, temas e outros componentes de terceiros mantêm suas próprias licenças e avisos. A licença deste repositório não altera as licenças dos componentes externos.

## Estado atual

- [x] Nome e repositório definidos.
- [x] Licença inicial presente.
- [x] Visão e princípios do projeto documentados.
- [x] Ubuntu 26.04.1 LTS aprovado como base inicial.
- [x] Identidade vetorial do sistema criada por gerador Rust.
- [x] Estratégia inicial de drivers e matriz de compatibilidade documentadas.
- [x] Script de inventário de hardware criado.
- [x] Perfis opcionais de impressoras, scanners, Bluetooth, vídeo e compatibilidade Windows.
- [x] Ferramenta de diagnóstico de drivers e instalação NVIDIA com confirmação explícita.
- [x] Atalho no menu Xfce para abrir o diagnóstico de hardware/drivers.
- [x] Associação MIME de executáveis PE ao Aceris PE Runtime.
- [x] Primeira ferramenta Rust para inspecionar PE e abrir executáveis Windows originais via Wine.
- [x] Manifesto inicial de pacotes e configuração `live-build` para o protótipo Live.
- [x] Scripts de preparação, configuração e validação do ambiente de build.
- [x] Workflow manual do GitHub Actions para gerar e publicar o artefato ISO como workflow artifact.
- [ ] Gerar a primeira ISO Live pelo workflow manual.
- [ ] Validar boot UEFI e sessão desktop em uma VM, sem escrita no disco.
- [ ] Inventariar o hardware real do Aspire 3 e preencher a matriz de compatibilidade.
- [ ] Testar Wi-Fi, gráficos, áudio, Bluetooth, touchpad, webcam, brilho e suspensão em hardware físico.
- [ ] Desenvolver e validar um instalador em fase posterior.

**Aceris OS está em desenvolvimento.** A prioridade é construir uma base pequena, verificável e sustentável antes de adicionar personalizações e aplicativos próprios.
