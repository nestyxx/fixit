@echo off
setlocal EnableExtensions
:: ============================================================================
::  FixIt packet_handler (Win Tools) - raccourcis systeme, services, reglages,
::  paquets et debloat.
::  Projet d'origine : Ec-25/FixIt (MIT). Ce fork est maintenu en interne.
::  Voir CHANGELOG.md pour la liste des modifications. Garder ce fichier en ASCII.
:: ============================================================================
set "PH_VERSION=1.2.0"
set "MODE="
set "SILENT=0"
set "FORCE=0"
set "RC=0"
set "restorePoint=0"
set "GUARD_OK=1"
set "RP_OK=1"

:: Controle des droits administrateur
net session >nul 2>&1
if errorlevel 1 (
    color 4f
    title Win Tools necessite les droits ADMINISTRATEUR
    echo Le script n'est pas execute avec les droits administrateur.
    echo Veuillez lancer le script en tant qu'administrateur.
    if "%~1"=="" pause
    exit /b 5
)

:: Journaux dans un emplacement fixe et inscriptible
set "LOGDIR=%ProgramData%\FixIt\logs"
if not exist "%LOGDIR%" mkdir "%LOGDIR%" >nul 2>&1
set "STAMP=run"
for /f "delims=" %%i in ('powershell -NoProfile -Command "Get-Date -Format yyyy-MM-dd_HH-mm-ss" 2^>nul') do set "STAMP=%%i"
set "LOGFILE=%LOGDIR%\packet_handler_%STAMP%.log"
echo packet_handler %PH_VERSION% demarre %STAMP% >> "%LOGFILE%" 2>&1

:: ---------------------------------------------------------------------------
:: Options, dans n'importe quel ordre
:: ---------------------------------------------------------------------------
:parse_args
if "%~1"=="" goto :args_done
set "ARG_OK=0"
if /i "%~1"=="-H"      (set "MODE=H" & set "ARG_OK=1")
if /i "%~1"=="-help"   (set "MODE=H" & set "ARG_OK=1")
if /i "%~1"=="/?"      (set "MODE=H" & set "ARG_OK=1")
if /i "%~1"=="-D"      (set "MODE=D" & set "ARG_OK=1")
if /i "%~1"=="-S"      (set "MODE=S" & set "ARG_OK=1")
if /i "%~1"=="-T"      (set "MODE=T" & set "ARG_OK=1")
if /i "%~1"=="-U"      (set "MODE=U" & set "ARG_OK=1")
if /i "%~1"=="-X"      (set "MODE=X" & set "ARG_OK=1")
if /i "%~1"=="-M"      (set "MODE=M" & set "ARG_OK=1")
if /i "%~1"=="-Y"      (set "SILENT=1" & set "ARG_OK=1")
if /i "%~1"=="-FORCE"  (set "FORCE=1" & set "ARG_OK=1")
if "%ARG_OK%"=="0" (
    echo option "%~1" non reconnue
    set "MODE=H"
    set "RC=2"
)
shift
goto :parse_args

:args_done
if "%MODE%"=="H" goto :Help
if "%MODE%"=="D" goto :Run_Debloat
if "%MODE%"=="S" goto :Run_Services
if "%MODE%"=="T" goto :Run_Telemetry
if "%MODE%"=="U" goto :Run_UpdateReset
if "%MODE%"=="X" goto :Run_ServicesRestore
if "%MODE%"=="M" goto :Run_MRT
goto :menu_init

:Run_Debloat
call :Do_Debloat
goto :Finish

:Run_Services
call :Do_Services
goto :Finish

:Run_Telemetry
call :Do_Telemetry
goto :Finish

:Run_UpdateReset
call :Do_UpdateReset
goto :Finish

:Run_ServicesRestore
call :Do_ServicesRestore
goto :Finish

:Run_MRT
mrt
goto :ExitNow

:Help
    echo Win Tools (packet_handler) %PH_VERSION%
    echo Utilisation : packet_handler.bat [-H] [-D ^| -S ^| -T ^| -U ^| -X ^| -M] [-Y] [-FORCE]
    echo.
    echo Options en ligne de commande :
    echo   -H      Affiche cette aide.
    echo   -D      Debloat : supprime les applications preinstallees et quelques fonctions grand public.
    echo   -S      Desactive une courte liste de services inutiles.
    echo   -T      Desactive la telemetrie par strategie et par services.
    echo   -U      Repare Windows Update ^(reinitialise les composants, retire les blocages des anciennes versions^).
    echo   -X      Restaure le demarrage par defaut des services desactives par les anciennes versions.
    echo   -M      Ouvre l'outil de suppression de logiciels malveillants Microsoft.
    echo   -Y      Silencieux : aucune confirmation ni pause.
    echo   -FORCE  Autorise -D sur un poste joint a un domaine ou a Entra ID.
    echo.
    echo Codes de retour : 0 ok, 2 option inconnue, 3 point de restauration impossible, 4 refuse sur poste gere, 5 pas administrateur.
    echo Journaux : %LOGDIR%
    goto :ExitNow

