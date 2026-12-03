@echo off
setlocal EnableExtensions
:: ============================================================================
::  FixIt - outil de reparation et de nettoyage Windows
::  Projet d'origine : Ec-25/FixIt (MIT). Ce fork est maintenu en interne.
::  Voir CHANGELOG.md pour la liste des modifications. Garder ce fichier en ASCII.
:: ============================================================================
set "FIXIT_VERSION=1.0.0"
set "MODE="
set "LEVEL=B"
set "SILENT=0"
set "CLEARLOGS=0"
set "RC=0"
set "EMPTY_COUNT=0"

set "LOGTAG=fixit"
set "ARGS=%*"
:: Journal unique a la racine du lecteur systeme, commun a fixit.bat et packet_handler.bat.
:: Il est identifiable par le @ de son nom et recoit toutes les actions et la sortie des commandes.
set "LOGFILE=%SystemDrive%\@Arobase-FixIt.log"
:: Sauvegardes des journaux d'evenements, avant effacement
set "LOGDIR=%ProgramData%\FixIt\sauvegardes"
set "STAMP=run"
for /f "delims=" %%i in ('powershell -NoProfile -Command "Get-Date -Format yyyy-MM-dd_HH-mm-ss" 2^>nul') do set "STAMP=%%i"

:: Controle des droits administrateur
net session >nul 2>&1
if errorlevel 1 (
    (>> "%LOGFILE%" echo %date% %time% ^| %USERNAME%@%COMPUTERNAME% ^| %LOGTAG% ^| ERREUR droits administrateur manquants, arguments [%*]) 2>nul
    color 4f
    title FixIt necessite les droits ADMINISTRATEUR
    echo Le script n'est pas execute avec les droits administrateur.
    echo Veuillez lancer le script en tant qu'administrateur.
    if "%~1"=="" pause
    exit /b 5
)

if not exist "%LOGDIR%" mkdir "%LOGDIR%" >nul 2>&1
:: Rotation : au dela de 10 Mo, l'ancien journal devient @Arobase-FixIt.old.log
if exist "%LOGFILE%" for %%F in ("%LOGFILE%") do if %%~zF GTR 10485760 move /y "%LOGFILE%" "%SystemDrive%\@Arobase-FixIt.old.log" >nul 2>&1
call :Log "=========================================================="
call :Log "DEMARRAGE fixit %FIXIT_VERSION% - arguments [%ARGS%]"
call :Log "Utilisateur %USERDOMAIN%\%USERNAME% - poste %COMPUTERNAME% - script %~f0"
for /f "delims=" %%v in ('ver') do call :Log "Systeme %%v"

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
    call :Log "ERREUR option %~1 non reconnue"
    set "MODE=H"
    set "RC=2"
)
shift
goto :parse_args

:args_done
call :Log "ACTION demandee : mode [%MODE%]"
if not "%MODE%"=="H" call :Check_OS
if "%OS_OK%"=="0" (
    set "RC=6"
    goto :ExitNow
)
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
    echo Codes de retour : 0 ok, 1 une etape a echoue, 2 option inconnue, 5 pas administrateur, 6 Windows non pris en charge.
    echo Journal : %LOGFILE%
    goto :ExitNow

:Finish
    call :Maybe_Pause
    goto :ExitNow

:ExitNow
    call :Log "FIN fixit - code de retour %RC%"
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
    echo.       =                                                                                 =
echo.       =        4]     Reparations rapides                                               =
    echo.       =        QUITTER                                                                  =
    echo.       =        0]     Quitter                                                           =
    echo.       =                                                                                 =
    echo.       ===================================================================================
    echo.                                          par Ec25 - maintenu en interne
    echo.
    set "option="
    set /p option="Option : "
    call :Log "MENU View_Menu : choix [%option%]"
    if "%option%"=="" (set /a EMPTY_COUNT+=1) else (set "EMPTY_COUNT=0")
    if %EMPTY_COUNT% GTR 10 (
        call :Log "ERREUR entree standard fermee ou vide, sortie du menu"
        set "RC=1"
        goto :ExitNow
    )
    if "%option%"=="0" goto :ExitNow
    if /i "%option%"=="s" call :Quick_Repair
    if /i "%option%"=="c" call :Quick_Clean
    if /i "%option%"=="t" call :View_Scheduled_Tasks
    if "%option%"=="1" call :View_System_Tools
    if "%option%"=="2" call :View_Web_Tools
    if "%option%"=="3" call :View_Cleaning_Tools
    if "%option%"=="4" call :View_Quick_Fixes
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
    call :Log "MENU View_Scheduled_Tasks : choix [%option%]"
    if "%option%"=="" (set /a EMPTY_COUNT+=1) else (set "EMPTY_COUNT=0")
    if %EMPTY_COUNT% GTR 10 (
        call :Log "ERREUR entree standard fermee ou vide, sortie du menu"
        set "RC=1"
        goto :EOF
    )
    if "%option%"=="0" goto :EOF
    if "%option%"=="1" call :Create_Task "Fixit.AutoRepair" "-R -B -Y"
    if "%option%"=="2" call :Create_Task "Fixit.AutoClean" "-C -B -Y"
    if "%option%"=="3" call :Remove_Tasks
    pause
    goto :View_Scheduled_Tasks

