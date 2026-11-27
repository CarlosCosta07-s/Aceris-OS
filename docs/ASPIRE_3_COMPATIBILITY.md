# Matriz Acer Aspire 3

Esta matriz não assume que o nome Aspire 3 representa uma única configuração. Cada linha de testes futura deve corresponder a uma máquina física com IDs de hardware registrados.

## Variações já observadas nas páginas de suporte Acer

| Modelo de referência | Variações indicadas pela Acer | Situação no Aceris OS |
|---|---|---|
| Aspire A315-34 | Opções WLAN Intel, Atheros e Realtek; Bluetooth Intel, Atheros e Realtek; áudio Realtek; gráficos Intel UMA | Não testado |
| Aspire A315-23G | Opções gráficas AMD Radeon RX 640 / RX 625; WLAN Atheros, Intel e Realtek; touchpads ELAN e Synaptics | Não testado |

Essas páginas representam opções de drivers publicadas pela Acer para configurações Windows e demonstram a diversidade de componentes. Elas não provam compatibilidade Linux e não substituem a leitura dos IDs PCI/USB do notebook real.

## Matriz de teste a preencher

| Modelo físico / SKU | CPU | GPU | Wi-Fi | Áudio | Touchpad | Armazenamento | Resultado |
|---|---|---|---|---|---|---|---|
| Acer Aspire 3 do mantenedor | Pendente | Pendente | Pendente | Pendente | Pendente | Pendente | Não testado |
| A315-34 (variante identificada) | — | — | — | — | — | — | Não testado |
| A315-23G (variante identificada) | — | — | — | — | — | — | Não testado |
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
