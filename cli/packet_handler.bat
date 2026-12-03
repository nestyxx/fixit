@echo off
setlocal EnableExtensions
:: ============================================================================
::  FixIt packet_handler (Win Tools) - system shortcuts, services, settings,
::  packages and debloat.
::  Original project: Ec-25/FixIt (MIT). This fork is maintained internally.
::  See CHANGELOG.md for the list of changes. Keep this file ASCII only.
:: ============================================================================
set "PH_VERSION=1.2.0"
set "MODE="
set "SILENT=0"
set "FORCE=0"
set "RC=0"
set "restorePoint=0"
set "GUARD_OK=1"
set "RP_OK=1"

:: Check administrative privileges
net session >nul 2>&1
if errorlevel 1 (
    color 4f
    title Win Tools requires ADMINISTRATOR PRIVILEGES
    echo The script is not running with administrative privileges.
    echo Please run the script as administrator.
    if "%~1"=="" pause
    exit /b 5
)

:: Logs live in a fixed, writable place
set "LOGDIR=%ProgramData%\FixIt\logs"
if not exist "%LOGDIR%" mkdir "%LOGDIR%" >nul 2>&1
set "STAMP=run"
for /f "delims=" %%i in ('powershell -NoProfile -Command "Get-Date -Format yyyy-MM-dd_HH-mm-ss" 2^>nul') do set "STAMP=%%i"
set "LOGFILE=%LOGDIR%\packet_handler_%STAMP%.log"
echo packet_handler %PH_VERSION% started %STAMP% >> "%LOGFILE%" 2>&1

:: ---------------------------------------------------------------------------
:: Flags (any order)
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
    echo flag "%~1" not recognized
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
    echo Use: packet_handler.bat [-H] [-D ^| -S ^| -T ^| -U ^| -X ^| -M] [-Y] [-FORCE]
    echo.
    echo Command line options:
    echo   -H      Displays this help screen.
    echo   -D      Debloat: remove pre-installed apps and a few consumer features.
    echo   -S      Disable a short list of unneeded services.
    echo   -T      Disable telemetry through policy and services.
    echo   -U      Repair Windows Update ^(reset components, remove old FixIt blocks^).
    echo   -X      Restore the default start type of services older versions disabled.
    echo   -M      Open Microsoft Malicious Software Removal tool.
    echo   -Y      Silent: no confirmation prompt and no pause.
    echo   -FORCE  Allow -D on domain joined or Entra ID joined computers.
    echo.
    echo Exit codes: 0 ok, 2 bad flag, 3 no restore point, 4 refused on managed computer, 5 not administrator.
    echo Logs: %LOGDIR%
    goto :ExitNow

:Finish
    if "%SILENT%"=="0" pause
    goto :ExitNow

:ExitNow
    endlocal & exit /b %RC%

:: ---------------------------------------------------------------------------
:: Shared helpers
:: ---------------------------------------------------------------------------
:Guard_Managed
    :: Refuse risky changes on domain joined or Entra ID joined computers unless -FORCE
    set "GUARD_OK=1"
    if "%FORCE%"=="1" goto :EOF
    set "MANAGED="
    powershell -NoProfile -Command "if ((Get-CimInstance Win32_ComputerSystem).PartOfDomain) { exit 1 } else { exit 0 }" >nul 2>&1
    if errorlevel 1 set "MANAGED=domain"
    dsregcmd /status 2>nul | findstr /i /c:"AzureAdJoined : YES" >nul && set "MANAGED=Entra ID"
    if defined MANAGED (
        echo REFUSED: this computer is managed - %MANAGED% joined.
        echo Policies of the organisation own these settings. Use -FORCE to override.
        set "GUARD_OK=0"
        set "RC=4"
    )
    goto :EOF

:Restore_Point
    set "RP_OK=1"
    if "%restorePoint%"=="1" goto :EOF
    echo Creating a restore point...
    reg add "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore" /v SystemRestorePointCreationFrequency /t REG_DWORD /d 0 /f >nul 2>&1
    powershell -NoProfile -Command "try { Enable-ComputerRestore -Drive ($env:SystemDrive + '\'); Checkpoint-Computer -Description 'FixIt packet_handler' -RestorePointType MODIFY_SETTINGS -ErrorAction Stop; exit 0 } catch { Write-Host $_.Exception.Message; exit 1 }"
    set "RP_RC=%errorlevel%"
    reg delete "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore" /v SystemRestorePointCreationFrequency /f >nul 2>&1
    if "%RP_RC%"=="0" (
        set "restorePoint=1"
        goto :EOF
    )
    echo WARNING: the restore point could not be created.
    if "%SILENT%"=="1" (
        set "RP_OK=0"
        set "RC=3"
        goto :EOF
    )
    choice /c YN /m "Continue WITHOUT a restore point"
    if errorlevel 2 (set "RP_OK=0") else (set "restorePoint=1")
    goto :EOF