:Create_Task
    call :Log "FONCTION Create_Task"
    :: %~1 = nom de la tache, %~2 = arguments. Execution sous SYSTEM, sans session ouverte.
    schtasks /create /tn "%~1" /tr "\"%~dp0fixit.bat\" %~2" /sc monthly /d 1 /st 12:00 /ru SYSTEM /rl HIGHEST /F >> "%LOGFILE%" 2>&1
    if errorlevel 1 (
        call :Say "Erreur lors de la creation de la tache planifiee %~1."
    ) else (
        call :Say "Tache planifiee %~1 creee avec succes."
    )
    goto :EOF

:Remove_Tasks
    call :Log "FONCTION Remove_Tasks"
    schtasks /delete /tn "Fixit.AutoRepair" /f >> "%LOGFILE%" 2>&1
    schtasks /delete /tn "Fixit.AutoClean" /f >> "%LOGFILE%" 2>&1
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
    call :Log "MENU View_System_Tools : choix [%option%]"
    if "%option%"=="" (set /a EMPTY_COUNT+=1) else (set "EMPTY_COUNT=0")
    if %EMPTY_COUNT% GTR 10 (
        call :Log "ERREUR entree standard fermee ou vide, sortie du menu"
        set "RC=1"
        goto :EOF
    )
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
    call :Log "MENU View_Web_Tools : choix [%option%]"
    if "%option%"=="" (set /a EMPTY_COUNT+=1) else (set "EMPTY_COUNT=0")
    if %EMPTY_COUNT% GTR 10 (
        call :Log "ERREUR entree standard fermee ou vide, sortie du menu"
        set "RC=1"
        goto :EOF
    )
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
    call :Log "MENU View_Cleaning_Tools : choix [%option%]"
    if "%option%"=="" (set /a EMPTY_COUNT+=1) else (set "EMPTY_COUNT=0")
    if %EMPTY_COUNT% GTR 10 (
        call :Log "ERREUR entree standard fermee ou vide, sortie du menu"
        set "RC=1"
        goto :EOF
    )
    if "%option%"=="0" goto :EOF
    if "%option%"=="1" call :Clear_Full
    if "%option%"=="2" cleanmgr
    if "%option%"=="3" call :Clear_Defender
    if "%option%"=="4" call :Clear_Recent_Files
    if "%option%"=="5" call :Clear_Event_Logs_Menu
    pause
    goto :View_Cleaning_Tools

:View_Quick_Fixes
    cls
    echo.
    echo.       ===================================================================================
    echo.                                                                                         =
    echo.       =        REPARATIONS RAPIDES                                                      =
    echo.                                                                                         =
    echo.       =        1]   Reinitialiser la pile reseau (redemarrage conseille)                =
    echo.       =        2]   Reparer le Microsoft Store (reinitialisation de l'application)      =
    echo.       =        3]   Debloquer l'impression (vide la file et relance le spouleur)        =
    echo.       =        4]   Reconstruire le cache des icones et des miniatures                  =
    echo.       =        5]   Resynchroniser l'heure du poste                                     =
    echo.       =        6]   Verifier la base WMI                                                =
    echo.       =        7]   Analyser le disque sans redemarrage (chkdsk /scan)                  =
    echo.       =        8]   Mettre a jour les signatures de Windows Defender                    =
    echo.                                                                                         =
    echo.       =        0]   Retour                                                              =
    echo.       ===================================================================================
    echo.
    set "option="
    set /p option="Option : "
    call :Log "MENU View_Quick_Fixes : choix [%option%]"
    if "%option%"=="" (set /a EMPTY_COUNT+=1) else (set "EMPTY_COUNT=0")
    if %EMPTY_COUNT% GTR 10 (
        call :Log "ERREUR entree standard fermee ou vide, sortie du menu"
        set "RC=1"
        goto :EOF
    )
    if "%option%"=="0" goto :EOF
    if "%option%"=="1" call :Fix_Network
    if "%option%"=="2" call :Fix_Store
    if "%option%"=="3" call :Fix_Printing
    if "%option%"=="4" call :Fix_Icon_Cache
    if "%option%"=="5" call :Fix_Time
    if "%option%"=="6" call :Fix_Wmi
    if "%option%"=="7" call :Fix_Disk_Scan
    if "%option%"=="8" call :Fix_Defender_Signatures
    pause
    goto :View_Quick_Fixes

