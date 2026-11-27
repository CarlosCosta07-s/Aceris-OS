# Hardware Support — Aceris OS

## Política de migração Windows → Aceris OS

O Aceris OS não instala drivers Windows `.sys` ou `.inf`. Drivers Windows são feitos para o modelo de drivers e as interfaces de kernel do Windows e não podem ser carregados como módulos Linux. A migração utiliza módulos do kernel Linux, firmware Linux e componentes de espaço de usuário.

Não existe um pacote universal que habilite qualquer dispositivo já fabricado. O kernel genérico e o firmware do Ubuntu cobrem uma ampla gama de hardware, mas a compatibilidade final depende do ID PCI/USB, revisão de hardware, versão do kernel e teste físico.

## Camadas do suporte

1. **Kernel e módulos:** drivers upstream distribuídos com o kernel Ubuntu (PCI, USB, ACPI, HID, I2C, SATA/AHCI, NVMe, DRM, ALSA, rede).
2. **Firmware:** metapacote Ubuntu `linux-firmware`, que no Ubuntu 26.04 agrega pacotes segmentados por fabricante.
3. **Microcode CPU:** `intel-microcode` e `amd64-microcode`; a CPU usa apenas o microcode correspondente.
4. **Gráficos:** Mesa/Vulkan por padrão; driver NVIDIA recomendado pelo `ubuntu-drivers` somente se a GPU for detectada e suportada.
5. **Rede e Bluetooth:** NetworkManager, wpa_supplicant e BlueZ, além dos módulos/firmwares correspondentes.
6. **Energia:** ACPI, power-profiles-daemon e, quando a plataforma Intel justificar, thermald.
7. **Impressoras e scanners:** CUPS, IPP-over-USB e SANE em perfis opcionais.
8. **Atualização de firmware:** fwupd/LVFS apenas para dispositivos e fornecedores suportados.

## Pacotes do sistema-base

O manifesto base deve manter os componentes de ampla utilidade:

- `linux-generic`
- `linux-firmware`
- `firmware-sof-signed`
- `intel-microcode`
- `amd64-microcode`
- `network-manager`
- `bluez`
- `power-profiles-daemon`
- `ubuntu-drivers-common`
- `mesa-vulkan-drivers`
- `fwupd`

O firmware de 26.04 é segmentado em pacotes como `linux-firmware-intel-wireless`, `linux-firmware-intel-graphics`, `linux-firmware-amd-graphics`, `linux-firmware-realtek`, `linux-firmware-mediatek`, `linux-firmware-qualcomm-wireless` e `linux-firmware-broadcom-wireless`. O metapacote `linux-firmware` agrega a cobertura geral para o protótipo; não é necessário enumerar cada subpacote no manifesto.

## Perfis de hardware opcionais

Instale somente quando necessário:

| Perfil | Conteúdo |
|---|---|
| `bluetooth` | Blueman UI adicional; BlueZ permanece no sistema base |
| `printing` | CUPS, IPP-over-USB e drivers de impressora comuns |
| `scanning` | SANE, sane-airscan e Simple Scan |
| `media-acceleration` | Intel VA-API (Gen8+), driver Gallium Mesa para GPUs AMD/Intel compatíveis, Vulkan Mesa e `vainfo` para diagnóstico |
| `intel-thermal` | thermald para sistemas Intel compatíveis |
| `windows-compat` | Wine, wine-binfmt, Winetricks e fontes |
| `windows-compat-32bit` | Wine 32-bit e arquitetura i386 |

Os perfis são instalados com:

```bash
sudo bash scripts/install-feature-profile.sh printing
```

## Diagnóstico e NVIDIA

O comando `aceris-drivers status` apresenta drivers vinculados, funções PCI sem driver, estado da rede, avisos de firmware e a recomendação NVIDIA do Ubuntu. Ele é somente diagnóstico.

Para instalar o driver NVIDIA recomendado, execute `sudo aceris-drivers install-nvidia`. O comando confirma a presença de GPU NVIDIA e pede aprovação explícita antes de chamar `ubuntu-drivers install`. Não altera Secure Boot automaticamente; siga as instruções MOK do Ubuntu se forem apresentadas.

## NVIDIA

Não instalar um driver NVIDIA sem verificar a GPU e a recomendação do Ubuntu. O procedimento suportado usa:

```bash
ubuntu-drivers devices
sudo ubuntu-drivers install
```

Reinicialize e valide Secure Boot/MOK quando o Ubuntu solicitar. O Aceris OS não baixa instaladores `.run`, não desabilita Secure Boot e não força DKMS não auditado.

## Diagnóstico

Execute:

```bash
bash tools/collect-hardware-report.sh
```

O relatório deve ser a base para decidir o suporte de um computador específico. Ele inclui IDs PCI/USB, modalias, drivers vinculados, CPU, memória, armazenamento e estado Secure Boot, sem coletar intencionalmente serial, UUID ou MAC.

## Critérios de compatibilidade

Cada combinação de dispositivo deve ser marcada como não testada, detectada, funcionando, funcionando com limitações ou não suportada. A palavra "compatível" só será usada depois de testar:

- boot frio e reinicialização;
- Wi-Fi e Bluetooth;
- vídeo, aceleração e saída externa;
- áudio, microfone e fones;
- touchpad, teclado e teclas Fn;
- webcam e leitor de cartão;
- suspensão, retomada, bateria e temperatura;
- armazenamento, atualização e Secure Boot.

## Referências

- [Ubuntu — política SRU do linux-firmware](https://ubuntu.com/project/docs/SRU/reference/package-specific/)
- [Ubuntu 26.04 — metapacote linux-firmware](https://packages.ubuntu.com/resolute/linux-firmware)
- [Ubuntu — instalar drivers NVIDIA](https://ubuntu.com/desktop/docs/en/latest/how-to/graphics/install-nvidia-drivers/)
- [Ubuntu — fwupd](https://fwupd.org/)
- [Linux kernel — driver binding](https://docs.kernel.org/driver-api/driver-model/binding.html)
