@echo off
setlocal EnableExtensions
:: ============================================================================
::  FixIt - outil de reparation et de nettoyage Windows
::  Projet d'origine : Ec-25/FixIt (MIT). Ce fork est maintenu en interne.
::  Voir CHANGELOG.md pour la liste des modifications. Garder ce fichier en ASCII.
:: ============================================================================
set "FIXIT_VERSION=2.3.0"
set "MODE="
set "LEVEL=B"
set "SILENT=0"
set "CLEARLOGS=0"
set "RC=0"

:: Controle des droits administrateur
net session >nul 2>&1
if errorlevel 1 (
    color 4f
    title FixIt necessite les droits ADMINISTRATEUR
    echo Le script n'est pas execute avec les droits administrateur.
    echo Veuillez lancer le script en tant qu'administrateur.
    if "%~1"=="" pause
    exit /b 5
)

:: Journaux dans un emplacement fixe et inscriptible, valable pour les taches planifiees
set "LOGDIR=%ProgramData%\FixIt\logs"
if not exist "%LOGDIR%" mkdir "%LOGDIR%" >nul 2>&1
set "STAMP=run"
for /f "delims=" %%i in ('powershell -NoProfile -Command "Get-Date -Format yyyy-MM-dd_HH-mm-ss" 2^>nul') do set "STAMP=%%i"
set "LOGFILE=%LOGDIR%\fixit_%STAMP%.log"
echo FixIt %FIXIT_VERSION% demarre %STAMP% >> "%LOGFILE%" 2>&1

:: ---------------------------------------------------------------------------
:: Options, dans n'importe quel ordre : -R reparation, -C nettoyage, -B basique, -F complet,
:: -Y silencieux sans confirmation ni pause, -L efface aussi les journaux apres export, -H aide
:: ---------------------------------------------------------------------------
:parse_args
if "%~1"=="" goto :args_done
set "ARG_OK=0"
if /i "%~1"=="-H"      (set "MODE=H" & set "ARG_OK=1")
if /i "%~1"=="-help"   (set "MODE=H" & set "ARG_OK=1")
if /i "%~1"=="/?"      (set "MODE=H" & set "ARG_OK=1")
if /i "%~1"=="-R"      (set "MODE=R" & set "ARG_OK=1")
if /i "%~1"=="-repair" (set "MODE=R" & set "ARG_OK=1")
if /i "%~1"=="-C"      (set "MODE=C" & set "ARG_OK=1")
if /i "%~1"=="-clean"  (set "MODE=C" & set "ARG_OK=1")
if /i "%~1"=="-B"      (set "LEVEL=B" & set "ARG_OK=1")
if /i "%~1"=="-F"      (set "LEVEL=F" & set "ARG_OK=1")
if /i "%~1"=="-Y"      (set "SILENT=1" & set "ARG_OK=1")
if /i "%~1"=="-L"      (set "CLEARLOGS=1" & set "ARG_OK=1")
if "%ARG_OK%"=="0" (
    echo option "%~1" non reconnue
    set "MODE=H"
    set "RC=2"
)
shift
goto :parse_args

:args_done
if "%MODE%"=="H" goto :Help
if "%MODE%"=="R" goto :Run_Repair
if "%MODE%"=="C" goto :Run_Clean
goto :App

:Run_Repair
if "%LEVEL%"=="F" (call :Repair_Full) else (call :Repair_Simple)
goto :Finish

:Run_Clean
if "%LEVEL%"=="F" (call :Clear_Full) else (call :Clear_Simple)
goto :Finish

:Help
    echo FixIt %FIXIT_VERSION%
    echo Utilisation : fixit.bat [-H] [-R ^| -C] [-B ^| -F] [-Y] [-L]
    echo.
    echo Options en ligne de commande :
    echo   -H   Affiche cette aide.
    echo   -R   Lance la reparation du systeme.
    echo   -C   Lance le nettoyage du systeme.
    echo   -B   Niveau basique, par defaut.
    echo   -F   Niveau complet.
    echo   -Y   Silencieux : aucune confirmation ni pause, pour les taches planifiees et le RMM.
    echo   -L   Avec -C -F : efface aussi les journaux d'evenements, apres export de sauvegarde.
    echo.
    echo Niveaux :
    echo   Reparation basique : sfc, DISM ScanHealth, DISM CheckHealth.
    echo   Reparation complete : basique + DISM StartComponentCleanup et RestoreHealth + optimisation du disque.
    echo   Nettoyage basique : temp de tous les profils, temp Windows, corbeille, cache DNS.
    echo   Nettoyage complet : basique + fichiers recents, rapports d'erreurs, cache de
    echo                       telechargement Windows Update, cache Delivery Optimization, DISM.
    echo.
    echo Codes de retour : 0 ok, 1 une etape a echoue, 2 option inconnue, 5 pas administrateur.
    echo Journaux : %LOGDIR%
    goto :ExitNow