:Disable_Service
    echo Disabling service %~1
    sc config "%~1" start= disabled >> "%LOGFILE%" 2>&1
    sc stop "%~1" >> "%LOGFILE%" 2>&1
    goto :EOF

:Set_Start
    :: %~1 = service, %~2 = auto / demand / delayed-auto / disabled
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
    :: Short, low risk list. Not touched on purpose: Netlogon, BITS, SysMain, defragsvc,
    :: TapiSrv, BDESVC, CertPropSvc, RmSvc, PcaSvc, WbioSrvc, SharedAccess.
    call :Restore_Point
    if "%RP_OK%"=="0" goto :EOF
    for %%S in (Fax MapsBroker SNMPTRAP RemoteRegistry DiagTrack dmwappushservice) do call :Disable_Service %%S
    echo Done.
    goto :EOF

:Do_Xbox
    call :Restore_Point
    if "%RP_OK%"=="0" goto :EOF
    for %%S in (XblGameSave XboxNetApiSvc XboxGipSvc) do call :Disable_Service %%S
    echo Done.
    goto :EOF

:Do_Telemetry
    call :Restore_Point
    if "%RP_OK%"=="0" goto :EOF
    reg add "HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection" /v AllowTelemetry /t REG_DWORD /d 0 /f
    call :Disable_Service DiagTrack
    call :Disable_Service dmwappushservice
    echo Telemetry policy set to 0. Note: Pro editions treat 0 as the Required level.
    goto :EOF

:Do_UpdateReset
    echo Removing update blocks set by older FixIt versions...
    for %%K in ("HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU" "HKLM\SOFTWARE\Wow6432Node\Policies\Microsoft\Windows\WindowsUpdate\AU") do (
        reg delete %%K /v NoAutoUpdate /f >nul 2>&1
        reg delete %%K /v AUOptions /f >nul 2>&1
        reg delete %%K /v ScheduledInstallDay /f >nul 2>&1
        reg delete %%K /v ScheduledInstallTime /f >nul 2>&1
    )
    :: *S-1-1-0 is the Everyone SID, valid on every Windows language
    icacls "%WinDir%\System32\MusNotification.exe" /remove:d *S-1-1-0 >> "%LOGFILE%" 2>&1
    icacls "%WinDir%\System32\MusNotificationUx.exe" /remove:d *S-1-1-0 >> "%LOGFILE%" 2>&1
    icacls "%WinDir%\System32\MusNotification.exe" /setowner "NT SERVICE\TrustedInstaller" >> "%LOGFILE%" 2>&1
    icacls "%WinDir%\System32\MusNotificationUx.exe" /setowner "NT SERVICE\TrustedInstaller" >> "%LOGFILE%" 2>&1
    call :Set_Start BITS demand
    call :Set_Start wuauserv demand
    echo Resetting Windows Update components...
    for %%S in (wuauserv cryptsvc bits msiserver) do net stop %%S /y >> "%LOGFILE%" 2>&1
    if exist "%SystemRoot%\SoftwareDistribution.old" rd /s /q "%SystemRoot%\SoftwareDistribution.old" >> "%LOGFILE%" 2>&1
    if exist "%SystemRoot%\System32\catroot2.old" rd /s /q "%SystemRoot%\System32\catroot2.old" >> "%LOGFILE%" 2>&1
    if exist "%SystemRoot%\SoftwareDistribution" ren "%SystemRoot%\SoftwareDistribution" SoftwareDistribution.old >> "%LOGFILE%" 2>&1
    if exist "%SystemRoot%\System32\catroot2" ren "%SystemRoot%\System32\catroot2" catroot2.old >> "%LOGFILE%" 2>&1
    for %%S in (cryptsvc bits wuauserv msiserver) do net start %%S >> "%LOGFILE%" 2>&1
    echo Windows Update components reset. Check for updates in Windows Update.
    goto :EOF

:Do_ServicesRestore
    echo Restoring default start types of services disabled by older versions...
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
    echo Done. Defaults are those of Windows 10 and 11 client editions. Reboot the computer.
    goto :EOF