:: ---------------------------------------------------------------------------
:: Reparations rapides
:: ---------------------------------------------------------------------------
:Fix_Network
    call :Log "FONCTION Fix_Network"
    call :Say "Reinitialisation de la pile reseau : Winsock, TCP/IP, cache DNS. Un redemarrage est conseille."
    choice /c ON /m "Continuer"
    call :LogEL "QUESTION Reinitialiser la pile reseau"
    if errorlevel 2 goto :EOF
    set "TEE_CMD=netsh winsock reset"
    call :RunTee
    set "TEE_CMD=netsh int ip reset"
    call :RunTee
    set "TEE_CMD=ipconfig /flushdns"
    call :RunTee
    call :Say "Pile reseau reinitialisee. Redemarrez le poste."
    goto :EOF

:Fix_Store
    call :Log "FONCTION Fix_Store"
    call :Say "Reinitialisation de l'application Microsoft Store..."
    set "TEE_CMD=powershell -NoProfile -Command Get-AppxPackage -AllUsers Microsoft.WindowsStore ^| Reset-AppxPackage"
    call :RunTee
    if errorlevel 1 (
        call :Say "Echec de la reinitialisation de Microsoft Store."
        set "RC=1"
    ) else (
        call :Say "Microsoft Store reinitialise."
    )
    goto :EOF

:Fix_Printing
    call :Log "FONCTION Fix_Printing"
    call :Say "Les travaux d'impression en attente seront supprimes."
    choice /c ON /m "Continuer"
    call :LogEL "QUESTION Debloquer l'impression"
    if errorlevel 2 goto :EOF
    net stop spooler /y >> "%LOGFILE%" 2>&1
    del /f /q "%SystemRoot%\System32\spool\PRINTERS\*" >> "%LOGFILE%" 2>&1
    net start spooler >> "%LOGFILE%" 2>&1
    if errorlevel 1 (
        call :Say "Le spouleur d'impression n'a pas redemarre."
        set "RC=1"
    ) else (
        call :Say "File d'impression videe, spouleur relance."
    )
    goto :EOF

:Fix_Icon_Cache
    call :Log "FONCTION Fix_Icon_Cache"
    call :Say "Reconstruction du cache des icones et des miniatures de l'utilisateur courant..."
    taskkill /f /im explorer.exe >> "%LOGFILE%" 2>&1
    del /f /q "%LocalAppData%\IconCache.db" >> "%LOGFILE%" 2>&1
    del /f /q /a "%LocalAppData%\Microsoft\Windows\Explorer\iconcache*" >> "%LOGFILE%" 2>&1
    del /f /q /a "%LocalAppData%\Microsoft\Windows\Explorer\thumbcache*" >> "%LOGFILE%" 2>&1
    start explorer.exe
    call :Say "Cache reconstruit, l'explorateur a ete relance."
    goto :EOF

:Fix_Time
    call :Log "FONCTION Fix_Time"
    call :Say "Resynchronisation de l'heure..."
    net start w32time >> "%LOGFILE%" 2>&1
    set "TEE_CMD=w32tm /resync /force"
    call :RunTee
    if errorlevel 1 (
        call :Say "La resynchronisation a echoue (service w32time ou serveur de temps injoignable)."
        set "RC=1"
    ) else (
        call :Say "Heure resynchronisee."
    )
    goto :EOF

