# Direção técnica inicial

**Estado:** proposta para prototipagem — ainda não aprovada como arquitetura definitiva.

## Proposta

Avaliar uma base Ubuntu 26.04 LTS com ambiente Xfce para a primeira edição x86-64 do Aceris OS.

A escolha busca combinar ciclo de suporte longo, disponibilidade de pacotes e ferramentas de desenvolvimento com um desktop que deixe mais recursos disponíveis em máquinas com 8 GB de RAM.

## Por que testar essa combinação

- Ubuntu 26.04 LTS possui manutenção de segurança padrão anunciada até maio de 2031.
- O Xfce é uma opção de desktop mais enxuta que pode ajudar a reservar memória para IDEs, compiladores, jogos e ferramentas abertas pelo usuário.
- APT e os repositórios Ubuntu oferecem um ecossistema amplo para desenvolvimento e uso diário.

Esses pontos justificam uma prova de conceito, não garantem por si só desempenho ou compatibilidade.

## Alternativas a comparar

- Ubuntu 26.04 LTS com Xfce instalado sobre uma base mínima.
- Uma base derivada da edição Xubuntu, após confirmar o ciclo de manutenção dos componentes do sabor.
- Debian Stable com Xfce, caso ofereça uma base de manutenção mais simples para o projeto.

## Decisões ainda abertas

- Ferramenta oficial/reproduzível para construir a ISO.
- Instalador e particionamento.
- Gestão de drivers e firmware.
- Política de kernels e atualizações.
- Gerenciador de aplicativos.
- Estratégia para atualizações do Aceris OS sem divergir excessivamente da base.

## Critérios para aprovar a base

1. Inicialização Live em UEFI.
2. Instalação limpa e funcional.
3. Wi-Fi, áudio, vídeo e suspensão funcionando na máquina de referência.
4. Atualização completa sem quebrar o sistema.
5. Uso de memória medido e adequado ao alvo.
6. Processo de build documentado e repetível.

## Referências upstream

- [Ubuntu — lista oficial de versões e ciclo de suporte](https://ubuntu.com/project/docs/release-team/list-of-releases/)
- [Ubuntu 26.04 LTS — notas oficiais](https://documentation.ubuntu.com/release-notes/26.04/)
- [Xfce — site oficial](https://www.xfce.org/)

Aceris OS é um projeto independente. O uso de pacotes ou documentação de uma distribuição upstream não implica endosso ou vínculo oficial com seus mantenedores.
