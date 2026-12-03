@echo off
setlocal EnableExtensions
:: ============================================================================
::  FixIt - Windows repair and cleanup tool
::  Original project: Ec-25/FixIt (MIT). This fork is maintained internally.
::  See CHANGELOG.md for the list of changes. Keep this file ASCII only.
:: ============================================================================
set "FIXIT_VERSION=2.3.0"
set "MODE="
set "LEVEL=B"
set "SILENT=0"
set "CLEARLOGS=0"
set "RC=0"

:: Check administrative privileges
net session >nul 2>&1
if errorlevel 1 (
    color 4f
    title FixIt requires ADMINISTRATOR PRIVILEGES
    echo The script is not running with administrative privileges.
    echo Please run the script as administrator.
    if "%~1"=="" pause
    exit /b 5
)

:: Logs live in a fixed, writable place (works from scheduled tasks and read-only folders)
set "LOGDIR=%ProgramData%\FixIt\logs"
if not exist "%LOGDIR%" mkdir "%LOGDIR%" >nul 2>&1
set "STAMP=run"
for /f "delims=" %%i in ('powershell -NoProfile -Command "Get-Date -Format yyyy-MM-dd_HH-mm-ss" 2^>nul') do set "STAMP=%%i"
set "LOGFILE=%LOGDIR%\fixit_%STAMP%.log"
echo FixIt %FIXIT_VERSION% started %STAMP% >> "%LOGFILE%" 2>&1

:: ---------------------------------------------------------------------------
:: Flags (any order): -R repair, -C clean, -B basic, -F full, -Y silent (no
:: prompt, no pause), -L also clear event logs (backup exported first), -H help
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
    echo flag "%~1" not recognized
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
    echo Use: fixit.bat [-H] [-R ^| -C] [-B ^| -F] [-Y] [-L]
    echo.
    echo Command line options:
    echo   -H   Displays this help screen.
    echo   -R   Run the system repair block.
    echo   -C   Run the system cleanup block.
    echo   -B   Basic level (default).
    echo   -F   Full level.
    echo   -Y   Silent: no confirmation prompt and no pause (scheduled tasks, RMM).
    echo   -L   With -C -F: also clear Windows event logs (a backup is exported first).
    echo.
    echo Levels:
    echo   Repair basic: sfc, DISM ScanHealth, DISM CheckHealth.
    echo   Repair full : basic + DISM StartComponentCleanup/RestoreHealth + disk optimize.
    echo   Clean basic : temp files of all profiles, Windows temp, recycle bin, DNS cache.
    echo   Clean full  : basic + recent files, error reports, Windows Update download
    echo                 cache, Delivery Optimization cache, DISM component cleanup.
    echo.
    echo Exit codes: 0 ok, 1 a step failed, 2 bad flag, 5 not administrator.
    echo Logs: %LOGDIR%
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
:: Views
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
    echo.       =        s]     Quick Repair                                                      =
    echo.       =                                                                                 =
    echo.       =        c]     Quick Clean  (event logs are kept)                                =
    echo.       =                                                                                 =
    echo.       =        t]     Scheduled Tasks                                                   =
    echo.       =                                                                                 =
    echo.       =        ADVANCED                                                                 =
    echo.       =        1]     System Tools                                                      =
    echo.       =                                                                                 =
    echo.       =        2]     Web Tools                                                         =
    echo.       =                                                                                 =
    echo.       =        3]     Clean Tools                                                       =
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
    echo.       =                               Scheduled Tasks                                   =
    echo.       ===================================================================================
    echo.       =                                                                                 =
    echo.       =      1]   Repair System Monthly (basic, silent, as SYSTEM)                      =
    echo.       =                                                                                 =
    echo.       =      2]   Clean The System Monthly (basic, silent, as SYSTEM)                   =
    echo.       =                                                                                 =
    echo.       =      3]   Remove both scheduled tasks                                           =
    echo.       =                                                                                 =
    echo.       =      0]   Go Back                                                               =
    echo.       =                                                                                 =
    echo.       ===================================================================================
    echo.       Keep fixit.bat in a permanent folder (for example C:\ProgramData\FixIt).
    echo.
    set "option="
    set /p option="Option: "
    if "%option%"=="0" goto :EOF
    if "%option%"=="1" call :Create_Task "Fixit.AutoRepair" "-R -B -Y"
    if "%option%"=="2" call :Create_Task "Fixit.AutoClean" "-C -B -Y"
    if "%option%"=="3" call :Remove_Tasks
    pause
    goto :View_Scheduled_Tasks

