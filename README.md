# Prisma

Barra de tarefas, launcher e painéis para o Windows 11, escritos em Rust.

- Barra em cápsulas, com música, estado do PC e relógio; pode se esconder sozinha
- 108 widgets (relógios, clima, tarefas, timer, sistema, mercado, notícias...) e uma central que junta os principais
- 21 temas, inclusive com as cores do papel de parede
- Launcher na tecla Windows, com os aplicativos que você mais usa, configurações e galeria de widgets
- Pesquisa própria na lupa da barra e em Win+S: aplicativos, arquivos, ajustes do Windows e contas em um campo só
- Espaços: Win+Alt+1 a 9 abre um conjunto de programas, cada um no seu lugar; Win+Alt+0 traz a última sessão
- Arraste uma parte da barra para mudar a ordem
- Agenda por dia, cadernos com páginas, aviso de download em andamento e letra a partir dos seus arquivos .lrc
- Painéis com acabamento, contorno e cantos à escolha, ponteiro próprio e cinco estilos de Alt+Tab
- Código de verificação das notificações a um clique (desligado de fábrica; nada é gravado nem enviado)
- Volume por programa: role o mouse sobre o ícone de quem está tocando
- Alt+Tab, painel rápido, ilha dinâmica e organização de janelas em quatro desenhos (repita Ctrl+Alt+T)

## Compilar

Precisa do Rust com a ferramenta `stable-x86_64-pc-windows-gnu`.

```powershell
powershell -ExecutionPolicy Bypass -File .\compilar.ps1
```

O `prisma.exe` aparece nesta pasta. Se o Prisma estiver aberto, feche antes com `.\prisma.exe --sair`.

## Comandos

Com o Prisma aberto, `prisma.exe` aceita `--rapido`, `--organizar`, `--launcher`, `--config`, `--widgets`, `--central`, `--busca`, `--widget=clima` e `--sair`, entre outros.

## Arquivos pessoais

`prisma.cfg` (ajustes), `prisma-dados.txt` (tarefas, notas, cidade) e `prisma-espacos.txt` (espaços) ficam ao lado do executável e não entram no repositório.

## Internet

Só os widgets em uso consultam a internet: Open-Meteo (clima), Yahoo Finanças (cotações), g1 e ge (notícias).

## Créditos

As cores de 18 temas e a ideia dos widgets vêm do [Solis](https://github.com/canraenn9/solis) (GPL-3.0). O código do Prisma é próprio. O visual foi inspirado no projeto Refract.