:Do_Debloat
    call :Guard_Managed
    if "%GUARD_OK%"=="0" goto :EOF
    echo.
    echo The Debloat option removes pre-installed Windows apps for ALL users and turns off
    echo consumer features. It does NOT disable Windows Update, does NOT edit the hosts file,
    echo does NOT add firewall rules and does NOT remove OneDrive.
    echo Removed apps can be restored with Packages option 5 or from the Microsoft Store.
    echo Do not turn off the computer or close this window during the execution.
    echo.
    if "%SILENT%"=="0" (
        choice /c YN /m "Are you sure"
        if errorlevel 2 goto :EOF
    )
    call :Restore_Point
    if "%RP_OK%"=="0" goto :EOF

    echo Uninstalling default apps...
    :: Kept on purpose: Snipping Tool, Camera, Sound Recorder, Alarms, OneNote, People,
    :: Mail and Calendar, Phone Link, Dolby Access and the Keeper password manager.
    set "apps=Microsoft.549981C3F5F10 Microsoft.3DBuilder Microsoft.Appconnector Microsoft.BingFinance Microsoft.BingNews Microsoft.BingSports Microsoft.BingTranslator Microsoft.BingWeather Microsoft.BingFoodAndDrink Microsoft.BingHealthAndFitness Microsoft.BingTravel Microsoft.GamingServices Microsoft.MicrosoftOfficeHub Microsoft.MicrosoftPowerBIForWindows Microsoft.MicrosoftSolitaireCollection Microsoft.MinecraftUWP Microsoft.NetworkSpeedTest Microsoft.Print3D Microsoft.SkypeApp Microsoft.Wallet Microsoft.WindowsMaps Microsoft.WindowsPhone Microsoft.Xbox.TCUI Microsoft.XboxApp Microsoft.XboxGameOverlay Microsoft.XboxGamingOverlay Microsoft.XboxSpeechToTextOverlay Microsoft.ZuneMusic Microsoft.ZuneVideo Microsoft.CommsPhone Microsoft.ConnectivityStore Microsoft.GetHelp Microsoft.Getstarted Microsoft.Messaging Microsoft.Office.Sway Microsoft.OneConnect Microsoft.WindowsFeedbackHub Microsoft.Microsoft3DViewer Microsoft.WindowsReadingList Microsoft.MixedReality.Portal 2FE3CB00.PicsArt-PhotoStudio 46928bounde.EclipseManager 4DF9E0F8.Netflix 613EBCEA.PolarrPhotoEditorAcademicEdition 6Wunderkinder.Wunderlist 7EE7776C.LinkedInforWindows 89006A2E.AutodeskSketchBook 9E2F88E3.Twitter A278AB0D.DisneyMagicKingdoms A278AB0D.MarchofEmpires ActiproSoftwareLLC.562882FEEB491 CAF9E577.Plex ClearChannelRadioDigital.iHeartRadio D52A8D61.FarmVille2CountryEscape D5EA27B7.Duolingo-LearnLanguagesforFree DB6EA5DB.CyberLinkMediaSuiteEssentials Drawboard.DrawboardPDF Facebook.Facebook Fitbit.FitbitCoach Flipboard.Flipboard GAMELOFTSA.Asphalt8Airborne NORDCURRENT.COOKINGFEVER PandoraMediaInc.29680B314EFC2 Playtika.CaesarsSlotsFreeCasino ShazamEntertainmentLtd.Shazam SlingTVLLC.SlingTV SpotifyAB.SpotifyMusic ThumbmunkeysLtd.PhototasticCollage TuneIn.TuneInRadio WinZipComputing.WinZipUniversal XINGAG.XING flaregamesGmbH.RoyalRevolt2 king.com.* A025C540.Yandex.Music"
    powershell -NoProfile -Command "$apps=@('%apps: =','%'); foreach ($n in $apps) { Write-Host ('Removing ' + $n); Get-AppxPackage -Name $n -AllUsers | Remove-AppxPackage -AllUsers -ErrorAction SilentlyContinue; Get-AppxProvisionedPackage -Online | Where-Object { $_.DisplayName -like $n } | Remove-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue | Out-Null }" >> "%LOGFILE%" 2>&1

    echo Preventing apps from re-installing...
    set "cdm=ContentDeliveryAllowed FeatureManagementEnabled OemPreInstalledAppsEnabled PreInstalledAppsEnabled PreInstalledAppsEverEnabled SilentInstalledAppsEnabled SubscribedContent-314559Enabled SubscribedContent-338387Enabled SubscribedContent-338388Enabled SubscribedContent-338389Enabled SubscribedContent-338393Enabled SubscribedContentEnabled SystemPaneSuggestionsEnabled"
    for %%i in (%cdm%) do reg add "HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager" /v %%i /t REG_DWORD /d 0 /f >> "%LOGFILE%" 2>&1
    reg add "HKLM\SOFTWARE\Policies\Microsoft\Windows\CloudContent" /v "DisableWindowsConsumerFeatures" /t REG_DWORD /d 1 /f >> "%LOGFILE%" 2>&1

    echo Disabling unneeded Windows services...
    set "services=diagnosticshub.standardcollector.service DiagTrack dmwappushservice lfsvc MapsBroker NetTcpPortSharing RemoteRegistry WMPNetworkSvc XblAuthManager XblGameSave XboxNetApiSvc"
    for %%i in (%services%) do call :Disable_Service %%i

    echo Disabling telemetry through policy...
    reg add "HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection" /v "AllowTelemetry" /t REG_DWORD /d 0 /f >> "%LOGFILE%" 2>&1

    echo Disabling peer to peer delivery of updates...
    reg add "HKLM\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization" /v "DODownloadMode" /t REG_DWORD /d 0 /f >> "%LOGFILE%" 2>&1

    echo Done. Sign out or restart the computer to finish. Log: %LOGFILE%
    goto :EOF

