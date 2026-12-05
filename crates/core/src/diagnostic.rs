//! Diagnostic : état des lieux du poste, **en lecture seule**, exportable en texte pour un ticket.

use serde::Serialize;

use crate::systeme::Systeme;

/// Une rubrique du diagnostic : un titre et un script PowerShell de lecture.
pub struct Rubrique {
    pub id: &'static str,
    pub titre: &'static str,
    pub script: &'static str,
}

/// Les rubriques. Aucune ne modifie quoi que ce soit (seulement des `Get-*`).
pub const RUBRIQUES: &[Rubrique] = &[
    Rubrique { id: "windows", titre: "Windows", script: "$o = Get-CimInstance Win32_OperatingSystem; $v = Get-ItemProperty 'HKLM:\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion'; \"$($o.Caption) - version $($v.DisplayVersion) - build $($o.BuildNumber).$($v.UBR) - édition $($v.EditionID)\"; \"Installé le : $($o.InstallDate.ToString('dd/MM/yyyy'))\"" },
    Rubrique { id: "poste", titre: "Poste", script: "$c = Get-CimInstance Win32_ComputerSystem; $b = Get-CimInstance Win32_BIOS; \"$($c.Manufacturer) $($c.Model)\"; \"Mémoire : $([math]::Round($c.TotalPhysicalMemory/1GB,1).ToString([Globalization.CultureInfo]::GetCultureInfo('fr-FR'))) Go\"; \"BIOS : $($b.SMBIOSBIOSVersion) ($($b.ReleaseDate.ToString('dd/MM/yyyy')))\"; \"Domaine : $($c.Domain) (joint à un domaine : $($c.PartOfDomain))\"" },
    Rubrique { id: "demarrage", titre: "Dernier démarrage", script: "$o = Get-CimInstance Win32_OperatingSystem; \"Dernier démarrage : $($o.LastBootUpTime.ToString('dd/MM/yyyy HH:mm'))\"; \"Allumé depuis : $([int]((Get-Date) - $o.LastBootUpTime).TotalDays) jour(s)\"" },
    Rubrique { id: "disques", titre: "Espace disque", script: "$f = [Globalization.CultureInfo]::GetCultureInfo('fr-FR'); Get-Volume | Where-Object { $_.DriveLetter } | ForEach-Object { \"$($_.DriveLetter): $([math]::Round($_.SizeRemaining/1GB,1).ToString($f)) Go libres sur $([math]::Round($_.Size/1GB,1).ToString($f)) Go ($($_.FileSystemType))\" }" },
    Rubrique { id: "smart", titre: "Santé des disques (SMART)", script: "Get-PhysicalDisk | ForEach-Object { \"$($_.FriendlyName) : $($_.HealthStatus) / $($_.OperationalStatus) ($($_.MediaType), $([math]::Round($_.Size/1GB)) Go)\" }" },
    Rubrique { id: "maj", titre: "Dernières mises à jour installées", script: "Get-HotFix | Sort-Object InstalledOn -Descending | Select-Object -First 5 | ForEach-Object { \"$($_.HotFixID) - $($_.InstalledOn.ToString('yyyy-MM-dd'))\" }" },
    Rubrique { id: "maj-attente", titre: "Mises à jour en attente", script: "$s = New-Object -ComObject Microsoft.Update.Session; $r = $s.CreateUpdateSearcher().Search('IsInstalled=0 and IsHidden=0'); if ($r.Updates.Count -eq 0) { 'Aucune mise à jour en attente.' } else { \"$($r.Updates.Count) mise(s) à jour en attente :\"; $r.Updates | ForEach-Object { '  - ' + $_.Title } }" },
    Rubrique { id: "defender", titre: "Windows Defender", script: "$m = Get-MpComputerStatus -ErrorAction SilentlyContinue; if ($m -and $m.AntivirusSignatureLastUpdated) { \"Antivirus : $($m.AMServiceEnabled) - protection en temps réel : $($m.RealTimeProtectionEnabled)\"; \"Signatures du : $($m.AntivirusSignatureLastUpdated.ToString('dd/MM/yyyy HH:mm')) (version $($m.AntivirusSignatureVersion))\" } else { 'Windows Defender inactif ou indisponible (un autre antivirus le remplace peut-être).'; Get-CimInstance -Namespace root/SecurityCenter2 -ClassName AntivirusProduct -ErrorAction SilentlyContinue | ForEach-Object { \"Antivirus déclaré à Windows : $($_.displayName)\" } }" },
    Rubrique { id: "pare-feu", titre: "Pare-feu", script: "Get-NetFirewallProfile | ForEach-Object { \"$($_.Name) : activé = $($_.Enabled)\" }" },
    Rubrique { id: "chiffrement", titre: "Chiffrement (BitLocker)", script: "Get-BitLockerVolume | ForEach-Object { \"$($_.MountPoint) : protection $($_.ProtectionStatus), $($_.VolumeStatus)\" }" },
    Rubrique { id: "vbs", titre: "Sécurité basée sur la virtualisation (VBS)", script: "$g = Get-CimInstance -ClassName Win32_DeviceGuard -Namespace root\\Microsoft\\Windows\\DeviceGuard; \"VBS (0 désactivée, 1 activée, 2 en cours) : $($g.VirtualizationBasedSecurityStatus)\"; \"Services en cours (2 = Intégrité de la mémoire) : $($g.SecurityServicesRunning -join ', ')\"" },
    Rubrique { id: "plantages", titre: "Derniers plantages", script: "$e = Get-WinEvent -FilterHashtable @{LogName='System'; Id=41,1001,6008} -MaxEvents 5 -ErrorAction SilentlyContinue; if ($e) { $e | ForEach-Object { \"$($_.TimeCreated.ToString('yyyy-MM-dd HH:mm')) - événement $($_.Id) - $($_.ProviderName)\" } } else { 'Aucun plantage récent dans le journal Système.' }" },
    Rubrique { id: "reseau", titre: "Réseau", script: "Get-NetIPConfiguration | Where-Object { $_.IPv4Address } | ForEach-Object { \"$($_.InterfaceAlias) : $($_.IPv4Address.IPAddress) - passerelle $($_.IPv4DefaultGateway.NextHop) - DNS $($_.DNSServer.ServerAddresses -join ', ')\" }" },
    Rubrique { id: "batterie", titre: "Batterie", script: "$b = Get-CimInstance Win32_Battery; if ($b) { \"Charge : $($b.EstimatedChargeRemaining) %\" } else { 'Pas de batterie (poste fixe).' }" },
];

