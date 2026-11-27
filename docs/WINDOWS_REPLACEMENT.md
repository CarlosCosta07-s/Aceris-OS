# Aceris OS — substituição do Windows

O Aceris OS deve ser capaz de **substituir o Windows no uso diário**. Este documento mapeia cada recurso importante do Windows para a solução escolhida no Aceris OS, diz como ela chega ao usuário e registra com honestidade o que ainda não tem equivalente.

Princípio: usar o melhor que o ecossistema Linux já oferece (pacotes assinados do Ubuntu, projetos upstream maduros) e criar **implementações próprias do Aceris** apenas onde falta integração ou uma experiência simples em português.

**Legenda da coluna "Como chega"**

- **Base:** já vem na imagem.
- **Perfil `x`:** instalável com `aceris-features x` ou pela tela de boas-vindas.
- **Aceris:** implementação própria do projeto.
- **Planejado:** ainda não implementado (ver [ROADMAP.md](ROADMAP.md)).

## Sistema, segurança e manutenção

| Windows | Aceris OS | Como chega |
| --- | --- | --- |
| Windows Update | `unattended-upgrades` instala correções de segurança automaticamente; atualizações gerais pelo gerenciador do Ubuntu | Base (ativado no build) |
| Windows Update (central única) | `aceris-update`: uma única ação para APT, Flatpak e firmware (fwupd), com snapshot antes | Planejado (Aceris) |
| Firewall do Windows Defender | `ufw` ativo por padrão (bloqueia entrada, libera saída) e `gufw` como interface gráfica | Base |
| Proteção do sistema (Defender) | AppArmor confinando serviços, pacotes assinados, sem executar `.exe` fora do runtime controlado | Base |
| BitLocker | Criptografia de disco LUKS2 (`cryptsetup`) no instalador | Base (ferramentas); instalador planejado |
| Restauração do Sistema | Timeshift (snapshots rsync/Btrfs) | Perfil `backup` |
| Histórico de Arquivos | Déjà Dup (backup agendado e criptografado) | Perfil `backup` |
| Gerenciador de Dispositivos | `aceris-drivers status`: drivers vinculados, dispositivos sem driver, avisos de firmware | Aceris |
| Drivers NVIDIA / Windows Update de drivers | `aceris-drivers install-nvidia` com `ubuntu-drivers` e confirmação explícita | Aceris |
| Atualização de BIOS/firmware | `fwupd` (LVFS), quando o fabricante publica | Base |
| Gerenciador de Tarefas | `xfce4-taskmanager` | Base |
| Gerenciamento de Disco | GNOME Disks (`gnome-disk-utility`) | Base |
| Painel de Controle / Configurações | Gerenciador de Configurações do Xfce | Base |
| Windows Hello (digital) | `fprintd` + PAM em leitores compatíveis com libfprint | Perfil `fingerprint` |

## Arquivos e migração

| Windows | Aceris OS | Como chega |
| --- | --- | --- |
| Trazer arquivos do PC antigo | `aceris-migrate`: copia Área de trabalho, Documentos, Downloads, Imagens, Músicas, Vídeos e a cópia local do OneDrive; monta o Windows **somente leitura**; detecta BitLocker e hibernação; nunca sobrescreve | Aceris |
| Ler pendrives e HDs do Windows | `ntfs-3g`, driver `ntfs3` do kernel, `exfatprogs`, `dosfstools` | Base |
| Abrir disco com BitLocker | `cryptsetup open --type bitlk --readonly` com a chave de recuperação | Base |
| Explorador de Arquivos / ZIP | Thunar e File Roller | Base |
| Fontes Arial, Times, Calibri, Cambria | Fontes métricas compatíveis Liberation, Carlito e Caladea (o layout dos documentos é preservado) | Base |
| OneDrive | Acesso pelo navegador; cópia local migrada pelo `aceris-migrate` | Parcial |

## Aplicativos

| Windows | Aceris OS | Como chega |
| --- | --- | --- |
| Microsoft Office | LibreOffice em pt-BR (Writer, Calc, Impress); Office 365 na web pelo navegador | Perfil `office` |
| Microsoft Store | GNOME Software com Flathub (Bottles, Heroic, OBS, Discord, Spotify e outros) | Perfil `flathub` |
| Media Player / codecs | GStreamer (good/bad/ugly/libav) e VLC | Perfil `multimedia` |
| Vincular ao Celular | KDE Connect (notificações, arquivos, área de transferência, SMS); as portas do firewall são liberadas automaticamente | Perfil `phone-link` |
| Conexão de Área de Trabalho Remota | Remmina com RDP e VNC | Perfil `remote-desktop` |
| Impressoras e scanners | CUPS com impressão sem driver (IPP) e SANE/airscan | Perfis `printing` e `scanning` |
| Ferramentas de desenvolvimento | GCC, Clang, Rust, Python, Git, GDB | Perfil `development` |

## Jogos

| Windows | Aceris OS | Como chega |
| --- | --- | --- |
| Steam | Steam com Proton para jogos Windows | Perfil `gaming-steam` |
| Game Mode / Xbox Game Bar (FPS) | Feral GameMode e MangoHud | Perfil `gaming` |
| DirectX | Vulkan (Mesa) + DXVK/VKD3D-Proton via Proton | Perfis `gaming` e `gaming-steam` |
| Epic, GOG, launchers | Heroic e Lutris via Flathub | Perfil `flathub` |

## Programas Windows (.exe)

| Windows | Aceris OS | Como chega |
| --- | --- | --- |
| Executar `.exe` com dois cliques | `aceris-exe run` valida o cabeçalho PE e abre pelo Wine; associação MIME no Xfce | Aceris + perfil `windows-compat` |
| Programas 32 bits antigos | Wine 32 bits (ativa i386) | Perfil `windows-compat-32bit` |
| Garrafas isoladas por programa | Bottles via Flathub | Perfil `flathub` |
| Runtime Win32 próprio | Aceris PE Runtime evoluindo para um runtime de console x86-64 sem Wine | Planejado (Aceris), ver [NATIVE_WINDOWS_RUNTIME.md](NATIVE_WINDOWS_RUNTIME.md) |

## Limitações conhecidas (sem equivalente completo hoje)

Estas limitações devem ser verificadas **antes de apagar o Windows**:

- **Jogos com anti-cheat em nível de kernel** (por exemplo Valorant e alguns jogos competitivos) não funcionam no Linux. Consulte o ProtonDB para cada jogo.
- **Adobe Creative Cloud, AutoCAD e outros programas profissionais** não têm versão Linux. As alternativas são GIMP, Krita, Inkscape, DaVinci Resolve, Kdenlive, FreeCAD e LibreCAD, ou a versão web quando ela existir.
- **Microsoft Office desktop:** documentos complexos (macros VBA, layouts avançados) podem abrir com diferenças no LibreOffice.
- **Periféricos com software só para Windows** (RGB, alguns controles, multifuncionais antigas) podem funcionar só parcialmente.
- **Leitores de digital** sem suporte no libfprint não funcionam.

## Transição recomendada

1. Rodar o Aceris OS Live pelo pendrive e usar o relatório de hardware e o `aceris-drivers status`.
2. Testar os programas e jogos essenciais na sessão Live ou em dual boot.
3. Fazer backup externo dos arquivos.
4. Instalar o Aceris OS (instalador previsto para a Alpha) e rodar `aceris-migrate` a partir do disco do Windows ou do backup.
5. Remover o Windows somente depois de confirmar que nada essencial ficou para trás.
