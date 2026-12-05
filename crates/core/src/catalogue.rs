//! Catalogue des actions de Fixit (réparation, nettoyage, optimisation, réparations rapides, outils).
//!
//! Chaque action reprend une fonction des anciens scripts `fixit.bat` et `packet_handler.bat` (voir `legacy/`), avec les
//! mêmes garde-fous. Rien ici ne s'exécute : ce sont des descriptions, consommées par `moteur`.

use crate::action::{Action, Commande, Famille, GenreParametre, Prerequis, Risque};

const SERVICES_COURTS: [&str; 6] = ["Fax", "MapsBroker", "SNMPTRAP", "RemoteRegistry", "DiagTrack", "dmwappushservice"];
const SERVICES_XBOX: [&str; 3] = ["XblGameSave", "XboxNetApiSvc", "XboxGipSvc"];
const SERVICES_DEBLOAT: [&str; 11] = [
    "diagnosticshub.standardcollector.service", "DiagTrack", "dmwappushservice", "lfsvc", "MapsBroker", "NetTcpPortSharing",
    "RemoteRegistry", "WMPNetworkSvc", "XblAuthManager", "XblGameSave", "XboxNetApiSvc",
];

/// Applications supprimées par le débloat. Conservées volontairement (absentes de la liste) : Capture d'écran, Appareil photo,
/// Enregistreur vocal, Alarmes, OneNote, Contacts, Courrier et Calendrier, Lien avec le téléphone, Dolby Access, Keeper.
pub const APPLICATIONS_DEBLOAT: &str = "Microsoft.549981C3F5F10 Microsoft.3DBuilder Microsoft.Appconnector Microsoft.BingFinance Microsoft.BingNews Microsoft.BingSports Microsoft.BingTranslator Microsoft.BingWeather Microsoft.BingFoodAndDrink Microsoft.BingHealthAndFitness Microsoft.BingTravel Microsoft.GamingServices Microsoft.MicrosoftOfficeHub Microsoft.MicrosoftPowerBIForWindows Microsoft.MicrosoftSolitaireCollection Microsoft.MinecraftUWP Microsoft.NetworkSpeedTest Microsoft.Print3D Microsoft.SkypeApp Microsoft.Wallet Microsoft.WindowsMaps Microsoft.WindowsPhone Microsoft.Xbox.TCUI Microsoft.XboxApp Microsoft.XboxGameOverlay Microsoft.XboxGamingOverlay Microsoft.XboxSpeechToTextOverlay Microsoft.ZuneMusic Microsoft.ZuneVideo Microsoft.CommsPhone Microsoft.ConnectivityStore Microsoft.GetHelp Microsoft.Getstarted Microsoft.Messaging Microsoft.Office.Sway Microsoft.OneConnect Microsoft.WindowsFeedbackHub Microsoft.Microsoft3DViewer Microsoft.WindowsReadingList Microsoft.MixedReality.Portal 2FE3CB00.PicsArt-PhotoStudio 46928bounde.EclipseManager 4DF9E0F8.Netflix 613EBCEA.PolarrPhotoEditorAcademicEdition 6Wunderkinder.Wunderlist 7EE7776C.LinkedInforWindows 89006A2E.AutodeskSketchBook 9E2F88E3.Twitter A278AB0D.DisneyMagicKingdoms A278AB0D.MarchofEmpires ActiproSoftwareLLC.562882FEEB491 CAF9E577.Plex ClearChannelRadioDigital.iHeartRadio D52A8D61.FarmVille2CountryEscape D5EA27B7.Duolingo-LearnLanguagesforFree DB6EA5DB.CyberLinkMediaSuiteEssentials Drawboard.DrawboardPDF Facebook.Facebook Fitbit.FitbitCoach Flipboard.Flipboard GAMELOFTSA.Asphalt8Airborne NORDCURRENT.COOKINGFEVER PandoraMediaInc.29680B314EFC2 Playtika.CaesarsSlotsFreeCasino ShazamEntertainmentLtd.Shazam SlingTVLLC.SlingTV SpotifyAB.SpotifyMusic ThumbmunkeysLtd.PhototasticCollage TuneIn.TuneInRadio WinZipComputing.WinZipUniversal XINGAG.XING flaregamesGmbH.RoyalRevolt2 king.com.* A025C540.Yandex.Music";

const CLES_CONTENU_GRAND_PUBLIC: &str = "ContentDeliveryAllowed FeatureManagementEnabled OemPreInstalledAppsEnabled PreInstalledAppsEnabled PreInstalledAppsEverEnabled SilentInstalledAppsEnabled SubscribedContent-314559Enabled SubscribedContent-338387Enabled SubscribedContent-338388Enabled SubscribedContent-338389Enabled SubscribedContent-338393Enabled SubscribedContentEnabled SystemPaneSuggestionsEnabled";

// ------------------------------------------------------------------------------------------ briques

fn service_off(nom: &str) -> Vec<Commande> {
    vec![
        Commande::exe(&format!("Désactivation du service {nom}"), "sc", &["config", nom, "start=", "disabled"]).tolere(),
        Commande::exe(&format!("Arrêt du service {nom}"), "sc", &["stop", nom]).tolere(),
    ]
}

fn service_demarrage(nom: &str, mode: &str) -> Commande {
    Commande::exe(&format!("Démarrage de {nom} : {mode}"), "sc", &["config", nom, "start=", mode]).tolere()
}

fn reg_ajouter(libelle: &str, cle: &str, valeur: &str, genre: &str, donnee: &str) -> Commande {
    Commande::exe(libelle, "reg", &["add", cle, "/v", valeur, "/t", genre, "/d", donnee, "/f"])
}

fn reg_supprimer_valeur(libelle: &str, cle: &str, valeur: &str) -> Commande {
    Commande::exe(libelle, "reg", &["delete", cle, "/v", valeur, "/f"]).tolere()
}

fn sfc() -> Commande {
    Commande::exe("Vérification des fichiers système (sfc /scannow)", "sfc", &["/scannow"])
}
fn dism_scan() -> Commande {
    Commande::exe("Analyse de l'image système (DISM /ScanHealth)", "dism", &["/Online", "/Cleanup-Image", "/ScanHealth"])
}
fn dism_check() -> Commande {
    Commande::exe("Vérification de l'image système (DISM /CheckHealth)", "dism", &["/Online", "/Cleanup-Image", "/CheckHealth"])
}
fn dism_nettoyage() -> Commande {
    Commande::exe("Nettoyage du magasin de composants (DISM /StartComponentCleanup)", "dism", &["/Online", "/Cleanup-Image", "/StartComponentCleanup"])
}
fn dism_restaurer() -> Vec<Commande> {
    vec![dism_nettoyage(), Commande::exe("Réparation de l'image système (DISM /RestoreHealth)", "dism", &["/Online", "/Cleanup-Image", "/RestoreHealth"])]
}
fn optimiser_disque() -> Commande {
    // /O choisit l'optimisation adaptée : TRIM sur SSD, défragmentation sur HDD.
    Commande::exe("Optimisation du disque système (TRIM sur SSD, défragmentation sur HDD)", "defrag", &["{systemdrive}", "/O", "/U", "/V"]).tolere()
}

fn nettoyage_temp() -> Vec<Commande> {
    vec![
        Commande::vider("Fichiers temporaires de tous les profils", "{systemdrive}\\Users\\*\\AppData\\Local\\Temp"),
        Commande::vider("Fichiers temporaires de Windows", "{systemroot}\\Temp"),
    ]
}
fn corbeille() -> Commande {
    Commande::ps("Vidage des corbeilles", "Clear-RecycleBin -Force -ErrorAction SilentlyContinue").tolere()
}
fn cache_dns() -> Commande {
    Commande::exe("Vidage du cache DNS", "ipconfig", &["/flushdns"]).tolere()
}
fn fichiers_recents() -> Commande {
    Commande::supprimer_fichiers("Historique des fichiers récents de l'utilisateur courant", "{appdata}\\Microsoft\\Windows\\Recent")
}
fn rapports_erreurs() -> Vec<Commande> {
    vec![
        Commande::vider("Rapports d'erreurs Windows (file d'attente)", "{programdata}\\Microsoft\\Windows\\WER\\ReportQueue"),
        Commande::vider("Rapports d'erreurs Windows (archives)", "{programdata}\\Microsoft\\Windows\\WER\\ReportArchive"),
    ]
}
fn cache_windows_update() -> Commande {
    // Ne touche qu'au cache de téléchargement : les mises à jour installées restent intactes. Le service n'est relancé que s'il tournait.
    Commande::ps(
        "Cache de téléchargement de Windows Update",
        r#"$r = (Get-Service wuauserv -ErrorAction SilentlyContinue).Status -eq 'Running'; if ($r) { Stop-Service wuauserv -Force }; $d = Join-Path $env:SystemRoot 'SoftwareDistribution\Download'; if (Test-Path -LiteralPath $d) { Get-ChildItem -LiteralPath $d -Force | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue }; if ($r) { Start-Service wuauserv }"#,
    )
    .tolere()
}
fn delivery_optimization() -> Commande {
    Commande::ps("Cache Delivery Optimization", "Delete-DeliveryOptimizationCache -Force -ErrorAction SilentlyContinue").tolere()
}