:Finish
    if "%SILENT%"=="0" pause
    goto :ExitNow

:ExitNow
    endlocal & exit /b %RC%

:: ---------------------------------------------------------------------------
:: Fonctions communes
:: ---------------------------------------------------------------------------
:Guard_Managed
    :: Refuse les changements risques sur un poste de domaine ou Entra ID sans -FORCE
    set "GUARD_OK=1"
    if "%FORCE%"=="1" goto :EOF
    set "MANAGED="
    powershell -NoProfile -Command "if ((Get-CimInstance Win32_ComputerSystem).PartOfDomain) { exit 1 } else { exit 0 }" >nul 2>&1
    if errorlevel 1 set "MANAGED=un domaine"
    dsregcmd /status 2>nul | findstr /i /c:"AzureAdJoined : YES" >nul && set "MANAGED=Entra ID"
    if defined MANAGED (
        echo REFUSE : ce poste est gere, joint a %MANAGED%.
        echo Les strategies de l'organisation gerent ces reglages. Utilisez -FORCE pour passer outre.
        set "GUARD_OK=0"
        set "RC=4"
    )
    goto :EOF

:Restore_Point
    set "RP_OK=1"
    if "%restorePoint%"=="1" goto :EOF
    echo Creation d'un point de restauration...
    reg add "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore" /v SystemRestorePointCreationFrequency /t REG_DWORD /d 0 /f >nul 2>&1
    powershell -NoProfile -Command "try { Enable-ComputerRestore -Drive ($env:SystemDrive + '\'); Checkpoint-Computer -Description 'FixIt packet_handler' -RestorePointType MODIFY_SETTINGS -ErrorAction Stop; exit 0 } catch { Write-Host $_.Exception.Message; exit 1 }"
    set "RP_RC=%errorlevel%"
    reg delete "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore" /v SystemRestorePointCreationFrequency /f >nul 2>&1
    if "%RP_RC%"=="0" (
        set "restorePoint=1"
        goto :EOF
    )
    echo ATTENTION : le point de restauration n'a pas pu etre cree.
    if "%SILENT%"=="1" (
        set "RP_OK=0"
        set "RC=3"
        goto :EOF
    )
    choice /c ON /m "Continuer SANS point de restauration"
    if errorlevel 2 (set "RP_OK=0") else (set "restorePoint=1")
    goto :EOF

:Disable_Service
    echo Desactivation du service %~1
    sc config "%~1" start= disabled >> "%LOGFILE%" 2>&1
    sc stop "%~1" >> "%LOGFILE%" 2>&1
    goto :EOF

:Set_Start
    :: %~1 = service, %~2 = auto, demand, delayed-auto ou disabled
    sc config "%~1" start= %~2 >> "%LOGFILE%" 2>&1
    goto :EOF

:Restart_Explorer
    taskkill /f /im explorer.exe >nul 2>&1
    start explorer.exe
    goto :EOF

:: ---------------------------------------------------------------------------
:: Actions
:: ---------------------------------------------------------------------------
:Do_Services
    :: Liste courte et peu risquee. Volontairement non touches : Netlogon, BITS, SysMain, defragsvc,
    :: TapiSrv, BDESVC, CertPropSvc, RmSvc, PcaSvc, WbioSrvc, SharedAccess.
    call :Restore_Point
    if "%RP_OK%"=="0" goto :EOF
    for %%S in (Fax MapsBroker SNMPTRAP RemoteRegistry DiagTrack dmwappushservice) do call :Disable_Service %%S
    echo Termine.
    goto :EOF

:Do_Xbox
    call :Restore_Point
    if "%RP_OK%"=="0" goto :EOF
    for %%S in (XblGameSave XboxNetApiSvc XboxGipSvc) do call :Disable_Service %%S
    echo Termine.
    goto :EOF

:Do_Telemetry
    call :Restore_Point
    if "%RP_OK%"=="0" goto :EOF
    reg add "HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection" /v AllowTelemetry /t REG_DWORD /d 0 /f
    call :Disable_Service DiagTrack
    call :Disable_Service dmwappushservice
    echo Strategie de telemetrie mise a 0. Note : les editions Pro traitent 0 comme le niveau Requis.
    goto :EOF

