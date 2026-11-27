# Estratégia de drivers e compatibilidade de hardware

**Objetivo:** oferecer a maior cobertura prática possível para a família Acer Aspire 3 sem assumir que todos os aparelhos possuem os mesmos componentes.

## 1. Princípio fundamental

O nome comercial **Aspire 3** não identifica uma configuração de hardware única. Há várias gerações e submodelos, com combinações diferentes de processadores Intel/AMD, gráficos integrados/dedicados, adaptadores Wi-Fi/Bluetooth, codecs de áudio, touchpads e controladores de armazenamento.

A estratégia do Aceris OS será **orientada por dispositivo e IDs de hardware**, não por uma lista rígida de nomes de notebooks.

O kernel Linux associa drivers aos dispositivos por identificadores e mecanismos de correspondência do barramento. O inventário deve, portanto, capturar PCI IDs, USB IDs, modalias e o driver que o kernel realmente vinculou a cada dispositivo.

## 2. Camadas de suporte

1. **Kernel Ubuntu:** usar o kernel genérico mantido pelo Ubuntu e seus módulos upstream. Não compilar um kernel próprio nem forçar módulos no primeiro protótipo.
2. **Firmware:** usar os pacotes oficiais Ubuntu linux-firmware e os pacotes separados disponíveis no Ubuntu 26.04, escolhendo o conjunto apropriado para a imagem final.
3. **Espaço de usuário gráfico:** usar Mesa e os drivers gráficos disponibilizados pela base Ubuntu para Intel e AMD.
4. **Drivers proprietários opcionais:** quando existir GPU NVIDIA compatível, usar somente o mecanismo de drivers empacotados e suportados pelo Ubuntu, com seleção explícita ou fluxo assistido.
5. **Detecção:** identificar componentes por PCI/USB ID e modalias, consultar driver vinculado e firmware necessário, e só então apresentar uma recomendação.
6. **Fallback seguro:** se o hardware não for reconhecido, preservar o boot, registrar IDs e logs e não instalar um driver aleatório.

## 3. Matriz inicial por componente

| Subsistema | Famílias que precisamos cobrir | Direção inicial |
|---|---|---|
| CPU | Intel Core/Celeron/Pentium; AMD Ryzen/Athlon | Kernel Ubuntu; microcode Intel ou AMD aplicável |
| GPU Intel | UHD, Iris e gerações Intel Xe compatíveis | módulo do kernel selecionado automaticamente (i915 ou xe); Mesa; firmware Intel quando exigido |
| GPU AMD | Radeon integrada/APU e dGPU opcional | amdgpu (ou driver legado suportado pelo kernel); Mesa; firmware AMD |
| GPU NVIDIA opcional | modelos dedicados de algumas configurações | ubuntu-drivers e pacotes Ubuntu assinados; nunca baixar instalador .run automaticamente |
| Wi-Fi Intel | placas PCIe Intel | iwlwifi + firmware Intel correspondente |
| Wi-Fi Realtek | diversas placas PCIe/USB | driver in-tree compatível (rtw88, rtw89, rtl8xxxu ou outro identificado) + firmware Realtek; evitar DKMS genérico |
| Wi-Fi Qualcomm/Atheros | placas Atheros/Qualcomm | driver in-tree correspondente (ath9k, ath10k, ath11k ou família aplicável) + firmware |
| Wi-Fi MediaTek | placas MediaTek | família mt76 e firmware correspondente |
| Wi-Fi Broadcom | placas Broadcom presentes em algumas configurações | escolher entre driver in-tree/firmware ou pacote específico apenas após conferir ID e compatibilidade |
| Bluetooth | controladores integrados USB/PCIe | módulos do kernel, normalmente btusb para dispositivos USB, com firmware correspondente |
| Ethernet | controladores Realtek/Intel e variantes | driver in-tree selecionado por ID, por exemplo r8169 quando aplicável |
| Áudio | Intel HDA/SOF, AMD ACP, codecs Realtek e outros | ALSA + módulos do kernel e firmware SOF quando exigido |
| Touchpad | I2C-HID, ELAN, Synaptics, PS/2 | HID/I2C/ACPI e libinput; não instalar driver Windows |
| Webcam | câmeras USB/UVC e variantes | uvcvideo quando o dispositivo for UVC; registrar exceções |
| Armazenamento | SATA/AHCI, NVMe e controladores Intel VMD/RST | módulos upstream; detectar modo RAID/VMD antes da instalação |
| Energia e teclas | ACPI, Intel/AMD power management, teclas Acer | kernel, ACPI e acer-wmi quando aplicável; validar suspensão, bateria e teclas |

A tabela é um **mapa de investigação**, não uma declaração de que cada driver é necessário em cada Aspire 3. O módulo efetivamente usado deve ser confirmado no hardware real.

## 4. Firmware e pacotes Ubuntu 26.04

A série Ubuntu 26.04 (Resolute) divide o firmware em pacotes por famílias de hardware. O primeiro protótipo usa o metapacote oficial `linux-firmware`, que depende dos pacotes segmentados para disponibilizar ampla cobertura. A edição final poderá medir e otimizar essa seleção depois de validar as variantes Aspire. Entre os nomes publicados estão:

- linux-firmware-intel-wireless
- linux-firmware-intel-graphics
- linux-firmware-amd-graphics
- linux-firmware-realtek
- linux-firmware-qualcomm-wireless
- linux-firmware-mediatek
- linux-firmware-broadcom-wireless

Antes de fechar o manifesto da ISO, verificar as dependências do metapacote linux-firmware, o tamanho instalado e a cobertura real no repositório Resolute. A imagem Live inicial pode priorizar ampla compatibilidade; a imagem instalada pode manter apenas os firmwares apropriados se a experiência de instalação e rede permanecer confiável.