:Fix_Wmi
    call :Log "FONCTION Fix_Wmi"
    call :Say "Verification de la base WMI..."
    set "TEE_CMD=winmgmt /verifyrepository"
    call :RunTee
    if errorlevel 1 (
        call :Say "La base WMI signale un probleme. Reparation manuelle : winmgmt /salvagerepository."
        set "RC=1"
    )
    goto :EOF

:Fix_Disk_Scan
    call :Log "FONCTION Fix_Disk_Scan"
    call :Say "Analyse en ligne du disque systeme (aucun redemarrage)..."
    set "TEE_CMD=chkdsk %SystemDrive% /scan"
    call :RunTee
    if errorlevel 1 (
        call :Say "chkdsk signale un probleme. Planifiez une verification complete (Outils systeme, option 4)."
        set "RC=1"
    )
    goto :EOF

:Fix_Defender_Signatures
    call :Log "FONCTION Fix_Defender_Signatures"
    call :Say "Mise a jour des signatures de Windows Defender..."
    set "TEE_CMD=powershell -NoProfile -Command Update-MpSignature"
    call :RunTee
    if errorlevel 1 (
        call :Say "La mise a jour des signatures a echoue."
        set "RC=1"
    )
    goto :EOF

:: ---------------------------------------------------------------------------
:: Fonctions de nettoyage
:: ---------------------------------------------------------------------------
:Clear_Warning
    call :Log "FONCTION Clear_Warning"
    call :Say "ATTENTION : cette operation supprime des fichiers temporaires."
    call :Say "Les fichiers des emplacements suivants seront supprimes :"
    call :Say "- dossier temp de chaque profil utilisateur"
    call :Say "- %SystemRoot%\Temp"
    call :Say "- corbeille de chaque lecteur"
    call :Say "Les journaux d'evenements Windows ne sont PAS touches."
    echo.
    if "%SILENT%"=="1" (
        set "confirm=1"
        goto :EOF
    )
    choice /c ON /m "Voulez-vous continuer le nettoyage"
    call :LogEL "QUESTION Voulez-vous continuer le nettoyage"
    if errorlevel 2 (set "confirm=0") else (set "confirm=1")
    goto :EOF

:Clear_Simple
    call :Log "FONCTION Clear_Simple"
    call :Clear_Warning
    if "%confirm%"=="0" goto :EOF
    call :Delete_Temp_Files
    call :Empty_Recycle_Bin
    call :Clear_Dns_Cache
    goto :EOF

:Clear_Full
    call :Log "FONCTION Clear_Full"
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
    call :Say "Nettoyage termine. Journal : %LOGFILE%"
    goto :EOF

:Quick_Clean
    call :Log "FONCTION Quick_Clean"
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
    call :Log "FONCTION Delete_Temp_Files"
    call :Say "Suppression des fichiers temporaires de tous les profils..."
    for /d %%U in ("%SystemDrive%\Users\*") do call :Clean_Dir "%%~fU\AppData\Local\Temp"
    call :Clean_Dir "%SystemRoot%\Temp"
    goto :EOF

:Empty_Recycle_Bin
    call :Log "FONCTION Empty_Recycle_Bin"
    call :Say "Vidage des corbeilles..."
    powershell -NoProfile -Command "Clear-RecycleBin -Force -ErrorAction SilentlyContinue" >> "%LOGFILE%" 2>&1
    goto :EOF

:Clear_Dns_Cache
    call :Log "FONCTION Clear_Dns_Cache"
    call :Say "Vidage du cache DNS..."
    ipconfig /flushdns >> "%LOGFILE%" 2>&1
    if errorlevel 1 (
        call :Say "Le cache DNS n'a pas pu etre vide."
    ) else (
        call :Say "Cache DNS vide avec succes."
    )
    goto :EOF

:Clear_Recent_History
    call :Log "FONCTION Clear_Recent_History"
    call :Say "Suppression de l'historique des fichiers recents de l'utilisateur courant..."
    del /f /q "%APPDATA%\Microsoft\Windows\Recent\*" >> "%LOGFILE%" 2>&1
    goto :EOF

:Clean_WER
    call :Log "FONCTION Clean_WER"
    call :Say "Suppression des rapports d'erreurs Windows..."
    call :Clean_Dir "%ProgramData%\Microsoft\Windows\WER\ReportQueue"
    call :Clean_Dir "%ProgramData%\Microsoft\Windows\WER\ReportArchive"
    goto :EOF

