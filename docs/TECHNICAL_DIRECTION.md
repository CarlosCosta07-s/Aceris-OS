# Direção técnica — Aceris OS

**Estado:** Ubuntu 26.04.1 LTS aprovado como base. O ícone vetorial e a estratégia inicial de compatibilidade já estão no repositório; a imagem de sistema ainda depende de prototipagem.

## 1. Base aprovada

- **Distribuição-base:** Ubuntu 26.04.1 LTS (Resolute Raccoon).
- **Arquitetura inicial:** amd64 / x86-64.
- **Canal de atualização:** repositórios oficiais Ubuntu, com política de atualização documentada pelo Aceris OS.
- **Kernel:** kernel fornecido pela base Ubuntu; sem kernel próprio na primeira edição.
- **Pacotes:** formato e ferramentas nativas Ubuntu (APT e pacotes DEB).
- **Idioma principal:** português brasileiro.

A escolha da versão LTS prioriza previsibilidade e janela longa de manutenção. A lista oficial de versões do Ubuntu informa manutenção de segurança padrão do Ubuntu 26.04 LTS até abril de 2031.

## 2. Ambiente gráfico

**Escolha para o primeiro protótipo Live: Xfce via `xubuntu-desktop-minimal`.**

Motivos para avaliar Xfce:
- É um ambiente de desktop relativamente enxuto.
- Permite manter a base de pacotes próxima do ecossistema Ubuntu.
- Pode reservar mais recursos para IDEs, compiladores, ferramentas Android e jogos do que um desktop mais pesado, dependendo da configuração final.

Essa escolha vale para o primeiro protótipo, não fecha a experiência definitiva do Aceris OS. A imagem usará o metapacote oficial `xubuntu-desktop-minimal` para herdar a composição mínima mantida pelo flavor, e testará sessão, compositor, escala, áudio, atalhos, gerenciamento de energia, Wayland/X11 e uso real de memória no hardware de referência.

**Atenção ao ciclo de suporte:** o flavor oficial Xubuntu 26.04 LTS anuncia três anos de suporte, até abril de 2029. O Ubuntu 26.04 LTS possui cinco anos de manutenção padrão, até abril de 2031. Como Aceris OS é independente, deverá acompanhar avisos de segurança e manter/atualizar seus componentes Xfce quando a cobertura do flavor terminar; não presumir que o metapacote `xubuntu-desktop-minimal` recebe automaticamente cinco anos de suporte.

## 3. Requisitos e máquina de referência

O Ubuntu Desktop 26.04 recomenda no mínimo 6 GB de RAM e 25 GB de armazenamento livre para uma experiência confortável. Como o Acer Aspire 3 de referência tem 8 GB de RAM, o projeto deve manter a instalação básica enxuta e deixar IDEs, SDKs, jogos e ferramentas pesadas como componentes opcionais.

Ainda precisamos registrar:
- modelo exato do Acer Aspire 3;
- processador e arquitetura;
- GPU integrada ou dedicada;
- controlador Wi-Fi/Bluetooth;
- áudio e touchpad;
- tipo, capacidade e estado do armazenamento;
- configuração UEFI e Secure Boot.

Não definir requisitos mínimos finais apenas com base nos 8 GB de RAM.

## 4. Estratégia de drivers para a família Aspire 3

O nome comercial Aspire 3 cobre diferentes gerações e configurações. A Acer publica, por exemplo, WLAN Intel/MediaTek/Realtek e touchpads ELAN/Synaptics para A314-35; GPU AMD RX 640/RX 625 para A315-23G; Intel UMA e NVIDIA MX350 para A315-58G; e plataforma AMD para A315-42G. Esses catálogos demonstram variações de componentes; não provam compatibilidade Linux e não devem ser usados como uma lista de drivers Windows a instalar.

A política está detalhada em [DRIVER_SUPPORT.md](DRIVER_SUPPORT.md) e [ASPIRE_3_COMPATIBILITY.md](ASPIRE_3_COMPATIBILITY.md).

### Regras de implementação