fn journal_evenements(nom: &str) -> Commande {
    // Sauvegarde .evtx d'abord ; le journal n'est effacé que si la sauvegarde a réussi.
    Commande::ps(
        &format!("Sauvegarde puis effacement du journal {nom}"),
        &format!(
            r#"$d = Join-Path $env:ProgramData 'Fixit\sauvegardes'; New-Item -ItemType Directory -Force -Path $d | Out-Null; $f = Join-Path $d 'eventlog_{nom}_{{horodatage}}.evtx'; wevtutil epl {nom} $f; if ($LASTEXITCODE -eq 0) {{ wevtutil cl {nom}; Write-Host "Journal {nom} sauvegardé dans $f puis effacé." }} else {{ Write-Host 'La sauvegarde de {nom} a échoué : journal NON effacé.'; exit 1 }}"#
        ),
    )
}

fn reinitialiser_windows_update() -> Vec<Commande> {
    let mut c = vec![Commande::info("Suppression des blocages de mise à jour posés par d'anciennes versions de Fixit…")];
    for cle in [
        "HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsUpdate\\AU",
        "HKLM\\SOFTWARE\\Wow6432Node\\Policies\\Microsoft\\Windows\\WindowsUpdate\\AU",
    ] {
        for v in ["NoAutoUpdate", "AUOptions", "ScheduledInstallDay", "ScheduledInstallTime"] {
            c.push(reg_supprimer_valeur(&format!("Suppression de {v}"), cle, v));
        }
    }
    // *S-1-1-0 est le SID du groupe « Tout le monde » : valable dans toutes les langues de Windows.
    for exe in ["MusNotification.exe", "MusNotificationUx.exe"] {
        let chemin = format!("{{systemroot}}\\System32\\{exe}");
        c.push(Commande::exe(&format!("Retrait du refus d'exécution sur {exe}"), "icacls", &[&chemin, "/remove:d", "*S-1-1-0"]).tolere());
        c.push(Commande::exe(&format!("Propriétaire de {exe} : TrustedInstaller"), "icacls", &[&chemin, "/setowner", "NT SERVICE\\TrustedInstaller"]).tolere());
    }
    c.push(service_demarrage("BITS", "demand"));
    c.push(service_demarrage("wuauserv", "demand"));
    for s in ["wuauserv", "cryptsvc", "bits", "msiserver"] {
        c.push(Commande::exe(&format!("Arrêt de {s}"), "net", &["stop", s, "/y"]).tolere());
    }
    c.push(
        Commande::ps(
            "Mise de côté des dossiers SoftwareDistribution et catroot2",
            r#"foreach ($p in @("$env:SystemRoot\SoftwareDistribution", "$env:SystemRoot\System32\catroot2")) { $old = "$p.old"; $nom = Split-Path $p -Leaf; if (Test-Path -LiteralPath $old) { Remove-Item -LiteralPath $old -Recurse -Force -ErrorAction SilentlyContinue }; if (-not (Test-Path -LiteralPath $p)) { continue }; $ok = $false; for ($i = 0; $i -lt 5 -and -not $ok; $i++) { Stop-Service cryptsvc, wuauserv, bits -Force -ErrorAction SilentlyContinue; try { Rename-Item -LiteralPath $p -NewName ($nom + '.old') -ErrorAction Stop; $ok = $true } catch { Start-Sleep -Seconds 2 } }; if ($ok) { Write-Output ($nom + ' mis de côté (' + $nom + '.old)') } else { Write-Output ('ATTENTION : ' + $nom + ' n’a pas pu être renommé (dossier verrouillé). Relancez après un redémarrage.') } }"#,
        )
        .tolere(),
    );
    for s in ["cryptsvc", "bits", "wuauserv", "msiserver"] {
        c.push(Commande::exe(&format!("Démarrage de {s}"), "net", &["start", s]).tolere());
    }
    c.push(Commande::info("Composants Windows Update réinitialisés. Recherchez les mises à jour dans Windows Update."));
    c
}

fn debloat() -> Vec<Commande> {
    let apps: Vec<String> = APPLICATIONS_DEBLOAT.split_whitespace().map(|a| format!("'{a}'")).collect();
    let script_apps = format!(
        "$apps=@({}); foreach ($n in $apps) {{ Write-Host ('Suppression ' + $n); Get-AppxPackage -Name $n -AllUsers | Remove-AppxPackage -AllUsers -ErrorAction SilentlyContinue; Get-AppxProvisionedPackage -Online | Where-Object {{ $_.DisplayName -like $n }} | Remove-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue | Out-Null }}",
        apps.join(",")
    );
    let cles: Vec<String> = CLES_CONTENU_GRAND_PUBLIC.split_whitespace().map(|k| format!("'{k}'")).collect();
    let script_cdm = format!(
        "foreach ($k in @({})) {{ reg add 'HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager' /v $k /t REG_DWORD /d 0 /f | Out-Null; Write-Host ('Réglage ' + $k + ' = 0') }}",
        cles.join(",")
    );
    let mut c = vec![
        Commande::ps("Désinstallation des applications préinstallées (tous les utilisateurs)", &script_apps).tolere(),
        Commande::ps("Blocage de la réinstallation silencieuse des applications", &script_cdm).tolere(),
        reg_ajouter("Désactivation des fonctions grand public de Windows", "HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\CloudContent", "DisableWindowsConsumerFeatures", "REG_DWORD", "1").tolere(),
    ];
    for s in SERVICES_DEBLOAT {
        c.extend(service_off(s));
    }
    c.push(reg_ajouter("Télémétrie : stratégie à 0", "HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection", "AllowTelemetry", "REG_DWORD", "0").tolere());
    c.push(reg_ajouter("Distribution des mises à jour en pair à pair : désactivée", "HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\DeliveryOptimization", "DODownloadMode", "REG_DWORD", "0").tolere());
    c.push(Commande::info("Terminé. Fermez la session ou redémarrez le poste pour finir."));
    c
}

fn onedrive() -> Vec<Commande> {
    let clsid = "HKCR\\CLSID\\{018D5C66-4533-4307-9B53-224DE2ED1FE6}";
    vec![
        Commande::exe("Arrêt du processus OneDrive", "taskkill", &["/f", "/im", "OneDrive.exe"]).tolere(),
        Commande::exe("Désinstallation de OneDrive (64 bits)", "{systemroot}\\System32\\OneDriveSetup.exe", &["/uninstall"]).tolere(),
        Commande::exe("Désinstallation de OneDrive (32 bits)", "{systemroot}\\SysWOW64\\OneDriveSetup.exe", &["/uninstall"]).tolere(),
        Commande::ps(
            "Suppression des restes de OneDrive (le dossier de l'utilisateur n'est supprimé que s'il est vide)",
            r#"Remove-Item -LiteralPath "$env:LOCALAPPDATA\Microsoft\OneDrive" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item -LiteralPath "$env:ProgramData\Microsoft OneDrive" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item -LiteralPath "$env:SystemDrive\OneDriveTemp" -Recurse -Force -ErrorAction SilentlyContinue; $d = Join-Path $env:USERPROFILE 'OneDrive'; if ((Test-Path -LiteralPath $d) -and -not (Get-ChildItem -LiteralPath $d -Force | Select-Object -First 1)) { Remove-Item -LiteralPath $d -Force; Write-Host 'Dossier OneDrive vide supprimé.' } elseif (Test-Path -LiteralPath $d) { Write-Host 'Dossier OneDrive conservé (il contient des fichiers).' }"#,
        )
        .tolere(),
        reg_ajouter("OneDrive désactivé par stratégie", "HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\OneDrive", "DisableFileSyncNGSC", "REG_DWORD", "1"),
        reg_ajouter("Retrait du volet de navigation de l'explorateur", clsid, "System.IsPinnedToNameSpaceTree", "REG_DWORD", "0").tolere(),
        reg_ajouter("Retrait du volet de navigation (32 bits)", "HKCR\\Wow6432Node\\CLSID\\{018D5C66-4533-4307-9B53-224DE2ED1FE6}", "System.IsPinnedToNameSpaceTree", "REG_DWORD", "0").tolere(),
        Commande::ps(
            "Retrait du lancement automatique pour les nouveaux utilisateurs, du raccourci et des tâches planifiées",
            r#"reg load 'HKU\FixitDefault' 'C:\Users\Default\NTUSER.DAT' 2>$null | Out-Null; if ($LASTEXITCODE -eq 0) { reg delete 'HKU\FixitDefault\SOFTWARE\Microsoft\Windows\CurrentVersion\Run' /v OneDriveSetup /f 2>$null | Out-Null; [gc]::Collect(); reg unload 'HKU\FixitDefault' 2>$null | Out-Null }; Remove-Item -LiteralPath "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\OneDrive.lnk" -Force -ErrorAction SilentlyContinue; Get-ScheduledTask -TaskName 'OneDrive*' -ErrorAction SilentlyContinue | Unregister-ScheduledTask -Confirm:$false"#,
        )
        .tolere(),
        Commande::info("OneDrive supprimé. Pour annuler : winget install Microsoft.OneDrive, puis supprimez la valeur de stratégie DisableFileSyncNGSC."),
    ]
}