:Clean_WU_Cache
    call :Log "FONCTION Clean_WU_Cache"
    :: Ne touche qu'au cache de telechargement, les mises a jour installees restent intactes.
    call :Say "Nettoyage du cache de telechargement Windows Update..."
    set "WU_WAS_RUNNING=0"
    sc query wuauserv | find "RUNNING" >nul && set "WU_WAS_RUNNING=1"
    if "%WU_WAS_RUNNING%"=="1" net stop wuauserv >> "%LOGFILE%" 2>&1
    call :Clean_Dir "%SystemRoot%\SoftwareDistribution\Download"
    if "%WU_WAS_RUNNING%"=="1" net start wuauserv >> "%LOGFILE%" 2>&1
    goto :EOF

:Clean_Delivery_Optimization
    call :Log "FONCTION Clean_Delivery_Optimization"
    call :Say "Nettoyage du cache Delivery Optimization..."
    powershell -NoProfile -Command "Delete-DeliveryOptimizationCache -Force -ErrorAction SilentlyContinue" >> "%LOGFILE%" 2>&1
    goto :EOF

:DISM_Cleanup
    call :Log "FONCTION DISM_Cleanup"
    call :Say "Nettoyage du magasin de composants, DISM /StartComponentCleanup..."
    set "TEE_CMD=dism /Online /Cleanup-Image /StartComponentCleanup"
    call :RunTee
    if errorlevel 1 (
        call :Say "ERREUR : DISM StartComponentCleanup a echoue. Consultez les journaux systeme."
        set "RC=1"
    )
    goto :EOF

:Clear_Event_Logs_Menu
    call :Log "FONCTION Clear_Event_Logs_Menu"
    call :Say "ATTENTION : cette operation efface les journaux Application, System et Security."
    call :Say "Cela supprime la trace d'audit de la machine. Une sauvegarde de chaque journal est exportee"
    call :Say "d'abord dans %LOGDIR%."
    echo.
    choice /c ON /m "Effacer les journaux d'evenements Windows"
    call :LogEL "QUESTION Effacer les journaux d'evenements Windows"
    if errorlevel 2 goto :EOF
    call :Clear_Event_Logs
    goto :EOF

:Clear_Event_Logs
    call :Log "FONCTION Clear_Event_Logs"
    call :Say "Export puis effacement des journaux d'evenements..."
    for %%L in (Application System Security) do (
        wevtutil epl %%L "%LOGDIR%\eventlog_%%L_%STAMP%.evtx" >> "%LOGFILE%" 2>&1
        if errorlevel 1 (
            call :Say "La sauvegarde de %%L a echoue, journal NON efface."
        ) else (
            wevtutil cl %%L >> "%LOGFILE%" 2>&1
            call :Say "Journal %%L sauvegarde et efface."
        )
    )
    goto :EOF

:Clear_Defender
    call :Log "FONCTION Clear_Defender"
    call :Say "ATTENTION : cette operation supprime l'historique des detections de Windows Defender."
    call :Say "Cet historique peut servir a analyser un incident."
    echo.
    choice /c ON /m "Voulez-vous continuer"
    call :LogEL "QUESTION Voulez-vous continuer"
    if errorlevel 2 goto :EOF
    call :Say "Suppression de l'historique de Defender..."
    call :Clean_Dir "%ProgramData%\Microsoft\Windows Defender\Scans\History\Service"
    goto :EOF

:Clear_Recent_Files
    call :Log "FONCTION Clear_Recent_Files"
    call :Say "ATTENTION : cette operation supprime l'historique des fichiers recents de l'utilisateur courant."
    echo.
    choice /c ON /m "Voulez-vous continuer"
    call :LogEL "QUESTION Voulez-vous continuer"
    if errorlevel 2 goto :EOF
    call :Clear_Recent_History
    goto :EOF

:: ---------------------------------------------------------------------------
:: Fonctions de reparation
:: ---------------------------------------------------------------------------
:Quick_Repair
    call :Log "FONCTION Quick_Repair"
    call :Repair_Full
    pause
    goto :EOF

:Repair_Simple
    call :Log "FONCTION Repair_Simple"
    call :Sfc
    call :DISM_Scan
    call :DISM_Check
    goto :EOF

:Repair_Full
    call :Log "FONCTION Repair_Full"
    call :Repair_Simple
    call :DISM_Restore
    call :Defrag_C
    goto :EOF

