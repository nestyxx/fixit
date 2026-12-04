> **Historique des scripts Batch.** Cette page décrit les anciens scripts (`legacy/`) ; elle est conservée pour mémoire. Le catalogue actuel est dans [Analyse des fonctionnalités](Analyse-fonctionnalites).

# Changements et raisons

La liste complète et numérotée est dans le [CHANGELOG](https://github.com/nestyxx/fixit/blob/main/CHANGELOG.md). Cette page explique **pourquoi** les fonctions risquées ont été retirées ou modifiées.

## Fonctions retirées ou neutralisées

| Fonction d'origine | Risque | Remplacement |
|---|---|---|
| Effacement automatique des journaux Application, Security, System | Perte de la traçabilité, de preuves en cas d'incident, incompatible avec un audit | Option `-L` ou menu, avec export de chaque journal d'abord |
| `Netlogon` désactivé | Casse l'authentification d'un poste joint à un domaine | Retiré ; `-X` restaure le démarrage par défaut |
| `BITS` désactivé | Casse Windows Update, Intune, Defender, Office, agents RMM | Retiré ; `-X` restaure |
| `defragsvc` désactivé | `defrag` (utilisé par `fixit.bat`) ne fonctionne plus | Retiré ; `-X` restaure |
| `TapiSrv` désactivé | Peut gêner la téléphonie logicielle | Retiré ; `-X` restaure |
| `RmSvc` désactivé | Peut casser les boutons Wi-Fi, Bluetooth, mode avion | Retiré ; `-X` restaure |
| `SharedAccess` désactivé | Casse le point d'accès mobile, le NAT Hyper-V et WSL | Retiré ; `-X` restaure |
| `WbioSrvc` désactivé | Casse Windows Hello (empreinte, visage) | Retiré ; `-X` restaure |
| `SysMain`, `PcaSvc`, `BDESVC`, `CertPropSvc`, `TrkWks` | Gain négligeable, risque réel (BitLocker, compatibilité, cartes à puce) | Retirés ; `-X` restaure |
| Option « Désactiver Windows Update » | Postes sans correctifs de sécurité, notifications masquées par `icacls /deny` | Option de **réparation** de Windows Update (`-U`), qui retire aussi les blocages posés auparavant |
| ≈ 250 domaines dans `hosts` + règles de pare-feu par IP | Casse des services Microsoft légitimes (Store, Teams, mises à jour), les IP changent, pas d'annulation | Retirés |
| Désactivation des tâches Application Experience | Peut bloquer les évaluations de compatibilité des mises à jour de fonctionnalités | Retirée |
| `AutoDownload=2` du Store | Les applications du Store ne se mettent plus à jour | Retiré |
| Téléchargement HEVC sur `free-codecs.com` | Source tierce, aucune vérification | Page du Microsoft Store |
| Office 2021 « sans licence » | Conformité des licences | Microsoft 365 Apps via `winget` |
| OneDrive supprimé dans le debloat | Casse la synchronisation SharePoint de Microsoft 365 | Option séparée, avec avertissement |
| `explorer.exe` tué systématiquement | Perte de travail dans les fenêtres ouvertes | Uniquement quand une option en a besoin |

## Fonctions conservées mais encadrées

- **Debloat** : refuse un poste géré, crée un point de restauration, liste d'applications réduite (voir [Guide d'utilisation](Guide-d-utilisation)).
- **Désactivation de SmartScreen** : réservée aux postes de test, avec option de réactivation.
- **Politique d'exécution PowerShell** : `RemoteSigned` recommandé. `AllSigned` casse les scripts non signés (par exemple un script téléchargé).
- **Changement de mot de passe** : saisie masquée par Windows.
- **Conversion MBR vers GPT** : confirmation explicite, avertissement BitLocker, aucun redémarrage automatique.

## Poste déjà traité par une ancienne version

1. `packet_handler.bat -U` : retire `NoAutoUpdate`, rend les droits d'exécution de `MusNotification.exe`, réinitialise les composants de Windows Update.
2. `packet_handler.bat -X` : restaure le démarrage des services désactivés.
3. Supprimer à la main les lignes `0.0.0.0 ...` ajoutées au fichier `C:\Windows\System32\drivers\etc\hosts` et les règles de pare-feu nommées `Block Telemetry IP ...`.
4. Redémarrer.

Les points 1 et 2 sont codés ; le point 3 n'a pas de commande dans l'outil.