#[derive(Debug, Clone, Serialize)]
pub struct ResultatRubrique {
    pub id: String,
    pub titre: String,
    pub ok: bool,
    pub texte: String,
}

/// Exécute toutes les rubriques. Une rubrique en erreur n'arrête pas les autres.
pub fn executer(systeme: &dyn Systeme) -> Vec<ResultatRubrique> {
    RUBRIQUES
        .iter()
        .map(|r| {
            let s = systeme.powershell(r.script);
            let texte = s.texte.trim().to_string();
            ResultatRubrique { id: r.id.into(), titre: r.titre.into(), ok: s.code == 0 && !texte.is_empty(), texte: if texte.is_empty() { "(aucune information)".into() } else { texte } }
        })
        .collect()
}

/// Rapport texte pour un ticket. Ne contient aucun secret : seulement l'état du poste.
pub fn formater(resultats: &[ResultatRubrique], poste: &str, utilisateur: &str, date: &str) -> String {
    let mut s = format!("Fixit {} - diagnostic du poste {poste}\nUtilisateur : {utilisateur}\nDate : {date}\n", crate::VERSION);
    for r in resultats {
        s.push_str(&format!("\n== {} ==\n", r.titre));
        if r.ok {
            s.push_str(&r.texte);
        } else {
            s.push_str(&format!("(non disponible) {}", r.texte));
        }
        s.push('\n');
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::systeme::{Sortie, SystemeSimule};

    #[test]
    fn aucune_rubrique_ne_modifie_le_systeme() {
        for r in RUBRIQUES {
            for interdit in ["Set-", "Remove-", "New-Item", "Rename-", "Stop-", "Start-", "Restart-", "Enable-", "Disable-", "reg add", "sc config", "Clear-", "Install-", "Update-", "Invoke-"] {
                assert!(!r.script.contains(interdit), "{} contient {interdit}", r.id);
            }
        }
    }

    #[test]
    fn identifiants_uniques() {
        let mut ids: Vec<&str> = RUBRIQUES.iter().map(|r| r.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), RUBRIQUES.len());
    }

    #[test]
    fn rapport_et_rubrique_en_erreur() {
        let s = SystemeSimule::new().repond("Win32_OperatingSystem; $v", Sortie::ok("Windows 11 Pro - build 26200")).repond("Get-PhysicalDisk", Sortie::echec(1, "accès refusé"));
        let r = executer(&s);
        assert_eq!(r.len(), RUBRIQUES.len());
        let t = formater(&r, "POSTE-TEST", "TEST\\u", "2026-12-04 10:00");
        assert!(t.contains("== Windows ==\nWindows 11 Pro - build 26200"));
        assert!(t.contains("== Santé des disques (SMART) ==\n(non disponible) accès refusé"));
        assert!(t.starts_with("Fixit "));
    }
}