1. Detectar componentes por DMI, PCI/USB IDs, modalias e driver efetivamente vinculado.
2. Usar módulos upstream do kernel Ubuntu para Intel, AMD, Realtek, Atheros/Qualcomm, MediaTek, Broadcom e periféricos quando suportados.
3. Usar os pacotes linux-firmware e as divisões de firmware do Ubuntu Resolute após validar dependências e tamanho.
4. Para NVIDIA, oferecer fluxo opcional com ubuntu-drivers e pacotes oficiais Ubuntu assinados; não usar instaladores .run nem fontes DKMS não auditadas.
5. Não alterar BIOS, RAID/RST/VMD, Secure Boot ou módulos do kernel automaticamente.
6. Disponibilizar `aceris-drivers status` para inventário e `sudo aceris-drivers install-nvidia` para instalação NVIDIA com confirmação explícita.
6. Se o dispositivo não for reconhecido, preservar o boot e registrar IDs/logs para investigação; nunca instalar driver aleatório.

O script [../tools/collect-hardware-report.sh](../tools/collect-hardware-report.sh) captura um relatório local com DMI não sensível, IDs PCI/USB, modalias, drivers vinculados, CPU, memória e armazenamento. Não é um instalador de drivers. Revise os relatórios antes de compartilhá-los.

### Firmware e Secure Boot

Ubuntu 26.04 divide o firmware Linux em pacotes por famílias de dispositivos, incluindo Intel wireless/graphics, AMD graphics, Realtek, Qualcomm wireless, MediaTek e Broadcom wireless. O manifesto da ISO deverá decidir entre o metapacote e os subconjuntos depois de medir cobertura e tamanho.

O mecanismo ubuntu-drivers é o caminho suportado pelo Ubuntu para selecionar drivers NVIDIA e, por padrão, usa módulos pré-compilados/assinados apropriados ao Secure Boot. A instalação de driver proprietário deve ser transparente e opcional. O primeiro manifesto inclui `linux-firmware` completo para maximizar a probabilidade de Wi-Fi, Bluetooth, gráficos e áudio funcionarem em variantes ainda não identificadas.

A criptografia TPM/FDE da versão 26.04 possui limitações de kernel/módulos descritas nas notas oficiais, inclusive cenários envolvendo VMD. Não ativar esse modo por padrão até testar o armazenamento e a recuperação nas variantes-alvo.

## 5. Componentes do primeiro protótipo Live

**Manifesto implementado; ISO ainda não construída.**

- `xubuntu-desktop-minimal` e `xfce4-terminal` para a sessão Xfce e a ferramenta terminal do lançador de diagnóstico.
- `casper` para inicialização da sessão Live.
- `linux-generic` para o kernel genérico Ubuntu.
- `linux-firmware` e `firmware-sof-signed` para uma cobertura ampla inicial de Wi-Fi, Bluetooth, gráficos e áudio.
- `intel-microcode` e `amd64-microcode` para microcode de processador aplicável.
- `network-manager`, `bluez` e `power-profiles-daemon` para conectividade, Bluetooth e perfis de energia.
- `ubuntu-drivers-common` para descoberta/instalação assistida de drivers suportados.
- `mesa-vulkan-drivers` e `vulkan-tools` para aceleração e diagnóstico Vulkan.
- `pciutils`, `usbutils`, `lshw`, `dmidecode`, `rfkill`, `mokutil`, `fwupd`, `nvme-cli` e `smartmontools` para diagnóstico.
- `aceris-drivers` para diagnóstico de vinculação de driver e instalação NVIDIA assistida.
- O binário Rust `aceris-exe`, compilado durante a construção da ISO, para inspeção segura de PE e integração com o perfil Wine opcional.
- Ferramentas de acessibilidade, idioma e configuração regional.
- `xfce4-terminal` para abrir o relatório de hardware a partir do menu de aplicativos.
- Navegador e utilitários essenciais selecionados após avaliação de tamanho, segurança e manutenção.

Ferramentas de desenvolvimento, Android SDK, Steam, Proton, Lutris e Blender não devem ser instalados todos por padrão. Devem ser oferecidos como perfis ou instalações opcionais para evitar consumir espaço e memória desnecessariamente.

## 6. Compatibilidade Windows e formato PE

O Aceris OS inclui o projeto Rust [Aceris PE Runtime](../tools/aceris-pe/). O comando `aceris-exe inspect` analisa formato PE32/PE32+, máquina, subsistema e marca DLL sem executar o binário. `aceris-exe run` verifica se é um aplicativo de usuário compatível e chama Wine com o caminho original do PE.