:Finish
    call :Maybe_Pause
    goto :ExitNow

:ExitNow
    endlocal & exit /b %RC%

:Maybe_Pause
    if "%SILENT%"=="0" pause
    goto :EOF

:: ---------------------------------------------------------------------------
:: Menus
:: ---------------------------------------------------------------------------
:App
    color 17
    title FixIt V%FIXIT_VERSION%
    goto :View_Menu

:View_Menu
    cls
    echo.
    echo.       ===================================================================================
    echo.       =                                      FIXIT                                      =
    echo.       ===================================================================================
    echo.       =                                                                                 =
    echo.       =        AUTO                                                                     =
    echo.       =        s]     Reparation rapide                                                 =
    echo.       =                                                                                 =
    echo.       =        c]     Nettoyage rapide  (journaux conserves)                            =
    echo.       =                                                                                 =
    echo.       =        t]     Taches planifiees                                                 =
    echo.       =                                                                                 =
    echo.       =        AVANCE                                                                   =
    echo.       =        1]     Outils systeme                                                    =
    echo.       =                                                                                 =
    echo.       =        2]     Outils reseau                                                     =
    echo.       =                                                                                 =
    echo.       =        3]     Outils de nettoyage                                               =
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
    if /i "%option%"=="s" call :Quick_Repair
    if /i "%option%"=="c" call :Quick_Clean
    if /i "%option%"=="t" call :View_Scheduled_Tasks
    if "%option%"=="1" call :View_System_Tools
    if "%option%"=="2" call :View_Web_Tools
    if "%option%"=="3" call :View_Cleaning_Tools
    goto :View_Menu

:View_Scheduled_Tasks
    cls
    echo.
    echo.       ===================================================================================
    echo.       =                               TACHES PLANIFIEES                                 =
    echo.       ===================================================================================
    echo.       =                                                                                 =
    echo.       =      1]   Reparation mensuelle du systeme, basique, silencieuse, SYSTEM         =
    echo.       =                                                                                 =
    echo.       =      2]   Nettoyage mensuel du systeme, basique, silencieux, SYSTEM             =
    echo.       =                                                                                 =
    echo.       =      3]   Supprimer les deux taches planifiees                                  =
    echo.       =                                                                                 =
    echo.       =      0]   Retour                                                                =
    echo.       =                                                                                 =
    echo.       ===================================================================================
    echo.       Garder fixit.bat dans un dossier permanent, par exemple C:\ProgramData\FixIt.
    echo.
    set "option="
    set /p option="Option : "
    if "%option%"=="0" goto :EOF
    if "%option%"=="1" call :Create_Task "Fixit.AutoRepair" "-R -B -Y"
    if "%option%"=="2" call :Create_Task "Fixit.AutoClean" "-C -B -Y"
    if "%option%"=="3" call :Remove_Tasks
    pause
    goto :View_Scheduled_Tasks

:Create_Task
    :: %~1 = nom de la tache, %~2 = arguments. Execution sous SYSTEM, sans session ouverte.
    schtasks /create /tn "%~1" /tr "\"%~dp0fixit.bat\" %~2" /sc monthly /d 1 /st 12:00 /ru SYSTEM /rl HIGHEST /F
    if errorlevel 1 (
        echo Erreur lors de la creation de la tache planifiee %~1.
    ) else (
        echo Tache planifiee %~1 creee avec succes.
    )
    goto :EOF

:Remove_Tasks
    schtasks /delete /tn "Fixit.AutoRepair" /f
    schtasks /delete /tn "Fixit.AutoClean" /f
    goto :EOF