:Sfc
    call :Log "FONCTION Sfc"
    call :Say "Verification des fichiers systeme, sfc /scannow..."
    call :Say "Cela peut prendre quelques minutes, veuillez patienter."
    set "TEE_CMD=sfc /scannow"
    call :RunTee
    if errorlevel 1 (
        call :Say "ERREUR : sfc a signale un probleme. Consultez CBS.log."
        set "RC=1"
    )
    goto :EOF

:DISM_Scan
    call :Log "FONCTION DISM_Scan"
    call :Say "Analyse de l'etat de l'image systeme, DISM /ScanHealth..."
    set "TEE_CMD=dism /Online /Cleanup-Image /ScanHealth"
    call :RunTee
    if errorlevel 1 (
        call :Say "ERREUR : DISM ScanHealth a echoue. Consultez les journaux systeme."
        set "RC=1"
    )
    goto :EOF

:DISM_Check
    call :Log "FONCTION DISM_Check"
    call :Say "Verification de l'image systeme, DISM /CheckHealth..."
    set "TEE_CMD=dism /Online /Cleanup-Image /CheckHealth"
    call :RunTee
    if errorlevel 1 (
        call :Say "ERREUR : DISM CheckHealth a echoue. Consultez les journaux systeme."
        set "RC=1"
    )
    goto :EOF

:DISM_Restore
    call :Log "FONCTION DISM_Restore"
    call :DISM_Cleanup
    call :Say "Reparation de l'image systeme, DISM /RestoreHealth..."
    call :Say "Cela peut prendre plusieurs minutes, veuillez patienter."
    set "TEE_CMD=dism /Online /Cleanup-Image /RestoreHealth"
    call :RunTee
    if errorlevel 1 (
        call :Say "ERREUR : DISM RestoreHealth a echoue. Consultez les journaux systeme."
        set "RC=1"
    )
    goto :EOF

:Defrag_C
    call :Log "FONCTION Defrag_C"
    :: /O choisit la bonne optimisation : TRIM sur SSD, defragmentation sur HDD.
    call :Say "Optimisation du lecteur %SystemDrive%..."
    set "TEE_CMD=defrag %SystemDrive% /O /U /V"
    call :RunTee
    if errorlevel 1 set "RC=1"
    goto :EOF

:Force_System_Update
    call :Log "FONCTION Force_System_Update"
    :: wuauclt ne fonctionne plus sous Windows 11, UsoClient le remplace.
    call :Say "Recherche des mises a jour..."
    UsoClient StartScan
    UsoClient StartDownload
    UsoClient StartInstall
    call :Say "Les mises a jour s'executent en arriere-plan et peuvent prendre du temps."
    goto :EOF

:Check_System_Data_Structure
    call :Log "FONCTION Check_System_Data_Structure"
    call :Say "ATTENTION : un redemarrage est necessaire, enregistrez tout avant de continuer."
    echo.
    choice /c ON /m "Planifier une verification complete du disque, chkdsk /F /R, au prochain redemarrage"
    call :LogEL "QUESTION Planifier une verification complete du disque, chkdsk /F /R, au prochain redemarrage"
    if errorlevel 2 goto :EOF
    :: Y pour Windows en anglais, O pour Windows en francais : la reponse non valide est ignoree
    (echo Y& echo O) | chkdsk %SystemDrive% /F /R >> "%LOGFILE%" 2>&1
    choice /c ON /m "Redemarrer dans 60 secondes"
    call :LogEL "QUESTION Redemarrer dans 60 secondes"
    if errorlevel 2 goto :EOF
    shutdown /r /t 60 /c "FixIt : verification du disque planifiee. Lancez shutdown /a pour annuler." >> "%LOGFILE%" 2>&1
    goto :EOF

