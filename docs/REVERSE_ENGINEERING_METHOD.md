# Pesquisa técnica e engenharia reversa — Aceris OS

## Objetivo

Construir ferramentas próprias e interoperáveis para que o Aceris OS substitua, progressivamente, as funções do Windows no desktop. A pesquisa pode incluir engenharia reversa de formatos, protocolos e comportamento observável. O resultado de engenharia deve ser uma implementação original do Aceris OS, não uma cópia de código ou de ativos proprietários.

## Métodos permitidos e preferenciais

1. **Especificações públicas:** estudar formatos de executáveis, convenções de chamada, ABI, protocolos, formatos de arquivos e interfaces documentadas.
2. **Análise estática:** inspecionar metadados e estruturas binárias sem executar payloads, como cabeçalhos PE, seções, imports, exports, relocations, TLS e recursos.
3. **Observação comportamental controlada:** quando necessário e autorizado, observar como um programa de referência se comporta em seu sistema de origem, registrando entradas, saídas, erros, arquivos, chaves de configuração e chamadas de API relevantes.
4. **Testes diferenciais:** criar pequenos programas e fixtures próprios para comparar resultados esperados com os resultados do Aceris.
5. **Pesquisa de implementações abertas:** consultar documentação e projetos de código aberto como material de estudo somente depois de revisar suas licenças e condições. Não transplantar ou copiar trechos para o código Aceris.
6. **Especificação por comportamento:** registrar cada descoberta como contrato verificável: pré-condições, parâmetros, retorno, erros, efeitos colaterais e testes.

## Processo clean-room

- Separar notas de pesquisa, especificações e código de implementação.
- Priorizar documentação oficial e formatos abertos.
- Registrar a origem de cada requisito técnico e a licença de cada referência consultada.
- Implementar os componentes em código original, com autoria e testes próprios.
- Não incorporar DLLs, drivers, binários, marcas, temas ou outros ativos proprietários ao repositório sem autorização e revisão de licença.
- Não usar código ou assets de outros sistemas operacionais como atalhos para a implementação própria.

## Limites de segurança e legais

Engenharia reversa pode estar sujeita a leis, contratos, licenças e restrições diferentes conforme a finalidade e a jurisdição. Antes de distribuir ferramentas ou compatibilidade derivada de uma análise, revisar a origem do material e os termos aplicáveis. Este documento não é aconselhamento jurídico.

Não contornar DRM, mecanismos de ativação, controles de acesso, anti-cheat ou proteções de cópia. Não desenvolver bypass para software malicioso, roubo de credenciais ou acesso não autorizado. Não tentar carregar drivers Windows de kernel no kernel Linux.

Arquivos PE desconhecidos devem ser tratados como dados não confiáveis. A inspeção estática nunca deve executar o payload. Qualquer observação dinâmica deve ocorrer em ambiente isolado, com software obtido legitimamente, sem credenciais ou dados pessoais.

## Regra específica do primeiro teste

O primeiro teste integrado do Aceris OS permanece marcado para **01/01/2029**. Até essa data, a equipe pode realizar revisão de código, análise estática, testes unitários com fixtures próprias, validação por CI e pesquisa de especificações. Não realizar o primeiro boot/ensaio operacional da distribuição completa antes da data definida.

## Entregáveis por subsistema

Cada subsistema pesquisado deve manter:

- documento de comportamento e compatibilidade;
- referências técnicas e suas licenças;
- matriz de APIs, formatos ou protocolos implementados;
- fixtures próprias para casos válidos, inválidos e extremos;
- testes de regressão;
- limitações conhecidas e riscos de segurança;
- critérios claros para declarar compatibilidade.

## Prioridade inicial: PE/Win32

A sequência de pesquisa e implementação do runtime Windows é:

1. PE32/PE32+: cabeçalhos, seções, diretórios e tabelas de imports/exports.
2. Mapeamento de imagem, relocations, proteções de página e política W^X.
3. Resolução de DLLs e imports por nome/ordinal, incluindo delay imports e forwarders.
4. Inicialização de processo e thread, TLS, exceções e convenções x64.
5. APIs de base: arquivos, memória, console, processos, threads e sincronização.
6. Registry e bibliotecas de runtime C/C++.
7. User32/GDI32 e interface gráfica.
8. Áudio, multimídia, gráficos e integração com jogos.

Uma função só será considerada compatível quando seus resultados e erros forem cobertos por testes. A presença de uma API com o nome esperado não é prova de compatibilidade.
