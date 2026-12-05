//! Actions d'atelier : diagnostics détaillés en lecture seule (gros fichiers, santé des disques et de la batterie,
//! Secure Boot) et gestion réversible des programmes au démarrage.
//!
//! Les scripts tiennent sur une ligne (comme dans `catalogue`). Les nombres sont écrits avec la virgule française.

use crate::action::{Action, Commande, Famille, GenreParametre, Risque};

/// Culture française pour les nombres décimaux (`409,9` et non `409.9`).
const CULTURE: &str = "$f = [Globalization.CultureInfo]::GetCultureInfo('fr-FR'); ";

/// Emplacements des programmes lancés au démarrage : clé « Run », clé `StartupApproved` qui porte l'état
/// (premier octet pair = actif, impair = désactivé), et libellé affiché.
const PS_CLES_DEMARRAGE: &str = r#"$cles = @(@{ Nom='Run (utilisateur)'; Cle='HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run'; Appr='HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run' }, @{ Nom='Run (tous les utilisateurs)'; Cle='HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run'; Appr='HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run' }, @{ Nom='Run (32 bits)'; Cle='HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run'; Appr='HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32' }); $dossiers = @(@{ Dossier=[Environment]::GetFolderPath('Startup'); Nom='Dossier Démarrage (utilisateur)'; Appr='HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder' }, @{ Dossier=[Environment]::GetFolderPath('CommonStartup'); Nom='Dossier Démarrage (tous les utilisateurs)'; Appr='HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder' }); "#;

/// Script « lister » : une ligne par programme, `état | nom | emplacement | commande`.
fn script_demarrage_lister() -> String {
    format!(
        r#"{PS_CLES_DEMARRAGE}$n = 0; foreach ($k in $cles) {{ $p = Get-ItemProperty -LiteralPath $k.Cle -ErrorAction SilentlyContinue; if ($p) {{ foreach ($e in ($p.PSObject.Properties | Where-Object {{ $_.Name -notlike 'PS*' }})) {{ $a = (Get-ItemProperty -LiteralPath $k.Appr -ErrorAction SilentlyContinue).($e.Name); $etat = if ($a -and ($a[0] % 2) -eq 1) {{ 'désactivé' }} else {{ 'actif' }}; $n++; ('{{0}} | {{1}} | {{2}} | {{3}}' -f $etat, $e.Name, $k.Nom, $e.Value) }} }} }}; foreach ($d in $dossiers) {{ Get-ChildItem -LiteralPath $d.Dossier -Force -ErrorAction SilentlyContinue | Where-Object {{ $_.Name -ne 'desktop.ini' }} | ForEach-Object {{ $a = (Get-ItemProperty -LiteralPath $d.Appr -ErrorAction SilentlyContinue).($_.Name); $etat = if ($a -and ($a[0] % 2) -eq 1) {{ 'désactivé' }} else {{ 'actif' }}; $n++; ('{{0}} | {{1}} | {{2}} | {{3}}' -f $etat, $_.Name, $d.Nom, $_.FullName) }} }}; if ($n -eq 0) {{ 'Aucun programme lancé au démarrage dans ces emplacements.' }}; exit 0"#
    )
}

/// Script « désactiver » (octet 3) ou « réactiver » (octet 2) : seul le nom exact de l'entrée est demandé. Aucune
/// entrée n'est supprimée : on écrit seulement l'état dans `StartupApproved`, comme le Gestionnaire des tâches.
fn script_demarrage_etat(octet: u8, verbe_passe: &str) -> String {
    format!(
        r#"{PS_CLES_DEMARRAGE}$nom = '{{nom}}'; $octets = [byte[]]({octet},0,0,0,0,0,0,0,0,0,0,0); $trouve = $false; foreach ($k in $cles) {{ $p = Get-ItemProperty -LiteralPath $k.Cle -ErrorAction SilentlyContinue; if ($p -and $p.PSObject.Properties[$nom]) {{ if (-not (Test-Path -LiteralPath $k.Appr)) {{ New-Item -Path $k.Appr -Force | Out-Null }}; New-ItemProperty -LiteralPath $k.Appr -Name $nom -PropertyType Binary -Value $octets -Force | Out-Null; "{verbe_passe} : $nom ($($k.Nom))"; $trouve = $true }} }}; foreach ($d in $dossiers) {{ if (Test-Path -LiteralPath (Join-Path $d.Dossier $nom)) {{ if (-not (Test-Path -LiteralPath $d.Appr)) {{ New-Item -Path $d.Appr -Force | Out-Null }}; New-ItemProperty -LiteralPath $d.Appr -Name $nom -PropertyType Binary -Value $octets -Force | Out-Null; "{verbe_passe} : $nom ($($d.Nom))"; $trouve = $true }} }}; if (-not $trouve) {{ "Entrée introuvable : $nom. Copiez le nom exact affiché par « Lister les programmes au démarrage »."; exit 1 }}; exit 0"#
    )
}

