# Aceris OS — primeira imagem Live

## Objetivo do primeiro protótipo

A primeira imagem é um **Live desktop de desenvolvimento**, destinado a iniciar o Aceris OS sem alterar o disco do computador. Esta etapa valida a base Ubuntu, a sessão gráfica e a cobertura inicial de firmware/drivers.

**Ela não é instalável.** Não há instalador, particionador nem procedimento de escrita no disco nesta versão.

## Base

- Ubuntu 26.04 LTS, suite `resolute`.
- Arquitetura `amd64`.
- Ambiente Xfce a partir do metapacote oficial `xubuntu-desktop-minimal`, com `xfce4-terminal` para o lançador de diagnóstico.
- Live boot com `casper`.
- Kernel genérico Ubuntu.
- Pacote agregado `linux-firmware` e firmware Intel SOF assinado.
- Mesa Vulkan, ferramenta de diagnóstico Vulkan e `ubuntu-drivers-common`.
- Ferramentas de inventário PCI/USB, armazenamento, Secure Boot e firmware.
- `network-manager`, `bluez`, microcode Intel/AMD e `power-profiles-daemon`.
- Binário Rust `aceris-exe`, compilado na etapa de build.

O Xubuntu 26.04 é um flavor oficial do Ubuntu, com Xfce 4.20. O flavor publica três anos de suporte; a base Ubuntu 26.04 LTS tem manutenção padrão de cinco anos. O Aceris OS é independente e deverá manter/validar os componentes específicos que distribuir além dos prazos do upstream. A primeira imagem usa o flavor apenas como origem dos pacotes desktop, sem se declarar Xubuntu.

## Por que manter o conjunto completo de firmware no protótipo

A família Acer Aspire 3 inclui configurações de Wi-Fi, Bluetooth, gráficos e áudio de fabricantes diferentes. Para a primeira imagem de teste, a cobertura é mais importante que reduzir cada megabyte: o metapacote `linux-firmware` puxa os pacotes oficiais de firmware segmentados por fabricante. Depois de obter relatórios de hardware e medir o tamanho da imagem, podemos decidir se a edição final deve continuar com o conjunto completo ou usar uma seleção mais enxuta.

O firmware permanece vindo dos repositórios Ubuntu, com origem e licenças próprias. Não baixamos blobs individualmente nem instalamos drivers Windows.

## Estrutura

- `build/live/VERSION`: versão da imagem.
- `build/live/config/package-lists/aceris-base.list.chroot`: manifesto dos pacotes.
- `build/live/config/includes.chroot/usr/lib/os-release`: identidade do sistema Live.
- `scripts/bootstrap-build-host.sh`: instala as ferramentas do host de build.
- `scripts/configure-live-build.sh`: configura o live-build no modo Ubuntu.
- `scripts/build-live-iso.sh`: prepara overlays e gera a ISO.
- `scripts/validate-live-config.sh`: valida manifesto, perfis opcionais, testes Rust e configuração live-build.
- `scripts/aceris-drivers.sh`: diagnóstico de drivers e instalação NVIDIA após confirmação.
- `aceris-drivers.desktop`: atalho de diagnóstico disponível no menu de aplicativos Xfce.
- `profiles/features/`: conjuntos opcionais de pacotes para hardware/periféricos e compatibilidade Windows.
- `aceris-features`: comando instalado em `/usr/bin` para adicionar um perfil opcional.
- `aceris-drivers`: comando instalado em `/usr/bin` para diagnosticar e instalar o driver NVIDIA recomendado com confirmação.
- `tools/aceris-pe/`: código Rust do Aceris PE Runtime.

O ícone, o relatório de hardware, o instalador de perfis e o binário `aceris-exe` são copiados/compilados a partir das fontes do repositório durante a construção. Os arquivos de perfil são colocados em `/usr/share/aceris-os/profiles/features`. Depois do boot, use `aceris-features printing` para adicionar impressão, `aceris-features windows-compat` para Wine e `aceris-drivers status` para diagnóstico de drivers.

## Preparar o host

Use um host Ubuntu 26.04 x86-64 com pelo menos 25 GiB livres. O host também precisa de `cargo`, `rustc` e `rustfmt` para compilar e testar o Aceris PE Runtime. A construção requer privilégios administrativos e pode consumir bastante CPU, RAM, espaço temporário e tráfego de rede.

```bash
bash scripts/bootstrap-build-host.sh
bash scripts/validate-live-config.sh --check-packages --check-live-build
```

## Gerar a imagem

```bash
bash scripts/build-live-iso.sh
```

O artefato local é colocado em `dist/Aceris-OS-0.1.0-dev.1-live-amd64.iso`, acompanhado de SHA-256 e informações básicas do build.

Também existe o workflow manual **Actions → Build Aceris OS Live ISO → Run workflow** no GitHub. Ele constrói a mesma imagem na infraestrutura do GitHub Actions e publica ISO, checksum e build-info por sete dias. Esse workflow é manual para não gerar uma imagem completa em cada commit. A execução precisa terminar com sucesso antes que o artefato seja disponibilizado na aba de artifacts.

O build usa os repositórios assinados atuais de Ubuntu `resolute`. Como os índices e versões de pacotes avançam, executar o mesmo comando em outra data não garante uma ISO bit a bit idêntica. O arquivo de informações registra o contexto do build; pinning por snapshot e assinatura de release serão adicionados antes de uma distribuição pública.

## Testes obrigatórios

1. Verificar SHA-256 antes de usar a imagem.
2. Inicializar primeiro em uma VM UEFI, com Secure Boot conforme a matriz de teste.
3. Confirmar que o desktop abre e que o modo Live não solicita particionamento nem escreve no disco.
4. Executar **Aceris OS Hardware Report** e guardar o relatório localmente.
5. Em hardware físico, validar vídeo/aceleração, Wi-Fi, Bluetooth, áudio, microfone, touchpad, webcam, brilho, suspensão e retomada.
6. Só considerar uma variante Aspire 3 validada quando seu modelo/IDs e resultados forem registrados em `ASPIRE_3_COMPATIBILITY.md`.

O relatório de hardware não instala drivers. Revise o conteúdo antes de compartilhar, pois IDs e nomes de dispositivos podem identificar a configuração específica do computador.

## Referências

- [Ubuntu — processo oficial de construção de imagens](https://ubuntu.com/project/docs/how-ubuntu-is-made/processes/image-builds/)
- [Ubuntu — cookbook para criar imagens installer](https://ubuntu.com/hardware/docs/image-cookbook/howto/images/create_installer_image/)
- [Ubuntu 26.04 — live-build](https://packages.ubuntu.com/resolute/live-build)
- [Xubuntu 26.04 — lançamento e ciclo de suporte](https://xubuntu.org/news/releases/26.04/2026-04-23-xubuntu-26-04-released/)
- [Xubuntu 26.04 — pacote desktop mínimo](https://packages.ubuntu.com/resolute/xubuntu-desktop-minimal)
- [Ubuntu 26.04 — metapacote linux-firmware](https://packages.ubuntu.com/resolute/linux-firmware)