:Do_UpdateReset
    echo Suppression des blocages de mise a jour poses par les anciennes versions de FixIt...
    for %%K in ("HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU" "HKLM\SOFTWARE\Wow6432Node\Policies\Microsoft\Windows\WindowsUpdate\AU") do (
        reg delete %%K /v NoAutoUpdate /f >nul 2>&1
        reg delete %%K /v AUOptions /f >nul 2>&1
        reg delete %%K /v ScheduledInstallDay /f >nul 2>&1
        reg delete %%K /v ScheduledInstallTime /f >nul 2>&1
    )
    :: *S-1-1-0 est le SID du groupe Tout le monde, valable dans toutes les langues de Windows
    icacls "%WinDir%\System32\MusNotification.exe" /remove:d *S-1-1-0 >> "%LOGFILE%" 2>&1
    icacls "%WinDir%\System32\MusNotificationUx.exe" /remove:d *S-1-1-0 >> "%LOGFILE%" 2>&1
    icacls "%WinDir%\System32\MusNotification.exe" /setowner "NT SERVICE\TrustedInstaller" >> "%LOGFILE%" 2>&1
    icacls "%WinDir%\System32\MusNotificationUx.exe" /setowner "NT SERVICE\TrustedInstaller" >> "%LOGFILE%" 2>&1
    call :Set_Start BITS demand
    call :Set_Start wuauserv demand
    echo Reinitialisation des composants Windows Update...
    for %%S in (wuauserv cryptsvc bits msiserver) do net stop %%S /y >> "%LOGFILE%" 2>&1
    if exist "%SystemRoot%\SoftwareDistribution.old" rd /s /q "%SystemRoot%\SoftwareDistribution.old" >> "%LOGFILE%" 2>&1
    if exist "%SystemRoot%\System32\catroot2.old" rd /s /q "%SystemRoot%\System32\catroot2.old" >> "%LOGFILE%" 2>&1
    if exist "%SystemRoot%\SoftwareDistribution" ren "%SystemRoot%\SoftwareDistribution" SoftwareDistribution.old >> "%LOGFILE%" 2>&1
    if exist "%SystemRoot%\System32\catroot2" ren "%SystemRoot%\System32\catroot2" catroot2.old >> "%LOGFILE%" 2>&1
    for %%S in (cryptsvc bits wuauserv msiserver) do net start %%S >> "%LOGFILE%" 2>&1
    echo Composants Windows Update reinitialises. Recherchez les mises a jour dans Windows Update.
    goto :EOF

:Do_ServicesRestore
    echo Restauration du demarrage par defaut des services desactives par les anciennes versions...
    call :Set_Start defragsvc demand
    call :Set_Start SysMain auto
    call :Set_Start TapiSrv demand
    call :Set_Start PcaSvc auto
    call :Set_Start BDESVC demand
    call :Set_Start CertPropSvc demand
    call :Set_Start BITS demand
    call :Set_Start RmSvc auto
    call :Set_Start SharedAccess demand
    call :Set_Start WbioSrvc demand
    call :Set_Start TrkWks auto
    powershell -NoProfile -Command "if ((Get-CimInstance Win32_ComputerSystem).PartOfDomain) { exit 1 } else { exit 0 }" >nul 2>&1
    if errorlevel 1 (call :Set_Start Netlogon auto) else (call :Set_Start Netlogon demand)
    for %%S in (SysMain PcaSvc RmSvc TrkWks) do sc start %%S >> "%LOGFILE%" 2>&1
    echo Termine. Valeurs par defaut des editions client de Windows 10 et 11. Redemarrez le poste.
    goto :EOF