:Do_OneDrive
    echo WARNING: this removes OneDrive from this computer and disables file sync by policy.
    echo Do NOT use it on computers that sync SharePoint or OneDrive for Business.
    echo The user OneDrive folder is never deleted unless it is empty.
    echo.
    choice /c YN /m "Remove OneDrive"
    if errorlevel 2 goto :EOF
    call :Restore_Point
    if "%RP_OK%"=="0" goto :EOF
    echo Kill OneDrive process
    taskkill /f /im OneDrive.exe >nul 2>&1
    echo Remove OneDrive
    if exist "%SystemRoot%\System32\OneDriveSetup.exe" "%SystemRoot%\System32\OneDriveSetup.exe" /uninstall
    if exist "%SystemRoot%\SysWOW64\OneDriveSetup.exe" "%SystemRoot%\SysWOW64\OneDriveSetup.exe" /uninstall
    echo Removing OneDrive leftovers
    rmdir /s /q "%localappdata%\Microsoft\OneDrive" >> "%LOGFILE%" 2>&1
    rmdir /s /q "%programdata%\Microsoft OneDrive" >> "%LOGFILE%" 2>&1
    rmdir /s /q "%systemdrive%\OneDriveTemp" >> "%LOGFILE%" 2>&1
    :: Non recursive: only removes the folder when it is empty
    rmdir "%userprofile%\OneDrive" >nul 2>&1
    echo Disable OneDrive via policy
    reg add "HKLM\SOFTWARE\Policies\Microsoft\Windows\OneDrive" /v "DisableFileSyncNGSC" /t REG_DWORD /d 1 /f
    echo Remove OneDrive from explorer sidebar
    reg add "HKCR\CLSID\{018D5C66-4533-4307-9B53-224DE2ED1FE6}" /v "System.IsPinnedToNameSpaceTree" /t REG_DWORD /d 0 /f
    reg add "HKCR\Wow6432Node\CLSID\{018D5C66-4533-4307-9B53-224DE2ED1FE6}" /v "System.IsPinnedToNameSpaceTree" /t REG_DWORD /d 0 /f
    echo Removing run hook for new users
    reg load "HKU\FixItDefault" "C:\Users\Default\NTUSER.DAT" >nul 2>&1
    if not errorlevel 1 (
        reg delete "HKU\FixItDefault\SOFTWARE\Microsoft\Windows\CurrentVersion\Run" /v "OneDriveSetup" /f >nul 2>&1
        reg unload "HKU\FixItDefault" >nul 2>&1
    )
    echo Removing start menu entry and scheduled tasks
    del /f /q "%userprofile%\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\OneDrive.lnk" >nul 2>&1
    powershell -NoProfile -Command "Get-ScheduledTask -TaskName 'OneDrive*' -ErrorAction SilentlyContinue | Unregister-ScheduledTask -Confirm:$false" >> "%LOGFILE%" 2>&1
    call :Restart_Explorer
    echo OneDrive removed. To undo: winget install Microsoft.OneDrive and delete the policy value DisableFileSyncNGSC.
    goto :EOF

