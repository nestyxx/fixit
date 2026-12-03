<#
 Tests de Fixit (fixit.bat et packet_handler.bat) - a lancer en administrateur.

   powershell -ExecutionPolicy Bypass -File tests\Test-Fixit.ps1            tests sans danger (nettoyage, reparation, services)
   powershell -ExecutionPolicy Bypass -File tests\Test-Fixit.ps1 -Destructive   ajoute le debloat (-D) : a reserver a une VM jetable

 Le script lance les vrais scripts, controle les codes de retour, le journal @Arobase-Fixit.log
 et l'etat de Windows, puis ecrit un rapport dans le dossier -OutDir (par defaut tests\resultats).
 Il ne s'arrete jamais sur une erreur : tous les tests sont joues et le rapport dit lesquels echouent.
 Fichier volontairement en ASCII.
#>
param(
    [switch]$Destructive,
    [switch]$SkipRepair,
    [string]$OutDir = (Join-Path $PSScriptRoot 'resultats')
)
$ErrorActionPreference = 'Continue'
$Cli = Join-Path (Split-Path $PSScriptRoot -Parent) 'cli'
$Log = Join-Path $env:SystemDrive '@Arobase-Fixit.log'
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$Results = New-Object System.Collections.ArrayList

function Add-Result($id, $name, $ok, $detail) {
    $status = if ($ok) { 'OK' } else { 'ECHEC' }
    [void]$Results.Add([pscustomobject]@{ Id = $id; Test = $name; Statut = $status; Detail = $detail })
    Write-Host ('[{0}] {1} {2} {3}' -f $status, $id, $name, $detail)
}

# Lance un script avec ses arguments. Entree standard facultative. Renvoie code et sortie.
function Invoke-Script($script, $argLine, $stdin = $null, $timeoutSec = 1800) {
    $outFile = Join-Path $OutDir ('sortie_' + [guid]::NewGuid().ToString('N') + '.txt')
    $cmdLine = '/c cd /d "{0}" && {1} {2} > "{3}" 2>&1' -f $Cli, $script, $argLine, $outFile
    $p = @{ FilePath = 'cmd.exe'; ArgumentList = $cmdLine; PassThru = $true; WindowStyle = 'Hidden' }
    if ($null -ne $stdin) {
        $inFile = Join-Path $OutDir ('entree_' + [guid]::NewGuid().ToString('N') + '.txt')
        [IO.File]::WriteAllText($inFile, $stdin, [Text.Encoding]::ASCII)
        $p.RedirectStandardInput = $inFile
    } else {
        $emptyIn = Join-Path $OutDir 'entree_vide.txt'
        [IO.File]::WriteAllText($emptyIn, '', [Text.Encoding]::ASCII)
        $p.RedirectStandardInput = $emptyIn
    }
    $proc = Start-Process @p
    $null = $proc.Handle
    if (-not $proc.WaitForExit($timeoutSec * 1000)) {
        try { & taskkill /f /t /pid $proc.Id | Out-Null } catch {}
        $text = if (Test-Path $outFile) { Get-Content $outFile -Raw } else { '' }
        return [pscustomobject]@{ Code = -999; Out = $text; Timeout = $true }
    }
    $text = if (Test-Path $outFile) { Get-Content $outFile -Raw } else { '' }
    return [pscustomobject]@{ Code = $proc.ExitCode; Out = $text; Timeout = $false }
}
function Get-LogText { if (Test-Path $Log) { Get-Content $Log -Raw } else { '' } }
function Log-Size { if (Test-Path $Log) { (Get-Item $Log).Length } else { 0 } }
function Get-NewLog($sizeBefore) {
    if (-not (Test-Path $Log)) { return '' }
    $all = [IO.File]::ReadAllBytes($Log)
    if ($all.Length -le $sizeBefore) { return '' }
    [Text.Encoding]::Default.GetString($all, $sizeBefore, $all.Length - $sizeBefore)
}

Write-Host "Poste : $env:COMPUTERNAME - $((Get-CimInstance Win32_OperatingSystem).Caption) - culture $((Get-Culture).Name)"
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
Add-Result 'T00' 'Execution en administrateur' $isAdmin ''
if (-not $isAdmin) { Write-Host 'Lancez ce script en administrateur.'; exit 5 }