:Do_Debloat
    call :Guard_Managed
    if "%GUARD_OK%"=="0" goto :EOF
    echo.
    echo L'option Debloat supprime les applications Windows preinstallees pour TOUS les utilisateurs et desactive
    echo les fonctions grand public. Elle NE desactive PAS Windows Update, NE modifie PAS le fichier hosts,
    echo N'ajoute PAS de regles de pare-feu et NE supprime PAS OneDrive.
    echo Les applications supprimees se restaurent avec l'option 5 du menu Paquets ou depuis le Microsoft Store.
    echo N'eteignez pas l'ordinateur et ne fermez pas cette fenetre pendant l'execution.
    echo.
    if "%SILENT%"=="0" (
        choice /c ON /m "Etes-vous sur"
        if errorlevel 2 goto :EOF
    )
    call :Restore_Point
    if "%RP_OK%"=="0" goto :EOF

    echo Desinstallation des applications par defaut...
    :: Conserves volontairement : Capture d'ecran, Appareil photo, Enregistreur vocal, Alarmes, OneNote, Contacts,
    :: Courrier et Calendrier, Lien avec le telephone, Dolby Access et le gestionnaire de mots de passe Keeper.
    set "apps=Microsoft.549981C3F5F10 Microsoft.3DBuilder Microsoft.Appconnector Microsoft.BingFinance Microsoft.BingNews Microsoft.BingSports Microsoft.BingTranslator Microsoft.BingWeather Microsoft.BingFoodAndDrink Microsoft.BingHealthAndFitness Microsoft.BingTravel Microsoft.GamingServices Microsoft.MicrosoftOfficeHub Microsoft.MicrosoftPowerBIForWindows Microsoft.MicrosoftSolitaireCollection Microsoft.MinecraftUWP Microsoft.NetworkSpeedTest Microsoft.Print3D Microsoft.SkypeApp Microsoft.Wallet Microsoft.WindowsMaps Microsoft.WindowsPhone Microsoft.Xbox.TCUI Microsoft.XboxApp Microsoft.XboxGameOverlay Microsoft.XboxGamingOverlay Microsoft.XboxSpeechToTextOverlay Microsoft.ZuneMusic Microsoft.ZuneVideo Microsoft.CommsPhone Microsoft.ConnectivityStore Microsoft.GetHelp Microsoft.Getstarted Microsoft.Messaging Microsoft.Office.Sway Microsoft.OneConnect Microsoft.WindowsFeedbackHub Microsoft.Microsoft3DViewer Microsoft.WindowsReadingList Microsoft.MixedReality.Portal 2FE3CB00.PicsArt-PhotoStudio 46928bounde.EclipseManager 4DF9E0F8.Netflix 613EBCEA.PolarrPhotoEditorAcademicEdition 6Wunderkinder.Wunderlist 7EE7776C.LinkedInforWindows 89006A2E.AutodeskSketchBook 9E2F88E3.Twitter A278AB0D.DisneyMagicKingdoms A278AB0D.MarchofEmpires ActiproSoftwareLLC.562882FEEB491 CAF9E577.Plex ClearChannelRadioDigital.iHeartRadio D52A8D61.FarmVille2CountryEscape D5EA27B7.Duolingo-LearnLanguagesforFree DB6EA5DB.CyberLinkMediaSuiteEssentials Drawboard.DrawboardPDF Facebook.Facebook Fitbit.FitbitCoach Flipboard.Flipboard GAMELOFTSA.Asphalt8Airborne NORDCURRENT.COOKINGFEVER PandoraMediaInc.29680B314EFC2 Playtika.CaesarsSlotsFreeCasino ShazamEntertainmentLtd.Shazam SlingTVLLC.SlingTV SpotifyAB.SpotifyMusic ThumbmunkeysLtd.PhototasticCollage TuneIn.TuneInRadio WinZipComputing.WinZipUniversal XINGAG.XING flaregamesGmbH.RoyalRevolt2 king.com.* A025C540.Yandex.Music"
    powershell -NoProfile -Command "$apps=@('%apps: =','%'); foreach ($n in $apps) { Write-Host ('Removing ' + $n); Get-AppxPackage -Name $n -AllUsers | Remove-AppxPackage -AllUsers -ErrorAction SilentlyContinue; Get-AppxProvisionedPackage -Online | Where-Object { $_.DisplayName -like $n } | Remove-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue | Out-Null }" >> "%LOGFILE%" 2>&1

    echo Blocage de la reinstallation des applications...
    set "cdm=ContentDeliveryAllowed FeatureManagementEnabled OemPreInstalledAppsEnabled PreInstalledAppsEnabled PreInstalledAppsEverEnabled SilentInstalledAppsEnabled SubscribedContent-314559Enabled SubscribedContent-338387Enabled SubscribedContent-338388Enabled SubscribedContent-338389Enabled SubscribedContent-338393Enabled SubscribedContentEnabled SystemPaneSuggestionsEnabled"
    for %%i in (%cdm%) do reg add "HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager" /v %%i /t REG_DWORD /d 0 /f >> "%LOGFILE%" 2>&1
    reg add "HKLM\SOFTWARE\Policies\Microsoft\Windows\CloudContent" /v "DisableWindowsConsumerFeatures" /t REG_DWORD /d 1 /f >> "%LOGFILE%" 2>&1

    echo Desactivation des services Windows inutiles...
    set "services=diagnosticshub.standardcollector.service DiagTrack dmwappushservice lfsvc MapsBroker NetTcpPortSharing RemoteRegistry WMPNetworkSvc XblAuthManager XblGameSave XboxNetApiSvc"
    for %%i in (%services%) do call :Disable_Service %%i

    echo Desactivation de la telemetrie par strategie...
    reg add "HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection" /v "AllowTelemetry" /t REG_DWORD /d 0 /f >> "%LOGFILE%" 2>&1

    echo Desactivation de la distribution des mises a jour en pair a pair...
    reg add "HKLM\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization" /v "DODownloadMode" /t REG_DWORD /d 0 /f >> "%LOGFILE%" 2>&1

    echo Termine. Fermez la session ou redemarrez le poste pour finir. Journal : %LOGFILE%
    goto :EOF

