# Aceris OS

**Uma distribuição Linux brasileira para trabalhar, desenvolver e jogar.**

O **Aceris OS** é um projeto comunitário independente em desenvolvimento. Seu objetivo é oferecer uma experiência Linux acessível, eficiente e bem integrada para uso diário, criação de software e jogos.

A primeira edição terá como alvo computadores **x86-64**. O Acer Aspire 3 com 8 GB de RAM será uma das máquinas de referência, mas a compatibilidade ainda precisa ser validada na prática.

> **Estado do projeto:** planejamento e prototipagem. Ainda não existe uma imagem ISO pronta para instalação. Não use este repositório como fonte de uma instalação de sistema operacional.

## Objetivos

- Oferecer uma experiência de desktop simples, consistente e em português do Brasil.
- Manter consumo de recursos adequado para computadores com memória limitada.
- Preparar caminhos opcionais para desenvolvimento com Rust, C/C++, Android e criação de jogos.
- Facilitar a instalação e configuração de jogos e tecnologias como Steam, Proton e Vulkan, respeitando as limitações de compatibilidade de cada jogo.
- Priorizar atualizações de segurança, documentação clara e processos de build reproduzíveis.
- Preservar a compatibilidade com componentes e ferramentas upstream sempre que possível.

## Base e direção técnica

**Decisão aprovada:** Ubuntu 26.04.1 LTS (Resolute Raccoon), arquitetura amd64/x86-64, como base da primeira edição.

O Ubuntu 26.04 LTS recebe manutenção de segurança padrão até maio de 2031. O Aceris OS acompanhará a base Ubuntu e documentará separadamente o suporte dos componentes próprios e adicionais que distribuir.

| Área | Estado |
| --- | --- |
| Sistema-base | **Ubuntu 26.04.1 LTS — aprovado** |
| Arquitetura inicial | amd64 / x86-64 |
| Ambiente gráfico | Xfce — candidato, sujeito a protótipo e testes |
| Gerenciamento de pacotes | APT / pacotes Ubuntu |
| Kernel | Kernel Ubuntu, sem modificações próprias na primeira fase |
| Idioma principal | Português do Brasil |
| Idioma adicional | Inglês |
| Construção da ISO | Ferramenta reproduzível a selecionar e validar |

O Aceris OS não pretende manter um kernel próprio nesta fase. A escolha final do ambiente gráfico, instalador, seleção de pacotes e ferramenta de construção da ISO depende da prova de conceito.

## Princípios do projeto

1. **Upstream primeiro:** reutilizar pacotes e componentes existentes em vez de criar substitutos sem necessidade.
2. **Leveza mensurável:** otimizações precisam ser demonstradas por testes de memória, inicialização e desempenho.
3. **Segurança e manutenção:** atualizações não podem depender de procedimentos manuais obscuros.
4. **Transparência:** documentar dependências, licenças, limitações e componentes de terceiros.
5. **Instalação segura:** nenhuma ISO será considerada pronta sem testes de inicialização, instalação, atualização e recuperação.
6. **Sem promessas irreais:** compatibilidade de jogos e hardware será documentada com base em testes.

## Roteiro

Consulte [docs/ROADMAP.md](docs/ROADMAP.md) e [docs/TECHNICAL_DIRECTION.md](docs/TECHNICAL_DIRECTION.md).

## Público e plataformas

A primeira meta é uma edição desktop de 64 bits para PCs e notebooks. O Acer Aspire 3 com 8 GB de RAM será uma máquina de referência, mas seu modelo exato de processador, GPU e armazenamento ainda precisa ser registrado antes de definir requisitos mínimos.

## Licença

O código e os materiais originais deste repositório são disponibilizados sob a licença **GNU General Public License v3.0 (GPL-3.0)**, conforme o arquivo [LICENSE](LICENSE).

Pacotes, firmwares, drivers, temas e outros componentes de terceiros mantêm suas próprias licenças e avisos. A licença deste repositório não altera as licenças dos componentes externos.

## Estado atual

- [x] Nome e repositório definidos.
- [x] Licença inicial presente.
- [x] Visão e princípios do projeto documentados.
- [x] Ubuntu 26.04.1 LTS aprovado como base inicial.
- [ ] Inventário completo do hardware de referência.
- [ ] Aprovar o ambiente gráfico após protótipo.
- [ ] Selecionar e validar a ferramenta de construção da ISO.
- [ ] Primeiro protótipo Live inicializável.
- [ ] Primeira ISO instalável e testada.

**Aceris OS está em desenvolvimento.** A prioridade é construir uma base pequena, verificável e sustentável antes de adicionar personalizações e aplicativos próprios.
