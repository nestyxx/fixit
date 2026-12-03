//! Scripts de secours autonomes pour un poste qui ne démarre plus.
//!
//! L'application graphique ne peut pas tourner dans l'environnement de récupération (WinRE) : Fixit génère donc un petit
//! fichier `.cmd` à copier sur une clé USB. Il affiche d'abord ce qu'il compte faire, demande confirmation avant
//! chaque commande, et écrit un compte rendu sur la clé. Texte en ASCII (pas d'accents) : la console de WinRE n'a pas la
//! page de code de Windows. Lancé avec `FIXIT_SECOURS_SIMULATION=1`, il n'exécute rien (pour le tester sans risque).

/// Un script prêt à être enregistré.
pub struct Script {
    pub nom_fichier: String,
    /// Contenu complet, fins de ligne CRLF.
    pub contenu: String,
}

/// Génère le script d'une fiche (`pxhlpa64`, `demarrage-0xc0000001`).
pub fn generer(id: &str) -> Option<Script> {
    let (nom, corps) = match id {
        "pxhlpa64" => ("Fixit-secours-PxHlpa64.cmd", SCRIPT_PXHLPA64),
        "demarrage-0xc0000001" => ("Fixit-secours-demarrage-0xc0000001.cmd", SCRIPT_0XC0000001),
        _ => return None,
    };
    let version = crate::VERSION;
    let contenu = corps.replace("{version}", version).replace("\r\n", "\n").replace('\n', "\r\n");
    Some(Script { nom_fichier: nom.into(), contenu })
}

/// Identifiants des scripts disponibles.
pub const IDENTIFIANTS: [&str; 2] = ["pxhlpa64", "demarrage-0xc0000001"];

