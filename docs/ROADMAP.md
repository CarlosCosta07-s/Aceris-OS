# Aceris OS — Roadmap

Este roteiro organiza o desenvolvimento em etapas verificáveis. Uma etapa só é considerada concluída quando seus critérios de aceitação forem atendidos.

## Fase 0 — Definição e inventário

- [x] Definir Ubuntu 26.04.1 LTS como base inicial.
- [x] Definir o alvo inicial amd64 / x86-64.
- [ ] Registrar o modelo completo do Acer Aspire 3.
- [ ] Identificar processador, GPU, Wi-Fi/Bluetooth, áudio e touchpad.
- [ ] Identificar tipo, capacidade e saúde do armazenamento.
- [ ] Confirmar UEFI, Secure Boot e possibilidade de inicialização por USB.
- [ ] Aprovar o ambiente gráfico após comparação e protótipo.
- [ ] Registrar decisões de arquitetura e política de suporte.

**Critério de saída:** hardware de referência documentado e composição da primeira imagem decidida.

## Fase 1 — Prova de conceito Ubuntu

- [ ] Preparar um ambiente de build limpo e documentado.
- [ ] Comparar ferramentas de construção de imagens Ubuntu e selecionar uma.
- [ ] Construir uma imagem Live mínima baseada no Ubuntu 26.04.1 LTS.
- [ ] Inicializar em UEFI a partir de USB.
- [ ] Verificar vídeo, rede sem fio, áudio, touchpad, teclado e suspensão.
- [ ] Medir memória em repouso, tempo de inicialização e espaço ocupado.
- [ ] Validar atualização de pacotes e recuperação após uma atualização interrompida.

**Critério de saída:** protótipo Live reproduzível, com resultados de hardware e limitações documentados.

## Fase 2 — Aceris OS Alpha

- [ ] Aplicar identidade visual própria sem reutilizar marcas de terceiros indevidamente.
- [ ] Configurar idioma, teclado, fuso horário e acessibilidade.
- [ ] Definir seleção de aplicativos padrão.
- [ ] Criar uma experiência inicial de boas-vindas e configuração.
- [ ] Documentar instalação, atualização, recuperação e solução de problemas.

**Critério de saída:** edição Alpha instalável em máquina de teste, com instalação e atualização repetíveis.

## Fase 3 — Perfis de uso

- [ ] Criar um perfil de desenvolvimento com ferramentas selecionáveis.
- [ ] Criar um perfil de jogos com Steam/Proton e componentes opcionais.
- [ ] Avaliar Vulkan e Mesa conforme a GPU detectada.
- [ ] Evitar instalar IDEs, SDKs e ferramentas pesadas por padrão.
- [ ] Medir o consumo de recursos de cada perfil.

**Critério de saída:** perfis opcionais documentados, sem comprometer a instalação básica.

## Fase 4 — Qualidade e primeira versão pública

- [ ] Testar instalação limpa e atualização em mais de um computador.
- [ ] Verificar integridade e assinatura/checksum dos artefatos publicados.
- [ ] Publicar notas de versão, limitações conhecidas e requisitos mínimos medidos.
- [ ] Definir processo de atualização de segurança e ciclo de suporte.
- [ ] Criar procedimento de rollback ou recuperação documentado.
- [ ] Publicar a ISO somente após aprovação dos critérios de qualidade.

**Critério de saída:** versão pública reproduzível, documentada e com processo de manutenção definido.

## Regras de qualidade

- Não anunciar suporte a um dispositivo sem teste ou evidência técnica.
- Não anunciar compatibilidade universal com jogos.
- Não incluir firmware, drivers ou software proprietário sem revisar sua licença e forma de distribuição.
- Não substituir o kernel upstream por um kernel customizado sem necessidade demonstrada.
- Não publicar imagens de instalação enquanto atualizações, integridade e recuperação não tiverem sido testadas.