Não distribuir blobs de firmware obtidos aleatoriamente da internet. Usar pacotes com origem, licença e integridade rastreáveis.

## 5. NVIDIA, módulos externos e Secure Boot

Se uma variante do Aspire 3 possuir GPU NVIDIA:

- Detectar a GPU antes de oferecer instalação de driver.
- Usar ubuntu-drivers ou a interface oficial Ubuntu de Drivers Adicionais.
- Preferir pacotes pré-compilados e assinados fornecidos pelo Ubuntu.
- Explicar a etapa MOK/Secure Boot quando for necessária.
- Não executar instaladores proprietários .run nem adicionar repositórios desconhecidos automaticamente.
- Não habilitar DKMS de terceiros sem revisão de manutenção, origem, compatibilidade com o kernel e assinatura.

A instalação de drivers proprietários deve ser opcional e transparente. A imagem básica precisa continuar inicializando com o driver aberto disponível.

## 6. Detecção e relatório

O inventário será baseado em:

- DMI: fabricante, nome do produto, versão e placa-base — sem coletar serial ou UUID.
- PCI: vendor/device/subsystem IDs, modalias e driver vinculado.
- USB: vendor/product IDs, modalias e topologia.
- Kernel: versão, módulos carregados e logs relevantes.
- Sistema: CPU, memória, GPU, rede, áudio, touchpad e controladores de armazenamento.

Ferramentas de referência: lspci -nnk, lsusb, lsblk, lscpu, sysfs em /sys/bus/pci/devices e /sys/bus/usb/devices, e udevadm.

O script tools/collect-hardware-report.sh gera um relatório local de diagnóstico sem coletar números de série, UUIDs ou endereços MAC.

## 7. Matriz de validação por aparelho

Cada máquina física ou virtual de teste terá uma linha própria. Não marcar uma família inteira como compatível depois de testar apenas um modelo.

| Campo | Valor a registrar |
|---|---|
| Modelo comercial | Ex.: Aspire A315-xx |
| DMI product / board | Nome e revisão, sem serial |
| CPU | Modelo e vendor |
| GPU(s) | PCI ID, driver e versão |
| Wi-Fi / Bluetooth | PCI/USB ID, módulo e firmware |
| Áudio | Codec/controlador, saída, microfone |
| Touchpad / webcam | ID e teste funcional |
| Armazenamento | Controlador, modo e dispositivo |
| Firmware/BIOS | Versão |
| Kernel | Versão Ubuntu |
| Secure Boot | Ligado/desligado e resultado |
| Resultado | Boot, rede, gráfico, áudio, suspensão, bateria |
| Evidência | Relatório e logs sanitizados |

Estados permitidos: **não testado**, **detectado**, **funcionando**, **funcionando com limitação**, **não suportado**. Sempre registrar a variante e os IDs que justificam o estado.

## 8. Segurança e recuperação

- Nunca alterar BIOS/UEFI, Secure Boot, RAID/RST ou VMD automaticamente.
- Não desabilitar Secure Boot como primeira tentativa de resolver um driver.
- Não descarregar ou substituir módulos de armazenamento/rede em uso.
- Não instalar vários drivers concorrentes para o mesmo dispositivo.
- Manter o kernel Ubuntu anterior disponível durante atualizações de kernel.
- Testar suspensão, retomada, Wi-Fi após retomada, áudio e brilho antes de publicar uma ISO.
- Se um driver opcional falhar, oferecer modo de recuperação e instruções claras.

## 9. Limite de suporte

A meta é cobrir o maior conjunto possível de configurações Acer Aspire 3 usando drivers upstream e pacotes Ubuntu. **Não será anunciada compatibilidade universal com todos os Aspire 3** até que variantes representativas tenham sido identificadas e testadas. O suporte publicado será por componente/ID e por configuração validada.

## Referências

- [Linux kernel — Driver Binding](https://docs.kernel.org/driver-api/driver-model/binding.html)
- [Linux kernel — PCI IDs e drivers](https://docs.kernel.org/PCI/pci.html)
- [Linux kernel — atributo modalias no sysfs](https://docs.kernel.org/admin-guide/abi-testing.html)
- [Ubuntu 26.04 — pacotes linux-firmware](https://packages.ubuntu.com/resolute/linux-firmware)
- [Ubuntu — instalação oficial de drivers NVIDIA](https://ubuntu.com/desktop/docs/en/latest/how-to/graphics/install-nvidia-drivers/)
- [Acer Brasil — Aspire A315-34: opções de WLAN, Bluetooth e outros componentes](https://www.acer.com/br-pt/support/product-support/Aspire%20A315-34/)
- [Acer Brasil — Aspire A315-23G: opções de GPU, WLAN e touchpad](https://www.acer.com/br-pt/support/product-support/A315-23G)
- [Acer Brasil — Aspire A314-35: opções de WLAN Intel/MediaTek/Realtek, Bluetooth e touchpad](https://www.acer.com/br-pt/support/product-support/Aspire_A314-35/downloads)
- [Acer Brasil — Aspire A315-42G: plataforma AMD e opções de WLAN](https://www.acer.com/br-pt/support/product-support/Aspire_A315-42G/)
- [Acer Brasil — Aspire A315-58G: Intel UMA, NVIDIA MX350 e opções de WLAN](https://www.acer.com/br-pt/support/product-support/Aspire_A315-58G)

As páginas de drivers Acer citadas são referências de variação de componentes nas versões Windows; não são instruções para instalar drivers Windows no Linux.
