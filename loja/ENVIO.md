# Enviar o Prisma para a loja da Microsoft

**Português** · [English](ENVIO.en.md)

## 1. Conta e nome

1. Abra a conta de desenvolvedor **individual** em https://storedeveloper.microsoft.com. É grátis e pede um documento e uma selfie.
2. No Partner Center, crie um aplicativo do tipo **MSIX** e reserve o nome. Se "Prisma" já tiver dono, use algo como "Prisma Barra".
3. Em Gerenciamento do produto, Identidade do produto, copie os três valores: `Package/Identity/Name`, `Package/Identity/Publisher` e `PublisherDisplayName`.

## 2. Pacote

```powershell
.\empacotar.ps1 -Nome "O NOME" -Editor "CN=O EDITOR" -Quem "O NOME DE EXIBICAO"
```

Envie o `saida\Prisma-<versão>.msix`. Não precisa assinar: a loja assina. Se o nome reservado não for "Prisma", troque também os `DisplayName` em `loja/AppxManifest.xml`.

## 3. Página da loja

- **Categoria**: Personalização. **Preço**: grátis. **Logo**: `loja/logo-da-pagina-300.png`.
- **Política de privacidade**: https://github.com/cleyziz1/prisma/blob/main/PRIVACIDADE.md
- **Capturas**: pelo menos uma, de 1366 x 768 ou maior, sem nada pessoal na tela.

**Descrição**

> O Prisma troca a barra de tarefas do Windows 11 por uma barra em cápsulas, com ilha dinâmica, launcher, widgets e pets em pixel art.
>
> Enquanto está aberto, ele fica no lugar da barra de tarefas. Ao sair, em Personalizar, Geral, Sair, ou ao desinstalar, a barra do Windows volta.
>
> - Quatro formatos de barra e temas claros e escuros
> - Ilha com música, notificações e timer
> - Launcher na tecla Windows e pesquisa própria
> - Widgets de clima, sistema, tarefas e mais
> - Notas, agenda e espaços de trabalho
>
> Sem conta, sem anúncios e sem telemetria.

## 4. Notas para a certificação

Cole em inglês:

> Prisma is a desktop customization app (Win32, Rust). While it is running it shows its own bar in place of the Windows taskbar.
>
> User consent: on first launch, before anything changes, a welcome window explains that Prisma takes the place of the taskbar while open and that the taskbar returns on exit. Nothing is changed if the user closes that window.
>
> How to exit: open Personalizar (Customize), Geral (General), Sair (Exit). The Windows taskbar is restored on exit, after a crash and on uninstall.
>
> runFullTrust: needed because this is a Win32 app that draws its own windows, lists and switches open windows, registers global hotkeys and hides the taskbar window while running. It never asks for elevation and installs no driver or service.
>
> userNotificationListener: shows the user's notifications inside the app's island. Windows asks for permission; notifications are kept in memory only and never sent.
>
> Startup: the startup task is disabled by default and only enabled by the user.
>
> Updates: the Store package does not download or replace code; updates come only from the Store.

## 5. O risco de recusa

A regra [10.2.8](https://learn.microsoft.com/windows/apps/publish/store-policies) pede consentimento e métodos suportados para mudar o Windows. O consentimento está nas boas-vindas, mas o Windows não oferece um jeito oficial de esconder a barra de tarefas, e quem analisa pode recusar por isso. As notas acima contam tudo de propósito: esconder do analista poderia custar a conta.
