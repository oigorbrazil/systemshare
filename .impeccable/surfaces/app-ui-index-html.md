---
version: 1
slug: "app-ui-index-html"
primary_target: "app/ui/index.html"
related_targets: []
---

# Superfície: janela principal do app (app/ui/index.html)

Modo: Operate. Usuário: público geral, muitas vezes não técnico, com um PC Windows e um Mac. Tarefa: configurar uma vez (pasta, papel, endereço, senha) e depois só conferir se está sincronizado. A janela abre a partir da bandeja; fecha para a bandeja.

Estados importantes: primeira execução (não configurado), aguardando o outro PC, sincronizando, sincronizado, sem conexão (com motivo legível), conflito recente.

Restrições: pt-BR e en; estado nunca só por cor; controles padrão (inputs, segmented control, botões); sem build de frontend; janela ~440×640.

## Direction contract

THESIS: A pasta são duas metades de uma folha dobrada: o que se pinta de um lado se imprime no outro. A tela recusa o padrão "nuvem azul com check verde" e mostra os dois PCs lado a lado, espelhados num vinco central.

OWN-WORLD: Papel branco frio (#F7F8FA, levemente azulado), guache azul-ultramar como campo do topo e cor de identidade, laranja-cádmio só para a ação principal e para a mancha de mudança, verde-óxido para "sincronizado", vermelho-cádmio para erro. Fonte do sistema (Segoe UI Variable/SF), escala apertada 1.15, hierarquia por peso e caixa. Cantos de 6 px, sem sombras de vidro; bordas finas de nanquim azulado.

STORY: O usuário vê na hora se as duas metades estão iguais, qual é o outro PC e quando foi a última impressão; se algo falhou, lê o motivo em linguagem simples e o que fazer. Na primeira vez, preenche 4 campos e começa.

FIRST VIEWPORT: Faixa ultramar no topo com o nome System Share e o seletor de idioma. Abaixo, o "díptico": duas plaquetas, Este PC | Outro PC, unidas por um vinco vertical tracejado; no vinco, o selo de estado (forma + palavra). Embaixo do díptico: pasta e última sincronização; depois a atividade recente (lista com marcas ↓ ✕ !); a configuração fica numa seção recolhível, aberta por padrão só na primeira execução. A ação principal (Começar/Parar) em laranja no fim da configuração.

FORM: Dobra de tinta (monotipia por dobra), candidato 5 de 7 na minha lista, seed:699aecd0c6ac1551. Raises: Ticket wallet → nada some, exclusões aparecem riscadas como "→ lixeira"; Emission-line rail → estado é forma (círculo cheio, tracejado, riscado) além de cor; Character catalog → cada PC tem plaqueta fixa (nome, sistema, ID curto); Slide rack → hierarquia por peso e caixa, não por tamanho. Movimento de assinatura: ao fim de cada rodada com mudanças, uma mancha de guache surge na metade de origem e se imprime espelhada na outra (uma vez, 400 ms; desligada com reduced-motion).

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