:Do_OneDrive
    echo ATTENTION : cette operation supprime OneDrive de ce poste et desactive la synchronisation par strategie.
    echo NE PAS l'utiliser sur un poste qui synchronise SharePoint ou OneDrive Entreprise.
    echo Le dossier OneDrive de l'utilisateur n'est jamais supprime, sauf s'il est vide.
    echo.
    choice /c ON /m "Supprimer OneDrive"
    if errorlevel 2 goto :EOF
    call :Restore_Point
    if "%RP_OK%"=="0" goto :EOF
    echo Arret du processus OneDrive
    taskkill /f /im OneDrive.exe >nul 2>&1
    echo Desinstallation de OneDrive
    if exist "%SystemRoot%\System32\OneDriveSetup.exe" "%SystemRoot%\System32\OneDriveSetup.exe" /uninstall
    if exist "%SystemRoot%\SysWOW64\OneDriveSetup.exe" "%SystemRoot%\SysWOW64\OneDriveSetup.exe" /uninstall
    echo Suppression des restes de OneDrive
    rmdir /s /q "%localappdata%\Microsoft\OneDrive" >> "%LOGFILE%" 2>&1
    rmdir /s /q "%programdata%\Microsoft OneDrive" >> "%LOGFILE%" 2>&1
    rmdir /s /q "%systemdrive%\OneDriveTemp" >> "%LOGFILE%" 2>&1
    :: Non recursif : ne supprime le dossier que s'il est vide
    rmdir "%userprofile%\OneDrive" >nul 2>&1
    echo Desactivation de OneDrive par strategie
    reg add "HKLM\SOFTWARE\Policies\Microsoft\Windows\OneDrive" /v "DisableFileSyncNGSC" /t REG_DWORD /d 1 /f
    echo Retrait de OneDrive du volet de navigation de l'explorateur
    reg add "HKCR\CLSID\{018D5C66-4533-4307-9B53-224DE2ED1FE6}" /v "System.IsPinnedToNameSpaceTree" /t REG_DWORD /d 0 /f
    reg add "HKCR\Wow6432Node\CLSID\{018D5C66-4533-4307-9B53-224DE2ED1FE6}" /v "System.IsPinnedToNameSpaceTree" /t REG_DWORD /d 0 /f
    echo Retrait du lancement automatique pour les nouveaux utilisateurs
    reg load "HKU\FixItDefault" "C:\Users\Default\NTUSER.DAT" >nul 2>&1
    if not errorlevel 1 (
        reg delete "HKU\FixItDefault\SOFTWARE\Microsoft\Windows\CurrentVersion\Run" /v "OneDriveSetup" /f >nul 2>&1
        reg unload "HKU\FixItDefault" >nul 2>&1
    )
    echo Suppression du raccourci du menu Demarrer et des taches planifiees
    del /f /q "%userprofile%\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\OneDrive.lnk" >nul 2>&1
    powershell -NoProfile -Command "Get-ScheduledTask -TaskName 'OneDrive*' -ErrorAction SilentlyContinue | Unregister-ScheduledTask -Confirm:$false" >> "%LOGFILE%" 2>&1
    call :Restart_Explorer
    echo OneDrive supprime. Pour annuler : winget install Microsoft.OneDrive et supprimez la valeur de strategie DisableFileSyncNGSC.
    goto :EOF

:Do_Office_Uninstall
    :: Outil officiel Microsoft Support and Recovery Assistant, signature verifiee avant lancement.
    set "SARA=%TEMP%\SetupProd_OffScrub.exe"
    echo Telechargement de l'outil de desinstallation de Microsoft Office...
    powershell -NoProfile -Command "try { Invoke-WebRequest -UseBasicParsing -Uri 'https://aka.ms/SaRA-officeUninstallFromPC' -OutFile '%SARA%' -ErrorAction Stop } catch { exit 1 }"
    if errorlevel 1 (
        echo Echec du telechargement.
        goto :EOF
    )
    powershell -NoProfile -Command "$s = Get-AuthenticodeSignature '%SARA%'; if ($s.Status -eq 'Valid' -and $s.SignerCertificate.Subject -like '*O=Microsoft Corporation*') { exit 0 } else { exit 1 }"
    if errorlevel 1 (
        echo ERREUR : le fichier telecharge n'a pas de signature Microsoft valide. Il a ete supprime.
        del /f /q "%SARA%"
        goto :EOF
    )
    start /wait "" "%SARA%"
    del /f /q "%SARA%"
    goto :EOF

:: ---------------------------------------------------------------------------
:: Menus
:: ---------------------------------------------------------------------------
:menu_init
color 17
title Win Tools V%PH_VERSION%

:menu
cls
echo.
echo.       ===================================================================================
echo.       =                                    WIN TOOLS                                    =
echo.       ===================================================================================
echo.       =                                                                                 =
echo.       =        1]     Raccourcis des outils systeme                                     =
echo.       =                                                                                 =
echo.       =        2]     Processus et services                                             =
echo.       =                                                                                 =
echo.       =        3]     Reglages systeme                                                  =
echo.       =                                                                                 =
echo.       =        4]     Paquets et applications                                           =
echo.       =                                                                                 =
echo.       =        5]     Debloat                                                           =
echo.       =                                                                                 =
echo.       =        QUITTER                                                                  =
echo.       =        0]     Quitter                                                           =
echo.       =                                                                                 =
echo.       ===================================================================================
echo.                                          par Ec25 - maintenu en interne
echo.
set "option="
set /p option="Option : "
if "%option%"=="0" goto :ExitNow
if "%option%"=="1" goto :system_shortcuts
if "%option%"=="2" goto :process_and_services
if "%option%"=="3" goto :system_settings
if "%option%"=="4" goto :packages
if "%option%"=="5" (
    call :Do_Debloat
    pause
)
goto :menu

