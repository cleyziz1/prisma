# Monta o pacote do Prisma para a loja da Microsoft: saida\Prisma-<versao>.msix
# Os tres dados da identidade estao no Partner Center, em Gerenciamento do produto, Identidade do produto.
#   .\empacotar.ps1 -Nome "12345cleyziz1.Prisma" -Editor "CN=..." -Quem "cleyziz1"
param(
    [string]$Nome = 'cleyziz1.Prisma.Teste',
    [string]$Editor = 'CN=Prisma-Teste',
    [string]$Quem = 'cleyziz1',
    [string]$Ferramentas = '',
    [switch]$SemCompilar
)
$ErrorActionPreference = 'Stop'
$raiz = $PSScriptRoot
if (-not $SemCompilar) { & "$raiz\compilar.ps1"; if ($LASTEXITCODE -ne 0) { exit 1 } }
if (-not (Test-Path "$raiz\prisma.exe")) { 'Falta o prisma.exe: rode sem -SemCompilar.'; exit 1 }

# makeappx e makepri: do SDK do Windows, se instalado; senao, do pacote oficial da Microsoft no NuGet.
if (-not $Ferramentas) {
    $sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" -ErrorAction SilentlyContinue | Sort-Object FullName | Select-Object -Last 1
    if ($sdk) { $Ferramentas = $sdk.DirectoryName }
}
if (-not $Ferramentas) {
    $v = '10.0.28000.3231'
    $Ferramentas = "$env:TEMP\prisma-build\sdk-$v"
    if (-not (Test-Path "$Ferramentas\makeappx.exe")) {
        'Baixando as ferramentas de pacote da Microsoft (22 MB)...'
        New-Item -ItemType Directory -Force $Ferramentas | Out-Null
        $nupkg = "$Ferramentas\sdk.zip"
        $ProgressPreference = 'SilentlyContinue'
        Invoke-WebRequest "https://api.nuget.org/v3-flatcontainer/microsoft.windows.sdk.buildtools/$v/microsoft.windows.sdk.buildtools.$v.nupkg" -OutFile $nupkg -UseBasicParsing
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $zip = [IO.Compression.ZipFile]::OpenRead($nupkg)
        foreach ($e in $zip.Entries) {
            if ($e.FullName -match '^bin/[^/]+/x64/(makeappx\.exe|makepri\.exe|mrmsupport\.dll|appxpackaging\.dll|opcservices\.dll|Microsoft\.Windows\.Build\.Appx\.\w+\.dll\.manifest)$') {
                [IO.Compression.ZipFileExtensions]::ExtractToFile($e, "$Ferramentas\$($e.Name)", $true)
            }
        }
        $zip.Dispose()
        Remove-Item $nupkg
    }
}
foreach ($f in 'makeappx.exe', 'makepri.exe') {
    $a = Get-AuthenticodeSignature "$Ferramentas\$f"
    if ($a.Status -ne 'Valid' -or $a.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') { "$f nao tem a assinatura da Microsoft."; exit 1 }
}

$versao = [regex]::Match((Get-Content "$raiz\Cargo.toml" -Raw), '(?m)^version = "([\d.]+)"').Groups[1].Value
$saida = "$raiz\saida"
$pasta = "$saida\pacote"
if (Test-Path $pasta) { Remove-Item $pasta -Recurse -Force }
New-Item -ItemType Directory -Force "$pasta\imagens" | Out-Null
Copy-Item "$raiz\prisma.exe" $pasta
Copy-Item "$raiz\loja\imagens\*.png" "$pasta\imagens"
$x = [IO.File]::ReadAllText("$raiz\loja\AppxManifest.xml")
$limpo = { param($s) [Security.SecurityElement]::Escape($s) }
$x = $x.Replace('@NOME@', (& $limpo $Nome)).Replace('@EDITOR@', (& $limpo $Editor)).Replace('@QUEM@', (& $limpo $Quem)).Replace('@VERSAO@', "$versao.0")
[IO.File]::WriteAllText("$pasta\AppxManifest.xml", $x)

# O indice das imagens: diz ao Windows qual usar em cada tamanho de tela.
& "$Ferramentas\makepri.exe" createconfig /cf "$saida\pri.xml" /dq pt-BR /pv 10.0.0 /o | Out-Null
if ($LASTEXITCODE -ne 0) { 'O makepri falhou na configuracao.'; exit 1 }
# Um pacote so, com todos os tamanhos: sem isto, os de tela ampliada iriam para um pacote a parte.
[IO.File]::WriteAllText("$saida\pri.xml", ([IO.File]::ReadAllText("$saida\pri.xml") -replace '(?s)<packaging>.*?</packaging>', ''))
& "$Ferramentas\makepri.exe" new /pr $pasta /cf "$saida\pri.xml" /mn "$pasta\AppxManifest.xml" /of "$pasta\resources.pri" /o | Out-Null
if ($LASTEXITCODE -ne 0) { 'O makepri falhou no indice.'; exit 1 }
$msix = "$saida\Prisma-$versao.msix"
& "$Ferramentas\makeappx.exe" pack /d $pasta /p $msix /o | Select-Object -Last 3
if ($LASTEXITCODE -ne 0) { 'O makeappx recusou o pacote.'; exit 1 }
"Pronto: $msix"
if ($Editor -eq 'CN=Prisma-Teste') { 'Este e um pacote de teste. Para enviar a loja, passe -Nome, -Editor e -Quem.' }
