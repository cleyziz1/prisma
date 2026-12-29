# Submitting Prisma to the Microsoft Store

[Português](ENVIO.md) · **English**

## 1. Account and name

1. Open an **individual** developer account at https://storedeveloper.microsoft.com. It is free and asks for an ID and a selfie.
2. In Partner Center, create an **MSIX** app and reserve the name. If "Prisma" is taken, use something like "Prisma Bar".
3. Under Product management, Product identity, copy the three values: `Package/Identity/Name`, `Package/Identity/Publisher` and `PublisherDisplayName`.

## 2. Package

```powershell
.\empacotar.ps1 -Nome "THE NAME" -Editor "CN=THE PUBLISHER" -Quem "THE DISPLAY NAME"
```

Upload `saida\Prisma-<version>.msix`. You don't need to sign it: the Store does. If the reserved name isn't "Prisma", also change the `DisplayName` values in `loja/AppxManifest.xml`.

## 3. Store page

- **Category**: Personalization. **Price**: free. **Logo**: `loja/logo-da-pagina-300.png`.
- **Privacy policy**: https://github.com/cleyziz1/prisma/blob/main/PRIVACY.md
- **Screenshots**: at least one, 1366 x 768 or larger, with nothing personal on screen.

**Description**

> Prisma replaces the Windows 11 taskbar with a capsule bar, with a dynamic island, launcher, widgets and pixel art pets.
>
> While it is open, it takes the place of the taskbar. When you exit, in Personalize, General, Quit, or uninstall it, the Windows taskbar comes back.
>
> - Four bar formats, and light and dark themes
> - Island with music, notifications and timer
> - Launcher on the Windows key and its own search
> - Weather, system, task widgets and more
> - Notes, calendar and workspaces
>
> No account, no ads and no telemetry. The interface is in English and Brazilian Portuguese; the news widgets are in Portuguese.

## 4. Certification notes

The text to paste, already in English, is in section 4 of [ENVIO.md](ENVIO.md).

## 5. The risk of rejection

Policy [10.2.8](https://learn.microsoft.com/windows/apps/publish/store-policies) asks for consent and supported methods to change Windows. Consent is given on the welcome screen, but Windows has no official way to hide the taskbar, and a reviewer may reject the app for that. The notes say all of this on purpose: hiding it from the reviewer could cost you the account.