Wine é uma camada de compatibilidade que implementa APIs Windows sobre POSIX; não converte o arquivo, mas também não equivale à execução nativa Linux. O perfil opcional `windows-compat` instala Wine e `wine-binfmt`; `windows-compat-32bit` habilita i386 e o loader de 32 bits. O runtime Aceris não tenta carregar drivers Windows `.sys` no kernel Linux e rejeita imagens PE de subsistema Native/EFI.

A implementação de uma ABI Win32 própria é um objetivo de longo prazo separado. Consulte [WINDOWS_EXECUTION.md](WINDOWS_EXECUTION.md) para os limites e as fases.

## 7. Identidade e integração do ícone

O ícone do sistema usa um monograma A com um controle integrado ao recorte central e uma faixa verde inspirada na folha do emblema do emulador Aceris. O vermelho, o violeta e o fundo roxo mantêm a identidade compartilhada.

A fonte canônica é [tools/branding/src/main.rs](../tools/branding/src/main.rs), que gera [assets/branding/aceris-os.svg](../assets/branding/aceris-os.svg). A arte é SVG autossuficiente e não baixa fontes, imagens ou recursos externos.

A integração desktop futura deverá instalar o ícone no tema hicolor em scalable/apps com o nome aceris-os. Os arquivos .desktop deverão referenciar Icon=aceris-os. Testes automatizados verificam a geração e a consistência do asset.

## 8. Construção da ISO

**Ferramenta escolhida para o primeiro protótipo: `live-build` no modo Ubuntu.** O manifesto está em `build/live/config/package-lists/aceris-base.list.chroot`; o fluxo é documentado em [LIVE_IMAGE.md](LIVE_IMAGE.md).

Critérios obrigatórios:
1. Build automatizável em ambiente limpo.
2. Entradas e versões de pacotes documentadas.
3. Saída reproduzível ou, no mínimo, auditável.
4. Integridade verificável por checksum.
5. Testes de boot UEFI e sessão Live em máquina virtual antes de testes físicos; o protótipo atual não contém instalador.
6. Processo seguro de atualização e recuperação.

A Canonical documenta a construção de imagens Ubuntu por meio de `ubuntu-cdimage`, `livecd-rootfs` e `live-build`. Aceris OS usa localmente o modo Ubuntu de `live-build` para a prova de conceito; isso não significa que o projeto tenha acesso ou esteja integrado ao pipeline oficial Ubuntu. O primeiro build é auditável, mas ainda não bit a bit reproduzível: o manifesto usa os repositórios atuais `resolute`, sem snapshot de versões fixado.

## 9. Critérios para aprovar a primeira imagem

- Inicialização Live em UEFI.
- Inicialização Live sem alterar o disco; a primeira imagem ainda não contém instalador.
- Wi-Fi, áudio, vídeo, teclado, touchpad e suspensão funcionais no Acer Aspire 3 testado.
- Atualização completa sem quebrar o sistema.
- Medição de RAM em repouso, tempo de inicialização e espaço ocupado.
- Verificação de integridade dos artefatos.
- Build documentado e repetível.
- Matriz de compatibilidade preenchida para cada variante testada.

## 10. Referências oficiais

- [Ubuntu — lista de versões e ciclo de suporte](https://ubuntu.com/project/docs/release-team/list-of-releases/)
- [Ubuntu 26.04 LTS — notas oficiais](https://documentation.ubuntu.com/release-notes/26.04/)
- [Ubuntu — ciclo de lançamento e manutenção](https://ubuntu.com/about/release-cycle)
- [Ubuntu — instalação oficial de drivers NVIDIA](https://ubuntu.com/desktop/docs/en/latest/how-to/graphics/install-nvidia-drivers/)
- [Ubuntu 26.04 — pacotes linux-firmware](https://packages.ubuntu.com/resolute/linux-firmware)
- [Linux kernel — Driver Binding](https://docs.kernel.org/driver-api/driver-model/binding.html)
- [Linux kernel — PCI IDs e drivers](https://docs.kernel.org/PCI/pci.html)
- [Xubuntu 26.04 — anúncio e ciclo de suporte](https://xubuntu.org/news/xubuntu-26-04-released/)
- [Xfce — site oficial](https://www.xfce.org/)
- [Ubuntu — processo de construção de imagens](https://ubuntu.com/project/docs/how-ubuntu-is-made/processes/image-builds/)

Aceris OS é independente e não é um produto oficial da Canonical ou do projeto Ubuntu. Marcas, pacotes, firmwares, drivers e componentes externos mantêm seus próprios termos e licenças.