:Convert_Mbr_To_Gpt
    call :Log "FONCTION Convert_Mbr_To_Gpt"
    cls
    echo.
    echo.   ====================== Conversion MBR vers GPT ======================
    echo.
    call :Say "   ATTENTION : cette operation convertit un disque de MBR en GPT."
    call :Say "   Elle n'est PAS reversible. Faites d'abord une sauvegarde."
    call :Say "   Si BitLocker est actif sur le disque, suspendez-le ou dechiffrez-le d'abord."
    call :Say "   Apres la conversion, le firmware doit etre passe en UEFI pour demarrer."
    call :Say "   L'ordinateur n'est PAS redemarre automatiquement."
    echo.
    choice /c ON /m "Voulez-vous continuer sous votre responsabilite"
    call :LogEL "QUESTION Voulez-vous continuer sous votre responsabilite"
    if errorlevel 2 goto :EOF
    echo list disk| diskpart
    echo.
    set "disk="
    set /p disk="Numero du disque a convertir, vide pour annuler : "
    if "%disk%"=="" (
        call :Say "Aucun disque selectionne."
        goto :EOF
    )
    call :Say "Validation du disque %disk%..."
    set "TEE_CMD=mbr2gpt /validate /disk:%disk% /allowFullOS"
    call :RunTee
    if errorlevel 1 (
        call :Say "ERREUR : le disque n'est pas convertible ou est deja en GPT."
        goto :EOF
    )
    choice /c ON /m "Validation reussie. Convertir le disque %disk% maintenant"
    call :LogEL "QUESTION Validation reussie. Convertir le disque %disk% maintenant"
    if errorlevel 2 goto :EOF
    set "TEE_CMD=mbr2gpt /convert /disk:%disk% /allowFullOS"
    call :RunTee
    if errorlevel 1 (
        call :Say "ERREUR : la conversion a echoue."
        goto :EOF
    )
    echo.
    call :Say "Conversion reussie. Activez le mode UEFI dans le firmware, puis redemarrez."
    goto :EOF

:: ---------------------------------------------------------------------------
:: Outils reseau
:: ---------------------------------------------------------------------------
:Get_Wifi
    call :Log "FONCTION Get_Wifi"
    call :Say "Reseaux Wi-Fi enregistres sur ce PC :"
    set "TEE_CMD=netsh wlan show profile"
    call :RunTee
    echo.
    set "wifi="
    set /p wifi=Reseau Wi-Fi =
    if "%wifi%"=="" (
        call :Say "Le nom du reseau ne peut pas etre vide"
        goto :EOF
    )
    echo.
    call :Log "Affichage de la cle Wi-Fi du reseau %wifi% (valeur NON journalisee)"
    netsh wlan show profile name="%wifi%" key=clear
    echo.
    goto :EOF

:Set_Dns
    call :Log "FONCTION Set_Dns"
    call :Say "Indiquez la carte reseau dont vous voulez changer les DNS."
    set "TEE_CMD=netsh interface show interface"
    call :RunTee
    echo.
    set "Red="
    set /p Red=Nom de l'interface a modifier =
    if "%Red%"=="" (
        call :Say "Le nom du reseau ne peut pas etre vide"
        goto :EOF
    )
    echo.
    set "DNS1="
    set /p DNS1=DNS principal a appliquer =
    if "%DNS1%"=="" (
        call :Say "Le DNS principal ne peut pas etre vide"
        goto :EOF
    )
    echo.
    set "DNS2="
    set /p DNS2=DNS secondaire a appliquer =
    if "%DNS2%"=="" (
        call :Say "Le DNS secondaire ne peut pas etre vide"
        goto :EOF
    )
    echo.
    set TEE_CMD=netsh interface ipv4 set dnsservers "%Red%" static "%DNS1%" primary
    call :RunTee
    set TEE_CMD=netsh interface ipv4 add dnsservers "%Red%" "%DNS2%" index=2
    call :RunTee
    echo.
    goto :EOF

:Test_Dns_s
    call :Log "FONCTION Test_Dns_s"
    ::    Pinguer plusieurs serveurs DNS permet de voir lequel a le moins de
    :: latence et de pertes, pour choisir ensuite avec le selecteur DNS.
    call :Say "Ping des principaux fournisseurs DNS."
    call :Say "DNS Google"
    set "TEE_CMD=ping 8.8.8.8"
    call :RunTee
    set "TEE_CMD=ping 8.8.4.4"
    call :RunTee
    echo.
    call :Say "DNS Cloudflare"
    set "TEE_CMD=ping 1.1.1.1"
    call :RunTee
    set "TEE_CMD=ping 1.0.0.1"
    call :RunTee
    echo.
    call :Say "DNS OpenDNS"
    set "TEE_CMD=ping 208.67.222.222"
    call :RunTee
    set "TEE_CMD=ping 208.67.220.220"
    call :RunTee
    echo.
    goto :EOF

