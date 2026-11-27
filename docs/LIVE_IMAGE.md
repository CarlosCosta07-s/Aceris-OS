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
- Português do Brasil como idioma padrão (`pt_BR.UTF-8`), inglês disponível, teclado ABNT2 (`br`/`abnt2`) e fuso `America/Sao_Paulo`.
- Tela de boas-vindas `aceris-welcome` (zenity), aberta no login até ser dispensada.

O Xubuntu 26.04 é um flavor oficial do Ubuntu, com Xfce 4.20. O flavor publica três anos de suporte; a base Ubuntu 26.04 LTS tem manutenção padrão de cinco anos. O Aceris OS é independente e deverá manter/validar os componentes específicos que distribuir além dos prazos do upstream. A primeira imagem usa o flavor apenas como origem dos pacotes desktop, sem se declarar Xubuntu.

## Por que manter o conjunto completo de firmware no protótipo

A família Acer Aspire 3 inclui configurações de Wi-Fi, Bluetooth, gráficos e áudio de fabricantes diferentes. Para a primeira imagem de teste, a cobertura é mais importante que reduzir cada megabyte: o metapacote `linux-firmware` puxa os pacotes oficiais de firmware segmentados por fabricante. Depois de obter relatórios de hardware e medir o tamanho da imagem, podemos decidir se a edição final deve continuar com o conjunto completo ou usar uma seleção mais enxuta.

O firmware permanece vindo dos repositórios Ubuntu, com origem e licenças próprias. Não baixamos blobs individualmente nem instalamos drivers Windows.

## Estrutura

- `build/live/VERSION`: versão da imagem.
- `build/live/config/package-lists/aceris-base.list.chroot`: manifesto dos pacotes.
- `scripts/bootstrap-build-host.sh`: instala as ferramentas do host de build.
- `scripts/configure-live-build.sh`: configura o live-build no modo Ubuntu.
- `scripts/build-live-iso.sh`: prepara overlays e gera a ISO.
- `scripts/validate-live-config.sh`: valida manifesto, perfis opcionais, testes Rust e configuração live-build.
- `scripts/aceris-drivers.sh`: diagnóstico de drivers e instalação NVIDIA após confirmação.
- `aceris-drivers.desktop`: atalho de diagnóstico disponível no menu de aplicativos Xfce.
- `build/live/config/hooks/normal/0900-aceris-locale.hook.chroot`: gera os locales pt_BR/en_US e define idioma e fuso dentro do chroot.
- `build/live/BASE` e `build/live/bases/*.env`: base Ubuntu selecionada (26.04 ativa, 28.04 planejada). Use `ACERIS_BASE=ubuntu-28.04` para escolher outra.
- `build/live/templates/os-release.in`: identidade do sistema, gerada com o codinome da base durante o build.
- `build/live/config/hooks/normal/0910-aceris-security.hook.chroot`: ativa o firewall e as atualizações automáticas de segurança.
- `scripts/aceris-migrate.sh`: migração somente leitura dos arquivos do Windows, instalada como `/usr/bin/aceris-migrate` (testes em `tests/`).
- `build/live/config/includes.chroot/etc/default/{locale,keyboard}`: idioma e teclado padrão.
- `scripts/aceris-welcome.sh`: tela de boas-vindas instalada como `/usr/bin/aceris-welcome`, com atalho no menu e autostart em `/etc/xdg/autostart`.
- `profiles/features/`: conjuntos opcionais de pacotes para hardware/periféricos e compatibilidade Windows.
- `aceris-features`: comando instalado em `/usr/bin` para adicionar um perfil opcional.
- `aceris-drivers`: comando instalado em `/usr/bin` para diagnosticar e instalar o driver NVIDIA recomendado com confirmação.
- `tools/aceris-pe/`: código Rust do Aceris PE Runtime.

O ícone, o relatório de hardware, o instalador de perfis e o binário `aceris-exe` são copiados/compilados a partir das fontes do repositório durante a construção. Os arquivos de perfil são colocados em `/usr/share/aceris-os/profiles/features`. Depois do boot, use `aceris-features printing` para adicionar impressão, `aceris-features windows-compat` para Wine e `aceris-drivers status` para diagnóstico de drivers.

### Perfis opcionais

| Perfil | Conteúdo | Observação |
| --- | --- | --- |
| `development` | build-essential, Git, CMake, Ninja, pkg-config, GDB, Rust (rustc/cargo), python3-venv | Sem IDEs, SDKs Android ou toolchains pesadas |
| `gaming` | GameMode, MangoHud, vulkan-tools, Mesa Vulkan | Funciona com o driver de vídeo já em uso |
| `gaming-steam` | steam-installer, Mesa Vulkan/DRI 32 bits | Ativa i386; a licença Steam é exibida e precisa ser aceita pelo usuário |
| `windows-compat` | Wine, wine-binfmt, winetricks | Programas Windows 64 bits |
| `windows-compat-32bit` | wine32:i386 | Ativa i386 |
| `office` | LibreOffice Writer/Calc/Impress em pt-BR | Substitui o Microsoft Office |
| `multimedia` | GStreamer good/bad/ugly/libav, VLC | Codecs comuns do Windows |
| `flathub` | Flatpak, GNOME Software | Adiciona o remoto Flathub após a instalação |
| `backup` | Timeshift, Déjà Dup | Restauração do Sistema e Histórico de Arquivos |
| `phone-link` | KDE Connect | Libera as portas 1714–1764 no ufw |
| `remote-desktop` | Remmina com RDP/VNC | Área de Trabalho Remota |
| `fingerprint` | fprintd, libpam-fprintd | Leitores suportados pelo libfprint |
| `printing`, `scanning`, `bluetooth`, `media-acceleration`, `intel-thermal` | Periféricos e hardware | Ver arquivos em `profiles/features/` |

Pacotes 32 bits são declarados explicitamente com o sufixo `:i386`; o instalador ativa a arquitetura i386 apenas quando o perfil escolhido precisa dela. `aceris-features --list` mostra os perfis revisados e `ACERIS_DRY_RUN=1 aceris-features <perfil>` mostra os pacotes sem instalar nada. O validador garante que a allowlist do instalador, os arquivos de perfil e as opções da tela de boas-vindas permaneçam sincronizados.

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

O artefato local é colocado em `dist/Aceris-OS-0.1.0-dev.1-ubuntu26.04-live-amd64.iso`, acompanhado de SHA-256 e informações básicas do build.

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