:View_System_Tools
    cls
    echo.
    echo.       ===================================================================================
    echo.       =                                 OUTILS WINDOWS                                  =
    echo.       ===================================================================================
    echo.       =                                                                                 =
    echo.       =      1]   Verification des fichiers systeme                                     =
    echo.       =                                                                                 =
    echo.       =      2]   Verification de l'image systeme                                       =
    echo.       =                                                                                 =
    echo.       =      3]   Restauration de l'image systeme                                       =
    echo.       =                                                                                 =
    echo.       =      4]   Analyse de la structure du disque, redemarrage requis                 =
    echo.       =                                                                                 =
    echo.       =      5]   Convertir un disque MBR en GPT, deconseille                           =
    echo.       =                                                                                 =
    echo.       =      6]   Forcer les mises a jour Windows                                       =
    echo.       =                                                                                 =
    echo.       =      7]   Optimiser le disque systeme, TRIM sur SSD, defrag sur HDD             =
    echo.       =                                                                                 =
    echo.       =      0]   Retour                                                                =
    echo.       =                                                                                 =
    echo.       ===================================================================================
    echo.                                          par Ec25
    echo.
    set "option="
    set /p option="Option : "
    if "%option%"=="0" goto :EOF
    if "%option%"=="1" call :Sfc
    if "%option%"=="2" (call :DISM_Scan & call :DISM_Check)
    if "%option%"=="3" call :DISM_Restore
    if "%option%"=="4" call :Check_System_Data_Structure
    if "%option%"=="5" call :Convert_Mbr_To_Gpt
    if "%option%"=="6" call :Force_System_Update
    if "%option%"=="7" call :Defrag_C
    pause
    goto :View_System_Tools

:View_Web_Tools
    cls
    echo.
    echo.       ===================================================================================
    echo.       =                                 OUTILS RESEAU                                   =
    echo.       ===================================================================================
    echo.       =                                                                                 =
    echo.       =      1]   Vider le cache DNS                                                    =
    echo.       =                                                                                 =
    echo.       =      2]   Test des serveurs DNS                                                 =
    echo.       =                                                                                 =
    echo.       =      3]   Changer les serveurs DNS                                              =
    echo.       =                                                                                 =
    echo.       =      4]   Afficher un mot de passe Wi-Fi                                        =
    echo.       =                                                                                 =
    echo.       =      0]   Retour                                                                =
    echo.       =                                                                                 =
    echo.       ===================================================================================
    echo.                                             par Ec25
    echo.
    set "option="
    set /p option="Option : "
    if "%option%"=="0" goto :EOF
    if "%option%"=="1" call :Clear_Dns_Cache
    if "%option%"=="2" call :Test_Dns_s
    if "%option%"=="3" call :Set_Dns
    if "%option%"=="4" call :Get_Wifi
    pause
    goto :View_Web_Tools

:View_Cleaning_Tools
    cls
    echo.
    echo.       ===================================================================================
    echo.       =                                 OUTILS DE NETTOYAGE                             =
    echo.       ===================================================================================
    echo.       =                                                                                 =
    echo.       =      1]   Nettoyage du systeme, niveau complet, journaux conserves              =
    echo.       =                                                                                 =
    echo.       =      2]   Nettoyage personnalise, outil Windows                                 =
    echo.       =                                                                                 =
    echo.       =      3]   Vider l'historique de Windows Defender                                =
    echo.       =                                                                                 =
    echo.       =      4]   Vider la liste des fichiers recents                                   =
    echo.       =                                                                                 =
    echo.       =      5]   Effacer les journaux d'evenements, export prealable                   =
    echo.       =                                                                                 =
    echo.       =      0]   Retour                                                                =
    echo.       =                                                                                 =
    echo.       ===================================================================================
    echo.                                             par Ec25
    echo.
    set "option="
    set /p option="Option : "
    if "%option%"=="0" goto :EOF
    if "%option%"=="1" call :Clear_Full
    if "%option%"=="2" cleanmgr
    if "%option%"=="3" call :Clear_Defender
    if "%option%"=="4" call :Clear_Recent_Files
    if "%option%"=="5" call :Clear_Event_Logs_Menu
    pause
    goto :View_Cleaning_Tools