fn desinstaller_office() -> Vec<Commande> {
    // Outil officiel Microsoft Support and Recovery Assistant : la signature Authenticode est vérifiée avant le lancement.
    vec![Commande::ps(
        "Téléchargement, vérification de la signature Microsoft puis lancement de l'outil de désinstallation d'Office",
        r#"$f = Join-Path $env:TEMP 'SetupProd_OffScrub.exe'; try { Invoke-WebRequest -UseBasicParsing -Uri 'https://aka.ms/SaRA-officeUninstallFromPC' -OutFile $f -ErrorAction Stop } catch { Write-Host 'Échec du téléchargement.'; exit 1 }; $s = Get-AuthenticodeSignature $f; if ($s.Status -eq 'Valid' -and $s.SignerCertificate.Subject -like '*O=Microsoft Corporation*') { Start-Process -FilePath $f -Wait; Remove-Item -LiteralPath $f -Force -ErrorAction SilentlyContinue } else { Write-Host 'ERREUR : le fichier téléchargé n''a pas de signature Microsoft valide. Il a été supprimé.'; Remove-Item -LiteralPath $f -Force -ErrorAction SilentlyContinue; exit 1 }"#,
    )]
}

fn raccourci(id: &str, libelle: &str, programme: &str, args: &[&str]) -> Action {
    Action::nouvelle(&format!("outils.ouvrir.{id}"), Famille::Outils, "Outils Windows", libelle, &format!("Ouvre {libelle} ({programme})."), Risque::Lecture, vec![Commande::lancer(libelle, programme, args)])
}

// ------------------------------------------------------------------------------------------ catalogue