:Create_Task
    :: %~1 = task name, %~2 = arguments. Runs as SYSTEM so it works without a logged-on session.
    schtasks /create /tn "%~1" /tr "\"%~dp0fixit.bat\" %~2" /sc monthly /d 1 /st 12:00 /ru SYSTEM /rl HIGHEST /F
    if errorlevel 1 (
        echo Error creating scheduled task %~1.
    ) else (
        echo Scheduled task %~1 created successfully.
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
    echo.       =                                 WINDOWS TOOLS                                   =
    echo.       ===================================================================================
    echo.       =                                                                                 =
    echo.       =      1]   System file check                                                     =
    echo.       =                                                                                 =
    echo.       =      2]   Check repair files                                                    =
    echo.       =                                                                                 =
    echo.       =      3]   System Image Restore                                                  =
    echo.       =                                                                                 =
    echo.       =      4]   Analysis of the data structure on disk (reboot is required)           =
    echo.       =                                                                                 =
    echo.       =      5]   Convert MBR Disk to GPT (Not Recommended)                             =
    echo.       =                                                                                 =
    echo.       =      6]   Force System Updates                                                  =
    echo.       =                                                                                 =
    echo.       =      7]   Optimize Main drive (TRIM on SSD, defrag on HDD)                      =
    echo.       =                                                                                 =
    echo.       =      0]   Go Back                                                               =
    echo.       =                                                                                 =
    echo.       ===================================================================================
    echo.                                          by Ec25
    echo.
    set "option="
    set /p option="Option: "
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
    echo.       =                                 WEB TOOLS                                       =
    echo.       ===================================================================================
    echo.       =                                                                                 =
    echo.       =      1]   Internal DNS cleanup                                                  =
    echo.       =                                                                                 =
    echo.       =      2]   DNS testing                                                           =
    echo.       =                                                                                 =
    echo.       =      3]   Internal DNS selector                                                 =
    echo.       =                                                                                 =
    echo.       =      4]   View WiFi Password                                                    =
    echo.       =                                                                                 =
    echo.       =      0]   Go Back                                                               =
    echo.       =                                                                                 =
    echo.       ===================================================================================
    echo.                                             by Ec25
    echo.
    set "option="
    set /p option="Option: "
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
    echo.       =                                 CLEANING TOOLS                                  =
    echo.       ===================================================================================
    echo.       =                                                                                 =
    echo.       =      1]   System Cleanup (full level, event logs are kept)                      =
    echo.       =                                                                                 =
    echo.       =      2]   Custom Cleanup (Windows Disk Cleanup)                                 =
    echo.       =                                                                                 =
    echo.       =      3]   Clean Windows Defender history                                        =
    echo.       =                                                                                 =
    echo.       =      4]   Clear Recent Files List                                               =
    echo.       =                                                                                 =
    echo.       =      5]   Clear Windows event logs (backup exported first)                      =
    echo.       =                                                                                 =
    echo.       =      0]   Go Back                                                               =
    echo.       =                                                                                 =
    echo.       ===================================================================================
    echo.                                             by Ec25
    echo.
    set "option="
    set /p option="Option: "
    if "%option%"=="0" goto :EOF
    if "%option%"=="1" call :Clear_Full
    if "%option%"=="2" cleanmgr
    if "%option%"=="3" call :Clear_Defender
    if "%option%"=="4" call :Clear_Recent_Files
    if "%option%"=="5" call :Clear_Event_Logs_Menu
    pause
    goto :View_Cleaning_Tools

:: ---------------------------------------------------------------------------
:: Cleanup functions
:: ---------------------------------------------------------------------------
:Clear_Warning
    echo WARNING: This operation will delete temporary files.
    echo Files from the following locations will be deleted:
    echo - temp folder of every user profile
    echo - %SystemRoot%\Temp
    echo - recycle bin of every drive
    echo Windows event logs are NOT touched.
    echo.
    if "%SILENT%"=="1" (
        set "confirm=1"
        goto :EOF
    )
    choice /c YN /m "Do you want to continue with the cleanup"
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
    echo Cleanup finished. Log: %LOGFILE%
    goto :EOF

:Quick_Clean
    call :Clear_Full
    pause
    goto :EOF

:Clean_Dir
    :: Empties a folder but keeps the folder itself. Files in use are skipped.
    if not exist "%~1\" goto :EOF
    del /f /q /s "%~1\*" >> "%LOGFILE%" 2>&1
    for /d %%D in ("%~1\*") do rd /s /q "%%~fD" >> "%LOGFILE%" 2>&1
    goto :EOF

:Delete_Temp_Files
    echo Deleting temporary files of all profiles...
    for /d %%U in ("%SystemDrive%\Users\*") do call :Clean_Dir "%%~fU\AppData\Local\Temp"
    call :Clean_Dir "%SystemRoot%\Temp"
    goto :EOF