:: ---------------------------------------------------------------------------
:: Fonctions de nettoyage
:: ---------------------------------------------------------------------------
:Clear_Warning
    echo ATTENTION : cette operation supprime des fichiers temporaires.
    echo Les fichiers des emplacements suivants seront supprimes :
    echo - dossier temp de chaque profil utilisateur
    echo - %SystemRoot%\Temp
    echo - corbeille de chaque lecteur
    echo Les journaux d'evenements Windows ne sont PAS touches.
    echo.
    if "%SILENT%"=="1" (
        set "confirm=1"
        goto :EOF
    )
    choice /c ON /m "Voulez-vous continuer le nettoyage"
    if errorlevel 2 (set "confirm=0") else (set "confirm=1")
    goto :EOF

:Clear_Simple
    call :Clear_Warning
    if "%confirm%"=="0" goto :EOF
    call :Delete_Temp_Files
    call :Empty_Recycle_Bin
    call :Clear_Dns_Cache
    goto :EOF

:Clear_Full
    call :Clear_Warning
    if "%confirm%"=="0" goto :EOF
    call :Delete_Temp_Files
    call :Empty_Recycle_Bin
    call :Clear_Dns_Cache
    call :Clear_Recent_History
    call :Clean_WER
    call :Clean_WU_Cache
    call :Clean_Delivery_Optimization
    call :DISM_Cleanup
    if "%CLEARLOGS%"=="1" call :Clear_Event_Logs
    echo Nettoyage termine. Journal : %LOGFILE%
    goto :EOF

:Quick_Clean
    call :Clear_Full
    pause
    goto :EOF

:Clean_Dir
    :: Vide un dossier en gardant le dossier. Les fichiers utilises sont ignores.
    if not exist "%~1\" goto :EOF
    del /f /q /s "%~1\*" >> "%LOGFILE%" 2>&1
    for /d %%D in ("%~1\*") do rd /s /q "%%~fD" >> "%LOGFILE%" 2>&1
    goto :EOF

:Delete_Temp_Files
    echo Suppression des fichiers temporaires de tous les profils...
    for /d %%U in ("%SystemDrive%\Users\*") do call :Clean_Dir "%%~fU\AppData\Local\Temp"
    call :Clean_Dir "%SystemRoot%\Temp"
    goto :EOF

:Empty_Recycle_Bin
    echo Vidage des corbeilles...
    powershell -NoProfile -Command "Clear-RecycleBin -Force -ErrorAction SilentlyContinue" >> "%LOGFILE%" 2>&1
    goto :EOF

:Clear_Dns_Cache
    echo Vidage du cache DNS...
    ipconfig /flushdns >> "%LOGFILE%" 2>&1
    if errorlevel 1 (
        echo Le cache DNS n'a pas pu etre vide.
    ) else (
        echo Cache DNS vide avec succes.
    )
    goto :EOF

:Clear_Recent_History
    echo Suppression de l'historique des fichiers recents de l'utilisateur courant...
    del /f /q "%APPDATA%\Microsoft\Windows\Recent\*" >> "%LOGFILE%" 2>&1
    goto :EOF

:Clean_WER
    echo Suppression des rapports d'erreurs Windows...
    call :Clean_Dir "%ProgramData%\Microsoft\Windows\WER\ReportQueue"
    call :Clean_Dir "%ProgramData%\Microsoft\Windows\WER\ReportArchive"
    goto :EOF

:Clean_WU_Cache
    :: Ne touche qu'au cache de telechargement, les mises a jour installees restent intactes.
    echo Nettoyage du cache de telechargement Windows Update...
    set "WU_WAS_RUNNING=0"
    sc query wuauserv | find "RUNNING" >nul && set "WU_WAS_RUNNING=1"
    if "%WU_WAS_RUNNING%"=="1" net stop wuauserv >> "%LOGFILE%" 2>&1
    call :Clean_Dir "%SystemRoot%\SoftwareDistribution\Download"
    if "%WU_WAS_RUNNING%"=="1" net start wuauserv >> "%LOGFILE%" 2>&1
    goto :EOF

:Clean_Delivery_Optimization
    echo Nettoyage du cache Delivery Optimization...
    powershell -NoProfile -Command "Delete-DeliveryOptimizationCache -Force -ErrorAction SilentlyContinue" >> "%LOGFILE%" 2>&1
    goto :EOF

:DISM_Cleanup
    echo Nettoyage du magasin de composants, DISM /StartComponentCleanup...
    dism /Online /Cleanup-Image /StartComponentCleanup
    if errorlevel 1 (
        echo ERREUR : DISM StartComponentCleanup a echoue. Consultez les journaux systeme.
        set "RC=1"
    )
    goto :EOF