:system_shortcuts
cls
echo.
echo.       ===================================================================================
echo.       =                                    RACCOURCIS                                   =
echo.       ===================================================================================
echo.       =                                                                                 =
echo.       =      1]   A propos de Windows           11]   Options Internet                  =
echo.       =      2]   Parametres UAC                12]   Configuration IP                  =
echo.       =      3]   Securite et maintenance       13]   Moniteur de performances          =
echo.       =      4]   Depannage Windows             14]   Moniteur de ressources            =
echo.       =      5]   Gestion de l'ordinateur       15]   Gestionnaire des taches           =
echo.       =      6]   Informations systeme          16]   Editeur du registre               =
echo.       =      7]   Utilisateurs locaux            17]   Restauration du systeme          =
echo.       =      8]   Observateur d'evenements      18]   Configuration du systeme          =
echo.       =      9]   Programmes                    19]   Diagnostic DirectX                =
echo.       =     10]   Proprietes systeme            20]   Logiciels malveillants            =
echo.       =                                                                                 =
echo.       =      0]   Retour                                                                =
echo.       =                                                                                 =
echo.       ===================================================================================
echo.                                         par Ec25
echo.
set "option="
set /p option="Option : "
if "%option%"=="0" goto :menu
if "%option%"=="1" winver
if "%option%"=="2" UserAccountControlSettings
if "%option%"=="3" start "" "%SystemRoot%\System32\wscui.cpl"
if "%option%"=="4" start "" "%SystemRoot%\System32\control.exe" /name Microsoft.Troubleshooting
if "%option%"=="5" start "" compmgmt.msc
if "%option%"=="6" start "" msinfo32
if "%option%"=="7" start "" "%SystemRoot%\System32\lusrmgr.msc"
if "%option%"=="8" start "" eventvwr.msc
if "%option%"=="9" start "" "%SystemRoot%\System32\appwiz.cpl"
if "%option%"=="10" start "" "%SystemRoot%\System32\control.exe" system
if "%option%"=="11" start "" "%SystemRoot%\System32\inetcpl.cpl"
if "%option%"=="12" ipconfig /all
if "%option%"=="13" start "" perfmon
if "%option%"=="14" start "" resmon
if "%option%"=="15" start "" "%SystemRoot%\System32\taskmgr.exe" /7
if "%option%"=="16" start "" regedit
if "%option%"=="17" start "" rstrui
if "%option%"=="18" start "" msconfig
if "%option%"=="19" start "" dxdiag
if "%option%"=="20" start "" mrt
if "%option%"=="12" pause
goto :system_shortcuts

:process_and_services
cls
echo.
echo.       ===================================================================================
echo.       =                             PROCESSUS ET SERVICES                               =
echo.       ===================================================================================
echo.       =                                                                                 =
echo.       =      1]  Arreter les services inutiles, liste courte et sure                    =
echo.       =                                                                                 =
echo.       =      2]  Arreter les services Xbox                                              =
echo.       =                                                                                 =
echo.       =      3]  Recuperer des fichiers supprimes                                       =
echo.       =                                                                                 =
echo.       =      4]  Desactiver la collecte de telemetrie                                   =
echo.       =                                                                                 =
echo.       =      5]  Reparer Windows Update, reinitialisation des composants                =
echo.       =                                                                                 =
echo.       =      6]  Restaurer les services desactives par les anciennes versions           =
echo.       =                                                                                 =
echo.       =      0]   Retour                                                                =
echo.       =                                                                                 =
echo.       ===================================================================================
echo.                                         par Ec25
echo.
set "option="
set /p option="Option : "
if "%option%"=="0" goto :menu
if "%option%"=="1" call :Do_Services
if "%option%"=="2" call :Do_Xbox
if "%option%"=="3" call :Recover_Files
if "%option%"=="4" call :Do_Telemetry
if "%option%"=="5" call :Do_UpdateReset
if "%option%"=="6" call :Do_ServicesRestore
pause
goto :process_and_services

:Recover_Files
    where winfr >nul 2>&1
    if errorlevel 1 (
        echo Windows File Recovery n'est pas installe. Ouverture de la page du Microsoft Store...
        start "" "https://apps.microsoft.com/store/detail/windows-file-recovery/9N26S50LN705"
        goto :EOF
    )
    echo La destination de la recuperation DOIT etre un autre lecteur que la source.
    echo Ecrivez les lecteurs sans barre oblique inverse finale, par exemple C: ou D:
    set "search="
    set "save="
    set "filters="
    set /p search="Lecteur a analyser, exemple C: : "
    set /p save="Dossier de destination, exemple D:\Recupere : "
    set /p filters="Filtres, exemple /n Users\nom\Downloads\ /n *.pdf : "
    winfr "%search%" "%save%" /regular %filters%
    goto :EOF