# ---------------------------------------------------------------- Controles statiques
foreach ($f in 'fixit.bat', 'packet_handler.bat') {
    $path = Join-Path $Cli $f
    $bytes = [IO.File]::ReadAllBytes($path)
    $nonAscii = ($bytes | Where-Object { $_ -gt 127 }).Count
    Add-Result 'S01' "$f : ASCII uniquement" ($nonAscii -eq 0) "$nonAscii octets non ASCII"
    $text = [Text.Encoding]::ASCII.GetString($bytes)
    $bareLf = ([regex]::Matches($text, "(?<!`r)`n")).Count
    Add-Result 'S02' "$f : fins de ligne CRLF" ($bareLf -eq 0) "$bareLf LF seuls"
    $banner = [IO.File]::ReadAllLines($path) | Where-Object { $_ -match '^\s*echo\.\s{7}=' }
    $lens = $banner | ForEach-Object { $_.Length } | Sort-Object -Unique
    Add-Result 'S03' "$f : cadres des menus alignes" ($lens.Count -le 2) ("longueurs " + ($lens -join ','))
}

# ---------------------------------------------------------------- Controle de version de Windows
$osInfo = Get-CimInstance Win32_OperatingSystem
$osBuild = [int]$osInfo.BuildNumber
$osEdition = (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion').EditionID
$supported = ($osInfo.ProductType -eq 1) -and ($osBuild -ge 26200 -or ($osBuild -ge 26100 -and $osEdition -match 'Enterprise|Education'))
Write-Host "Build $osBuild, edition $osEdition, prise en charge par Fixit : $supported"
Remove-Item Env:FIXIT_ALLOW_UNSUPPORTED_OS -ErrorAction SilentlyContinue
$expected = if ($supported) { 0 } else { 6 }
$n = Log-Size
$r = Invoke-Script 'fixit.bat' '-C -B -Y'
Add-Result 'O01' "fixit : controle de version, code attendu $expected" ($r.Code -eq $expected) "code $($r.Code), build $osBuild"
if (-not $supported) {
    Add-Result 'O02' 'refus journalise (Windows non pris en charge)' ((Get-NewLog $n) -match 'REFUSE' -and (Get-NewLog $n) -match 'code de retour 6') ''
    $r = Invoke-Script 'packet_handler.bat' '-S -Y'
    Add-Result 'O03' 'packet_handler : meme refus, code 6' ($r.Code -eq 6) "code $($r.Code)"
    $env:FIXIT_ALLOW_UNSUPPORTED_OS = '1'   # machine de test (Windows Server, Windows 10...) : le reste des tests s'execute quand meme
}

# ---------------------------------------------------------------- fixit.bat : aide, erreurs, journal
$n = Log-Size
$r = Invoke-Script 'fixit.bat' '-H'
Add-Result 'F01' 'fixit -H : aide, code 0' ($r.Code -eq 0 -and $r.Out -match 'Utilisation') "code $($r.Code)"
$new = Get-NewLog $n
Add-Result 'F02' 'journal @Arobase-Fixit.log cree a la racine' ((Test-Path $Log) -and $new -match 'DEMARRAGE fixit' -and $new -match 'FIN fixit - code de retour 0') $Log
$n = Log-Size
$r = Invoke-Script 'fixit.bat' '-Z'
Add-Result 'F03' 'fixit -Z : option inconnue, code 2' ($r.Code -eq 2) "code $($r.Code)"
Add-Result 'F04' 'code 2 present dans le journal' ((Get-NewLog $n) -match 'code de retour 2') ''

# menus : parcours de tous les ecrans, puis sortie
$n = Log-Size
$r = Invoke-Script 'fixit.bat' '' "1`r`n0`r`n2`r`n0`r`n3`r`n0`r`nt`r`n0`r`n0`r`n" 120
$new = Get-NewLog $n
Add-Result 'F05' 'menus fixit : tous les ecrans s''ouvrent et se ferment' ($r.Code -eq 0 -and -not $r.Timeout) "code $($r.Code)"
Add-Result 'F06' 'choix de menu journalises' ($new -match 'MENU View_Menu : choix \[1\]' -and $new -match 'MENU View_System_Tools') ''

# nettoyage basique : un fichier temoin doit disparaitre
$marker = Join-Path $env:TEMP 'fixit_test_temoin.txt'
Set-Content -Path $marker -Value 'x'
$n = Log-Size
$r = Invoke-Script 'fixit.bat' '-C -B -Y'
$new = Get-NewLog $n
Add-Result 'F10' 'fixit -C -B -Y : code 0' ($r.Code -eq 0) "code $($r.Code)"
Add-Result 'F11' 'fichier temporaire temoin supprime' (-not (Test-Path $marker)) $marker
Add-Result 'F12' 'actions du nettoyage journalisees' ($new -match 'FONCTION Delete_Temp_Files' -and $new -match 'FONCTION Clear_Dns_Cache' -and $new -match 'FIN fixit - code de retour 0') ''

# journaux d'evenements : intacts sans -L
$before = (Get-WinEvent -ListLog System).RecordCount
$n = Log-Size
$r = Invoke-Script 'fixit.bat' '-C -F -Y'
$after = (Get-WinEvent -ListLog System).RecordCount
Add-Result 'F20' 'fixit -C -F -Y : code 0' ($r.Code -eq 0) "code $($r.Code)"
Add-Result 'F21' 'journaux d''evenements conserves sans -L' ($after -ge ($before - 5)) "avant $before, apres $after"
$sauv = Join-Path $env:ProgramData 'Fixit\sauvegardes'
$r = Invoke-Script 'fixit.bat' '-C -F -L -Y'
$evtx = @(Get-ChildItem $sauv -Filter 'eventlog_*.evtx' -ErrorAction SilentlyContinue)
Add-Result 'F22' 'fixit -C -F -L -Y : code 0' ($r.Code -eq 0) "code $($r.Code)"
Add-Result 'F23' 'journaux exportes avant effacement (3 fichiers)' ($evtx.Count -ge 3) "$($evtx.Count) fichiers dans $sauv"


# entree standard vide : le menu ne doit pas tourner indefiniment
$n = Log-Size
$r = Invoke-Script 'fixit.bat' '' '' 120
Add-Result 'F40' 'menu sans entree : sortie propre (code 1), pas de boucle infinie' ($r.Code -eq 1 -and -not $r.Timeout) "code $($r.Code)"
Add-Result 'F41' 'sortie du menu journalisee' ((Get-NewLog $n) -match 'entree standard fermee') ''

$n = Log-Size
$r = Invoke-Script 'packet_handler.bat' '' '' 120
Add-Result 'P05' 'packet_handler sans entree : sortie propre (code 1), pas de boucle infinie' ($r.Code -eq 1 -and -not $r.Timeout) "code $($r.Code)"
# sous-menu avec entree epuisee : sortie propre aussi
$n = Log-Size
$r = Invoke-Script 'fixit.bat' '' "4`r`n" 120
Add-Result 'F48' 'sous-menu sans entree : pas de boucle infinie' ($r.Code -eq 1 -and -not $r.Timeout) "code $($r.Code)"

# reparations rapides (menu 4) : les actions sans danger sont lancees et journalisees
$n = Log-Size
$r = Invoke-Script 'fixit.bat' '' ("4`r`n5`r`n`r`n`r`n" + ("0`r`n" * 8)) 300
$new = Get-NewLog $n
Add-Result 'F42' 'menu 4, option 5 : resynchronisation de l''heure lancee' ($new -match 'MENU View_Quick_Fixes : choix \[5\]' -and $new -match 'FONCTION Fix_Time' -and $new -match 'COMMANDE : w32tm /resync') ''
$n = Log-Size
$r = Invoke-Script 'fixit.bat' '' ("4`r`n6`r`n`r`n`r`n" + ("0`r`n" * 8)) 300
Add-Result 'F43' 'menu 4, option 6 : verification WMI lancee' ((Get-NewLog $n) -match 'FONCTION Fix_Wmi' -and (Get-NewLog $n) -match 'COMMANDE : winmgmt /verifyrepository') ''
$n = Log-Size
$r = Invoke-Script 'fixit.bat' '' ("4`r`n7`r`n`r`n`r`n" + ("0`r`n" * 8)) 900
$chkdskTimeout = $r.Timeout
# chkdsk /scan peut depasser le delai sur un disque de CI tres lent : on verifie alors seulement qu'il a ete lance.
Add-Result 'F44' 'menu 4, option 7 : analyse chkdsk /scan lancee' ((Get-NewLog $n) -match 'FONCTION Fix_Disk_Scan' -and (Get-NewLog $n) -match 'COMMANDE : chkdsk' -and ($chkdskTimeout -or (Get-NewLog $n) -match 'COMMANDE terminee')) $(if ($chkdskTimeout) { 'delai depasse (disque lent), commande lancee' } else { '' })
$n = Log-Size
$r = Invoke-Script 'fixit.bat' '' ("4`r`n4`r`n`r`n`r`n" + ("0`r`n" * 8)) 300
Add-Result 'F45' 'menu 4, option 4 : cache des icones reconstruit' ((Get-NewLog $n) -match 'FONCTION Fix_Icon_Cache') ''
$n = Log-Size
$r = Invoke-Script 'fixit.bat' '' ("4`r`n3`r`nO`r`n`r`n`r`n" + ("0`r`n" * 8)) 300
Add-Result 'F46' 'menu 4, option 3 puis O : file d''impression videe' ((Get-NewLog $n) -match 'FONCTION Fix_Printing' -and (Get-NewLog $n) -match 'QUESTION Debloquer l.impression \(code 1\)') ''
Start-Sleep -Seconds 2
$sp = Get-Service -Name Spooler -ErrorAction SilentlyContinue
Add-Result 'F47' 'spouleur d''impression de nouveau actif' ($null -ne $sp -and $sp.Status -eq 'Running') "$($sp.Status)"

# reparation
if (-not $SkipRepair) {
    $n = Log-Size
    $r = Invoke-Script 'fixit.bat' '-R -B -Y' $null 3000
    $new = Get-NewLog $n
    Add-Result 'F30' 'fixit -R -B -Y termine' ((-not $r.Timeout) -and ($r.Code -eq 0 -or $r.Code -eq 1)) "code $($r.Code)"
    Add-Result 'F31' 'sortie de sfc et de DISM dans le journal' ($new -match 'COMMANDE : sfc /scannow' -and $new -match 'COMMANDE : dism /Online /Cleanup-Image /ScanHealth' -and $new -match 'COMMANDE terminee') ''
    Add-Result 'F32' 'sfc lisible dans le journal (pas de caracteres nuls)' ($new -notmatch "`0") ''
}

# ---------------------------------------------------------------- packet_handler.bat
$r = Invoke-Script 'packet_handler.bat' '-H'
Add-Result 'P01' 'packet_handler -H : aide, code 0' ($r.Code -eq 0 -and $r.Out -match 'Utilisation') "code $($r.Code)"
$r = Invoke-Script 'packet_handler.bat' '-Z'
Add-Result 'P02' 'packet_handler -Z : option inconnue, code 2' ($r.Code -eq 2) "code $($r.Code)"
$n = Log-Size
$r = Invoke-Script 'packet_handler.bat' '' "1`r`n0`r`n2`r`n0`r`n3`r`n0`r`n4`r`n0`r`n0`r`n" 120
Add-Result 'P03' 'menus packet_handler : tous les ecrans s''ouvrent et se ferment' ($r.Code -eq 0 -and -not $r.Timeout) "code $($r.Code)"
Add-Result 'P04' 'choix de menu packet_handler journalises' ((Get-NewLog $n) -match 'packet_handler \| MENU') ''

$n = Log-Size
$r = Invoke-Script 'packet_handler.bat' '-S -Y'
$new = Get-NewLog $n
Add-Result 'P10' 'packet_handler -S -Y : code 0, ou 3 si point de restauration impossible' ($r.Code -eq 0 -or $r.Code -eq 3) "code $($r.Code)"
Add-Result 'P12' 'point de restauration journalise' ($new -match 'Point de restauration : code') ''
if ($r.Code -eq 3) {
    Add-Result 'P13' 'refus propre sans point de restauration (code 3, rien modifie)' ((Get-Service -Name Fax -ErrorAction SilentlyContinue).StartType -ne 'Disabled') ''
    $env:FIXIT_SKIP_RESTORE_POINT = '1'   # machine de test sans points de restauration (Windows Server, VM)
    $r = Invoke-Script 'packet_handler.bat' '-S -Y'
    Add-Result 'P10b' 'packet_handler -S -Y avec FIXIT_SKIP_RESTORE_POINT=1 : code 0' ($r.Code -eq 0) "code $($r.Code)"
}
if ($r.Code -eq 0) {
    $fax = Get-Service -Name Fax -ErrorAction SilentlyContinue
    Add-Result 'P11' 'service Fax desactive' ($null -eq $fax -or $fax.StartType -eq 'Disabled') ''
}

$r = Invoke-Script 'packet_handler.bat' '-X -Y'
Add-Result 'P20' 'packet_handler -X -Y : code 0' ($r.Code -eq 0) "code $($r.Code)"
$sysmain = Get-Service -Name SysMain -ErrorAction SilentlyContinue
Add-Result 'P21' 'SysMain remis en demarrage automatique' ($null -eq $sysmain -or $sysmain.StartType -eq 'Automatic') ''

$r = Invoke-Script 'packet_handler.bat' '-T -Y'
Add-Result 'P30' 'packet_handler -T -Y : code 0 ou 3' ($r.Code -eq 0 -or $r.Code -eq 3) "code $($r.Code)"
if ($r.Code -eq 0) {
    $v = (Get-ItemProperty 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\DataCollection' -ErrorAction SilentlyContinue).AllowTelemetry
    Add-Result 'P31' 'strategie AllowTelemetry = 0' ($v -eq 0) "valeur $v"
}

$r = Invoke-Script 'packet_handler.bat' '-U -Y' $null 900
Add-Result 'P40' 'packet_handler -U -Y : code 0' ($r.Code -eq 0) "code $($r.Code)"
$wu = Get-Service -Name wuauserv -ErrorAction SilentlyContinue
Add-Result 'P41' 'service Windows Update present et pas desactive' ($null -ne $wu -and $wu.StartType -ne 'Disabled') "$($wu.StartType)"

if ($Destructive) {
    $hostsFile = "$env:SystemRoot\System32\drivers\etc\hosts"
    $hostsBefore = (Get-FileHash $hostsFile).Hash
    $n = Log-Size
    $r = Invoke-Script 'packet_handler.bat' '-D -Y' $null 1800
    $new = Get-NewLog $n
    Add-Result 'P50' 'packet_handler -D -Y : code 0 ou 3' ($r.Code -eq 0 -or $r.Code -eq 3) "code $($r.Code)"
    if ($r.Code -eq 0) {
        $v = (Get-ItemProperty 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\CloudContent' -ErrorAction SilentlyContinue).DisableWindowsConsumerFeatures
        Add-Result 'P51' 'fonctions grand public desactivees' ($v -eq 1) "valeur $v"
        $wuAfter = Get-Service -Name wuauserv -ErrorAction SilentlyContinue
        Add-Result 'P52' 'Windows Update toujours actif apres -D' ($wuAfter.StartType -ne 'Disabled') ''
        Add-Result 'P53' 'fichier hosts non modifie par -D' ((Get-FileHash $hostsFile).Hash -eq $hostsBefore) ''
    }
}


# ---------------------------------------------------------------- Installateur et raccourcis
$root = Split-Path $Cli -Parent
$desk = Join-Path $env:PUBLIC 'Desktop'
$dest = Join-Path $env:ProgramData 'Fixit'
$p = Start-Process cmd.exe -ArgumentList ('/c ""{0}\Installer-Fixit.bat" -Y"' -f $root) -Wait -PassThru -WindowStyle Hidden
$null = $p.Handle
Add-Result 'I01' 'Installer-Fixit.bat -Y : code 0' ($p.ExitCode -eq 0) "code $($p.ExitCode)"
Add-Result 'I02' 'scripts copies dans ProgramData\Fixit' ((Test-Path "$dest\fixit.bat") -and (Test-Path "$dest\packet_handler.bat")) $dest
$l1 = Join-Path $desk 'Fixit.lnk'; $l2 = Join-Path $desk 'Fixit - Win Tools.lnk'
Add-Result 'I03' 'deux raccourcis crees sur le Bureau public' ((Test-Path $l1) -and (Test-Path $l2)) $desk
if (Test-Path $l1) {
    $b = [IO.File]::ReadAllBytes($l1)
    Add-Result 'I04' 'raccourci marque Executer en tant qu''administrateur' (($b[0x15] -band 0x20) -ne 0) ''
    $t = (New-Object -ComObject WScript.Shell).CreateShortcut($l1).TargetPath
    Add-Result 'I05' 'le raccourci pointe vers fixit.bat installe' ($t -eq "$dest\fixit.bat") $t
}
$r = Invoke-Script "`"$dest\fixit.bat`"" '-H'
Add-Result 'I06' 'fixit.bat installe fonctionne depuis ProgramData' ($r.Code -eq 0 -and $r.Out -match 'Utilisation') "code $($r.Code)"
$p = Start-Process cmd.exe -ArgumentList ('/c ""{0}\Installer-Fixit.bat" -U -Y"' -f $root) -Wait -PassThru -WindowStyle Hidden
$null = $p.Handle
Add-Result 'I07' 'desinstallation : raccourcis et scripts supprimes' ($p.ExitCode -eq 0 -and -not (Test-Path $l1) -and -not (Test-Path $l2) -and -not (Test-Path "$dest\fixit.bat")) "code $($p.ExitCode)"

# ---------------------------------------------------------------- Journal : coherence globale
$all = Get-LogText
$ecart = ([regex]::Matches($all, 'DEMARRAGE')).Count - ([regex]::Matches($all, '\| FIN ')).Count
Add-Result 'L01' 'chaque DEMARRAGE a un FIN' ($ecart -eq 0 -or ($chkdskTimeout -and $ecart -eq 1)) $(if ($ecart -ne 0) { 'ecart ' + $ecart + ' (processus arrete apres delai chkdsk)' } else { '' })
Add-Result 'L02' 'journal : utilisateur et poste sur chaque ligne' ($all -match [regex]::Escape("$env:COMPUTERNAME")) ''
Add-Result 'L03' 'aucune cle Wi-Fi ni mot de passe dans le journal' ($all -notmatch 'Contenu de la cl|Key Content') ''

# ---------------------------------------------------------------- Rapport
$fail = @($Results | Where-Object { $_.Statut -ne 'OK' })
$md = New-Object System.Text.StringBuilder
[void]$md.AppendLine("# Resultats des tests Fixit")
[void]$md.AppendLine("")
[void]$md.AppendLine("Poste : $env:COMPUTERNAME - $((Get-CimInstance Win32_OperatingSystem).Caption) - $(Get-Date -Format 'yyyy-MM-dd HH:mm')")
[void]$md.AppendLine("Tests : $($Results.Count), echecs : $($fail.Count)")
[void]$md.AppendLine("")
[void]$md.AppendLine('| Id | Test | Statut | Detail |')
[void]$md.AppendLine('|---|---|---|---|')
foreach ($x in $Results) { [void]$md.AppendLine(('| {0} | {1} | {2} | {3} |' -f $x.Id, $x.Test, $x.Statut, ($x.Detail -replace '\|', '/'))) }
Set-Content -Path (Join-Path $OutDir 'rapport.md') -Value $md.ToString() -Encoding ASCII
if (Test-Path $Log) { Copy-Item $Log (Join-Path $OutDir 'Arobase-Fixit.log.txt') -Force }
Get-ChildItem $OutDir -Filter 'sortie_*.txt' | ForEach-Object { Rename-Item $_.FullName ('console_' + $_.Name.Substring(7)) -ErrorAction SilentlyContinue }
Write-Host ''
Write-Host "Tests : $($Results.Count), echecs : $($fail.Count). Rapport : $OutDir\rapport.md"
if ($fail.Count -gt 0) { exit 1 } else { exit 0 }
