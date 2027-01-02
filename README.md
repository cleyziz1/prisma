# Prisma

**Português** · [English](README.en.md)

Barra de tarefas, launcher e painéis para o Windows 11, escritos em Rust.

- Barra em cápsulas, com música, estado do PC e relógio; pode se esconder sozinha
- Quatro formatos de barra, cinco tamanhos, espaço entre os ícones e cantos à escolha; os ícones crescem em onda sob o mouse e têm reflexo na base, como no macOS
- Cada ícone se arrasta sozinho para outro lugar, e a ordem fica guardada
- A barra some e volta com animação: fecha no centro e se abre dele, desliza, em cascata ou suave
- Grupos: vários aplicativos em um ícone só (botão direito em um aplicativo, Colocar em um grupo)
- Barra de menus no topo, como no Mac, com os menus do programa em uso; quem não tem menu clássico ganha Editar, Exibir e Janela
- Olhada: espaço em um arquivo selecionado no Explorador mostra a imagem, o texto ou os detalhes dele
- Bandeja própria na seta da barra: os ícones dos programas em segundo plano, com clique, clique duplo e o menu de cada um, sem trazer a barra do Windows de volta
- O painel de música sobe só de passar o mouse por cima dela na barra (dá para desligar)
- Dynamic Island em cima, embaixo ou nos lados da tela; arraste para escolher o ponto da borda, em quatro estilos (vidro, preta, colorida e neon), três formas e três jeitos de repousar
- Sem a ilha, o cartão de mídia fica com tudo: música, timer, copiados, tarefas, notificações, agenda e os avisos
- A central de personalização é uma janela comum: dá para mover e minimizar, e só fecha quando você quiser
- Painel de chamada: tempo, níveis de som, microfone, som, abrir e desligar, e por onde falar e ouvir
- Prévias ao vivo das janelas ao passar o mouse em um aplicativo aberto, e ícones empilhados de quem mandou notificações
- Ferramentas: roda que encaixa janelas (Win+Alt+J), copiar o texto da tela (Win+Alt+O), conta-gotas (Win+Alt+P) e histórico do que você copiou (Win+Alt+V, desligado de fábrica)
- 141 widgets (relógios, clima, tarefas, timer, sistema, mercado, notícias...), 18 deles desenhados na própria barra, e uma central que junta os principais
- Widgets em pilha: vários no mesmo lugar, trocando sozinhos ou com a roda do mouse
- QR code de qualquer texto, feito no próprio PC (`qr` na pesquisa), e selos com o número de notificações nos ícones
- 47 temas e cor de destaque livre, inclusive com as cores do papel de parede; painéis com acabamento, contorno e cantos à escolha, e uma família de 15 ponteiros do mouse, em quatro formas
- Prateleira: solte arquivos na barra e arraste daí para onde precisar; soltos sobre um programa, abrem nele
- Pets em pixel art que passeiam na barra: Kiko, Boba, Byte, Mochi e Puff, com quantidade, tamanho, passeio e gestos à escolha. Clique para o gesto, arraste para mudar de lugar e botão direito para o menu
- Em português e em inglês: segue o idioma do Windows, ou você escolhe em Personalizar, Geral; a troca vale na hora
- Central de personalização com todos os ajustes, prévia da barra e de cada animação, busca e páginas que deslizam
- Launcher na tecla Windows, com os aplicativos que você mais usa e os seus espaços
- Pesquisa própria na lupa da barra e em Win+S: aplicativos, arquivos, ajustes do Windows, contas e medidas ("10 km em milhas") em um campo só; "fechar" e o nome fecha um programa
- Comandos na pesquisa: "1h30" liga um timer, "foco 25" começa o foco, "tarefa dentista amanhã às 15h" anota, "!yt lofi" pesquisa no YouTube
- Foco que ajuda: os aplicativos marcados com "Esperar durante o foco" ficam minimizados até o fim
- Copiados com arrumação de texto: tirar espaços e linhas, maiúsculas, limpar links, arrumar JSON e outros
- Organizador de downloads por tipo, que mostra antes o que vai mudar, nunca substitui um arquivo e desfaz a última vez
- Código do visual: copie a aparência da sua barra em um texto curto e passe para outra pessoa
- Alt+Tab em 9 estilos, com filtro pelo que você escreve, painel rápido, ilha dinâmica e janelas organizadas em quatro desenhos (repita Ctrl+Alt+T) ou sozinhas
- Espaços: Win+Ctrl+Alt+1 a 9 abre um conjunto de programas e páginas, cada um no seu lugar; Win+Ctrl+Alt+0 traz a última sessão
- Notas em pastas, cadernos com páginas, agenda por dia com lembretes que se repetem e calculadora
- Barra embaixo, em cima ou em pé, na esquerda ou na direita da tela; deitada, tem partes que se arrastam, volume por aplicativo e downloads em andamento
- Letra das músicas, dos seus arquivos .lrc ou, se você ligar, da internet
- Notificações do Windows na ilha: aparecem por alguns segundos, uma por vez, e o clique abre a mensagem. Chamadas e alarmes com botões voltam para a lateral depois de alguns segundos, para você responder
- Painel do relógio (clique nele ou Win+N) com as notificações, o calendário e o tempo de foco
- Código de verificação das notificações em números grandes, com botão de copiar (nada é gravado nem enviado; respeita o "Não perturbe"; dá para desligar em Personalizar, Avisos)