:system_settings
cls
echo.
echo.       ===================================================================================
echo.       =                                 REGLAGES SYSTEME                                =
echo.       ===================================================================================
echo.       =                                                                                 =
echo.       =      1]  Activer l'ancienne visionneuse de photos                               =
echo.       =      2]  UAC : identifiants sur le bureau securise, plus strict                 =
echo.       =      3]  UAC : restaurer le comportement par defaut de Windows                  =
echo.       =      4]  Windows 11 : ancien menu contextuel                                    =
echo.       =      5]  Windows 11 : retour au nouveau menu contextuel                         =
echo.       =      6]  Lancer Chrome et Edge sans extensions                                  =
echo.       =      7]  Strategie d'execution des scripts PowerShell                           =
echo.       =      8]  Windows SmartScreen, a desactiver seulement sur poste de test          =
echo.       =      9]  Dossier GodMode                                                        =
echo.       =                                                                                 =
echo.       =                ============== UTILISATEURS ==============                       =
echo.       =     10]  Changer le mot de passe d'un utilisateur                               =
echo.       =                                                                                 =
echo.       =      0]   Retour                                                                =
echo.       =                                                                                 =
echo.       ===================================================================================
echo.                                          par Ec25
echo.
set "option="
set /p option="Option : "
if "%option%"=="0" goto :menu
if "%option%"=="1" call :Set_PhotoViewer
if "%option%"=="2" reg add "HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System" /v "ConsentPromptBehaviorAdmin" /t REG_DWORD /d 1 /f
if "%option%"=="3" reg add "HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System" /v "ConsentPromptBehaviorAdmin" /t REG_DWORD /d 5 /f
if "%option%"=="4" (
    reg add "HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32" /f /ve
    call :Restart_Explorer
)
if "%option%"=="5" (
    reg delete "HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}" /f
    call :Restart_Explorer
)
if "%option%"=="6" (
    rem start retrouve le navigateur via le registre App Paths, quel que soit le dossier
    start "" chrome --disable-extensions
    start "" msedge --disable-extensions
)
if "%option%"=="7" call :Set_ExecutionPolicy
if "%option%"=="8" call :Set_SmartScreen
if "%option%"=="9" call :GodMode
if "%option%"=="10" call :Change_Password
pause
goto :system_settings

:Set_PhotoViewer
    :: active les cles de registre de l'ancienne visionneuse de photos Windows
    reg add "HKCR\PhotoViewer.FileAssoc.Bitmap" /v "ImageOptionFlags" /t REG_DWORD /d 1 /f
    reg add "HKCR\PhotoViewer.FileAssoc.Bitmap" /v "FriendlyTypeName" /t REG_EXPAND_SZ /d "@%%ProgramFiles%%\Windows Photo Viewer\PhotoViewer.dll,-3056" /f
    reg add "HKCR\PhotoViewer.FileAssoc.Bitmap\DefaultIcon" /ve /t REG_EXPAND_SZ /d "%%SystemRoot%%\System32\imageres.dll,-70" /f
    reg add "HKCR\PhotoViewer.FileAssoc.Bitmap\shell\open\command" /ve /t REG_EXPAND_SZ /d "%%SystemRoot%%\System32\rundll32.exe \"%%ProgramFiles%%\Windows Photo Viewer\PhotoViewer.dll\", ImageView_Fullscreen %%1" /f
    reg add "HKCR\PhotoViewer.FileAssoc.Bitmap\shell\open\DropTarget" /v "Clsid" /t REG_SZ /d "{FFE2A43C-56B9-4bf5-9A79-CC6D4285608A}" /f
    reg add "HKCR\PhotoViewer.FileAssoc.JFIF" /v "EditFlags" /t REG_DWORD /d 65536 /f
    reg add "HKCR\PhotoViewer.FileAssoc.JFIF" /v "ImageOptionFlags" /t REG_DWORD /d 1 /f
    reg add "HKCR\PhotoViewer.FileAssoc.JFIF" /v "FriendlyTypeName" /t REG_EXPAND_SZ /d "@%%ProgramFiles%%\Windows Photo Viewer\PhotoViewer.dll,-3056" /f
    goto :EOF

:Set_ExecutionPolicy
    echo 1] RemoteSigned - les scripts locaux s'executent, les scripts telecharges doivent etre signes, recommande
    echo 2] AllSigned    - tous les scripts doivent etre signes, bloque les scripts internes non signes
    echo 3] Restaurer la valeur par defaut de Windows, supprime les valeurs posees ici
    choice /c 123 /m "Choix"
    if errorlevel 3 (
        reg delete "HKLM\SOFTWARE\Microsoft\PowerShell\1\ShellIds\Microsoft.PowerShell" /v ExecutionPolicy /f
        reg delete "HKCU\SOFTWARE\Microsoft\PowerShell\1\ShellIds\Microsoft.PowerShell" /v ExecutionPolicy /f
        goto :EOF
    )
    if errorlevel 2 (
        reg add "HKLM\SOFTWARE\Microsoft\PowerShell\1\ShellIds\Microsoft.PowerShell" /v ExecutionPolicy /t REG_SZ /d "AllSigned" /f
        goto :EOF
    )
    reg add "HKLM\SOFTWARE\Microsoft\PowerShell\1\ShellIds\Microsoft.PowerShell" /v ExecutionPolicy /t REG_SZ /d "RemoteSigned" /f
    goto :EOF