:Clear_Event_Logs_Menu
    echo ATTENTION : cette operation efface les journaux Application, System et Security.
    echo Cela supprime la trace d'audit de la machine. Une sauvegarde de chaque journal est exportee
    echo d'abord dans %LOGDIR%.
    echo.
    choice /c ON /m "Effacer les journaux d'evenements Windows"
    if errorlevel 2 goto :EOF
    call :Clear_Event_Logs
    goto :EOF

:Clear_Event_Logs
    echo Export puis effacement des journaux d'evenements...
    for %%L in (Application System Security) do (
        wevtutil epl %%L "%LOGDIR%\eventlog_%%L_%STAMP%.evtx" >> "%LOGFILE%" 2>&1
        if errorlevel 1 (
            echo La sauvegarde de %%L a echoue, journal NON efface.
        ) else (
            wevtutil cl %%L >> "%LOGFILE%" 2>&1
            echo Journal %%L sauvegarde et efface.
        )
    )
    goto :EOF

:Clear_Defender
    echo ATTENTION : cette operation supprime l'historique des detections de Windows Defender.
    echo Cet historique peut servir a analyser un incident.
    echo.
    choice /c ON /m "Voulez-vous continuer"
    if errorlevel 2 goto :EOF
    echo Suppression de l'historique de Defender...
    call :Clean_Dir "%ProgramData%\Microsoft\Windows Defender\Scans\History\Service"
    goto :EOF

:Clear_Recent_Files
    echo ATTENTION : cette operation supprime l'historique des fichiers recents de l'utilisateur courant.
    echo.
    choice /c ON /m "Voulez-vous continuer"
    if errorlevel 2 goto :EOF
    call :Clear_Recent_History
    goto :EOF

:: ---------------------------------------------------------------------------
:: Fonctions de reparation
:: ---------------------------------------------------------------------------
:Quick_Repair
    call :Repair_Full
    pause
    goto :EOF

:Repair_Simple
    call :Sfc
    call :DISM_Scan
    call :DISM_Check
    goto :EOF

:Repair_Full
    call :Repair_Simple
    call :DISM_Restore
    call :Defrag_C
    goto :EOF

:Sfc
    echo Verification des fichiers systeme, sfc /scannow...
    echo Cela peut prendre quelques minutes, veuillez patienter.
    sfc /scannow
    if errorlevel 1 (
        echo ERREUR : sfc a signale un probleme. Consultez CBS.log.
        set "RC=1"
    )
    goto :EOF

:DISM_Scan
    echo Analyse de l'etat de l'image systeme, DISM /ScanHealth...
    dism /Online /Cleanup-Image /ScanHealth
    if errorlevel 1 (
        echo ERREUR : DISM ScanHealth a echoue. Consultez les journaux systeme.
        set "RC=1"
    )
    goto :EOF

:DISM_Check
    echo Verification de l'image systeme, DISM /CheckHealth...
    dism /Online /Cleanup-Image /CheckHealth
    if errorlevel 1 (
        echo ERREUR : DISM CheckHealth a echoue. Consultez les journaux systeme.
        set "RC=1"
    )
    goto :EOF

:DISM_Restore
    call :DISM_Cleanup
    echo Reparation de l'image systeme, DISM /RestoreHealth...
    echo Cela peut prendre plusieurs minutes, veuillez patienter.
    dism /Online /Cleanup-Image /RestoreHealth
    if errorlevel 1 (
        echo ERREUR : DISM RestoreHealth a echoue. Consultez les journaux systeme.
        set "RC=1"
    )
    goto :EOF

:Defrag_C
    :: /O choisit la bonne optimisation : TRIM sur SSD, defragmentation sur HDD.
    echo Optimisation du lecteur %SystemDrive%...
    defrag %SystemDrive% /O /U /V
    if errorlevel 1 set "RC=1"
    goto :EOF

:Force_System_Update
    :: wuauclt ne fonctionne plus sous Windows 10 et 11, UsoClient le remplace.
    echo Recherche des mises a jour...
    UsoClient StartScan
    UsoClient StartDownload
    UsoClient StartInstall
    echo Les mises a jour s'executent en arriere-plan et peuvent prendre du temps.
    goto :EOF