F1, com um painel aberto, mostra todos os atalhos.

## Instalar e atualizar

Baixe o `prisma.exe` da [versão mais nova](https://github.com/cleyziz1/prisma/releases/latest) e abra. Na primeira vez ele explica o que faz, deixa escolher o formato e o tema e se instala na sua pasta de programas, sem pedir administrador. Quem preferir pode usar sem instalar; nesse caso, deixe o arquivo em uma pasta só dele.

Para remover: Personalizar, Geral, Desinstalar. Serve também para quem usa sem instalar ou veio de uma versão anterior à 0.9.0, que não aparece na lista do Windows. O Prisma instalado também sai por Configurações do Windows, Aplicativos, Aplicativos instalados. Dá para guardar os ajustes e as notas.

O Prisma avisa quando sai uma versão e se troca sozinho com um clique; em Personalizar, Geral, dá para deixar automático ou desligar.

## Compilar

Precisa do Rust com a ferramenta `stable-x86_64-pc-windows-gnu`.

```powershell
powershell -ExecutionPolicy Bypass -File .\compilar.ps1
```

O `prisma.exe` aparece nesta pasta. Se o Prisma estiver aberto, feche antes com `.\prisma.exe --sair`.

## Pacote da loja

`.\empacotar.ps1` monta o pacote MSIX da loja da Microsoft; o passo a passo do envio está em [loja/ENVIO.md](loja/ENVIO.md). Os ícones saem do próprio desenho do símbolo: `cargo test --release gerar_icones -- --ignored`.

## Comandos

Com o Prisma aberto, `prisma.exe` aceita `--rapido`, `--organizar`, `--launcher`, `--config`, `--widgets`, `--pets`, `--central`, `--busca`, `--widget=clima`, `--atualizar` e `--sair`, entre outros.

## Arquivos pessoais

`prisma.cfg` (ajustes), `prisma-dados.txt` (grupos e ordem dos ícones da barra, tarefas, lembretes, cadernos, cidade e, com um widget de tempo de tela na barra, os minutos de hoje em cada programa), `prisma-notas` (suas notas, em .txt) e `prisma-espacos.txt`, `prisma-sessao.txt` e `prisma-ontem.txt` (programas dos espaços e das sessões) ficam ao lado do executável (no pacote da loja, na pasta de dados do aplicativo) e não entram no repositório.

## Notificações

O Prisma lê as notificações na memória para mostrá-las; nada é gravado nem enviado. Elas precisam estar ligadas nas Configurações do Windows, e o "Não perturbe" e as faixas desligadas por programa continuam valendo. Em Personalizar, Avisos, dá para deixar só no painel ou voltar ao jeito do Windows.

## Ferramentas de tela e chamadas

O texto é lido pelo leitor que já vem no Windows, no próprio PC, e a imagem da tela só existe na memória enquanto a ferramenta está aberta. O histórico do que você copiou também fica só na memória e pula o que os gerenciadores de senha marcam como secreto. Desligar a chamada aperta o botão do próprio programa; se ele não for encontrado, o Prisma mostra a janela dele.

## Internet

A lista completa do que é lido e enviado está em [PRIVACIDADE.md](PRIVACIDADE.md).

A cada 10 minutos o Prisma pergunta ao GitHub qual é a versão mais nova e, se houver uma, mostra o que mudou e o botão de instalar. Isso se desliga em Personalizar, Geral.

Os widgets só consultam a internet em uso: Open-Meteo (clima), Yahoo Finanças (cotações), g1 e ge (notícias). A letra das músicas vem desligada; ligada, envia título e artista ao lrclib.net. A capa em HD vem ligada: com um vídeo tocando no navegador, envia o título dele ao YouTube para buscar a imagem grande. Desliga em Personalizar, Formato da barra.

## Créditos

As cores de 18 temas e a ideia dos widgets vêm do [Solis](https://github.com/canraenn9/solis) (GPL-3.0). O código do Prisma é próprio. O visual foi inspirado no projeto Refract. Algumas ideias de recursos vieram do [ChalzDock](https://github.com/chals1029/ChalzDock), do [PixelPerch](https://github.com/Rover1218/PixelPerch), do [Muelle](https://github.com/crafter-station/Muelle) e do [Pilune](https://junndung.github.io/pilune/), sem usar o código deles.
