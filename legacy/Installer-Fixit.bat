@echo off
setlocal EnableExtensions
:: ============================================================================
::  Installer-Fixit.bat - installe Fixit sur un poste
::    - copie fixit.bat, packet_handler.bat et l'icone dans C:\ProgramData\Fixit
::    - cree deux raccourcis sur le Bureau (tous les utilisateurs), lances en administrateur
::  Utilisation : Installer-Fixit.bat [-U] [-Y]
::    -U  desinstalle (supprime les raccourcis et le dossier, le journal est conserve)
::    -Y  silencieux : pas de pause (UAC non propose, lancer deja en administrateur)
::  Garder ce fichier en ASCII.
:: ============================================================================
set "MODE=I"
set "SILENT=0"
set "RC=0"
set "LOGTAG=installateur"
set "LOGFILE=%SystemDrive%\@Arobase-Fixit.log"
set "DEST=%ProgramData%\Fixit"
set "DESK=%PUBLIC%\Desktop"
set "SRC=%~dp0cli"

:parse
if "%~1"=="" goto :parsed
if /i "%~1"=="-U" set "MODE=U"
if /i "%~1"=="-Y" set "SILENT=1"
shift
goto :parse
:parsed

net session >nul 2>&1
if errorlevel 1 (
    if "%SILENT%"=="1" (
        echo Droits administrateur manquants.
        exit /b 5
    )
    echo Demande des droits administrateur...
    powershell -NoProfile -Command "Start-Process -FilePath '%~f0' -ArgumentList '%*' -Verb RunAs"
    exit /b 0
)

if "%MODE%"=="U" goto :Uninstall

call :Log "INSTALLATION de Fixit depuis %SRC% vers %DEST%"
if not exist "%SRC%\fixit.bat" (
    echo Introuvable : %SRC%\fixit.bat. Lancez l'installateur depuis le dossier du depot.
    call :Log "ERREUR source introuvable %SRC%"
    set "RC=1"
    goto :End
)
if not exist "%DEST%" mkdir "%DEST%"
copy /y "%SRC%\fixit.bat" "%DEST%\" >> "%LOGFILE%" 2>&1
copy /y "%SRC%\packet_handler.bat" "%DEST%\" >> "%LOGFILE%" 2>&1
if exist "%~dp0fixit.ico" copy /y "%~dp0fixit.ico" "%DEST%\" >> "%LOGFILE%" 2>&1
call :Shortcut "%DESK%\Fixit.lnk" "%DEST%\fixit.bat" "Fixit - reparation et nettoyage Windows"
call :Shortcut "%DESK%\Fixit - Win Tools.lnk" "%DEST%\packet_handler.bat" "Fixit - reglages, services et applications"
if exist "%DESK%\Fixit.lnk" if exist "%DESK%\Fixit - Win Tools.lnk" (
    echo Fixit est installe dans %DEST%
    echo Deux raccourcis ont ete crees sur le Bureau : "Fixit" et "Fixit - Win Tools".
    call :Log "INSTALLATION terminee"
) else (
    echo ERREUR : les raccourcis n'ont pas pu etre crees.
    call :Log "ERREUR raccourcis non crees"
    set "RC=1"
)
goto :End

:Uninstall
call :Log "DESINSTALLATION de Fixit"
del /f /q "%DESK%\Fixit.lnk" "%DESK%\Fixit - Win Tools.lnk" >> "%LOGFILE%" 2>&1
del /f /q "%DEST%\fixit.bat" "%DEST%\packet_handler.bat" "%DEST%\fixit.ico" >> "%LOGFILE%" 2>&1
rmdir "%DEST%\sauvegardes" >nul 2>&1
rmdir "%DEST%" >nul 2>&1
echo Fixit est desinstalle. Le journal %LOGFILE% est conserve.
call :Log "DESINSTALLATION terminee"
goto :End

:End
if "%SILENT%"=="0" pause
endlocal & exit /b %RC%

:: %~1 = fichier .lnk, %~2 = cible, %~3 = description. Le raccourci est marque "Executer en tant qu'administrateur".
:Shortcut
    set "LNK=%~1"
    set "TGT=%~2"
    set "DSC=%~3"
    set "WD=%~dp2"
    set "ICO=%DEST%\fixit.ico"
    powershell -NoProfile -Command "$ws = New-Object -ComObject WScript.Shell; $s = $ws.CreateShortcut($env:LNK); $s.TargetPath = $env:TGT; $s.WorkingDirectory = $env:WD; $s.Description = $env:DSC; if (Test-Path $env:ICO) { $s.IconLocation = $env:ICO }; $s.Save(); $b = [IO.File]::ReadAllBytes($env:LNK); $b[0x15] = $b[0x15] -bor 0x20; [IO.File]::WriteAllBytes($env:LNK, $b)" >> "%LOGFILE%" 2>&1
    call :Log "Raccourci %~1 -> %~2 (code %errorlevel%)"
    goto :EOF

:Log
    set "LG_EL=%errorlevel%"
    setlocal EnableDelayedExpansion
    set "LG_MSG=%~1"
    set "LG_T=%time: =0%"
    >> "%LOGFILE%" echo(!date! !LG_T:~0,8! ^| %USERDOMAIN%\%USERNAME%@%COMPUTERNAME% ^| %LOGTAG% ^| !LG_MSG!
    endlocal & exit /b %LG_EL%