:Do_Office_Uninstall
    :: Official Microsoft Support and Recovery Assistant scrub tool, signature checked before it runs.
    set "SARA=%TEMP%\SetupProd_OffScrub.exe"
    echo Downloading the Microsoft Office uninstall tool...
    powershell -NoProfile -Command "try { Invoke-WebRequest -UseBasicParsing -Uri 'https://aka.ms/SaRA-officeUninstallFromPC' -OutFile '%SARA%' -ErrorAction Stop } catch { exit 1 }"
    if errorlevel 1 (
        echo Download failed.
        goto :EOF
    )
    powershell -NoProfile -Command "$s = Get-AuthenticodeSignature '%SARA%'; if ($s.Status -eq 'Valid' -and $s.SignerCertificate.Subject -like '*O=Microsoft Corporation*') { exit 0 } else { exit 1 }"
    if errorlevel 1 (
        echo ERROR: the downloaded file has no valid Microsoft signature. It was deleted.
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
echo.       =        1]     System Tools Shortcuts                                            =
echo.       =                                                                                 =
echo.       =        2]     Process and Services                                              =
echo.       =                                                                                 =
echo.       =        3]     System Settings                                                   =
echo.       =                                                                                 =
echo.       =        4]     Packages                                                          =
echo.       =                                                                                 =
echo.       =        5]     Debloat                                                           =
echo.       =                                                                                 =
echo.       =        EXIT                                                                     =
echo.       =        0]     Go Out                                                            =
echo.       =                                                                                 =
echo.       ===================================================================================
echo.                                          by Ec25 - maintained internally
echo.
set "option="
set /p option="Option: "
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
echo.       =                                    SHORTCUTS                                    =
echo.       ===================================================================================
echo.       =                                                                                 =
echo.       =      1]   About Windows                 11]   Internet Options                  =
echo.       =      2]   Change UAC Settings           12]   Internet Protocol Configuration   =
echo.       =      3]   Security and Maintenance      13]   Performance Monitor               =
echo.       =      4]   Windows Troubleshooting       14]   Resource Monitor                  =
echo.       =      5]   Computer Management           15]   Task Manager                      =
echo.       =      6]   System Information            16]   Registry Editor                   =
echo.       =      7]   Users Information             17]   System Restore                    =
echo.       =      8]   Event Viewer                  18]   System Configuration              =
echo.       =      9]   Programs                      19]   DirectX Diagnostic Tool           =
echo.       =     10]   System Properties             20]   Microsoft Malicious Software Rem. =
echo.       =                                                                                 =
echo.       =      0]   Exit                                                                  =
echo.       =                                                                                 =
echo.       ===================================================================================
echo.                                         by Ec25
echo.
set "option="
set /p option="Option: "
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
echo.       =                             PROCESSES AND SERVICES                              =
echo.       ===================================================================================
echo.       =                                                                                 =
echo.       =      1]  Stop Unnecessary Services (short safe list)                            =
echo.       =                                                                                 =
echo.       =      2]  Stop Xbox Services                                                     =
echo.       =                                                                                 =
echo.       =      3]  Recover Deleted Files                                                  =
echo.       =                                                                                 =
echo.       =      4]  Disable Telemetry Collection                                           =
echo.       =                                                                                 =
echo.       =      5]  Repair Windows Update (reset components)                               =
echo.       =                                                                                 =
echo.       =      6]  Restore services disabled by older FixIt versions                      =
echo.       =                                                                                 =
echo.       =      0]   Go Back                                                               =
echo.       =                                                                                 =
echo.       ===================================================================================
echo.                                         by Ec25
echo.
set "option="
set /p option="Option: "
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
        echo Windows File Recovery is not installed. Opening the Microsoft Store page...
        start "" "https://apps.microsoft.com/store/detail/windows-file-recovery/9N26S50LN705"
        goto :EOF
    )
    echo The recovery destination MUST be a different drive than the source.
    echo Write drives without a trailing backslash, for example C: or D:
    set "search="
    set "save="
    set "filters="
    set /p search="Location to Search (example C:): "
    set /p save="Location to Store the Found (example D:\Recovered): "
    set /p filters="Filters (example /n Users\name\Downloads\ /n *.pdf): "
    winfr "%search%" "%save%" /regular %filters%
    goto :EOF