:Empty_Recycle_Bin
    echo Emptying recycle bins...
    powershell -NoProfile -Command "Clear-RecycleBin -Force -ErrorAction SilentlyContinue" >> "%LOGFILE%" 2>&1
    goto :EOF

:Clear_Dns_Cache
    echo Clearing DNS cache...
    ipconfig /flushdns >> "%LOGFILE%" 2>&1
    if errorlevel 1 (
        echo The DNS cache could not be flushed.
    ) else (
        echo DNS cache flushed successfully.
    )
    goto :EOF

:Clear_Recent_History
    echo Deleting recent files history of the current user...
    del /f /q "%APPDATA%\Microsoft\Windows\Recent\*" >> "%LOGFILE%" 2>&1
    goto :EOF

:Clean_WER
    echo Deleting Windows error reports...
    call :Clean_Dir "%ProgramData%\Microsoft\Windows\WER\ReportQueue"
    call :Clean_Dir "%ProgramData%\Microsoft\Windows\WER\ReportArchive"
    goto :EOF

:Clean_WU_Cache
    :: Only touches the download cache; installed updates and history stay untouched.
    echo Cleaning the Windows Update download cache...
    set "WU_WAS_RUNNING=0"
    sc query wuauserv | find "RUNNING" >nul && set "WU_WAS_RUNNING=1"
    if "%WU_WAS_RUNNING%"=="1" net stop wuauserv >> "%LOGFILE%" 2>&1
    call :Clean_Dir "%SystemRoot%\SoftwareDistribution\Download"
    if "%WU_WAS_RUNNING%"=="1" net start wuauserv >> "%LOGFILE%" 2>&1
    goto :EOF

:Clean_Delivery_Optimization
    echo Cleaning the Delivery Optimization cache...
    powershell -NoProfile -Command "Delete-DeliveryOptimizationCache -Force -ErrorAction SilentlyContinue" >> "%LOGFILE%" 2>&1
    goto :EOF

:DISM_Cleanup
    echo Component store cleanup (DISM /StartComponentCleanup)...
    dism /Online /Cleanup-Image /StartComponentCleanup
    if errorlevel 1 (
        echo ERROR: DISM StartComponentCleanup failed. Please check system logs.
        set "RC=1"
    )
    goto :EOF

:Clear_Event_Logs_Menu
    echo WARNING: This clears the Application, System and Security event logs.
    echo This removes the audit trail of the machine. A backup of each log is exported
    echo to %LOGDIR% first.
    echo.
    choice /c YN /m "Clear the Windows event logs"
    if errorlevel 2 goto :EOF
    call :Clear_Event_Logs
    goto :EOF

:Clear_Event_Logs
    echo Exporting then clearing event logs...
    for %%L in (Application System Security) do (
        wevtutil epl %%L "%LOGDIR%\eventlog_%%L_%STAMP%.evtx" >> "%LOGFILE%" 2>&1
        if errorlevel 1 (
            echo Backup of %%L failed, log NOT cleared.
        ) else (
            wevtutil cl %%L >> "%LOGFILE%" 2>&1
            echo Event log %%L backed up and cleared.
        )
    )
    goto :EOF

:Clear_Defender
    echo WARNING: This operation will delete the Windows Defender detection history.
    echo This history can be useful to investigate an incident.
    echo.
    choice /c YN /m "Do you want to continue"
    if errorlevel 2 goto :EOF
    echo Deleting Defender history of actions...
    call :Clean_Dir "%ProgramData%\Microsoft\Windows Defender\Scans\History\Service"
    goto :EOF

:Clear_Recent_Files
    echo WARNING: This operation will delete the recent files history of the current user.
    echo.
    choice /c YN /m "Do you want to continue"
    if errorlevel 2 goto :EOF
    call :Clear_Recent_History
    goto :EOF

:: ---------------------------------------------------------------------------
:: Repair functions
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
    echo Running System File Check (sfc /scannow)...
    echo This may take a few minutes, please wait.
    sfc /scannow
    if errorlevel 1 (
        echo ERROR: System File Check reported a problem. Please check CBS.log.
        set "RC=1"
    )
    goto :EOF

:DISM_Scan
    echo Scanning the health of the system image (DISM /ScanHealth)...
    dism /Online /Cleanup-Image /ScanHealth
    if errorlevel 1 (
        echo ERROR: DISM ScanHealth failed. Please check system logs.
        set "RC=1"
    )
    goto :EOF

:DISM_Check
    echo Checking system image health (DISM /CheckHealth)...
    dism /Online /Cleanup-Image /CheckHealth
    if errorlevel 1 (
        echo ERROR: DISM CheckHealth failed. Please check system logs.
        set "RC=1"
    )
    goto :EOF

