# Prisma

Barra de tarefas, launcher e painéis para o Windows 11, escritos em Rust.

- Barra em cápsulas, com música, estado do PC e relógio; pode se esconder sozinha
- 109 widgets (relógios, clima, tarefas, timer, sistema, mercado, notícias...) e uma central que junta os principais
- 21 temas, inclusive com as cores do papel de parede; painéis com acabamento, contorno e cantos à escolha, e ponteiro próprio
- Launcher na tecla Windows, com os aplicativos que você mais usa, configurações e galeria de widgets
- Pesquisa própria na lupa da barra e em Win+S: aplicativos, arquivos, ajustes do Windows e contas em um campo só
- Alt+Tab em 9 estilos, painel rápido, ilha dinâmica e janelas organizadas em quatro desenhos (repita Ctrl+Alt+T) ou sozinhas
- Espaços: Win+Alt+1 a 9 abre um conjunto de programas e páginas, cada um no seu lugar; Win+Alt+0 traz a última sessão
- Notas em pastas, cadernos com páginas, agenda por dia com lembretes que se repetem e calculadora
- Barra embaixo ou em cima, com partes que se arrastam, volume por aplicativo e downloads em andamento
- Letra das músicas, dos seus arquivos .lrc ou, se você ligar, da internet
- Notificações do Windows na ilha: aparecem por alguns segundos, uma por vez, e o clique abre a mensagem. Chamadas e alarmes com botões voltam para a lateral depois de alguns segundos, para você responder
- Painel do relógio (clique nele ou Win+N) com as notificações, o calendário e o tempo de foco
- Código de verificação das notificações a um clique (desligado de fábrica; nada é gravado nem enviado)

F1, com um painel aberto, mostra todos os atalhos.

## Instalar e atualizar

Baixe o `prisma.exe` da [versão mais nova](https://github.com/cleyziz1/prisma/releases/latest) e coloque em uma pasta só dele. A partir da 0.3.0, o Prisma avisa quando sai uma versão e se troca sozinho com um clique; em Configurações, Geral, dá para deixar automático ou desligar.

## Compilar

Precisa do Rust com a ferramenta `stable-x86_64-pc-windows-gnu`.

```powershell
powershell -ExecutionPolicy Bypass -File .\compilar.ps1
```

O `prisma.exe` aparece nesta pasta. Se o Prisma estiver aberto, feche antes com `.\prisma.exe --sair`.

## Comandos

Com o Prisma aberto, `prisma.exe` aceita `--rapido`, `--organizar`, `--launcher`, `--config`, `--widgets`, `--central`, `--busca`, `--widget=clima`, `--atualizar` e `--sair`, entre outros.

## Arquivos pessoais

`prisma.cfg` (ajustes), `prisma-dados.txt` (tarefas, lembretes, cadernos, cidade), `prisma-notas` (suas notas, em .txt) e `prisma-espacos.txt`, `prisma-sessao.txt` e `prisma-ontem.txt` (programas dos espaços e das sessões) ficam ao lado do executável e não entram no repositório.

## Notificações

O Prisma lê as notificações na memória para mostrá-las; nada é gravado nem enviado. Elas precisam estar ligadas nas Configurações do Windows, e o "Não perturbe" e as faixas desligadas por programa continuam valendo. Em Configurações, Painéis, dá para deixar só no painel ou voltar ao jeito do Windows.

## Internet

Uma vez por dia o Prisma pergunta ao GitHub qual é a versão mais nova. Isso se desliga em Configurações, Geral.

Só os widgets em uso consultam a internet: Open-Meteo (clima), Yahoo Finanças (cotações), g1 e ge (notícias). A letra das músicas vem desligada; ligada, envia título e artista ao lrclib.net.

## Créditos

As cores de 18 temas e a ideia dos widgets vêm do [Solis](https://github.com/canraenn9/solis) (GPL-3.0). O código do Prisma é próprio. O visual foi inspirado no projeto Refract.