:Set_SmartScreen
    echo 1] Desactiver SmartScreen et le filtre anti-hameconnage d'Edge, postes de test uniquement
    echo 2] Reactiver SmartScreen, supprime les valeurs de strategie
    choice /c 12 /m "Choix"
    if errorlevel 2 (
        reg delete "HKLM\SOFTWARE\Policies\Microsoft\Windows\System" /v EnableSmartScreen /f
        reg delete "HKLM\SOFTWARE\Policies\Microsoft\MicrosoftEdge\PhishingFilter" /v EnabledV9 /f
        goto :EOF
    )
    reg add "HKLM\SOFTWARE\Policies\Microsoft\Windows\System" /v EnableSmartScreen /t REG_DWORD /d 0 /f
    reg add "HKLM\SOFTWARE\Policies\Microsoft\MicrosoftEdge\PhishingFilter" /v EnabledV9 /t REG_DWORD /d 0 /f
    goto :EOF

:GodMode
    set "GM=%USERPROFILE%\Desktop\GodMode.{ED7BA470-8E54-465E-825C-99712043E01C}"
    if exist "%GM%" (
        start explorer.exe "%GM%"
    ) else (
        mkdir "%GM%"
    )
    goto :EOF

:Change_Password
    echo.
    net user
    echo.
    set "user="
    set /p user="Nom d'utilisateur dont changer le mot de passe, vide pour annuler : "
    if "%user%"=="" goto :EOF
    :: L'asterisque fait demander le mot de passe par Windows lui-meme, masque et saisi deux fois
    net user "%user%" *
    goto :EOF

:packages
cls
echo.
echo.       ===================================================================================
echo.       =                                    PAQUETS ET APPLICATIONS                      =
echo.       ===================================================================================
echo.       =                                                                                 =
echo.       =       1]  Desinstaller une application tierce, winget                           =
echo.       =       2]  Desinstaller une application Windows                                  =
echo.       =       3]  Desinstaller Microsoft Office, outil Microsoft                        =
echo.       =       4]  Desinstaller OneDrive                                                 =
echo.       =       5]  Reenregistrer toutes les applications Windows                         =
echo.       =       6]  Reenregistrer une application Windows                                 =
echo.       =       7]  Extension video HEVC H.265, page du Microsoft Store                   =
echo.       =       8]  Installer Microsoft 365 Apps, winget, licence M365 requise            =
echo.       =       9]  PowerToys                                                             =
echo.       =      10]  Mettre a jour toutes les applications, winget                         =
echo.       =                                                                                 =
echo.       =       0]  Go Back                                                               =
echo.       =                                                                                 =
echo.       ===================================================================================
echo.                                          par Ec25
echo.
set "option="
set /p option="Option : "
if "%option%"=="0" goto :menu
if "%option%"=="1" call :Uninstall_App
if "%option%"=="2" call :Uninstall_Appx
if "%option%"=="3" call :Do_Office_Uninstall
if "%option%"=="4" call :Do_OneDrive
if "%option%"=="5" powershell -NoProfile -Command "Get-AppxPackage -AllUsers | ForEach-Object { Add-AppxPackage -DisableDevelopmentMode -Register ($_.InstallLocation + '\AppXManifest.xml') -ErrorAction SilentlyContinue }"
if "%option%"=="6" call :Register_One_Appx
if "%option%"=="7" start "" "ms-windows-store://pdp/?ProductId=9N4WGH0Z6VHQ"
if "%option%"=="8" winget install --id Microsoft.Office --source winget --accept-package-agreements --accept-source-agreements
if "%option%"=="9" winget install --id Microsoft.PowerToys --source winget --accept-package-agreements --accept-source-agreements
if "%option%"=="10" winget upgrade --all --accept-package-agreements --accept-source-agreements
pause
goto :packages

:Uninstall_App
    winget list
    echo.
    echo Saisissez le nom ou l'Id de l'application tel qu'affiche dans la liste ci-dessus.
    set "produn="
    set /p produn="Application, vide pour annuler : "
    if "%produn%"=="" goto :EOF
    choice /c ON /m "Desinstaller %produn%"
    if errorlevel 2 goto :EOF
    winget uninstall "%produn%"
    goto :EOF

:Uninstall_Appx
    powershell -NoProfile -Command "Get-AppxPackage | Select-Object Name, PackageFullName | Format-Table -AutoSize"
    echo.
    echo Saisissez le PackageFullName, colonne de droite, de l'application a desinstaller.
    set "appak="
    set /p appak="PackageFullName, vide pour annuler : "
    if "%appak%"=="" goto :EOF
    choice /c ON /m "Desinstaller %appak%"
    if errorlevel 2 goto :EOF
    powershell -NoProfile -Command "Remove-AppxPackage -Package '%appak%'"
    goto :EOF

:Register_One_Appx
    powershell -NoProfile -Command "Get-AppxPackage -AllUsers | Select-Object Name, PackageFullName | Format-Table -AutoSize"
    echo.
    echo Saisissez le PackageFullName, colonne de droite, de l'application a reenregistrer.
    set "appname="
    set /p appname="PackageFullName, vide pour annuler : "
    if "%appname%"=="" goto :EOF
    powershell -NoProfile -Command "Add-AppxPackage -DisableDevelopmentMode -Register 'C:\Program Files\WindowsApps\%appname%\AppXManifest.xml'"
    echo Dans certains cas, un redemarrage est necessaire.
    goto :EOF
