# Direção técnica — Aceris OS

**Estado:** Ubuntu 26.04.1 LTS aprovado como base. Os demais componentes da imagem inicial continuam sujeitos a prototipagem.

## 1. Base aprovada

- **Distribuição-base:** Ubuntu 26.04.1 LTS (Resolute Raccoon).
- **Arquitetura inicial:** amd64 / x86-64.
- **Canal de atualização:** repositórios oficiais Ubuntu, com política de atualização documentada pelo Aceris OS.
- **Kernel:** kernel fornecido pela base Ubuntu; sem kernel próprio na primeira edição.
- **Pacotes:** formato e ferramentas nativas Ubuntu (APT e pacotes DEB).
- **Idioma principal:** português brasileiro.

A escolha da versão LTS prioriza previsibilidade e janela longa de manutenção. A lista oficial de versões do Ubuntu informa manutenção de segurança padrão do Ubuntu 26.04 LTS até maio de 2031.

## 2. Ambiente gráfico

**Candidato para a primeira prova de conceito: Xfce.**

Motivos para avaliar Xfce:
- É um ambiente de desktop relativamente enxuto.
- Permite manter a base de pacotes próxima do ecossistema Ubuntu.
- Pode reservar mais recursos para IDEs, compiladores, ferramentas Android e jogos do que um desktop mais pesado, dependendo da configuração final.

Xfce ainda não está aprovado. A decisão depende de testar sessão, compositor, escala, áudio, atalhos, gerenciamento de energia, Wayland/X11 e uso real de memória no hardware de referência.

**Atenção ao ciclo de suporte:** a edição oficial Xubuntu 26.04 LTS anuncia três anos de suporte, até abril de 2029. O Aceris OS será um projeto independente e deverá documentar e manter os componentes adicionais que incluir; não deve sugerir que todo pacote Xfce herda automaticamente a mesma cobertura de suporte padrão do Ubuntu Main.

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

## 4. Componentes da primeira imagem

**Apenas candidatos; nenhuma ISO foi construída ainda.**

- Sessão gráfica Xfce, se aprovada pelos testes.
- NetworkManager para conexões.
- PipeWire/PulseAudio conforme a composição suportada pela base.
- Mesa e drivers fornecidos pela base Ubuntu, quando aplicáveis.
- Ferramentas de acessibilidade, idioma e configuração regional.
- Navegador e utilitários essenciais selecionados após avaliação de tamanho, segurança e manutenção.

Ferramentas de desenvolvimento, Android SDK, Steam, Proton, Lutris e Blender não devem ser instalados todos por padrão. Devem ser oferecidos como perfis ou instalações opcionais para evitar consumir espaço e memória desnecessariamente.

## 5. Construção da ISO

Ainda não foi escolhida a ferramenta de geração da imagem.

Critérios obrigatórios:
1. Build automatizável em ambiente limpo.
2. Entradas e versões de pacotes documentadas.
3. Saída reproduzível ou, no mínimo, auditável.
4. Integridade verificável por checksum.
5. Testes de boot UEFI e instalação em máquina virtual antes de testes físicos.
6. Processo seguro de atualização e recuperação.

A infraestrutura oficial de imagens Ubuntu utiliza componentes como ubuntu-cdimage, Launchpad e live-build. Isso serve como referência arquitetural, mas não significa que o Aceris OS já tenha acesso ou esteja integrado ao pipeline oficial Ubuntu.

## 6. Critérios para aprovar a primeira imagem

- Inicialização Live em UEFI.
- Instalação limpa em disco de teste.
- Wi-Fi, áudio, vídeo, teclado, touchpad e suspensão funcionais no Acer Aspire 3.
- Atualização completa sem quebrar o sistema.
- Medição de RAM em repouso, tempo de inicialização e espaço ocupado.
- Verificação de integridade dos artefatos.
- Build documentado e repetível.

## 7. Referências oficiais

- [Ubuntu — lista de versões e ciclo de suporte](https://ubuntu.com/project/docs/release-team/list-of-releases/)
- [Ubuntu 26.04 LTS — notas oficiais](https://documentation.ubuntu.com/release-notes/26.04/)
- [Ubuntu — ciclo de lançamento e manutenção](https://ubuntu.com/about/release-cycle)
- [Xubuntu 26.04 — anúncio e ciclo de suporte](https://xubuntu.org/news/xubuntu-26-04-released/)
- [Xfce — site oficial](https://www.xfce.org/)
- [Ubuntu — processo de construção de imagens](https://ubuntu.com/project/docs/how-ubuntu-is-made/processes/image-builds/)

Aceris OS é independente e não é um produto oficial da Canonical ou do projeto Ubuntu. Marcas, pacotes, firmwares, drivers e componentes externos mantêm seus próprios termos e licenças.
