> **Historique des scripts Batch.** Cette page décrit les anciens scripts (`legacy/`) ; elle est conservée pour mémoire. Le catalogue actuel est dans [Analyse des fonctionnalités](Analyse-fonctionnalites).

# Analyse initiale du projet d'origine

Base : `Ec-25/FixIt`, commit `626ee42` du 11/10/2024. Analyse statique de `cli/fixit.bat` (688 lignes) et `cli/packet_handler.bat` (863 lignes). Rien n'a été exécuté.

## fixit.bat (2.2.1)

| Entrée | Actions réelles |
|---|---|
| Quick Repair (`s`, `-R -F`) | `sfc /scannow`, `DISM /ScanHealth`, `/CheckHealth`, `/StartComponentCleanup`, `/RestoreHealth`, `defrag C: /U /V` |
| Repair simple (`-R`) | `sfc` + `DISM` Scan + Check |
| Quick Clean (`c`) | temp de l'utilisateur courant, `C:\Windows\Temp`, `C:\$Recycle.Bin`, cache DNS, **journaux Application, Security, System effacés**, historique récent, `cleanmgr /sagerun:65535`, arrêt et relance d'`explorer.exe` |
| Clean simple (`-C`) | temp + corbeille + DNS |
| Clean complet (`-C -F`) | simple + journaux + récents + relance de l'explorateur |
| Tâches planifiées | `schtasks` mensuel le 1er à 12:00 : `fixit.bat -R -B` et `fixit.bat -C -B` |
| System Tools | `sfc`, `DISM`, `chkdsk C: /F /R` + redémarrage, `mbr2gpt`, mises à jour forcées (fonction vide), `defrag` |
| Web Tools | cache DNS, test DNS, changement de DNS, affichage des clés Wi-Fi en clair |
| Clean Tools | nettoyage complet, `cleanmgr`, historique Defender, historique récent |

## packet_handler.bat (1.1.4)

- **Raccourcis** : 20 lanceurs d'outils Windows.
- **Services** : désactive `defragsvc`, `SysMain`, `Fax`, `RemoteRegistry`, `TapiSrv`, `MapsBroker`, `SNMPTRAP`, `CertPropSvc`, `DiagTrack`, `dmwappushservice`, `BITS`, `Netlogon`, `RmSvc` ; met `PcaSvc` et `BDESVC` en manuel. Option Xbox : 3 services.
- **Récupération de fichiers** : `winfr`.
- **Télémétrie** : `AllowTelemetry=0`, arrêt de `DiagTrack` et `dmwappushservice`.
- **Windows Update** : `NoAutoUpdate=1` + arrêt de `wuauserv`.
- **Réglages** : visionneuse photo classique, `ConsentPromptBehaviorAdmin`, menu contextuel Windows 11, extensions Chrome/Edge, politique PowerShell `AllSigned`, SmartScreen désactivé, GodMode, changement de mot de passe.
- **Paquets** : désinstallation d'applications (`WMIC product`), Appx, Office, OneDrive, réinstallation d'Appx, HEVC, Office 2021, PowerToys, `winget upgrade --all`.
- **Debloat** : OneDrive supprimé, ~100 paquets Appx supprimés pour tous les utilisateurs, clés ContentDeliveryManager, ≈ 250 domaines dans `hosts`, règles de pare-feu par IP, 4 tâches planifiées désactivées, `NoAutoUpdate`, `DODownloadMode=0`, `icacls /deny Everyone:(X)` sur `MusNotification`.

## Défauts constatés

Le détail et la correction de chacun sont dans le [CHANGELOG](https://github.com/nestyxx/fixit/blob/main/CHANGELOG.md). Les plus graves :

1. La conversion MBR vers GPT se lance si l'on tape « 0 ».
2. La suppression d'OneDrive efface le dossier de l'utilisateur quand il n'est pas vide.
3. Le changement de mot de passe affiche le mot de passe en clair.
4. Les tâches planifiées bouclent indéfiniment (attente d'une saisie au clavier).
5. Quick Clean efface les journaux de sécurité.
6. Le debloat désactive Windows Update, `Netlogon`, `BITS`, et ajoute des centaines de lignes au fichier `hosts`.
7. `-D` s'exécute sans confirmation.

## Points positifs conservés

- Menus courts, options `-R` et `-C` bien adaptées à l'automatisation.
- Contrôle des droits administrateur au démarrage.
- Séquence de réparation correcte : `sfc`, puis `DISM` Scan, Check, Restore.
- Journalisation.