:: ---------------------------------------------------------------------------
:: Controle de version : Windows 11 poste de travail, versions encore maintenues.
:: 25H2 (build 26200), 26H1 (28000), 26H2 (26300) et suivantes. La 24H2 (26100) n'est
:: acceptee qu'en Enterprise et Education (fin de maintenance le 12 octobre 2027).
:: Pour une machine de test : FIXIT_ALLOW_UNSUPPORTED_OS=1 ignore ce controle.
:: ---------------------------------------------------------------------------
:Check_OS
    set "OS_OK=1"
    set "OS_BUILD=0"
    set "OS_TYPE=0"
    set "OS_ED=inconnue"
    for /f "usebackq tokens=1-3" %%a in (`powershell -NoProfile -Command "$o = Get-CimInstance Win32_OperatingSystem; $e = (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion').EditionID; '{0} {1} {2}' -f $o.BuildNumber, $o.ProductType, $e" 2^>nul`) do (
        set "OS_BUILD=%%a"
        set "OS_TYPE=%%b"
        set "OS_ED=%%c"
    )
    call :Log "Systeme detecte : build %OS_BUILD%, type %OS_TYPE% (1 = poste de travail), edition %OS_ED%"
    if "%FIXIT_ALLOW_UNSUPPORTED_OS%"=="1" (
        call :Log "ATTENTION controle de version ignore, FIXIT_ALLOW_UNSUPPORTED_OS=1, reserve aux machines de test"
        goto :EOF
    )
    if not "%OS_TYPE%"=="1" (
        set "OS_OK=0"
        call :Say "REFUSE : FixIt est prevu pour Windows 11 sur poste de travail, pas pour Windows Server."
        goto :OS_Refused
    )
    if %OS_BUILD% LSS 26100 (
        set "OS_OK=0"
        call :Say "REFUSE : build %OS_BUILD% trop ancienne. FixIt demande Windows 11 25H2 ou plus recent."
        goto :OS_Refused
    )
    if %OS_BUILD% LSS 26200 (
        echo %OS_ED% | findstr /i /c:"Enterprise" /c:"Education" >nul
        if errorlevel 1 (
            set "OS_OK=0"
            call :Say "REFUSE : Windows 11 24H2 ne recoit plus de mises a jour en edition %OS_ED% depuis le 13 octobre 2026."
            goto :OS_Refused
        )
        call :Say "ATTENTION : Windows 11 24H2 Enterprise ou Education n'est maintenue que jusqu'au 12 octobre 2027."
    )
    goto :EOF

:OS_Refused
    call :Say "Versions acceptees : 25H2 (build 26200), 26H1 (28000), 26H2 (26300) et suivantes. Build detectee : %OS_BUILD%."
    goto :EOF

:: ---------------------------------------------------------------------------
:: Journal : une ligne par evenement, dans le journal unique de la racine.
:: Ces sous-routines conservent ERRORLEVEL, elles peuvent etre appelees n'importe ou.
:: ---------------------------------------------------------------------------
:Log
    set "LG_EL=%errorlevel%"
    setlocal EnableDelayedExpansion
    set "LG_MSG=%~1"
    set "LG_T=%time: =0%"
    >> "%LOGFILE%" echo(!date! !LG_T:~0,8! ^| %USERDOMAIN%\%USERNAME%@%COMPUTERNAME% ^| %LOGTAG% ^| !LG_MSG!
    endlocal & exit /b %LG_EL%

:LogEL
    set "LE_EL=%errorlevel%"
    call :Log "%~1 (code %LE_EL%)"
    exit /b %LE_EL%

:Say
    setlocal EnableDelayedExpansion
    set "SY_MSG=%~1"
    echo(!SY_MSG!
    endlocal
    call :Log "%~1"
    goto :EOF

:: Lance la commande de TEE_CMD, l'affiche et l'ecrit dans le journal, renvoie son code de retour.
:RunTee
    call :Log "COMMANDE : %TEE_CMD%"
    powershell -NoProfile -Command "& cmd /c $env:TEE_CMD 2>&1 | ForEach-Object { ([string]$_).Replace([string][char]0,'') } | ForEach-Object { Add-Content -LiteralPath $env:LOGFILE -Value $_ -Encoding ASCII; $_ }; exit $LASTEXITCODE"
    set "TEE_RC=%errorlevel%"
    call :Log "COMMANDE terminee, code %TEE_RC%"
    exit /b %TEE_RC%