:DISM_Restore
    call :DISM_Cleanup
    echo Restoring system image health (DISM /RestoreHealth)...
    echo This may take several minutes, please wait.
    dism /Online /Cleanup-Image /RestoreHealth
    if errorlevel 1 (
        echo ERROR: DISM RestoreHealth failed. Please check system logs.
        set "RC=1"
    )
    goto :EOF

:Defrag_C
    :: /O picks the right optimization: TRIM for SSD, defragmentation for HDD.
    echo Optimizing %SystemDrive% drive...
    defrag %SystemDrive% /O /U /V
    if errorlevel 1 set "RC=1"
    goto :EOF

:Force_System_Update
    :: wuauclt no longer works on Windows 10/11, UsoClient is the replacement.
    echo Searching for updates...
    UsoClient StartScan
    UsoClient StartDownload
    UsoClient StartInstall
    echo The update process runs in the background and may take time.
    goto :EOF

:Check_System_Data_Structure
    echo WARNING: A reboot is required, save everything before continuing.
    echo.
    choice /c YN /m "Schedule a full disk check (chkdsk /F /R) at the next reboot"
    if errorlevel 2 goto :EOF
    echo Y| chkdsk %SystemDrive% /F /R
    choice /c YN /m "Reboot in 60 seconds"
    if errorlevel 2 goto :EOF
    shutdown /r /t 60 /c "FixIt: disk check scheduled. Run shutdown /a to cancel."
    goto :EOF

:Convert_Mbr_To_Gpt
    cls
    echo.
    echo.   ====================== MBR to GPT Conversion ======================
    echo.
    echo.   WARNING: This operation converts a disk from MBR to GPT.
    echo.   It is NOT reversible. Make sure you have a backup first.
    echo.   If BitLocker is enabled on the disk, suspend or decrypt it first.
    echo.   After the conversion the firmware must be switched to UEFI to boot.
    echo.   The computer is NOT restarted automatically.
    echo.
    choice /c YN /m "Do you want to continue under your responsibility"
    if errorlevel 2 goto :EOF
    echo list disk| diskpart
    echo.
    set "disk="
    set /p disk="Enter the number of the disk to convert (empty to cancel): "
    if "%disk%"=="" (
        echo No disk selected.
        goto :EOF
    )
    echo Validating disk %disk%...
    mbr2gpt /validate /disk:%disk% /allowFullOS
    if errorlevel 1 (
        echo ERROR: The disk is either not suitable for conversion or already GPT.
        goto :EOF
    )
    choice /c YN /m "Validation passed. Convert disk %disk% now"
    if errorlevel 2 goto :EOF
    mbr2gpt /convert /disk:%disk% /allowFullOS
    if errorlevel 1 (
        echo ERROR: Conversion failed.
        goto :EOF
    )
    echo.
    echo Conversion successful. Enable UEFI mode in the firmware setup, then reboot.
    goto :EOF

:: ---------------------------------------------------------------------------
:: Network helpers
:: ---------------------------------------------------------------------------
:Get_Wifi
    echo Showing the wifi connections registered on the PC.
    netsh wlan show profile
    echo.
    set "wifi="
    set /p wifi=Wifi =
    if "%wifi%"=="" (
        echo The network name cannot be blank
        goto :EOF
    )
    echo.
    netsh wlan show profile name="%wifi%" key=clear
    echo.
    goto :EOF

:Set_Dns
    echo Please indicate the network adapter to which to change your DNS.
    netsh interface show interface
    echo.
    set "Red="
    set /p Red=Indicate the name of the interface to apply the DNS change =
    if "%Red%"=="" (
        echo The network name cannot be blank
        goto :EOF
    )
    echo.
    set "DNS1="
    set /p DNS1=Indicate the primary DNS you want to apply =
    if "%DNS1%"=="" (
        echo DNS1 cannot be blank
        goto :EOF
    )
    echo.
    set "DNS2="
    set /p DNS2=Indicate the secondary DNS you want to apply =
    if "%DNS2%"=="" (
        echo DNS2 cannot be blank
        goto :EOF
    )
    echo.
    netsh interface ipv4 set dnsservers "%Red%" static "%DNS1%" primary
    netsh interface ipv4 add dnsservers "%Red%" "%DNS2%" index=2
    echo.
    goto :EOF

:Test_Dns_s
    ::    Pinging different DNS points allows you to see which one has less
    :: latency and data loss, so you can pick one with the DNS selector.
    echo PING major DNS providers.
    echo Google DNS
    ping 8.8.8.8
    ping 8.8.4.4
    echo.
    echo Cloudflare DNS
    ping 1.1.1.1
    ping 1.0.0.1
    echo.
    echo Open DNS
    ping 208.67.222.222
    ping 208.67.220.220
    echo.
    goto :EOF