pub fn actions() -> Vec<Action> {
    use Famille::Outils;
    let mut a = Vec::new();

    // ---------------------------------------------------------------- Espace disque
    a.push(Action::nouvelle(
        "outils.gros-fichiers", Outils, "Diagnostic détaillé", "Gros fichiers et dossiers (disque plein)",
        "Les 10 dossiers les plus volumineux du lecteur système, les fichiers de plus de 500 Mo des profils, Windows.old, fichier d'hibernation et de pagination. Lecture seule ; peut durer plusieurs minutes.",
        Risque::Lecture,
        vec![
            Commande::ps("Dossiers les plus volumineux du lecteur système", &format!(r#"{CULTURE}$r = $env:SystemDrive + '\'; Get-ChildItem -LiteralPath $r -Force -Directory -ErrorAction SilentlyContinue | ForEach-Object {{ $t = (Get-ChildItem -LiteralPath $_.FullName -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object -Property Length -Sum).Sum; [pscustomobject]@{{ Chemin = $_.FullName; Taille = [double]$t }} }} | Sort-Object Taille -Descending | Select-Object -First 10 | ForEach-Object {{ ('{{0,9}} Go  {{1}}' -f ([math]::Round($_.Taille/1GB,2)).ToString('0.00',$f), $_.Chemin) }}; exit 0"#)).tolere(),
            Commande::ps("Fichiers de plus de 500 Mo dans les profils", &format!(r#"{CULTURE}$n = 0; Get-ChildItem -LiteralPath ($env:SystemDrive + '\Users') -Recurse -Force -File -ErrorAction SilentlyContinue | Where-Object {{ $_.Length -gt 500MB }} | Sort-Object Length -Descending | Select-Object -First 20 | ForEach-Object {{ $n++; ('{{0,9}} Go  {{1}}' -f ([math]::Round($_.Length/1GB,2)).ToString('0.00',$f), $_.FullName) }}; if ($n -eq 0) {{ 'Aucun fichier de plus de 500 Mo dans les profils.' }}; exit 0"#)).tolere(),
            Commande::ps("Windows.old, hibernation, pagination", &format!(r#"{CULTURE}foreach ($c in @('Windows.old','hiberfil.sys','pagefile.sys','swapfile.sys')) {{ $p = Join-Path ($env:SystemDrive + '\') $c; $i = Get-Item -LiteralPath $p -Force -ErrorAction SilentlyContinue; if ($i) {{ if ($i.PSIsContainer) {{ $t = (Get-ChildItem -LiteralPath $p -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object -Property Length -Sum).Sum }} else {{ $t = $i.Length }}; "$c : $(([math]::Round([double]$t/1GB,2)).ToString('0.00',$f)) Go" }} else {{ "$c : absent" }} }}; exit 0"#)).tolere(),
            Commande::info("Pour libérer de la place : Windows.old se supprime avec « Nettoyage de disque » (fichiers système) ; l'hibernation se coupe avec powercfg /h off sur un poste fixe."),
        ],
    ));

    // ---------------------------------------------------------------- Santé du matériel
    a.push(Action::nouvelle(
        "outils.sante-disques", Outils, "Diagnostic détaillé", "Santé détaillée des disques (usure, température, erreurs)",
        "Santé, usure du SSD, température, heures de fonctionnement, erreurs de lecture et d'écriture, prédiction de panne SMART. Lecture seule ; certains disques ne communiquent pas tous les compteurs.",
        Risque::Lecture,
        vec![
            Commande::ps("Compteurs de fiabilité des disques", r#"Get-PhysicalDisk | ForEach-Object { $d = $_; $c = $d | Get-StorageReliabilityCounter -ErrorAction SilentlyContinue; "$($d.FriendlyName) ($($d.MediaType), $([math]::Round($d.Size/1GB)) Go) : santé $($d.HealthStatus), état $($d.OperationalStatus)"; if ($c) { $u = if ($null -ne $c.Wear) { "$($c.Wear) % d'usure" } else { 'usure non communiquée' }; $t = if ($null -ne $c.Temperature) { "$($c.Temperature) °C" } else { 'température non communiquée' }; $h = if ($null -ne $c.PowerOnHours) { "$($c.PowerOnHours) h de fonctionnement" } else { 'durée non communiquée' }; "  $u | $t | $h | erreurs de lecture $($c.ReadErrorsTotal), d'écriture $($c.WriteErrorsTotal)" } else { '  Compteurs de fiabilité non disponibles pour ce disque.' } }; exit 0"#).tolere(),
            Commande::ps("Prédiction de panne (SMART)", r#"$s = Get-CimInstance -Namespace root\wmi -ClassName MSStorageDriver_FailurePredictStatus -ErrorAction SilentlyContinue; if ($s) { $s | ForEach-Object { 'Prédiction de panne SMART : ' + $(if ($_.PredictFailure) { 'ALERTE, sauvegardez les données et remplacez le disque' } else { 'aucune alerte' }) } } else { 'Prédiction de panne SMART non disponible (disque NVMe ou pilote sans prise en charge).' }; exit 0"#).tolere(),
        ],
    ));
    a.push(Action::nouvelle(
        "outils.batterie", Outils, "Diagnostic détaillé", "État de la batterie (usure, cycles)",
        "Capacité à pleine charge comparée à la capacité d'origine, cycles de charge. Lecture seule ; sans effet sur un poste fixe.",
        Risque::Lecture,
        vec![Commande::ps("Capacité de la batterie", r#"$b = @(Get-CimInstance Win32_Battery -ErrorAction SilentlyContinue); if ($b.Count -eq 0) { 'Pas de batterie (poste fixe).'; exit 0 }; "Charge actuelle : $($b[0].EstimatedChargeRemaining) %"; $p = Get-CimInstance -Namespace root\wmi -ClassName BatteryFullChargedCapacity -ErrorAction SilentlyContinue | Select-Object -First 1; $s = Get-CimInstance -Namespace root\wmi -ClassName BatteryStaticData -ErrorAction SilentlyContinue | Select-Object -First 1; $c = Get-CimInstance -Namespace root\wmi -ClassName BatteryCycleCount -ErrorAction SilentlyContinue | Select-Object -First 1; if ($p -and $s -and $s.DesignedCapacity) { $pct = [math]::Round(100 * $p.FullChargedCapacity / $s.DesignedCapacity); "Capacité à pleine charge : $($p.FullChargedCapacity) mWh sur $($s.DesignedCapacity) mWh d'origine ($pct % de l'état neuf)"; if ($pct -lt 60) { 'Usure importante : remplacement à envisager.' } elseif ($pct -lt 80) { 'Usure modérée.' } else { 'Batterie en bon état.' } } else { "Capacité d'origine non communiquée par ce matériel." }; if ($c) { "Cycles de charge : $($c.CycleCount)" }; exit 0"#)],
    ));

    // ---------------------------------------------------------------- Démarrage
    a.push(Action::nouvelle(
        "outils.demarrage-lister", Outils, "Démarrage", "Lister les programmes au démarrage et le temps de démarrage",
        "Programmes lancés à l'ouverture de session (clés Run et dossiers Démarrage) avec leur état, durée des derniers démarrages et programmes qui les ont ralentis (journal Diagnostics-Performance). Lecture seule.",
        Risque::Lecture,
        vec![
            Commande::ps("Programmes lancés au démarrage (état | nom | emplacement | commande)", &script_demarrage_lister()).tolere(),
            Commande::ps("Durée des derniers démarrages", r#"$e = Get-WinEvent -FilterHashtable @{ LogName='Microsoft-Windows-Diagnostics-Performance/Operational'; Id=100 } -MaxEvents 5 -ErrorAction SilentlyContinue; if ($e) { 'Durée des derniers démarrages :'; $e | ForEach-Object { $x = [xml]$_.ToXml(); $ms = ($x.Event.EventData.Data | Where-Object { $_.Name -eq 'BootTime' }).'#text'; ('  {0} : {1} s' -f $_.TimeCreated.ToString('dd/MM/yyyy HH:mm'), [math]::Round([double]$ms/1000)) } } else { 'Aucune mesure de démarrage dans le journal (journal vide ou désactivé).' }; exit 0"#).tolere(),
            Commande::ps("Programmes qui ont ralenti le démarrage", r#"$e = Get-WinEvent -FilterHashtable @{ LogName='Microsoft-Windows-Diagnostics-Performance/Operational'; Id=101 } -MaxEvents 30 -ErrorAction SilentlyContinue; if ($e) { 'Programmes signalés par Windows comme ayant ralenti le démarrage (durée perdue la plus récente) :'; $e | ForEach-Object { $x = [xml]$_.ToXml(); $d = $x.Event.EventData.Data; $nom = ($d | Where-Object { $_.Name -eq 'Name' }).'#text'; $t = ($d | Where-Object { $_.Name -eq 'TotalTime' }).'#text'; ('  {0} : +{1} s' -f $nom, [math]::Round([double]$t/1000)) } | Select-Object -Unique -First 8 } else { 'Aucun programme signalé comme ralentissant le démarrage.' }; exit 0"#).tolere(),
            Commande::info("Pour désactiver un programme : « Désactiver un programme au démarrage », en recopiant son nom exact. Il n'est pas désinstallé, et « Réactiver » le remet comme avant."),
        ],
    ));
    a.push(
        Action::nouvelle(
            "outils.demarrage-desactiver", Outils, "Démarrage", "Désactiver un programme au démarrage",
            "Empêche un programme de se lancer à l'ouverture de session (même réglage que le Gestionnaire des tâches).",
            Risque::Moyen,
            vec![Commande::ps("Désactivation du programme au démarrage", &script_demarrage_etat(3, "Désactivé")).bloque()],
        )
        .avec_parametre("nom", "Nom exact du programme", "Recopiez le nom affiché par « Lister les programmes au démarrage » (deuxième colonne).", GenreParametre::Texte, true, "OneDrive")
        .avertit("Le programme ne se lancera plus à l'ouverture de session ; il n'est pas désinstallé et reste utilisable à la main. Retour arrière : « Réactiver un programme au démarrage » avec le même nom."),
    );
    a.push(
        Action::nouvelle(
            "outils.demarrage-reactiver", Outils, "Démarrage", "Réactiver un programme au démarrage",
            "Remet un programme désactivé dans le lancement automatique à l'ouverture de session.",
            Risque::Moyen,
            vec![Commande::ps("Réactivation du programme au démarrage", &script_demarrage_etat(2, "Réactivé")).bloque()],
        )
        .avec_parametre("nom", "Nom exact du programme", "Recopiez le nom affiché par « Lister les programmes au démarrage » (deuxième colonne).", GenreParametre::Texte, true, "OneDrive")
        .avertit("Le programme se relancera à chaque ouverture de session, comme avant sa désactivation."),
    );

    // ---------------------------------------------------------------- Secure Boot (fiche « secure-boot-certificats-2011 »)
    a.push(Action::nouvelle(
        "connus.secureboot-etat", Outils, "Problèmes connus", "Afficher l'état de Secure Boot et des certificats de 2023",
        "Secure Boot activé ou non, certificats de 2023 présents dans le micrologiciel (db et KEK), statut de déploiement Windows, version du BIOS. Lecture seule.",
        Risque::Lecture,
        vec![Commande::ps("État de Secure Boot", &format!(r#"{CULTURE}try {{ $sb = [bool](Confirm-SecureBootUEFI -ErrorAction Stop); 'Secure Boot : ' + $(if ($sb) {{ 'activé' }} else {{ 'désactivé' }}) }} catch {{ 'Secure Boot : indisponible (BIOS hérité non UEFI, ou accès refusé).'; exit 0 }}; try {{ $db = [Text.Encoding]::ASCII.GetString((Get-SecureBootUEFI -Name db -ErrorAction Stop).Bytes); $kek = [Text.Encoding]::ASCII.GetString((Get-SecureBootUEFI -Name KEK -ErrorAction Stop).Bytes); 'Windows UEFI CA 2023 dans db : ' + $(if ($db -match 'Windows UEFI CA 2023') {{ 'présent' }} else {{ 'absent' }}); 'Microsoft KEK 2K CA 2023 dans KEK : ' + $(if ($kek -match 'Microsoft Corporation KEK 2K CA 2023') {{ 'présent' }} else {{ 'absent' }}); 'Ancien certificat Windows Production PCA 2011 dans db : ' + $(if ($db -match 'Windows Production PCA 2011') {{ 'présent' }} else {{ 'absent' }}) }} catch {{ 'Certificats du micrologiciel illisibles : ' + $_.Exception.Message }}; $s = Get-ItemProperty -LiteralPath 'HKLM:\SYSTEM\CurrentControlSet\Control\SecureBoot\Servicing' -ErrorAction SilentlyContinue; 'Statut de déploiement (UEFICA2023Status) : ' + $(if ($s -and $s.UEFICA2023Status) {{ $s.UEFICA2023Status }} else {{ 'non renseigné' }}); if ($s -and $s.UEFICA2023Error) {{ 'Erreur de déploiement signalée (UEFICA2023Error) : ' + $s.UEFICA2023Error }}; $b = Get-CimInstance Win32_BIOS; 'BIOS : ' + $b.Manufacturer + ' ' + $b.SMBIOSBIOSVersion + ' du ' + $b.ReleaseDate.ToString('dd/MM/yyyy'); exit 0"#)),
        Commande::info("Fixit ne modifie rien : le déploiement des certificats de 2023 passe par Windows Update et par la mise à jour du BIOS du constructeur."),
        ],
    ));

    a
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Genre;

    #[test]
    fn les_actions_de_lecture_ne_modifient_rien() {
        for x in actions().into_iter().filter(|x| x.risque == Risque::Lecture) {
            for c in &x.commandes {
                if let Genre::PowerShell { script } = &c.genre {
                    for interdit in ["Set-", "Remove-", "New-Item", "New-ItemProperty", "Stop-", "Start-", "Restart-", "Disable-", "Enable-", "reg add", "reg delete"] {
                        assert!(!script.contains(interdit), "{} : « {interdit} » dans une action de lecture", x.id);
                    }
                }
            }
        }
    }

    #[test]
    fn demarrage_desactiver_et_reactiver_ecrivent_les_bons_octets() {
        let d = actions().into_iter().find(|x| x.id == "outils.demarrage-desactiver").unwrap();
        let r = actions().into_iter().find(|x| x.id == "outils.demarrage-reactiver").unwrap();
        let script = |a: &Action| match &a.commandes[0].genre {
            Genre::PowerShell { script } => script.clone(),
            _ => panic!("script attendu"),
        };
        assert!(script(&d).contains("[byte[]](3,0,0,0"));
        assert!(script(&r).contains("[byte[]](2,0,0,0"));
        assert!(script(&d).contains("'{nom}'"), "le nom saisi est inséré par le moteur");
        assert!(d.parametres.iter().any(|p| p.id == "nom" && p.obligatoire));
        assert!(d.avertissement.is_some() && r.avertissement.is_some());
    }

    #[test]
    fn la_culture_francaise_est_utilisee_pour_les_decimales() {
        let a = actions().into_iter().find(|x| x.id == "outils.gros-fichiers").unwrap();
        for c in &a.commandes {
            if let Genre::PowerShell { script } = &c.genre {
                assert!(script.contains("fr-FR"), "{}", c.libelle);
            }
        }
    }
}
