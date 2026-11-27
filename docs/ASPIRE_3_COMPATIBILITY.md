# Matriz Acer Aspire 3

Esta matriz não assume que o nome Aspire 3 representa uma única configuração. Cada linha de testes futura deve corresponder a uma máquina física com IDs de hardware registrados.

## Variações observadas nas páginas oficiais de suporte Acer

| Modelo de referência | Variações indicadas pela Acer | Situação no Aceris OS |
|---|---|---|
| Aspire A314-35 | Áudio Realtek; WLAN Intel AX101/9560, MediaTek MTK7902, Realtek RTL8821CE e Atheros; Bluetooth Intel, MediaTek, Realtek e Atheros; touchpads ELAN e Synaptics | Não testado |
| Aspire A315-23G | Opções gráficas AMD Radeon RX 640 / RX 625; WLAN Atheros, Intel e Realtek; touchpads ELAN e Synaptics | Não testado |
| Aspire A315-34 | Opções WLAN Intel, Atheros e Realtek; Bluetooth Intel, Atheros e Realtek; áudio Realtek; gráficos Intel UMA | Não testado |
| Aspire A315-42G | Plataforma AMD; áudio Realtek; WLAN Atheros/Intel; touchpads ELAN e Synaptics | Não testado |
| Aspire A315-58G | Gráficos Intel UMA e NVIDIA GeForce MX350; WLAN Atheros, Intel e MediaTek; Ethernet Realtek; áudio Realtek; Intel RST listado no catálogo Acer | Não testado |

Essas páginas representam opções de drivers publicadas pela Acer para configurações Windows e demonstram a diversidade de componentes. Elas não provam compatibilidade Linux e não substituem a leitura dos IDs PCI/USB do notebook real.

## Matriz de teste a preencher

| Modelo físico / SKU | CPU | GPU | Wi-Fi | Áudio | Touchpad | Armazenamento | Resultado |
|---|---|---|---|---|---|---|---|
| Acer Aspire 3 do mantenedor | Pendente | Pendente | Pendente | Pendente | Pendente | Pendente | Não testado |
| A314-35 (variante identificada) | — | — | — | — | — | — | Não testado |
| A315-23G (variante identificada) | — | — | — | — | — | — | Não testado |
| A315-34 (variante identificada) | — | — | — | — | — | — | Não testado |
| A315-42G (variante identificada) | — | — | — | — | — | — | Não testado |
| A315-58G (variante identificada) | — | — | — | — | — | — | Não testado |
| Outras variantes A314/A315/A317 | — | — | — | — | — | — | Não testado |

Não copiar automaticamente dados de uma variante para outra. Uma combinação só recebe estado "funcionando" quando o hardware, o kernel, os pacotes/firmwares e os testes funcionais estiverem registrados.

## Como coletar os dados

1. Inicialize uma sessão Live Linux, sem instalar no disco.
2. Abra um terminal.
3. Execute:

    bash tools/collect-hardware-report.sh

4. Copie o relatório para uma issue privada/local ou remova dados que não queira compartilhar antes de publicar.
5. Use o relatório para preencher a linha da máquina real e identificar o conjunto de drivers correto.

O script não coleta de propósito serial, UUID de máquina ou endereço MAC. Ainda assim, revise o relatório antes de compartilhá-lo: nomes de modelo e IDs de hardware podem caracterizar a configuração.

## Critérios de aprovação por variante

- Boot UEFI e instalação em disco de teste.
- Vídeo com aceleração e resolução nativa.
- Wi-Fi, Bluetooth e Ethernet quando presentes.
- Alto-falantes, fone e microfone.
- Teclas Fn, brilho e touchpad.
- Webcam e leitor de cartão quando presentes.
- Suspensão/retomada, bateria e controle térmico.
- Atualização de kernel sem perda de dispositivos.
- Secure Boot documentado e funcional quando aplicável.

## Referências oficiais Acer

- [Aspire A314-35](https://www.acer.com/br-pt/support/product-support/Aspire_A314-35/downloads)
- [Aspire A315-23G](https://www.acer.com/br-pt/support/product-support/A315-23G)
- [Aspire A315-34](https://www.acer.com/br-pt/support/product-support/Aspire%20A315-34/)
- [Aspire A315-42G](https://www.acer.com/br-pt/support/product-support/Aspire_A315-42G/)
- [Aspire A315-58G](https://www.acer.com/br-pt/support/product-support/Aspire_A315-58G)

Os catálogos de drivers Acer citados são referências de variação de componentes em configurações Windows; não são instruções para instalar drivers Windows no Linux.