/// Le catalogue sans les préréglages (qui en sont composés).
pub fn actions_sans_preregalages() -> Vec<Action> {
    let mut a: Vec<Action> = Vec::new();
    use Famille::*;
    use Risque::*;

    // ------------------------------------------------------------------ Réparation
    a.push(Action::nouvelle("reparation.sfc", Reparation, "Fichiers système", "Vérifier les fichiers système", "Lance sfc /scannow : vérifie et répare les fichiers système protégés. Quelques minutes.", Faible, vec![sfc()]));
    a.push(Action::nouvelle("reparation.dism-scan", Reparation, "Image système", "Analyser l'image système", "DISM /ScanHealth puis /CheckHealth : détecte les corruptions du magasin de composants, sans rien modifier.", Faible, vec![dism_scan(), dism_check()]));
    let mut restaurer = dism_restaurer();
    restaurer.insert(0, Commande::info("Cela peut prendre plusieurs minutes."));
    a.push(Action::nouvelle("reparation.dism-restore", Reparation, "Image système", "Réparer l'image système", "Nettoie le magasin de composants puis lance DISM /RestoreHealth (télécharge les fichiers sains depuis Windows Update).", Faible, restaurer));
    let mut basique = vec![sfc(), dism_scan(), dism_check()];
    a.push(Action::nouvelle("reparation.basique", Reparation, "Réparation complète", "Réparation basique", "sfc, DISM ScanHealth et CheckHealth : la vérification de base d'un poste.", Faible, basique.clone()));
    basique.extend(dism_restaurer());
    basique.push(optimiser_disque());
    a.push(Action::nouvelle("reparation.complete", Reparation, "Réparation complète", "Réparation complète", "Réparation basique, puis DISM StartComponentCleanup et RestoreHealth, puis optimisation du disque. Peut durer longtemps.", Faible, basique));
    a.push(
        Action::nouvelle(
            "reparation.disque-planifie", Reparation, "Disque", "Planifier une vérification complète du disque", "chkdsk /F /R planifié au prochain redémarrage.", Moyen,
            vec![Commande::ps("Planification de chkdsk /F /R sur le lecteur système", r#"$r = if ((Get-UICulture).TwoLetterISOLanguageName -eq 'fr') { 'O' } else { 'Y' }; $o = ($r | chkdsk $env:SystemDrive /F /R 2>&1 | Out-String); Write-Output $o; if ($o -match 'prochain|next') { exit 0 } else { exit 1 }"#)],
        )
        .avertit("Le disque système sera vérifié au prochain redémarrage, ce qui peut durer plusieurs heures. Enregistrez vos travaux : Fixit ne redémarre pas le poste (voir Outils pour planifier un redémarrage annulable).")
        .redemarrage(),
    );
    a.push(Action::nouvelle("reparation.disque-planifie-annuler", Reparation, "Disque", "Annuler la vérification du disque planifiée", "chkntfs /d : retire la vérification planifiée au prochain redémarrage (retour arrière).", Faible, vec![Commande::exe("Annulation de la vérification planifiée", "chkntfs", &["/d"])]));
    a.push(Action::nouvelle("reparation.disque-optimiser", Reparation, "Disque", "Optimiser le disque système", "TRIM sur SSD, défragmentation sur HDD.", Faible, vec![optimiser_disque()]));
    a.push(
        Action::nouvelle("reparation.maj-reinitialiser", Reparation, "Windows Update", "Réparer Windows Update", "Réinitialise les composants Windows Update et retire les blocages posés par d'anciennes versions de Fixit.", Moyen, reinitialiser_windows_update())
            .avertit("Les dossiers SoftwareDistribution et catroot2 sont renommés en .old (Windows en recrée de neufs), les services de mise à jour sont redémarrés et d'anciens blocages (NoAutoUpdate, droits sur MusNotification.exe) sont retirés. Les mises à jour déjà installées ne sont pas touchées. Retour arrière : renommer les dossiers .old.")
            .avec_point_restauration(),
    );
    a.push(Action::nouvelle(
        "reparation.maj-forcer", Reparation, "Windows Update", "Forcer la recherche de mises à jour", "UsoClient StartScan, StartDownload, StartInstall (wuauclt ne fonctionne plus sous Windows 11).", Faible,
        vec![
            Commande::exe("Recherche des mises à jour", "UsoClient", &["StartScan"]),
            Commande::exe("Téléchargement", "UsoClient", &["StartDownload"]).tolere(),
            Commande::exe("Installation", "UsoClient", &["StartInstall"]).tolere(),
            Commande::info("UsoClient lance les étapes en arrière-plan et renvoie parfois un code d'erreur quand il n'y a rien à télécharger : suivez le résultat dans Paramètres > Windows Update."),
        ],
    ));

    // ------------------------------------------------------------------ Nettoyage
    let mut nb = nettoyage_temp();
    nb.push(corbeille());
    nb.push(cache_dns());
    let avert_nettoyage = "Seront supprimés : le dossier temporaire de chaque profil utilisateur, C:\\Windows\\Temp et la corbeille de chaque lecteur. Les journaux d'événements Windows ne sont PAS touchés.";
    a.push(Action::nouvelle("nettoyage.basique", Nettoyage, "Nettoyage du système", "Nettoyage basique", "Fichiers temporaires de tous les profils, temp Windows, corbeille, cache DNS.", Moyen, nb.clone()).avertit(avert_nettoyage));
    nb.push(fichiers_recents());
    nb.extend(rapports_erreurs());
    nb.push(cache_windows_update());
    nb.push(delivery_optimization());
    nb.push(dism_nettoyage());
    a.push(Action::nouvelle("nettoyage.complet", Nettoyage, "Nettoyage du système", "Nettoyage complet (journaux conservés)", "Basique, plus fichiers récents, rapports d'erreurs, cache de téléchargement Windows Update, Delivery Optimization et DISM StartComponentCleanup.", Moyen, nb).avertit(avert_nettoyage));
    a.push(Action::nouvelle("nettoyage.temp", Nettoyage, "Éléments", "Fichiers temporaires", "Vide le dossier temporaire de chaque profil et C:\\Windows\\Temp.", Faible, nettoyage_temp()));
    a.push(Action::nouvelle("nettoyage.corbeille", Nettoyage, "Éléments", "Vider les corbeilles", "Vide la corbeille de chaque lecteur.", Moyen, vec![corbeille()]).avertit("Le contenu des corbeilles sera supprimé définitivement."));
    a.push(Action::nouvelle("nettoyage.dns", Nettoyage, "Éléments", "Vider le cache DNS", "ipconfig /flushdns.", Faible, vec![cache_dns()]));
    a.push(Action::nouvelle("nettoyage.recents", Nettoyage, "Éléments", "Vider les fichiers récents", "Supprime l'historique des fichiers récents de l'utilisateur courant.", Moyen, vec![fichiers_recents()]).avertit("L'historique des fichiers récents de l'utilisateur courant sera supprimé."));
    a.push(Action::nouvelle("nettoyage.wer", Nettoyage, "Éléments", "Rapports d'erreurs Windows", "Supprime les rapports d'erreurs en attente et archivés.", Faible, rapports_erreurs()));
    a.push(Action::nouvelle("nettoyage.cache-maj", Nettoyage, "Éléments", "Cache de téléchargement Windows Update", "Vide SoftwareDistribution\\Download (les mises à jour installées restent intactes).", Faible, vec![cache_windows_update()]));
    a.push(Action::nouvelle("nettoyage.delivery-optimization", Nettoyage, "Éléments", "Cache Delivery Optimization", "Vide le cache de distribution pair à pair des mises à jour.", Faible, vec![delivery_optimization()]));
    a.push(Action::nouvelle("nettoyage.composants", Nettoyage, "Éléments", "Magasin de composants (WinSxS)", "DISM /StartComponentCleanup.", Faible, vec![dism_nettoyage()]));
    a.push(Action::nouvelle("nettoyage.outil-windows", Nettoyage, "Éléments", "Nettoyage de disque (outil Windows)", "Ouvre l'outil Nettoyage de disque de Windows pour un choix personnalisé.", Lecture, vec![Commande::lancer("Nettoyage de disque", "cleanmgr", &[])]));
    a.push(
        Action::nouvelle("nettoyage.defender", Nettoyage, "Sécurité", "Vider l'historique des détections de Defender", "Supprime l'historique des détections de Windows Defender.", Moyen, vec![Commande::vider("Historique de Defender", "{programdata}\\Microsoft\\Windows Defender\\Scans\\History\\Service")])
            .avertit("Cet historique peut servir à analyser un incident de sécurité. Il sera supprimé définitivement."),
    );
    a.push(
        Action::nouvelle(
            "nettoyage.journaux-evenements", Nettoyage, "Sécurité", "Effacer les journaux d'événements", "Exporte puis efface les journaux Application, System et Security.", Eleve,
            vec![journal_evenements("Application"), journal_evenements("System"), journal_evenements("Security")],
        )
        .avertit("Cela supprime la trace d'audit de la machine. Une sauvegarde .evtx de chaque journal est d'abord exportée dans C:\\ProgramData\\Fixit\\sauvegardes ; un journal dont la sauvegarde échoue n'est pas effacé. Les journaux ne sont jamais effacés par les autres nettoyages."),
    );

    // ------------------------------------------------------------------ Optimisation et débloat
    let mut svc = Vec::new();
    for s in SERVICES_COURTS {
        svc.extend(service_off(s));
    }
    a.push(
        Action::nouvelle("optimisation.services-courts", Optimisation, "Services", "Arrêter les services inutiles (liste courte et sûre)", "Désactive Fax, MapsBroker, SNMPTRAP, RemoteRegistry, DiagTrack et dmwappushservice.", Moyen, svc)
            .avertit("Six services peu utiles sont désactivés. Netlogon, BITS, SysMain, defragsvc, TapiSrv, BDESVC, CertPropSvc, RmSvc, PcaSvc, WbioSrvc et SharedAccess ne sont volontairement jamais touchés. Retour arrière : « Restaurer les services » ou le point de restauration créé avant.")
            .avec_point_restauration(),
    );
    let mut xbox = Vec::new();
    for s in SERVICES_XBOX {
        xbox.extend(service_off(s));
    }
    a.push(
        Action::nouvelle("optimisation.services-xbox", Optimisation, "Services", "Arrêter les services Xbox", "Désactive XblGameSave, XboxNetApiSvc et XboxGipSvc.", Moyen, xbox)
            .avertit("Les services Xbox sont désactivés : les jeux Xbox / Game Pass peuvent ne plus fonctionner.")
            .avec_point_restauration(),
    );
    let mut tele = vec![reg_ajouter("Télémétrie : stratégie à 0", "HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection", "AllowTelemetry", "REG_DWORD", "0")];
    tele.extend(service_off("DiagTrack"));
    tele.extend(service_off("dmwappushservice"));
    tele.push(Commande::info("Stratégie de télémétrie mise à 0. Note : les éditions Pro traitent 0 comme le niveau « Requis »."));
    a.push(
        Action::nouvelle("optimisation.telemetrie", Optimisation, "Confidentialité", "Désactiver la collecte de télémétrie", "Stratégie AllowTelemetry = 0 et arrêt de DiagTrack et dmwappushservice.", Moyen, tele)
            .avertit("Une stratégie locale est écrite dans le registre. Retour arrière : supprimer la valeur AllowTelemetry de HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection ou utiliser le point de restauration.")
            .avec_point_restauration(),
    );
    a.push(
        Action::nouvelle("optimisation.debloat", Optimisation, "Débloat", "Débloat : applications préinstallées et fonctions grand public", "Supprime les applications Windows préinstallées pour tous les utilisateurs et désactive les fonctions grand public.", Eleve, debloat())
            .avertit("Les applications préinstallées sont supprimées pour TOUS les utilisateurs, la réinstallation silencieuse est bloquée et quelques services et la télémétrie sont désactivés. Ne touche PAS à Windows Update, au fichier hosts, au pare-feu ni à OneDrive. Retour arrière : « Réenregistrer les applications Windows » ou le Microsoft Store.")
            .avec_point_restauration()
            .refuse_poste_gere(),
    );
    a.push(
        Action::nouvelle("optimisation.onedrive", Optimisation, "Débloat", "Supprimer OneDrive", "Désinstalle OneDrive et le désactive par stratégie.", Eleve, onedrive())
            .avertit("OneDrive est désinstallé et désactivé par stratégie. NE PAS l'utiliser sur un poste qui synchronise SharePoint ou OneDrive Entreprise. Le dossier OneDrive de l'utilisateur n'est jamais supprimé, sauf s'il est vide. Retour arrière : winget install Microsoft.OneDrive et suppression de la valeur DisableFileSyncNGSC.")
            .avec_point_restauration(),
    );
    a.push(
        Action::nouvelle("optimisation.office-desinstaller", Optimisation, "Débloat", "Désinstaller Microsoft Office (outil Microsoft)", "Télécharge l'outil officiel de Microsoft, vérifie sa signature, puis le lance.", Eleve, desinstaller_office())
            .avertit("Fixit télécharge l'outil de désinstallation d'Office depuis aka.ms (Microsoft), vérifie sa signature Authenticode, puis le lance. Office sera supprimé du poste."),
    );
    a.push(
        Action::nouvelle(
            "optimisation.services-restaurer", Optimisation, "Services", "Restaurer les services désactivés par d'anciennes versions", "Remet le démarrage par défaut de Windows 11 pour les services désactivés par les anciennes versions du script.", Moyen,
            {
                let mut c: Vec<Commande> = [("defragsvc", "demand"), ("SysMain", "auto"), ("TapiSrv", "demand"), ("PcaSvc", "auto"), ("BDESVC", "demand"), ("CertPropSvc", "demand"), ("BITS", "demand"), ("RmSvc", "auto"), ("SharedAccess", "demand"), ("WbioSrvc", "demand"), ("TrkWks", "auto")]
                    .iter()
                    .map(|(n, m)| service_demarrage(n, m))
                    .collect();
                c.push(Commande::ps("Netlogon : automatique si le poste est joint à un domaine, sinon manuel", "if ((Get-CimInstance Win32_ComputerSystem).PartOfDomain) { sc.exe config Netlogon start= auto } else { sc.exe config Netlogon start= demand }").tolere());
                for s in ["SysMain", "PcaSvc", "RmSvc", "TrkWks"] {
                    c.push(Commande::exe(&format!("Démarrage de {s}"), "sc", &["start", s]).tolere());
                }
                c.push(Commande::info("Valeurs par défaut des éditions client de Windows 11. Redémarrez le poste."));
                c
            },
        )
        .avertit("Le type de démarrage de onze services est remis à sa valeur par défaut de Windows 11.")
        .avec_point_restauration()
        .redemarrage(),
    );
    a.push(
        Action::nouvelle(
            "optimisation.appx-reenregistrer", Optimisation, "Applications", "Réenregistrer toutes les applications Windows", "Réenregistre les applications du Store pour tous les utilisateurs (répare des applications cassées, annule un débloat).", Moyen,
            vec![Commande::ps("Réenregistrement des applications", "Get-AppxPackage -AllUsers | ForEach-Object { if ($_.InstallLocation) { Add-AppxPackage -DisableDevelopmentMode -Register ($_.InstallLocation + '\\AppXManifest.xml') -ErrorAction SilentlyContinue } }").tolere()],
        )
        .avertit("Toutes les applications du Store sont réenregistrées ; cela peut durer plusieurs minutes. Un redémarrage est parfois nécessaire."),
    );
    a.push(
        Action::nouvelle(
            "optimisation.appx-reenregistrer-une", Optimisation, "Applications", "Réenregistrer une application Windows", "Réenregistre une seule application du Store.", Faible,
            vec![Commande::ps("Réenregistrement de l'application", "$p = Get-AppxPackage -AllUsers | Where-Object { $_.PackageFullName -eq '{package}' } | Select-Object -First 1; if (-not $p) { Write-Host 'Paquet introuvable : copiez le PackageFullName exact.'; exit 1 }; Add-AppxPackage -DisableDevelopmentMode -Register ($p.InstallLocation + '\\AppXManifest.xml')")],
        )
        .avec_parametre("package", "PackageFullName", "Nom complet du paquet (Get-AppxPackage)", GenreParametre::Identifiant, true, "Microsoft.WindowsStore_22401.1400.6.0_x64__8wekyb3d8bbwe"),
    );
    a.push(
        Action::nouvelle(
            "optimisation.appx-desinstaller", Optimisation, "Applications", "Désinstaller une application Windows", "Désinstalle une application du Store pour l'utilisateur courant.", Moyen,
            vec![Commande::ps("Désinstallation de l'application", "Remove-AppxPackage -Package '{package}'")],
        )
        .avertit("L'application sera désinstallée pour l'utilisateur courant. Retour arrière : la réinstaller depuis le Microsoft Store.")
        .avec_parametre("package", "PackageFullName", "Nom complet du paquet (colonne de droite de Get-AppxPackage)", GenreParametre::Identifiant, true, "Microsoft.BingNews_4.55.62231.0_x64__8wekyb3d8bbwe"),
    );
    a.push(
        Action::nouvelle(
            "optimisation.winget-desinstaller", Optimisation, "Applications", "Désinstaller une application (winget)", "winget uninstall d'une application tierce.", Moyen,
            vec![Commande::exe("Désinstallation avec winget", "winget", &["uninstall", "--id", "{identifiant}", "--accept-source-agreements"])],
        )
        .avertit("L'application sera désinstallée.")
        .avec_parametre("identifiant", "Identifiant winget", "Identifiant exact (winget list)", GenreParametre::Identifiant, true, "Microsoft.PowerToys"),
    );
    a.push(Action::nouvelle("optimisation.winget-maj", Optimisation, "Applications", "Mettre à jour toutes les applications (winget)", "winget upgrade --all.", Moyen, vec![Commande::exe("Mise à jour des applications", "winget", &["upgrade", "--all", "--accept-package-agreements", "--accept-source-agreements"])]).avertit("Toutes les applications gérées par winget seront mises à jour ; certaines peuvent se fermer."));
    a.push(Action::nouvelle("optimisation.m365-installer", Optimisation, "Applications", "Installer Microsoft 365 Apps (licence requise)", "winget install Microsoft.Office.", Moyen, vec![Commande::exe("Installation de Microsoft 365 Apps", "winget", &["install", "--id", "Microsoft.Office", "--source", "winget", "--accept-package-agreements", "--accept-source-agreements"])]).avertit("Microsoft 365 Apps est installé depuis winget ; une licence Microsoft 365 est nécessaire pour l'utiliser."));
    a.push(Action::nouvelle("optimisation.powertoys", Optimisation, "Applications", "Installer PowerToys", "winget install Microsoft.PowerToys.", Faible, vec![Commande::exe("Installation de PowerToys", "winget", &["install", "--id", "Microsoft.PowerToys", "--source", "winget", "--accept-package-agreements", "--accept-source-agreements"])]));
    a.push(Action::nouvelle("optimisation.hevc", Optimisation, "Applications", "Extension vidéo HEVC (page du Microsoft Store)", "Ouvre la page du Microsoft Store de l'extension HEVC.", Lecture, vec![Commande::lancer("Page du Microsoft Store", "ms-windows-store://pdp/?ProductId=9N4WGH0Z6VHQ", &[])]));

    // Réglages Windows
    const SYS: &str = "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System";
    a.push(Action::nouvelle("optimisation.uac-strict", Optimisation, "Réglages Windows", "UAC : identifiants sur le bureau sécurisé (plus strict)", "ConsentPromptBehaviorAdmin = 1.", Moyen, vec![reg_ajouter("UAC strict", SYS, "ConsentPromptBehaviorAdmin", "REG_DWORD", "1")]).avertit("Windows demandera le nom et le mot de passe d'un administrateur sur le bureau sécurisé pour toute élévation.").avec_point_restauration());
    a.push(Action::nouvelle("optimisation.uac-defaut", Optimisation, "Réglages Windows", "UAC : restaurer le comportement par défaut", "ConsentPromptBehaviorAdmin = 5.", Faible, vec![reg_ajouter("UAC par défaut", SYS, "ConsentPromptBehaviorAdmin", "REG_DWORD", "5")]));
    let menu = "HKCU\\Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}";
    a.push(Action::nouvelle("optimisation.menu-contextuel-ancien", Optimisation, "Réglages Windows", "Windows 11 : ancien menu contextuel", "Rétablit l'ancien menu contextuel complet.", Faible, vec![
        Commande::exe("Création de la clé", "reg", &["add", &format!("{menu}\\InprocServer32"), "/f", "/ve"]),
        Commande::info("Fermez puis rouvrez l'explorateur (ou la session) pour voir le changement."),
    ]));
    a.push(Action::nouvelle("optimisation.menu-contextuel-nouveau", Optimisation, "Réglages Windows", "Windows 11 : retour au nouveau menu contextuel", "Supprime la clé de l'ancien menu.", Faible, vec![Commande::exe("Suppression de la clé", "reg", &["delete", menu, "/f"]), Commande::info("Fermez puis rouvrez l'explorateur (ou la session) pour voir le changement.")]));
    a.push(Action::nouvelle("optimisation.visionneuse-photos", Optimisation, "Réglages Windows", "Activer l'ancienne visionneuse de photos", "Réactive les clés de registre de la visionneuse de photos classique.", Faible, vec![
        reg_ajouter("Bitmap : options", "HKCR\\PhotoViewer.FileAssoc.Bitmap", "ImageOptionFlags", "REG_DWORD", "1"),
        reg_ajouter("Bitmap : nom", "HKCR\\PhotoViewer.FileAssoc.Bitmap", "FriendlyTypeName", "REG_EXPAND_SZ", "@%ProgramFiles%\\Windows Photo Viewer\\PhotoViewer.dll,-3056"),
        Commande::exe("Bitmap : icône", "reg", &["add", "HKCR\\PhotoViewer.FileAssoc.Bitmap\\DefaultIcon", "/ve", "/t", "REG_EXPAND_SZ", "/d", "%SystemRoot%\\System32\\imageres.dll,-70", "/f"]),
        Commande::exe("Bitmap : commande", "reg", &["add", "HKCR\\PhotoViewer.FileAssoc.Bitmap\\shell\\open\\command", "/ve", "/t", "REG_EXPAND_SZ", "/d", "%SystemRoot%\\System32\\rundll32.exe \"%ProgramFiles%\\Windows Photo Viewer\\PhotoViewer.dll\", ImageView_Fullscreen %1", "/f"]),
        reg_ajouter("Bitmap : cible de dépôt", "HKCR\\PhotoViewer.FileAssoc.Bitmap\\shell\\open\\DropTarget", "Clsid", "REG_SZ", "{FFE2A43C-56B9-4bf5-9A79-CC6D4285608A}"),
        reg_ajouter("JFIF : indicateurs", "HKCR\\PhotoViewer.FileAssoc.JFIF", "EditFlags", "REG_DWORD", "65536"),
        reg_ajouter("JFIF : options", "HKCR\\PhotoViewer.FileAssoc.JFIF", "ImageOptionFlags", "REG_DWORD", "1"),
        reg_ajouter("JFIF : nom", "HKCR\\PhotoViewer.FileAssoc.JFIF", "FriendlyTypeName", "REG_EXPAND_SZ", "@%ProgramFiles%\\Windows Photo Viewer\\PhotoViewer.dll,-3056"),
    ]));
    const POLEXEC: &str = "HKLM\\SOFTWARE\\Microsoft\\PowerShell\\1\\ShellIds\\Microsoft.PowerShell";
    a.push(Action::nouvelle("optimisation.exec-remotesigned", Optimisation, "Réglages Windows", "Politique d'exécution PowerShell : RemoteSigned (recommandé)", "Les scripts locaux s'exécutent, les scripts téléchargés doivent être signés.", Moyen, vec![reg_ajouter("ExecutionPolicy = RemoteSigned", POLEXEC, "ExecutionPolicy", "REG_SZ", "RemoteSigned")]).avertit("La politique d'exécution des scripts PowerShell de la machine est modifiée.").avec_point_restauration());
    a.push(Action::nouvelle("optimisation.exec-allsigned", Optimisation, "Réglages Windows", "Politique d'exécution PowerShell : AllSigned", "Tous les scripts doivent être signés.", Moyen, vec![reg_ajouter("ExecutionPolicy = AllSigned", POLEXEC, "ExecutionPolicy", "REG_SZ", "AllSigned")]).avertit("AllSigned bloque tous les scripts PowerShell non signés : des outils et des tâches existants peuvent cesser de fonctionner.").avec_point_restauration());
    a.push(Action::nouvelle("optimisation.exec-defaut", Optimisation, "Réglages Windows", "Politique d'exécution PowerShell : valeur par défaut", "Supprime les valeurs posées par Fixit.", Faible, vec![
        Commande::exe("Suppression (machine)", "reg", &["delete", POLEXEC, "/v", "ExecutionPolicy", "/f"]).tolere(),
        Commande::exe("Suppression (utilisateur)", "reg", &["delete", "HKCU\\SOFTWARE\\Microsoft\\PowerShell\\1\\ShellIds\\Microsoft.PowerShell", "/v", "ExecutionPolicy", "/f"]).tolere(),
    ]));
    a.push(Action::nouvelle("optimisation.smartscreen-desactiver", Optimisation, "Réglages Windows", "SmartScreen : désactiver (postes de test uniquement)", "Désactive SmartScreen et le filtre anti-hameçonnage d'Edge par stratégie.", Eleve, vec![
        reg_ajouter("SmartScreen désactivé", "HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\System", "EnableSmartScreen", "REG_DWORD", "0"),
        reg_ajouter("Filtre anti-hameçonnage désactivé", "HKLM\\SOFTWARE\\Policies\\Microsoft\\MicrosoftEdge\\PhishingFilter", "EnabledV9", "REG_DWORD", "0"),
    ]).avertit("SmartScreen protège contre les téléchargements malveillants. À ne désactiver que sur un poste de test. Retour arrière : « SmartScreen : réactiver ».").avec_point_restauration());
    a.push(Action::nouvelle("optimisation.smartscreen-reactiver", Optimisation, "Réglages Windows", "SmartScreen : réactiver", "Supprime les valeurs de stratégie.", Faible, vec![
        reg_supprimer_valeur("Retrait de EnableSmartScreen", "HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\System", "EnableSmartScreen"),
        reg_supprimer_valeur("Retrait de EnabledV9", "HKLM\\SOFTWARE\\Policies\\Microsoft\\MicrosoftEdge\\PhishingFilter", "EnabledV9"),
    ]));
    a.push(Action::nouvelle("optimisation.godmode", Optimisation, "Réglages Windows", "Créer le dossier GodMode sur le Bureau", "Crée le dossier GodMode (tous les réglages) sur le Bureau de l'utilisateur.", Faible, vec![Commande::ps("Création du dossier GodMode", "$d = Join-Path ([Environment]::GetFolderPath('Desktop')) 'GodMode.{ED7BA470-8E54-465E-825C-99712043E01C}'; if (-not (Test-Path -LiteralPath $d)) { New-Item -ItemType Directory -Path $d | Out-Null; Write-Host 'Dossier GodMode créé sur le Bureau.' } else { Write-Host 'Le dossier GodMode existe déjà.' }")]));
    a.push(Action::nouvelle("optimisation.navigateurs-sans-extensions", Optimisation, "Réglages Windows", "Lancer Chrome et Edge sans extensions", "Ouvre les navigateurs avec --disable-extensions (diagnostic).", Lecture, vec![
        Commande::lancer("Chrome sans extensions", "chrome", &["--disable-extensions"]).tolere(),
        Commande::lancer("Edge sans extensions", "msedge", &["--disable-extensions"]).tolere(),
    ]));

    // ------------------------------------------------------------------ Réparations rapides
    a.push(Action::nouvelle("rapide.reseau", Rapides, "Réseau", "Réinitialiser la pile réseau", "Winsock, TCP/IP et cache DNS.", Moyen, vec![
        Commande::exe("Réinitialisation de Winsock", "netsh", &["winsock", "reset"]),
        Commande::exe("Réinitialisation de TCP/IP", "netsh", &["int", "ip", "reset"]),
        cache_dns(),
        Commande::info("Pile réseau réinitialisée. Redémarrez le poste."),
    ]).avertit("La pile réseau (Winsock et TCP/IP) est réinitialisée : les réglages IP manuels peuvent être perdus. Un redémarrage est conseillé.").redemarrage());
    a.push(Action::nouvelle("rapide.store", Rapides, "Microsoft Store", "Réparer le Microsoft Store", "Réinitialise l'application Microsoft Store.", Faible, vec![Commande::ps("Réinitialisation du Microsoft Store", "Get-AppxPackage -AllUsers Microsoft.WindowsStore | Reset-AppxPackage")]));
    a.push(Action::nouvelle("rapide.impression", Rapides, "Impression", "Débloquer l'impression", "Vide la file d'impression et relance le spouleur.", Moyen, vec![
        Commande::exe("Arrêt du spouleur", "net", &["stop", "spooler", "/y"]).tolere(),
        Commande::vider("Vidage de la file d'impression", "{systemroot}\\System32\\spool\\PRINTERS"),
        Commande::exe("Démarrage du spouleur", "net", &["start", "spooler"]).bloque(),
    ]).avertit("Les travaux d'impression en attente seront supprimés."));
    a.push(Action::nouvelle("rapide.icones", Rapides, "Affichage", "Reconstruire le cache des icônes et des miniatures", "Supprime IconCache.db, iconcache* et thumbcache* de l'utilisateur courant. L'explorateur est relancé par Windows.", Faible, vec![
        Commande::exe("Arrêt de l'explorateur (Windows le relance seul)", "taskkill", &["/f", "/im", "explorer.exe"]).tolere(),
        Commande::ps("Suppression des caches", "$e = Join-Path $env:LOCALAPPDATA 'Microsoft\\Windows\\Explorer'; Remove-Item -LiteralPath (Join-Path $env:LOCALAPPDATA 'IconCache.db') -Force -ErrorAction SilentlyContinue; Get-ChildItem -LiteralPath $e -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'iconcache*' -or $_.Name -like 'thumbcache*' } | Remove-Item -Force -ErrorAction SilentlyContinue; Write-Host 'Caches supprimés.'").tolere(),
        Commande::info("Si la barre des tâches n'est pas revenue, ouvrez le Gestionnaire des tâches (Ctrl+Maj+Échap) puis Exécuter une nouvelle tâche : explorer.exe."),
    ]));
    a.push(Action::nouvelle("rapide.heure", Rapides, "Système", "Resynchroniser l'heure", "Démarre w32time et force la synchronisation.", Faible, vec![
        Commande::exe("Démarrage du service de temps", "net", &["start", "w32time"]).tolere(),
        Commande::ps("Synchronisation forcée", r#"$o = (w32tm /resync /force 2>&1 | Out-String); Write-Output $o; if ($LASTEXITCODE -ne 0 -or $o -match "rreur|error|n.a pas") { exit 1 }"#),
    ]));
    a.push(Action::nouvelle("rapide.wmi", Rapides, "Système", "Vérifier la base WMI", "winmgmt /verifyrepository.", Faible, vec![Commande::exe("Vérification de la base WMI", "winmgmt", &["/verifyrepository"]), Commande::info("En cas de problème : winmgmt /salvagerepository (à lancer à la main).")]));
    a.push(Action::nouvelle("rapide.disque-scan", Rapides, "Disque", "Analyser le disque sans redémarrage", "chkdsk /scan sur le lecteur système.", Faible, vec![Commande::exe("Analyse en ligne du disque", "chkdsk", &["{systemdrive}", "/scan"])]));
    a.push(Action::nouvelle("rapide.defender-signatures", Rapides, "Sécurité", "Mettre à jour les signatures de Defender", "Update-MpSignature.", Faible, vec![Commande::ps("Mise à jour des signatures", "Update-MpSignature")]));

    // ------------------------------------------------------------------ Outils
    a.push(Action::nouvelle("outils.dns-vider", Outils, "Réseau", "Vider le cache DNS", "ipconfig /flushdns.", Faible, vec![cache_dns()]));
    a.push(Action::nouvelle("outils.dns-tester", Outils, "Réseau", "Tester les serveurs DNS publics", "Ping de Google, Cloudflare et OpenDNS pour comparer latence et pertes.", Lecture, {
        let mut c = vec![];
        for (nom, ips) in [("Google", ["8.8.8.8", "8.8.4.4"]), ("Cloudflare", ["1.1.1.1", "1.0.0.1"]), ("OpenDNS", ["208.67.222.222", "208.67.220.220"])] {
            for ip in ips {
                c.push(Commande::exe(&format!("DNS {nom} ({ip})"), "ping", &["-n", "4", ip]).tolere());
            }
        }
        c
    }));
    a.push(
        Action::nouvelle("outils.dns-changer", Outils, "Réseau", "Changer les serveurs DNS", "Fixe deux serveurs DNS sur une carte réseau.", Moyen, vec![
            Commande::exe("DNS principal", "netsh", &["interface", "ipv4", "set", "dnsservers", "{interface}", "static", "{dns1}", "primary"]).bloque(),
            Commande::exe("DNS secondaire", "netsh", &["interface", "ipv4", "add", "dnsservers", "{interface}", "{dns2}", "index=2"]),
        ])
        .avertit("Les serveurs DNS de la carte choisie sont remplacés. Retour arrière : « Remettre le DNS en automatique ».")
        .avec_parametre("interface", "Carte réseau", "Nom tel qu'affiché par « netsh interface show interface »", GenreParametre::Interface, true, "Ethernet")
        .avec_parametre("dns1", "DNS principal", "Adresse IPv4", GenreParametre::Ip, true, "1.1.1.1")
        .avec_parametre("dns2", "DNS secondaire", "Adresse IPv4", GenreParametre::Ip, true, "1.0.0.1"),
    );
    a.push(
        Action::nouvelle("outils.dns-automatique", Outils, "Réseau", "Remettre le DNS en automatique (DHCP)", "Retour arrière de « Changer les serveurs DNS ».", Faible, vec![Commande::exe("DNS automatique", "netsh", &["interface", "ipv4", "set", "dnsservers", "{interface}", "dhcp"])])
            .avec_parametre("interface", "Carte réseau", "Nom tel qu'affiché par « netsh interface show interface »", GenreParametre::Interface, true, "Ethernet"),
    );
    a.push(Action::nouvelle("outils.reseau-cartes", Outils, "Réseau", "Lister les cartes réseau et la configuration IP", "netsh interface show interface et ipconfig /all.", Lecture, vec![Commande::exe("Cartes réseau", "netsh", &["interface", "show", "interface"]), Commande::exe("Configuration IP", "ipconfig", &["/all"])]));
    a.push(Action::nouvelle("outils.wifi-lister", Outils, "Réseau", "Lister les réseaux Wi-Fi enregistrés", "netsh wlan show profiles.", Lecture, vec![Commande::exe("Profils Wi-Fi", "netsh", &["wlan", "show", "profiles"]).tolere()]));
    a.push(
        Action::nouvelle("outils.wifi-cle", Outils, "Réseau", "Afficher la clé d'un réseau Wi-Fi", "Affiche la clé enregistrée d'un réseau Wi-Fi. La sortie n'est jamais journalisée.", Moyen, vec![Commande::exe("Détail du profil Wi-Fi", "netsh", &["wlan", "show", "profile", "name={ssid}", "key=clear"])])
            .avertit("La clé Wi-Fi s'affichera à l'écran. Elle n'est écrite ni dans le journal ni dans l'historique.")
            .sensible()
            .avec_parametre("ssid", "Nom du réseau Wi-Fi", "Nom exact (voir la liste des réseaux enregistrés)", GenreParametre::Texte, true, "MonWifi"),
    );
    a.push(Action::nouvelle("outils.gpt-lister", Outils, "Disques", "Lister les disques (diskpart)", "diskpart : list disk.", Lecture, vec![Commande::exe_avec_entree("Liste des disques", "diskpart", &[], "list disk\nexit\n")]));
    a.push(
        Action::nouvelle("outils.gpt-valider", Outils, "Disques", "MBR vers GPT : valider un disque", "mbr2gpt /validate : vérifie qu'un disque est convertible, sans rien modifier.", Lecture, vec![Commande::exe("Validation du disque", "mbr2gpt", &["/validate", "/disk:{disque}", "/allowFullOS"])])
            .avec_parametre("disque", "Numéro du disque", "Voir « Lister les disques »", GenreParametre::Entier, true, "0"),
    );
    a.push(
        Action::nouvelle(
            "outils.gpt-convertir", Outils, "Disques", "MBR vers GPT : convertir un disque", "mbr2gpt /convert, après validation. Irréversible.", Eleve,
            vec![
                Commande::exe("Validation du disque", "mbr2gpt", &["/validate", "/disk:{disque}", "/allowFullOS"]).bloque(),
                Commande::exe("Conversion du disque", "mbr2gpt", &["/convert", "/disk:{disque}", "/allowFullOS"]).bloque(),
                Commande::info("Conversion réussie. Activez le mode UEFI dans le firmware, puis redémarrez. Fixit ne redémarre pas le poste."),
            ],
        )
        .avertit("Cette opération convertit un disque de MBR en GPT. Elle n'est PAS réversible : faites d'abord une sauvegarde. Si BitLocker est actif sur le disque, suspendez-le ou déchiffrez-le d'abord. Après la conversion, le firmware doit passer en UEFI pour démarrer. Le poste n'est pas redémarré automatiquement.")
        .confirmation("CONVERTIR")
        .avec_parametre("disque", "Numéro du disque", "Voir « Lister les disques »", GenreParametre::Entier, true, "0"),
    );
    a.push(
        Action::nouvelle(
            "outils.recuperer-fichiers", Outils, "Disques", "Récupérer des fichiers supprimés (Windows File Recovery)", "winfr en mode régulier. La destination doit être un autre lecteur que la source.", Moyen,
            vec![
                Commande::ps("Présence de Windows File Recovery", "if (-not (Get-Command winfr -ErrorAction SilentlyContinue)) { Write-Host 'Windows File Recovery n''est pas installé : ouverture de la page du Microsoft Store.'; Start-Process 'ms-windows-store://pdp/?ProductId=9N26S50LN705'; exit 1 }").bloque(),
                Commande::ps("Contrôle source et destination", "if ('{source}'.Substring(0,1) -eq '{destination}'.Substring(0,1)) { Write-Host 'La destination doit être un autre lecteur que la source.'; exit 1 }").bloque(),
                Commande::exe_avec_entree("Récupération", "winfr", &["{source}", "{destination}", "/regular", "/n", "{filtre}"], "y\n"),
            ],
        )
        .avertit("Windows File Recovery lit le lecteur source et écrit les fichiers retrouvés dans le dossier de destination, qui doit être sur un autre lecteur.")
        .avec_parametre("source", "Lecteur à analyser", "Sans barre oblique finale", GenreParametre::Lecteur, true, "C:")
        .avec_parametre("destination", "Dossier de destination", "Sur un autre lecteur", GenreParametre::Dossier, true, "D:\\Recupere")
        .avec_parametre("filtre", "Filtre", "Chemin ou motif de fichiers", GenreParametre::Texte, true, "*.pdf"),
    );
    a.push(
        Action::nouvelle(
            "outils.tache-reparation", Outils, "Tâches planifiées", "Créer la tâche de réparation mensuelle", "Réparation basique silencieuse le 1er de chaque mois à 12 h, sous SYSTEM.", Moyen,
            vec![Commande::exe("Création de la tâche Fixit.AutoRepair", "schtasks", &["/create", "/tn", "Fixit.AutoRepair", "/tr", "\"{exe_permanent}\" --reparer --basique --silencieux", "/sc", "monthly", "/d", "1", "/st", "12:00", "/ru", "SYSTEM", "/rl", "HIGHEST", "/F"])],
        )
        .avertit("Une tâche planifiée Windows est créée : elle lance C:\\ProgramData\\Fixit\\Fixit.exe chaque mois. Copiez d'abord Fixit dans ce dossier permanent (Réglages).")
        .avec_prerequis(Prerequis::ExePermanent),
    );
    a.push(
        Action::nouvelle(
            "outils.tache-nettoyage", Outils, "Tâches planifiées", "Créer la tâche de nettoyage mensuelle", "Nettoyage basique silencieux le 1er de chaque mois à 12 h, sous SYSTEM.", Moyen,
            vec![Commande::exe("Création de la tâche Fixit.AutoClean", "schtasks", &["/create", "/tn", "Fixit.AutoClean", "/tr", "\"{exe_permanent}\" --nettoyer --basique --silencieux", "/sc", "monthly", "/d", "1", "/st", "12:00", "/ru", "SYSTEM", "/rl", "HIGHEST", "/F"])],
        )
        .avertit("Une tâche planifiée Windows est créée : elle lance C:\\ProgramData\\Fixit\\Fixit.exe chaque mois. Copiez d'abord Fixit dans ce dossier permanent (Réglages).")
        .avec_prerequis(Prerequis::ExePermanent),
    );
    a.push(Action::nouvelle("outils.taches-supprimer", Outils, "Tâches planifiées", "Supprimer les deux tâches planifiées", "Supprime Fixit.AutoRepair et Fixit.AutoClean.", Faible, vec![
        Commande::exe("Suppression de Fixit.AutoRepair", "schtasks", &["/delete", "/tn", "Fixit.AutoRepair", "/f"]).tolere(),
        Commande::exe("Suppression de Fixit.AutoClean", "schtasks", &["/delete", "/tn", "Fixit.AutoClean", "/f"]).tolere(),
    ]));
    a.push(Action::nouvelle("outils.redemarrer-60s", Outils, "Système", "Redémarrer dans 60 secondes (annulable)", "shutdown /r /t 60.", Moyen, vec![Commande::exe("Redémarrage planifié", "shutdown", &["/r", "/t", "60", "/c", "Fixit : redémarrage demandé. Lancez shutdown /a pour annuler."])]).avertit("Le poste redémarrera dans 60 secondes. Enregistrez vos travaux ; « Annuler le redémarrage » l'interrompt."));
    a.push(Action::nouvelle("outils.redemarrer-annuler", Outils, "Système", "Annuler le redémarrage planifié", "shutdown /a.", Faible, vec![Commande::exe("Annulation du redémarrage", "shutdown", &["/a"])]));
    a.push(Action::nouvelle("outils.malware", Outils, "Sécurité", "Outil de suppression de logiciels malveillants Microsoft", "Ouvre mrt.exe.", Lecture, vec![Commande::lancer("Outil de suppression de logiciels malveillants", "mrt", &[])]));

    a.push(raccourci("a-propos-de-windows", "À propos de Windows", "winver", &[]));
    a.push(raccourci("uac", "Paramètres UAC", "UserAccountControlSettings", &[]));
    a.push(raccourci("securite-maintenance", "Sécurité et maintenance", "wscui.cpl", &[]));
    a.push(raccourci("depannage", "Dépannage Windows", "control.exe", &["/name", "Microsoft.Troubleshooting"]));
    a.push(raccourci("gestion-ordinateur", "Gestion de l'ordinateur", "compmgmt.msc", &[]));
    a.push(raccourci("infos-systeme", "Informations système", "msinfo32", &[]));
    a.push(raccourci("utilisateurs-locaux", "Utilisateurs locaux (changer un mot de passe)", "lusrmgr.msc", &[]));
    a.push(raccourci("observateur-evenements", "Observateur d'événements", "eventvwr.msc", &[]));
    a.push(raccourci("programmes", "Programmes et fonctionnalités", "appwiz.cpl", &[]));
    a.push(raccourci("proprietes-systeme", "Propriétés système", "control.exe", &["system"]));
    a.push(raccourci("options-internet", "Options Internet", "inetcpl.cpl", &[]));
    a.push(raccourci("moniteur-performances", "Moniteur de performances", "perfmon", &[]));
    a.push(raccourci("moniteur-ressources", "Moniteur de ressources", "resmon", &[]));
    a.push(raccourci("gestionnaire-taches", "Gestionnaire des tâches (démarrage)", "taskmgr.exe", &["/7"]));
    a.push(raccourci("registre", "Éditeur du registre", "regedit", &[]));
    a.push(raccourci("restauration", "Restauration du système", "rstrui", &[]));
    a.push(raccourci("configuration-systeme", "Configuration du système", "msconfig", &[]));
    a.push(raccourci("directx", "Diagnostic DirectX", "dxdiag", &[]));
    a.push(raccourci("services", "Services", "services.msc", &[]));
    a.push(raccourci("peripheriques", "Gestionnaire de périphériques", "devmgmt.msc", &[]));
    a.push(raccourci("disques", "Gestion des disques", "diskmgmt.msc", &[]));

    // ------------------------------------------------------------------ Problèmes connus : corrections
    a.extend(crate::problemes::actions_de_correction());

    // ------------------------------------------------------------------ Actions d'atelier
    a.extend(crate::catalogue_atelier::actions());
    a
}

/// Tout le catalogue : les actions, puis les préréglages d'atelier qui les enchaînent.
pub fn toutes_les_actions() -> Vec<Action> {
    let mut a = actions_sans_preregalages();
    let preregalages = crate::preregalages::actions(&a);
    a.extend(preregalages);
    a
}

pub fn trouver(id: &str) -> Option<Action> {
    toutes_les_actions().into_iter().find(|a| a.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Genre;
    use std::collections::HashSet;

    #[test]
    fn identifiants_uniques() {
        let a = toutes_les_actions();
        let ids: HashSet<&str> = a.iter().map(|x| x.id.as_str()).collect();
        assert_eq!(ids.len(), a.len(), "identifiants en double");
    }

    #[test]
    fn chaque_action_a_des_commandes_et_un_libelle() {
        for x in toutes_les_actions() {
            assert!(!x.commandes.is_empty(), "{} sans commande", x.id);
            assert!(!x.libelle.is_empty() && !x.description.is_empty(), "{}", x.id);
        }
    }

    #[test]
    fn actions_risquees_ont_un_avertissement() {
        for x in toutes_les_actions() {
            if x.risque.demande_confirmation() {
                assert!(x.avertissement.is_some() || x.confirmation_forte.is_some(), "{} : risque {:?} sans avertissement", x.id, x.risque);
            }
        }
    }

    #[test]
    fn changements_systeme_avec_point_de_restauration() {
        for id in ["optimisation.debloat", "optimisation.services-courts", "optimisation.telemetrie", "optimisation.onedrive", "optimisation.exec-allsigned"] {
            let x = trouver(id).unwrap();
            assert!(x.point_restauration, "{id} doit créer un point de restauration");
        }
        assert!(trouver("optimisation.debloat").unwrap().refuse_si_gere);
        assert_eq!(trouver("outils.gpt-convertir").unwrap().confirmation_forte.as_deref(), Some("CONVERTIR"));
    }

    #[test]
    fn journaux_d_evenements_jamais_effaces_par_les_nettoyages_courants() {
        for id in ["nettoyage.basique", "nettoyage.complet"] {
            let x = trouver(id).unwrap();
            for c in &x.commandes {
                if let Genre::PowerShell { script } = &c.genre {
                    assert!(!script.contains("wevtutil cl"), "{id} efface des journaux");
                }
            }
        }
        // l'effacement explicite sauvegarde d'abord
        let j = trouver("nettoyage.journaux-evenements").unwrap();
        for c in &j.commandes {
            if let Genre::PowerShell { script } = &c.genre {
                let epl = script.find("wevtutil epl").unwrap();
                let cl = script.find("wevtutil cl").unwrap();
                assert!(epl < cl, "la sauvegarde doit précéder l'effacement");
                assert!(script.contains("-eq 0"), "l'effacement doit dépendre du succès de la sauvegarde");
            }
        }
    }

    #[test]
    fn services_critiques_jamais_desactives() {
        let interdits = ["Netlogon", "BITS", "defragsvc", "TapiSrv", "RmSvc", "SysMain", "PcaSvc", "BDESVC", "CertPropSvc", "SharedAccess", "WbioSrvc", "TrkWks", "RemoteAccess", "wuauserv"];
        for x in toutes_les_actions() {
            for c in &x.commandes {
                if let Genre::Exe { programme, args, .. } = &c.genre
                    && programme == "sc" && args.first().map(|s| s.as_str()) == Some("config") && args.iter().any(|a| a == "disabled") {
                        assert!(!interdits.contains(&args[1].as_str()), "{} désactive {}", x.id, args[1]);
                    }
            }
        }
    }

    #[test]
    fn windows_update_jamais_bloque() {
        for x in toutes_les_actions() {
            for c in &x.commandes {
                let texte = serde_json::to_string(c).unwrap();
                assert!(!texte.contains("NoAutoUpdate") || x.id == "reparation.maj-reinitialiser", "{} touche NoAutoUpdate", x.id);
                assert!(!texte.contains("wuauclt"), "{} utilise wuauclt", x.id);
                assert!(!texte.contains("/deny"), "{} pose un refus d'accès", x.id);
            }
        }
        let f = trouver("reparation.maj-forcer").unwrap();
        assert!(serde_json::to_string(&f.commandes).unwrap().contains("UsoClient"));
    }

    #[test]
    fn debloat_conserve_les_applications_utiles() {
        for garde in ["ScreenSketch", "WindowsCamera", "WindowsSoundRecorder", "WindowsAlarms", "Office.OneNote", "People", "windowscommunicationsapps", "YourPhone", "DolbyAccess", "Keeper"] {
            assert!(!APPLICATIONS_DEBLOAT.contains(garde), "{garde} ne doit pas être supprimée");
        }
        let d = trouver("optimisation.debloat").unwrap();
        let t = serde_json::to_string(&d.commandes).unwrap();
        assert!(!t.contains("OneDrive"), "le débloat ne touche pas à OneDrive");
        assert!(!t.contains("hosts") && !t.contains("netsh advfirewall"));
    }

    #[test]
    fn onedrive_ne_supprime_le_dossier_que_s_il_est_vide() {
        let o = trouver("optimisation.onedrive").unwrap();
        let t = serde_json::to_string(&o.commandes).unwrap();
        assert!(t.contains("Select-Object -First 1"), "test de dossier vide attendu");
    }

    #[test]
    fn nettoyage_ne_touche_que_des_dossiers_sur_et_profonds() {
        for x in toutes_les_actions() {
            for c in &x.commandes {
                if let Genre::ViderDossier { chemin, .. } = &c.genre {
                    assert!(crate::executeur::chemin_de_vidage_sur(chemin), "{} : chemin {chemin} trop court", x.id);
                }
            }
        }
    }

    #[test]
    fn taches_planifiees_exigent_l_exe_permanent() {
        for id in ["outils.tache-reparation", "outils.tache-nettoyage"] {
            let x = trouver(id).unwrap();
            assert!(x.prerequis.contains(&Prerequis::ExePermanent));
        }
    }

    #[test]
    fn wifi_cle_est_sensible() {
        assert!(trouver("outils.wifi-cle").unwrap().sortie_sensible);
    }

    #[test]
    fn toutes_les_familles_sont_representees() {
        let a = toutes_les_actions();
        for f in [Famille::Reparation, Famille::Nettoyage, Famille::Optimisation, Famille::Rapides, Famille::Outils] {
            assert!(a.iter().any(|x| x.famille == f), "{f:?}");
        }
    }
}