const SCRIPT_PXHLPA64: &str = r#"@echo off
setlocal EnableExtensions EnableDelayedExpansion
title Fixit - secours PxHlpa64.sys
rem ============================================================================
rem  Fixit {version} - script de secours PxHlpa64.sys (a lancer depuis WinRE)
rem  Probleme : Windows ne demarre plus (logo bloque, redemarrages en boucle,
rem  Reparation automatique) a cause d'un ancien pilote PxHlpa64.sys (3.1.16 ou
rem  anterieur) quand la VBS est active. Contournement indique par Microsoft :
rem  renommer le pilote en PxHlpa64.sys.old.
rem  Source : https://learn.microsoft.com/fr-fr/windows/release-health/status-windows-11-25h2
rem  Lancer : Depannage > Options avancees > Invite de commandes
rem  (la cle de recuperation BitLocker peut etre demandee), puis : X:\ ...
rem  Pour tester sans rien modifier : set FIXIT_SECOURS_SIMULATION=1
rem ============================================================================
set "RAPPORT=%~dp0fixit-secours-rapport.txt"
set "SIM=0"
if "%FIXIT_SECOURS_SIMULATION%"=="1" set "SIM=1"
echo.
call :Rapport "=== Fixit secours PxHlpa64.sys, version {version} ==="
if "%SIM%"=="1" call :Rapport "MODE SIMULATION : aucune commande ne sera executee."
echo.
echo Recherche du pilote sur les lecteurs (la lettre de Windows change en WinRE : D:, E:...)
set "NB=0"
set "LISTE="
for %%D in (C D E F G H I J K L M N O P Q R S T U V W Y Z) do (
  if exist "%%D:\Windows\System32\drivers\PxHlpa64.sys" (
    set /a NB+=1
    set "LISTE=!LISTE! %%D:"
    set "CIBLE=%%D:"
  )
)
if "%NB%"=="0" goto :aucun
if "%NB%"=="1" goto :confirmer
:choisir
echo Plusieurs lecteurs contiennent le pilote :%LISTE%
set "CIBLE="
set /p "CIBLE=Lecteur Windows a traiter, exemple D: : "
if not defined CIBLE goto :choisir
set "CIBLE=%CIBLE: =%"
if not "%CIBLE:~2%"=="" (
  echo Saisie invalide : ecrivez la lettre et les deux-points seulement, par exemple D: sans barre oblique.
  goto :choisir
)
if not "%CIBLE:~1,1%"==":" (
  echo Saisie invalide : il manque les deux-points, par exemple D:
  goto :choisir
)
if not exist "%CIBLE%\Windows\System32\drivers\PxHlpa64.sys" (
  echo Ce lecteur ne contient pas PxHlpa64.sys. Lecteurs possibles :%LISTE%
  goto :choisir
)
:confirmer
echo.
echo Pilote trouve sur %CIBLE%
call :Rapport "Pilote trouve : %CIBLE%\Windows\System32\drivers\PxHlpa64.sys"
if exist "%CIBLE%\Windows\System32\drivers\PxHlpa64.sys.old" (
  call :Rapport "ERREUR : PxHlpa64.sys.old existe deja. Rien n'est modifie pour ne pas ecraser un fichier."
  goto :fin
)
echo.
echo Fixit va executer la commande suivante :
echo     ren "%CIBLE%\Windows\System32\drivers\PxHlpa64.sys" PxHlpa64.sys.old
echo.
echo Le logiciel de gravure qui utilise ce pilote ne fonctionnera plus. Apres le demarrage de Windows :
echo mettez ce logiciel a jour ou desinstallez-le, puis lancez Windows Update.
echo.
set "REP="
set /p "REP=Tapez O pour confirmer, une autre touche pour annuler : "
if /i not "%REP%"=="O" (
  call :Rapport "Annule par l'utilisateur. Rien n'a ete modifie."
  goto :fin
)
call :Rapport "Confirme. Commande : ren %CIBLE%\Windows\System32\drivers\PxHlpa64.sys PxHlpa64.sys.old"
if "%SIM%"=="1" (
  call :Rapport "[SIMULATION] commande non executee."
  goto :fin
)
ren "%CIBLE%\Windows\System32\drivers\PxHlpa64.sys" PxHlpa64.sys.old
if errorlevel 1 (
  call :Rapport "ECHEC : le renommage a echoue (code %errorlevel%). Verifiez que BitLocker est deverrouille et que le lecteur est le bon."
  goto :fin
)
call :Rapport "Pilote renomme en PxHlpa64.sys.old."
echo.
echo Termine. Tapez exit, puis choisissez Continuer pour demarrer Windows.
goto :fin
:aucun
call :Rapport "Aucun PxHlpa64.sys trouve : ce contournement ne s'applique pas. Si le poste redemarre toujours en boucle, contactez le support Microsoft."
:fin
echo.
echo Compte rendu enregistre dans : %RAPPORT%
endlocal
exit /b 0
:Rapport
echo(%~1
>> "%RAPPORT%" echo(%date% %time% : %~1
exit /b 0
"#;

const SCRIPT_0XC0000001: &str = r#"@echo off
setlocal EnableExtensions EnableDelayedExpansion
title Fixit - secours demarrage 0xc0000001
rem ============================================================================
rem  Fixit {version} - script de secours : Windows 11 ne demarre plus (0xc0000001,
rem  Reparation automatique en echec, binaire de demarrage corrompu).
rem  Statut : procedure d'atelier, NON CONFIRMEE par une annonce Microsoft.
rem  A lancer depuis WinRE : Depannage > Options avancees > Invite de commandes,
rem  ou depuis une cle Windows 11 de la MEME version que le poste (Maj+F10).
rem  Chaque etape affiche sa commande et demande confirmation avant de la lancer.
rem  Pour tester sans rien modifier : set FIXIT_SECOURS_SIMULATION=1
rem  Sources : https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/bcdboot-command-line-options-techref-di
rem            https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/repair-a-windows-image
rem ============================================================================
set "RAPPORT=%~dp0fixit-secours-rapport.txt"
set "SIM=0"
if "%FIXIT_SECOURS_SIMULATION%"=="1" set "SIM=1"
call :Rapport "=== Fixit secours demarrage 0xc0000001, version {version} ==="
if "%SIM%"=="1" call :Rapport "MODE SIMULATION : aucune commande ne sera executee."
echo.
echo Rappel : les lettres de lecteur different en WinRE (Windows est souvent sur D: ou E:).
echo Ecrivez toujours une lettre suivie de deux-points, sans barre oblique : D:  (et non D:\ ni D:/)
:choisir_win
set "WIN="
set /p "WIN=Lettre du lecteur ou se trouve Windows, exemple D: (L pour lister les volumes) : "
if not defined WIN goto :choisir_win
set "WIN=%WIN: =%"
if /i "%WIN%"=="L" (
  call :Volumes
  goto :choisir_win
)
call :ValiderLecteur "%WIN%" || goto :choisir_win
if not exist "%WIN%\Windows\System32\config\SYSTEM" (
  echo %WIN% ne contient pas Windows ^(fichier Windows\System32\config\SYSTEM introuvable^). Tapez L pour lister les volumes.
  goto :choisir_win
)
set "SCRATCH=%WIN%\fixit-scratch"
if "%SIM%"=="0" if not exist "%SCRATCH%" mkdir "%SCRATCH%"
call :Rapport "Lecteur Windows : %WIN%  (dossier temporaire DISM : %SCRATCH%)"
:menu
echo.
echo ===== Fixit secours : Windows sur %WIN% =====
echo  1 - Afficher les volumes (diskpart)
echo  2 - Annuler les actions en attente (DISM /RevertPendingActions)
echo  3 - Lister les paquets installes (DISM /Get-Packages)
echo  4 - Desinstaller un paquet, par exemple une mise a jour recente (DISM /Remove-Package)
echo  5 - Verifier les fichiers systeme hors ligne (sfc)
echo  6 - Reparer l'image avec la cle Windows 11 (DISM /RestoreHealth /Source)
echo  7 - Reconstruire les fichiers de demarrage (bcdboot)
echo  8 - Changer de lecteur Windows
echo  0 - Quitter
set "CH="
set /p "CH=Choix : "
if "%CH%"=="1" call :Volumes
if "%CH%"=="2" call :Etape2
if "%CH%"=="3" call :Etape3
if "%CH%"=="4" call :Etape4
if "%CH%"=="5" call :Etape5
if "%CH%"=="6" call :Etape6
if "%CH%"=="7" call :Etape7
if "%CH%"=="8" goto :choisir_win
if "%CH%"=="0" goto :fin
goto :menu
:fin
call :Rapport "Fin du script. Si tout s'est bien passe : tapez exit puis Continuer pour demarrer Windows."
echo.
echo Compte rendu enregistre dans : %RAPPORT%
if "%SIM%"=="0" if exist "%SCRATCH%" rd "%SCRATCH%" 2>nul
endlocal
exit /b 0

:Volumes
call :Rapport "Liste des volumes (diskpart)"
if "%SIM%"=="1" (
  call :Rapport "[SIMULATION] diskpart : list volume"
  exit /b 0
)
> "%TEMP%\fixit-dp.txt" echo list volume
diskpart /s "%TEMP%\fixit-dp.txt"
del "%TEMP%\fixit-dp.txt" 2>nul
exit /b 0

:ValiderLecteur
rem Controle de saisie : erreurs observees a l'atelier (barre oblique oubliee, C:/ au lieu de C:\, mauvaise lettre)
set "V=%~1"
if "%V:/=%"=="%V%" goto :vl_pas_slash
echo Saisie invalide : utilisez la barre oblique inverse et ecrivez seulement la lettre et les deux-points : D:
exit /b 1
:vl_pas_slash
if "%V:\=%"=="%V%" goto :vl_pas_antislash
echo Saisie invalide : ecrivez D: sans barre oblique inverse finale.
exit /b 1
:vl_pas_antislash
if not "%V:~2%"=="" (
  echo Saisie invalide : une lettre suivie de deux-points, par exemple D:
  exit /b 1
)
if not "%V:~1,1%"==":" (
  echo Saisie invalide : il manque les deux-points, par exemple D:
  exit /b 1
)
if not exist "%V%\" (
  echo Le lecteur %V% n'existe pas. Tapez L pour lister les volumes.
  exit /b 1
)
exit /b 0

:Executer
rem Affiche la commande de CMD, demande confirmation, l'execute (sauf simulation) et note le resultat.
echo.
echo Fixit va executer :
echo     %CMD%
set "REP="
set /p "REP=Tapez O pour confirmer, une autre touche pour passer : "
if /i not "%REP%"=="O" (
  call :Rapport "Etape ignoree : %CMD%"
  exit /b 0
)
call :Rapport "Commande : %CMD%"
if "%SIM%"=="1" (
  call :Rapport "[SIMULATION] commande non executee."
  exit /b 0
)
%CMD%
set "CODE=%errorlevel%"
call :Rapport "Code de retour : %CODE%"
exit /b 0

:Etape2
echo Annule les actions de mise a jour en attente. Le dossier temporaire DISM est %SCRATCH% (il doit exister : cree au debut).
set "CMD=dism /Image:%WIN%\ /ScratchDir:%SCRATCH% /Cleanup-Image /RevertPendingActions"
call :Executer
exit /b 0

:Etape3
set "CMD=dism /Image:%WIN%\ /ScratchDir:%SCRATCH% /Get-Packages /Format:Table"
call :Executer
exit /b 0

:Etape4
echo Copiez le nom exact du paquet (colonne Identite du paquet) de l'etape 3, il commence par Package_for_.
set "PKG="
set /p "PKG=Nom du paquet a desinstaller : "
if not defined PKG exit /b 0
echo %PKG%| findstr /b /i /c:"Package_for_" >nul
if errorlevel 1 (
  echo Nom invalide : il doit commencer par Package_for_, copiez-le depuis la liste de l'etape 3.
  exit /b 0
)
echo %PKG%| findstr /r /c:"[^A-Za-z0-9_.~-]" >nul
if not errorlevel 1 (
  echo Nom invalide : espaces et caracteres speciaux interdits.
  exit /b 0
)
set "CMD=dism /Image:%WIN%\ /ScratchDir:%SCRATCH% /Remove-Package /PackageName:%PKG%"
call :Executer
exit /b 0

:Etape5
set "CMD=sfc /scannow /offbootdir=%WIN%\ /offwindir=%WIN%\Windows"
call :Executer
exit /b 0

:Etape6
echo Il faut une cle ou un DVD Windows 11 de la MEME version que le poste.
set "MEDIA="
set /p "MEDIA=Lettre de la cle Windows 11, exemple E: : "
if not defined MEDIA exit /b 0
set "MEDIA=%MEDIA: =%"
call :ValiderLecteur "%MEDIA%" || exit /b 0
set "FICHIER="
if exist "%MEDIA%\sources\install.wim" set "FICHIER=%MEDIA%\sources\install.wim" & set "TYPE=wim"
if exist "%MEDIA%\sources\install.esd" set "FICHIER=%MEDIA%\sources\install.esd" & set "TYPE=esd"
if not defined FICHIER (
  echo install.wim ou install.esd introuvable dans %MEDIA%\sources. Est-ce bien la cle Windows 11 ?
  exit /b 0
)
set "IDX=1"
set /p "IDX=Numero d'edition dans l'image (1 par defaut) : "
echo %IDX%| findstr /r "^[0-9][0-9]*$" >nul
if errorlevel 1 (
  echo Numero invalide.
  exit /b 0
)
set "CMD=dism /Image:%WIN%\ /ScratchDir:%SCRATCH% /Cleanup-Image /RestoreHealth /Source:%TYPE%:%FICHIER%:%IDX% /LimitAccess"
call :Executer
exit /b 0

:Etape7
echo bcdboot recree les fichiers de demarrage a partir de Windows. Sur un poste UEFI, la partition systeme EFI
echo doit etre accessible : si bcdboot echoue, assignez-lui une lettre avec diskpart puis ajoutez /s Z: a la commande.
set "CMD=bcdboot %WIN%\Windows"
call :Executer
exit /b 0

:Rapport
echo(%~1
>> "%RAPPORT%" echo(%date% %time% : %~1
exit /b 0
"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn script(id: &str) -> String {
        generer(id).unwrap().contenu
    }

    #[test]
    fn scripts_connus_et_inconnus() {
        for id in IDENTIFIANTS {
            assert!(generer(id).is_some(), "{id}");
        }
        assert!(generer("n'existe-pas").is_none());
    }

    #[test]
    fn ascii_et_fins_de_ligne_crlf() {
        for id in IDENTIFIANTS {
            let c = script(id);
            assert!(c.is_ascii(), "{id} : caractère non ASCII (la console de WinRE ne le supporterait pas)");
            assert!(!c.replace("\r\n", "").contains('\n'), "{id} : fin de ligne LF seule");
            assert!(c.contains("{version}") == false, "{id} : version non remplacée");
            assert!(c.contains(crate::VERSION));
        }
    }

    #[test]
    fn pxhlpa64_suit_la_procedure_microsoft() {
        let c = script("pxhlpa64");
        // boucle sur les lettres de lecteur (X: exclu, c'est le disque virtuel de WinRE), renommage simple, rien d'autre
        assert!(c.contains("for %%D in (C D E F G H I J K L M N O P Q R S T U V W Y Z)"));
        assert!(!c.contains(" X ") && !c.contains("X:\\Windows\\System32\\drivers"));
        assert!(c.contains("ren \"%CIBLE%\\Windows\\System32\\drivers\\PxHlpa64.sys\" PxHlpa64.sys.old"));
        assert!(!c.contains("del ") && !c.contains("rd ") && !c.contains("format"), "aucune suppression");
    }

    #[test]
    fn pxhlpa64_affiche_puis_confirme_puis_ecrit_un_compte_rendu() {
        let c = script("pxhlpa64");
        let affiche = c.find("Fixit va executer la commande suivante").unwrap();
        let confirme = c.find("Tapez O pour confirmer").unwrap();
        let execute = c.rfind("\r\nren \"%CIBLE%").unwrap();
        assert!(affiche < confirme && confirme < execute, "afficher, confirmer, puis exécuter");
        assert!(c.contains("fixit-secours-rapport.txt") && c.contains("%~dp0"), "compte rendu sur la clé");
        assert!(c.contains("PxHlpa64.sys.old existe deja"), "n'écrase rien");
        assert!(c.contains("FIXIT_SECOURS_SIMULATION"));
    }

    #[test]
    fn demarrage_0xc0000001_controles_de_saisie_et_scratchdir() {
        let c = script("demarrage-0xc0000001");
        // pièges observés : barre oblique oubliée, C:/ au lieu de C:\, mauvaise lettre, /scratchdir manquant
        assert!(c.contains("Saisie invalide : utilisez la barre oblique inverse"));
        assert!(c.contains("sans barre oblique inverse finale"));
        assert!(c.contains("/Image:%WIN%\\ "), "la barre oblique inverse finale est ajoutée par le script");
        for etape in ["/RevertPendingActions", "/Get-Packages", "/Remove-Package", "/RestoreHealth"] {
            let ligne = c.lines().find(|l| l.contains(etape) && l.starts_with("set \"CMD=")).unwrap_or_else(|| panic!("{etape}"));
            assert!(ligne.contains("/ScratchDir:%SCRATCH%"), "{etape} sans /ScratchDir");
        }
        assert!(c.contains("sfc /scannow /offbootdir=%WIN%\\ /offwindir=%WIN%\\Windows"));
        assert!(c.contains("bcdboot %WIN%\\Windows"));
        assert!(c.contains("Package_for_"), "contrôle du nom de paquet");
        assert!(c.contains("NON CONFIRMEE"), "statut de la procédure affiché");
    }

    #[test]
    fn demarrage_0xc0000001_chaque_etape_demande_confirmation() {
        let c = script("demarrage-0xc0000001");
        let executer = c.find(":Executer").unwrap();
        let corps = &c[c.find(":Executer\r\nrem").unwrap()..];
        assert!(executer > 0);
        let confirme = corps.find("Tapez O pour confirmer").unwrap();
        let lance = corps.find("\r\n%CMD%").unwrap();
        assert!(confirme < lance);
    }
}
