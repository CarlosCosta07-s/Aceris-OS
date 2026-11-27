# Aceris OS

**Uma distribuição Linux brasileira para trabalhar, desenvolver e jogar.**

O **Aceris OS** é um projeto comunitário em desenvolvimento que pretende oferecer uma experiência Linux acessível, eficiente e bem integrada para uso diário, criação de software e jogos.

O projeto começa com foco em computadores **x86-64**, usando o Acer Aspire 3 com 8 GB de RAM como uma das máquinas de referência para os primeiros testes. A compatibilidade com esse notebook ainda precisa ser validada na prática.

> **Estado do projeto:** fase inicial de planejamento e prototipagem. Ainda não existe uma imagem ISO pronta para instalação. Não use este repositório como fonte de uma instalação de sistema operacional.

## Objetivos

- Oferecer uma experiência de desktop simples, consistente e em português do Brasil.
- Manter consumo de recursos adequado para computadores com memória limitada.
- Preparar caminhos opcionais para desenvolvimento com Rust, C/C++, Android e criação de jogos.
- Facilitar a instalação e configuração de jogos e tecnologias como Steam, Proton e Vulkan, respeitando as limitações de compatibilidade de cada jogo.
- Priorizar atualizações de segurança, documentação clara e processos de build reproduzíveis.
- Preservar a compatibilidade com componentes e ferramentas das distribuições upstream sempre que possível.

## Direção técnica inicial

As escolhas abaixo são **propostas para prototipagem**, não decisões definitivas:

| Área | Direção em avaliação |
| --- | --- |
| Arquitetura inicial | x86-64 |
| Sistema-base | Ubuntu 26.04 LTS |
| Ambiente gráfico | Xfce |
| Gerenciamento de pacotes | APT |
| Kernel | Kernel Linux fornecido e mantido pela distribuição-base |
| Idioma principal | Português do Brasil |
| Idioma adicional | Inglês |
| Construção da ISO | Ferramentas reproduzíveis a selecionar após o primeiro protótipo |

O sistema-base e o ambiente gráfico só serão fixados depois de uma prova de conceito inicial, testes de hardware e avaliação da manutenção de longo prazo. O Aceris OS não pretende manter um kernel próprio nesta fase.

## Princípios do projeto

1. **Upstream primeiro:** reutilizar pacotes e componentes existentes em vez de criar substitutos sem necessidade.
2. **Leveza mensurável:** otimizações precisam ser demonstradas por testes de uso de memória, inicialização e desempenho.
3. **Segurança e manutenção:** atualizações não podem depender de procedimentos manuais obscuros.
4. **Transparência:** documentar dependências, licenças, limitações e componentes de terceiros.
5. **Instalação segura:** nenhuma ISO será considerada pronta sem testes de inicialização, instalação, atualização e recuperação.
6. **Sem promessas irreais:** compatibilidade de jogos e hardware será documentada com base em testes.

## Roteiro

Consulte [docs/ROADMAP.md](docs/ROADMAP.md) para acompanhar as etapas e os critérios de conclusão.

## Público e plataformas

A primeira meta é uma edição desktop de 64 bits para PCs e notebooks. O Acer Aspire 3 com 8 GB de RAM será uma máquina de referência, mas seu modelo exato de processador, GPU e armazenamento ainda precisa ser registrado antes de definir requisitos mínimos.

## Licença

O código e os materiais originais deste repositório são disponibilizados sob a licença **GNU General Public License v3.0 (GPL-3.0)**, conforme o arquivo [LICENSE](LICENSE).

Pacotes, firmwares, drivers, temas e outros componentes de terceiros mantêm suas próprias licenças e avisos. A licença deste repositório não altera as licenças dos componentes externos.

## Estado atual

- [x] Nome e repositório definidos.
- [x] Licença inicial presente.
- [x] Visão e princípios do projeto documentados.
- [ ] Inventário completo do hardware de referência.
- [ ] Decisão final sobre a distribuição-base e o ambiente gráfico.
- [ ] Primeiro protótipo Live inicializável.
- [ ] Primeira ISO instalável e testada.

**Aceris OS está em desenvolvimento.** A prioridade é construir uma base pequena, verificável e sustentável antes de adicionar personalizações e aplicativos próprios.