:system_settings
cls
echo.
echo.       ===================================================================================
echo.       =                                 SYSTEM SETTINGS                                 =
echo.       ===================================================================================
echo.       =                                                                                 =
echo.       =      1]  Activate Old Photo Viewer                                              =
echo.       =      2]  UAC: prompt for credentials on the secure desktop (stricter)           =
echo.       =      3]  UAC: restore the Windows default prompt                                =
echo.       =      4]  Windows 11: use the old context menu                                   =
echo.       =      5]  Windows 11: return to the new context menu                             =
echo.       =      6]  Start Chrome and Edge without extensions                               =
echo.       =      7]  PowerShell script execution policy                                     =
echo.       =      8]  Windows SmartScreen (disable only for sandbox or test machines)        =
echo.       =      9]  GodMode folder                                                         =
echo.       =                                                                                 =
echo.       =                ================= USER CONTROLS =================                =
echo.       =     10]  Change User Password                                                   =
echo.       =                                                                                 =
echo.       =      0]   Go Back                                                               =
echo.       =                                                                                 =
echo.       ===================================================================================
echo.                                          by Ec25
echo.
set "option="
set /p option="Option: "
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
    rem start resolves the browser through the App Paths registry, whatever the install folder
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
    :: activates the registry keys needed to run the old Windows photo viewer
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
    echo 1] RemoteSigned - local scripts run, downloaded scripts must be signed (recommended)
    echo 2] AllSigned    - every script must be signed (breaks unsigned internal scripts)
    echo 3] Restore the Windows default (remove the values set here)
    choice /c 123 /m "Choice"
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
    echo 1] Disable SmartScreen and the Edge phishing filter (sandbox or test machines only)
    echo 2] Enable SmartScreen again (remove the policy values)
    choice /c 12 /m "Choice"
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
    set /p user="Enter the username to change the password (empty to cancel): "
    if "%user%"=="" goto :EOF
    :: The asterisk makes Windows ask for the password itself, hidden and typed twice
    net user "%user%" *
    goto :EOF

:packages
cls
echo.
echo.       ===================================================================================
echo.       =                                    PACKAGES                                     =
echo.       ===================================================================================
echo.       =                                                                                 =
echo.       =       1]  Uninstall a Third Party Application (winget)                          =
echo.       =       2]  Uninstall a Windows App                                               =
echo.       =       3]  Uninstall Microsoft Office (Microsoft scrub tool)                     =
echo.       =       4]  Uninstall OneDrive                                                    =
echo.       =       5]  Re-register All Windows Apps                                          =
echo.       =       6]  Re-register One Windows App                                           =
echo.       =       7]  HEVC (H.265) Video Extension (Microsoft Store page)                   =
echo.       =       8]  Install Microsoft 365 Apps (winget, needs a Microsoft 365 license)    =
echo.       =       9]  PowerToys                                                             =
echo.       =      10]  Update All Apps (winget)                                              =
echo.       =                                                                                 =
echo.       =       0]  Go Back                                                               =
echo.       =                                                                                 =
echo.       ===================================================================================
echo.                                          by Ec25
echo.
set "option="
set /p option="Option: "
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
    echo Type the name or the Id of the application as shown in the list above.
    set "produn="
    set /p produn="Application (empty to cancel): "
    if "%produn%"=="" goto :EOF
    choice /c YN /m "Uninstall %produn%"
    if errorlevel 2 goto :EOF
    winget uninstall "%produn%"
    goto :EOF

:Uninstall_Appx
    powershell -NoProfile -Command "Get-AppxPackage | Select-Object Name, PackageFullName | Format-Table -AutoSize"
    echo.
    echo Type the PackageFullName (right column) of the app to uninstall.
    set "appak="
    set /p appak="PackageFullName (empty to cancel): "
    if "%appak%"=="" goto :EOF
    choice /c YN /m "Uninstall %appak%"
    if errorlevel 2 goto :EOF
    powershell -NoProfile -Command "Remove-AppxPackage -Package '%appak%'"
    goto :EOF

:Register_One_Appx
    powershell -NoProfile -Command "Get-AppxPackage -AllUsers | Select-Object Name, PackageFullName | Format-Table -AutoSize"
    echo.
    echo Type the PackageFullName (right column) of the app to register again.
    set "appname="
    set /p appname="PackageFullName (empty to cancel): "
    if "%appname%"=="" goto :EOF
    powershell -NoProfile -Command "Add-AppxPackage -DisableDevelopmentMode -Register 'C:\Program Files\WindowsApps\%appname%\AppXManifest.xml'"
    echo In some cases a reboot is required for it to take effect.
    goto :EOF