:Check_System_Data_Structure
    echo ATTENTION : un redemarrage est necessaire, enregistrez tout avant de continuer.
    echo.
    choice /c ON /m "Planifier une verification complete du disque, chkdsk /F /R, au prochain redemarrage"
    if errorlevel 2 goto :EOF
    :: Y pour Windows en anglais, O pour Windows en francais : la reponse non valide est ignoree
        (echo Y& echo O) | chkdsk %SystemDrive% /F /R
    choice /c ON /m "Redemarrer dans 60 secondes"
    if errorlevel 2 goto :EOF
    shutdown /r /t 60 /c "FixIt : verification du disque planifiee. Lancez shutdown /a pour annuler."
    goto :EOF

:Convert_Mbr_To_Gpt
    cls
    echo.
    echo.   ====================== Conversion MBR vers GPT ======================
    echo.
    echo.   ATTENTION : cette operation convertit un disque de MBR en GPT.
    echo.   Elle n'est PAS reversible. Faites d'abord une sauvegarde.
    echo.   Si BitLocker est actif sur le disque, suspendez-le ou dechiffrez-le d'abord.
    echo.   Apres la conversion, le firmware doit etre passe en UEFI pour demarrer.
    echo.   L'ordinateur n'est PAS redemarre automatiquement.
    echo.
    choice /c ON /m "Voulez-vous continuer sous votre responsabilite"
    if errorlevel 2 goto :EOF
    echo list disk| diskpart
    echo.
    set "disk="
    set /p disk="Numero du disque a convertir, vide pour annuler : "
    if "%disk%"=="" (
        echo Aucun disque selectionne.
        goto :EOF
    )
    echo Validation du disque %disk%...
    mbr2gpt /validate /disk:%disk% /allowFullOS
    if errorlevel 1 (
        echo ERREUR : le disque n'est pas convertible ou est deja en GPT.
        goto :EOF
    )
    choice /c ON /m "Validation reussie. Convertir le disque %disk% maintenant"
    if errorlevel 2 goto :EOF
    mbr2gpt /convert /disk:%disk% /allowFullOS
    if errorlevel 1 (
        echo ERREUR : la conversion a echoue.
        goto :EOF
    )
    echo.
    echo Conversion reussie. Activez le mode UEFI dans le firmware, puis redemarrez.
    goto :EOF

:: ---------------------------------------------------------------------------
:: Outils reseau
:: ---------------------------------------------------------------------------
:Get_Wifi
    echo Reseaux Wi-Fi enregistres sur ce PC :
    netsh wlan show profile
    echo.
    set "wifi="
    set /p wifi=Reseau Wi-Fi =
    if "%wifi%"=="" (
        echo Le nom du reseau ne peut pas etre vide
        goto :EOF
    )
    echo.
    netsh wlan show profile name="%wifi%" key=clear
    echo.
    goto :EOF

:Set_Dns
    echo Indiquez la carte reseau dont vous voulez changer les DNS.
    netsh interface show interface
    echo.
    set "Red="
    set /p Red=Nom de l'interface a modifier =
    if "%Red%"=="" (
        echo Le nom du reseau ne peut pas etre vide
        goto :EOF
    )
    echo.
    set "DNS1="
    set /p DNS1=DNS principal a appliquer =
    if "%DNS1%"=="" (
        echo Le DNS principal ne peut pas etre vide
        goto :EOF
    )
    echo.
    set "DNS2="
    set /p DNS2=DNS secondaire a appliquer =
    if "%DNS2%"=="" (
        echo Le DNS secondaire ne peut pas etre vide
        goto :EOF
    )
    echo.
    netsh interface ipv4 set dnsservers "%Red%" static "%DNS1%" primary
    netsh interface ipv4 add dnsservers "%Red%" "%DNS2%" index=2
    echo.
    goto :EOF

:Test_Dns_s
    ::    Pinguer plusieurs serveurs DNS permet de voir lequel a le moins de
    :: latence et de pertes, pour choisir ensuite avec le selecteur DNS.
    echo Ping des principaux fournisseurs DNS.
    echo DNS Google
    ping 8.8.8.8
    ping 8.8.4.4
    echo.
    echo DNS Cloudflare
    ping 1.1.1.1
    ping 1.0.0.1
    echo.
    echo DNS OpenDNS
    ping 208.67.222.222
    ping 208.67.220.220
    echo.
    goto :EOF
