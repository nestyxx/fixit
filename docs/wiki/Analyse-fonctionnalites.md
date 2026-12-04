# Analyse des fonctionnalités de Fixit 2.0

Ce document dit **ce que Fixit 2.0 fait, pourquoi, avec quelle commande, et ce qu'il laisse volontairement de côté**.
Il est écrit pour les techniciens qui réparent des postes, pas pour les développeurs.

## Méthode et limites

- **Sources d'idées** : les anciens scripts de Fixit (fixit.bat, packet_handler.bat), la documentation Microsoft Learn de chaque commande, et les outils de la même famille, regardés pour leurs *idées* uniquement : WinUtil, Sophia Script, O&O ShutUp10++, BleachBit, Windows Repair Toolbox, Sysinternals. **Aucun code de ces projets n'est repris** (BleachBit est sous GPL, O&O ShutUp10++ et Windows Repair Toolbox sont propriétaires). Détail dans `THIRD-PARTY-NOTICES.md`.
- **Aucune commande de ce catalogue n'a été exécutée pendant le développement** : les réparations ne sont jamais lancées sur la machine de développement (règle du projet). Les tests passent par la simulation et par des réponses système simulées. Le comportement réel sur Windows 11 reste à confirmer avec `Checklist-de-test.md`.
- **Priorités** : *indispensable* (un atelier s'en sert toutes les semaines), *utile* (régulier, ou gain de temps net), *anecdotique* (rare, gardé parce que l'ancien script l'avait et que ça ne coûte rien).
- **Risque** : *lecture* (ne modifie rien), *faible* (cache, file d'attente), *moyen* (réglage ou suppression de données : confirmation), *élevé* (difficile à annuler : confirmation forte, point de restauration).
- Le mot « Windows » dans les tableaux désigne les versions prises en charge : 11 25H2 (build 26200), 26H1 (28000), 26H2 (26300) et suivantes ; 24H2 (26100) en Entreprise et Éducation seulement. Les règles sont dans `crates/core/data/versions-windows.json`.

## Garde-fous communs

Valables pour toute action, quel que soit l'écran :

1. Le journal `C:\fixit-log.txt` est écrit **avant** chaque action ; s'il est inaccessible, les actions à risque sont bloquées.
2. Version de Windows non prise en charge : refus (code 6). Droits administrateur absents : refus (code 5).
3. Poste géré (domaine, Entra ID, Intune) : les actions marquées sont refusées (code 4) sauf `--forcer`.
4. Confirmation explicite à partir du risque *moyen* ; texte à recopier pour le risque *élevé* de type conversion de disque.
5. Point de restauration automatique avant une action qui change le système ; s'il est impossible, refus (code 3) sauf option explicite.
6. Mode **simulation** : chaque commande est décrite et journalisée, rien n'est exécuté.
7. Les commandes sont des programmes avec arguments (jamais une ligne passée à un interpréteur) : pas d'injection par un paramètre saisi. Les paramètres sont validés par type (IP, interface, lecteur, identifiant, dossier).

## 1. Réparation

| Idée | Problème traité | Commande | Source | Risque | Réversible | Priorité | Dans Fixit |
|---|---|---|---|---|---|---|---|
| Vérifier les fichiers système | Fichiers Windows corrompus, comportements étranges | `sfc /scannow` | Microsoft Learn (SFC) ; ancien script | faible | oui (SFC ne remplace que ce qui est corrompu) | indispensable | `reparation.sfc` |
| Analyser l'image système | Magasin de composants endommagé | `DISM /Online /Cleanup-Image /ScanHealth` puis `/CheckHealth` | Microsoft Learn (DISM) | faible | lecture | indispensable | `reparation.dism-scan` |
| Réparer l'image système | SFC échoue ou signale une corruption non réparable | `DISM /Online /Cleanup-Image /StartComponentCleanup` puis `/RestoreHealth` | Microsoft Learn (DISM) | faible | oui | indispensable | `reparation.dism-restore` |
| Réparation basique / complète | Enchaînement habituel de l'atelier | SFC, DISM ; en complet : nettoyage des composants et `/RestoreHealth` | anciens scripts | faible | oui | indispensable | `reparation.basique`, `reparation.complete` |
| Planifier un chkdsk complet | Erreurs disque, secteurs défectueux | `chkdsk C: /F /R` au prochain démarrage, réponse automatique | Microsoft Learn (chkdsk) ; ancien script | moyen | non (long, déplace des données) | utile | `reparation.disque-planifie` |
| Optimiser le disque | Lenteur après beaucoup d'écritures | `defrag /O` (TRIM sur SSD, défragmentation sur disque dur) | Microsoft Learn (defrag) | faible | oui | utile | `reparation.disque-optimiser` |
| Réparer Windows Update | Mises à jour bloquées, erreurs 0x8024…, 0x800f… | arrêt des services, renommage de `SoftwareDistribution` et `catroot2`, redémarrage des services, retrait des blocages posés par d'anciennes versions | KB Microsoft « Reset Windows Update » ; ancien script | moyen | oui (les dossiers sont renommés, pas supprimés) | indispensable | `reparation.maj-reinitialiser` |
| Forcer la recherche de mises à jour | Windows Update n'a pas cherché depuis longtemps | `UsoClient StartScan`, `StartDownload`, `StartInstall` | Microsoft Learn ; remplace `wuauclt` obsolète | faible | oui | utile | `reparation.maj-forcer` |

## 2. Nettoyage

Principe hérité de l'audit des scripts : **les journaux d'événements ne sont jamais effacés par défaut**. Ils servent au diagnostic des pannes et à la traçabilité ; un nettoyage « de confort » ne doit pas les détruire.

| Idée | Problème traité | Commande | Source | Risque | Réversible | Priorité | Dans Fixit |
|---|---|---|---|---|---|---|---|
| Fichiers temporaires | Espace disque | vidage de `%TEMP%` de tous les profils et de `C:\Windows\Temp` (profondeur minimale contrôlée) | ancien script ; idée commune à BleachBit et CCleaner | faible | non, mais ce sont des fichiers jetables | indispensable | `nettoyage.temp` |
| Corbeilles | Espace disque | `Clear-RecycleBin` / vidage des `$Recycle.Bin` | ancien script | moyen | non | utile | `nettoyage.corbeille` |
| Cache DNS | Mauvaise résolution de noms | `ipconfig /flushdns` | Microsoft Learn | faible | oui | indispensable | `nettoyage.dns` |
| Fichiers récents | Confidentialité | vidage de `%APPDATA%\Microsoft\Windows\Recent` | ancien script | moyen | non | anecdotique | `nettoyage.recents` |
| Rapports d'erreurs Windows | Espace disque | vidage de `ProgramData\Microsoft\Windows\WER` | ancien script | faible | non | utile | `nettoyage.wer` |
| Cache de téléchargement de Windows Update | Espace disque, mises à jour bloquées | vidage de `SoftwareDistribution\Download` | KB Microsoft | faible | oui (re-téléchargé) | utile | `nettoyage.cache-maj` |
| Cache Delivery Optimization | Espace disque | vidage du cache DO | Microsoft Learn | faible | oui | utile | `nettoyage.delivery-optimization` |
| Magasin de composants | Espace disque sous `WinSxS` | `DISM /Online /Cleanup-Image /StartComponentCleanup` (sans `/ResetBase`) | Microsoft Learn | faible | oui (sans `/ResetBase`) | utile | `nettoyage.composants` |
| Nettoyage de disque Windows | L'utilisateur veut choisir lui-même | ouvre `cleanmgr` | Microsoft Learn | lecture | — | anecdotique | `nettoyage.outil-windows` |
| Historique de Defender | Confidentialité | vidage du dossier d'historique des détections | ancien script | moyen | non | anecdotique | `nettoyage.defender` |
| Journaux d'événements | Purge demandée explicitement (`-L`) | export `.evtx` de chaque journal dans `%ProgramData%\Fixit\sauvegardes`, puis `wevtutil cl` | audit des scripts | élevé | **oui tant que la sauvegarde existe** | anecdotique | `nettoyage.journaux-evenements` |
| Nettoyage basique / complet | Enchaînement habituel | voir ci-dessus ; journaux conservés | anciens scripts | moyen | non | indispensable | `nettoyage.basique`, `nettoyage.complet` |

## 3. Optimisation et débloat

C'est la zone où les outils concurrents sont le plus agressifs. Fixit garde la ligne de l'audit : **Windows Update n'est jamais bloqué, Defender n'est jamais coupé, les services critiques ne sont jamais désactivés**, et OneDrive et Office restent des options séparées avec avertissement.

| Idée | Problème traité | Commande | Source | Risque | Réversible | Priorité | Dans Fixit |
|---|---|---|---|---|---|---|---|
| Services inutiles (liste courte) | Ressources inutilisées | `sc config … start= disabled` pour Fax, MapsBroker, SNMPTRAP… (jamais Netlogon, BITS, BDESVC, SharedAccess…) | WinUtil et Sophia Script (idée de la liste, reprise réduite) | moyen | oui (`services-restaurer`) | utile | `optimisation.services-courts` |
| Services Xbox | Poste professionnel sans jeux | arrêt et désactivation de XblGameSave, XboxNetApiSvc, XboxGipSvc | idem | moyen | oui | utile | `optimisation.services-xbox` |
| Restaurer les services | Un ancien Fixit ou un outil a désactivé des services critiques | remise du démarrage d'origine (defragsvc, SysMain, TapiSrv, PcaSvc, BDESVC…) | CHANGELOG 1.0.0 | moyen | oui | indispensable | `optimisation.services-restaurer` |
| Télémétrie | Confidentialité | stratégie `AllowTelemetry` à 0 (là où l'édition le permet), service DiagTrack arrêté. **Pas** de fichier `hosts` ni de règles de pare-feu par IP | O&O ShutUp10++, WinUtil (idée) | moyen | oui | utile | `optimisation.telemetrie` |
| Débloat | Applications préinstallées (jeux, démos) | `Remove-AppxPackage` / `Remove-AppxProvisionedPackage` sur une liste fixe ; blocage de la réinstallation silencieuse ; les applications utiles (Capture d'écran, Appareil photo, Alarmes, OneNote, Courrier…) sont conservées | WinUtil, Sophia Script (idée) | élevé | partiel : `appx-reenregistrer` ou le Microsoft Store | utile | `optimisation.debloat` |
| OneDrive | Client OneDrive indésirable | désinstallation du client ; le dossier de l'utilisateur n'est supprimé que **s'il est vide** | anciens scripts (bug de suppression corrigé) | élevé | partiel (réinstallable) | utile | `optimisation.onedrive` |
| Désinstaller Office | Office cassé ou en conflit | outil officiel Microsoft, **signature vérifiée avant lancement** | Microsoft Learn | élevé | non | utile | `optimisation.office-desinstaller` |
| Réenregistrer les applications | Menu Démarrer ou Store cassé | `Get-AppxPackage … Add-AppxPackage -Register` | Microsoft Learn | moyen / faible | oui | utile | `optimisation.appx-reenregistrer(-une)` |
| Désinstaller une application | Retrait ciblé | Appx (`Remove-AppxPackage`) ou `winget uninstall` (remplace `WMIC product`, supprimé de Windows 11) | Microsoft Learn | moyen | non | utile | `optimisation.appx-desinstaller`, `winget-desinstaller` |
| Mettre à jour les applications | Applications obsolètes | `winget upgrade --all` | Microsoft Learn | moyen | non | utile | `optimisation.winget-maj` |
| Microsoft 365 / PowerToys | Installation rapide | `winget install` (licence requise pour M365) | Microsoft Learn | moyen / faible | oui | anecdotique | `optimisation.m365-installer`, `powertoys` |
| Extension HEVC | Vidéos HEVC illisibles | ouvre la page du Microsoft Store (plus de téléchargement depuis un site tiers) | CHANGELOG 1.0.0 | lecture | — | anecdotique | `optimisation.hevc` |
| UAC | Durcir ou rétablir | `ConsentPromptBehaviorAdmin` / `PromptOnSecureDesktop` | Microsoft Learn | moyen / faible | oui (`uac-defaut`) | utile | `optimisation.uac-strict`, `uac-defaut` |
| Menu contextuel Windows 11 | Retrouver l'ancien menu | clé `{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}` | pratique courante (Sophia Script, WinUtil) | faible | oui | utile | `optimisation.menu-contextuel-ancien/nouveau` |
| Visionneuse de photos classique | Préférence | associations `PhotoViewer.dll` | pratique courante | faible | oui | anecdotique | `optimisation.visionneuse-photos` |
| Politique d'exécution PowerShell | Scripts bloqués ou trop permissifs | `Set-ExecutionPolicy RemoteSigned` (recommandé), `AllSigned`, valeur par défaut. **`Unrestricted` n'est plus proposé** | Microsoft Learn | moyen / faible | oui | utile | `optimisation.exec-*` |
| SmartScreen | Postes de test | désactivation (risque élevé, point de restauration) ou réactivation | Microsoft Learn | élevé / faible | oui | anecdotique | `optimisation.smartscreen-*` |
| GodMode, navigateurs sans extensions | Confort / diagnostic | dossier `{ED7BA470-…}` ; `chrome --disable-extensions`, `msedge --disable-extensions` | anciens scripts | faible / lecture | oui | anecdotique | `optimisation.godmode`, `navigateurs-sans-extensions` |

## 4. Réparations rapides

| Idée | Problème traité | Commande | Source | Risque | Réversible | Priorité | Dans Fixit |
|---|---|---|---|---|---|---|---|
| Pile réseau | « Pas d'Internet » après un changement de carte, un VPN ou une mise à jour | `netsh winsock reset`, `netsh int ip reset`, `ipconfig /flushdns` (redémarrage conseillé) | Microsoft Learn ; KB réseau | moyen (efface des réglages IP manuels) | non | indispensable | `rapide.reseau` |
| Microsoft Store | Store qui ne s'ouvre pas ou ne télécharge pas | `wsreset.exe` | Microsoft Learn | faible | oui | utile | `rapide.store` |
| Impression | File d'attente bloquée | arrêt du spouleur, vidage de `System32\spool\PRINTERS`, redémarrage | KB Microsoft | moyen (les travaux en attente sont perdus) | non | indispensable | `rapide.impression` |
| Cache des icônes | Icônes ou miniatures fausses | suppression de `IconCache.db`, `iconcache*`, `thumbcache*` ; l'explorateur est relancé | pratique courante | faible | oui | utile | `rapide.icones` |
| Heure | Dérive de l'heure, erreurs de certificat | `w32tm /resync /force` | Microsoft Learn | faible | oui | utile | `rapide.heure` |
| WMI | Outils de supervision muets, lenteurs | `winmgmt /verifyrepository` (la réparation `salvagerepository` reste manuelle) | Microsoft Learn | faible | lecture | utile | `rapide.wmi` |
| chkdsk en ligne | Soupçon d'erreurs disque sans redémarrer | `chkdsk C: /scan` | Microsoft Learn | faible | lecture | utile | `rapide.disque-scan` |
| Signatures Defender | Antivirus pas à jour | `Update-MpSignature` | Microsoft Learn | faible | oui | utile | `rapide.defender-signatures` |

## 5. Outils

| Idée | Problème traité | Commande | Source | Risque | Réversible | Priorité | Dans Fixit |
|---|---|---|---|---|---|---|---|
| Cartes réseau et IP | Diagnostic réseau | `Get-NetAdapter`, `ipconfig /all` | Microsoft Learn | lecture | — | indispensable | `outils.reseau-cartes` |
| DNS | Résolution lente ou filtrée | test de 8.8.8.8, 8.8.4.4, 1.1.1.1, 1.0.0.1, 208.67.222.222, 208.67.220.220 ; changement sur une interface ; retour en automatique | ancien script | lecture / moyen / faible | oui | utile | `outils.dns-*` |
| Wi-Fi | Retrouver un réseau enregistré | `netsh wlan show profiles` ; clé en clair **affichée mais jamais journalisée ni conservée dans l'historique** | ancien script | lecture / moyen | — | utile | `outils.wifi-lister`, `wifi-cle` |
| Conversion MBR vers GPT | Passer en UEFI (Windows 11) | `mbr2gpt /validate` puis `/convert`, **confirmation par texte recopié, pas de redémarrage automatique** | Microsoft Learn (MBR2GPT) ; corrections du CHANGELOG 1.0.0 | élevé | non | utile | `outils.gpt-*` |
| Récupérer des fichiers supprimés | Fichiers perdus | `winfr` (Windows File Recovery), source et destination contrôlées | Microsoft Learn | moyen | — | anecdotique | `outils.recuperer-fichiers` |
| Tâches planifiées | Réparation et nettoyage mensuels | `schtasks /create` sous SYSTEM ; **elles pointent vers `C:\ProgramData\Fixit\Fixit.exe`**, d'où la copie proposée par l'application | ancien script | moyen | oui (`taches-supprimer`) | utile | `outils.tache-*` |
| Redémarrage | Après une réparation | `shutdown /r /t 60`, annulable avec `shutdown /a` | Microsoft Learn | moyen / faible | oui | utile | `outils.redemarrer-*` |
| Suppression de logiciels malveillants | Poste suspect | ouvre `mrt.exe` | Microsoft Learn | lecture | — | anecdotique | `outils.malware` |
| Raccourcis | Gagner du temps | 21 outils Windows (Gestionnaire de périphériques, Services, Observateur d'événements, Restauration du système…) | ancien script | lecture | — | utile | `outils.ouvrir.*` |
| Changer un mot de passe | Compte local | **ouvre `lusrmgr.msc`** au lieu de saisir un mot de passe dans Fixit : aucun mot de passe ne transite par l'application | décision de conception | lecture | — | utile | `outils.ouvrir.utilisateurs-locaux` |

## 6. Diagnostic (lecture seule)

Écran d'accueil, bouton « Lancer le diagnostic ». Rien n'est modifié ; chaque rubrique est un `Get-*` PowerShell (un test vérifie qu'aucun verbe de modification n'y figure). Le résultat s'exporte en texte pour un ticket.

| Rubrique | Ce qu'elle montre |
|---|---|
| Windows | version, build et révision, édition, date d'installation |
| Poste | constructeur, modèle, mémoire, BIOS, appartenance à un domaine |
| Dernier démarrage | date et nombre de jours d'activité (utile : beaucoup de « pannes » disparaissent après un vrai redémarrage) |
| Espace disque | espace libre par volume |
| Santé des disques | état SMART (`Get-PhysicalDisk`) |
| Mises à jour | cinq dernières installées ; mises à jour en attente |
| Defender, pare-feu | état, signatures, profils |
| Chiffrement | BitLocker par volume |
| VBS | état de la sécurité basée sur la virtualisation et de l'intégrité de la mémoire |
| Plantages | derniers événements 41, 1001, 6008 |
| Réseau, batterie | adresses, passerelle, DNS ; charge |

## 7. Problèmes connus

Catalogue embarqué (aucun appel réseau), voir `crates/core/data/problemes-connus.json`. Chaque fiche porte : symptômes, cause, versions concernées, mise à jour déclencheuse, **détection en lecture seule**, corrections avec leur risque, retour arrière, **statut** (confirmé / non confirmé / résolu), sources avec date de consultation, date d'ajout et version de Fixit.

| Fiche | Statut | Détection | Correction |
|---|---|---|---|
| **PxHlpa64.sys et sécurité basée sur la virtualisation (VBS)** : après certaines mises à jour cumulatives (KB5127936, KB5132061, KB5127653), le poste reste bloqué sur le logo, redémarre en boucle ou affiche l'écran de récupération quand un ancien pilote Roxio/Sonic est présent | **Confirmé par Microsoft** (page Microsoft Learn consultée le 2026-12-04) | présence du pilote, version inférieure à 3.1.17, VBS activée | identifier le logiciel concerné, le mettre à jour ou le désinstaller ; en dernier recours renommer le pilote en `.old` (point de restauration, journalisé, réversible avec `pxhlpa64.annuler`) ; script autonome `.cmd` pour un poste qui ne démarre plus |
| **Écran « Réparation automatique » en échec, code 0xc0000001** | **Non confirmé** : procédure d'atelier assemblée à partir de la documentation Microsoft (dépannage du démarrage, `bcdboot`, réparation d'une image Windows), pas d'un bulletin Microsoft | `SrtTrail.txt` lisible | procédure guidée depuis une clé USB d'installation de la même version : `diskpart`, désinstallation des mises à jour récentes, `DISM /RevertPendingActions` avec `/ScratchDir` valide, `sfc` hors ligne, `bcdboot` |

**Pièges de la procédure 0xc0000001**, devenus contrôles dans le script de secours : barre oblique inverse oubliée (`C:` au lieu de `C:\`), `C:/` à la place de `C:\`, lettre de lecteur différente dans l'environnement de récupération (le script boucle sur les lettres, affiche le résultat et demande confirmation), `/ScratchDir` absent ou inexistant (le script le crée sur le lecteur choisi).

### Autres problèmes récents à instruire (non couverts par une fiche en 2.0.0)

Ce tableau est une **liste de travail**, pas un constat : chaque ligne doit être vérifiée dans *Windows release health* (24H2, 25H2, 26H1, 26H2) avant de devenir une fiche. La colonne « fréquence » est une estimation de l'atelier, **non mesurée**.

| Sujet | Fréquence estimée en atelier | Piste de détection | À faire avant d'ajouter la fiche |
|---|---|---|---|
| Échecs de Windows Update (codes 0x800f0922, 0x80073712, 0x8024…) | très élevée | journaux `WindowsUpdate.log`, état des services | `reparation.maj-reinitialiser` couvre déjà la réparation générique ; documenter les codes |
| Réseau ou Wi-Fi coupé après une mise à jour | élevée | cartes réseau, pilotes récents | lire Windows release health ; `rapide.reseau` en première intention |
| Impression cassée après une mise à jour | élevée | spouleur, événements PrintService | `rapide.impression` ; chercher le bulletin éventuel |
| Récupération BitLocker demandée après une mise à jour ou un changement de microprogramme | moyenne | état BitLocker, journaux TPM | rédiger la procédure **sans jamais afficher ni stocker la clé de récupération** |
| Menu Démarrer ou barre des tâches figés | moyenne | applications Appx, processus `explorer` | `optimisation.appx-reenregistrer` |

## 8. Non retenu en 2.0.0 (« à valider »)

Ces idées sont **volontairement absentes** : trop risquées, irréversibles ou douteuses. Elles ne seront ajoutées qu'après validation par vous.

| Idée | Pourquoi pas | Source de l'idée |
|---|---|---|
| Bloquer ou désactiver Windows Update | Contraire à la règle du projet ; le script précédent le faisait et c'est retiré | ancien fixit.bat |
| Désactiver Defender ou le pare-feu | Contournement d'une protection de Windows : interdit | outils de « durcissement » |
| Fichier `hosts` de télémétrie et règles de pare-feu par adresse IP | Peut casser des services Microsoft légitimes, sans retour arrière simple | ancien fixit.bat, O&O ShutUp10++ |
| Désactiver les tâches Application Experience | Peut bloquer l'évaluation de compatibilité des mises à jour de fonctionnalités | ancien fixit.bat |
| Nettoyeur de registre | Gain nul, risque réel de casser des logiciels | BleachBit, CCleaner |
| Nettoyage des caches de navigateurs et des mots de passe enregistrés | Touche aux données personnelles de l'utilisateur | BleachBit |
| `DISM /ResetBase` | Rend définitivement impossible la désinstallation des mises à jour déjà installées | Microsoft Learn |
| Réinitialiser tous les pilotes réseau (`netcfg -d`) | Supprime des cartes virtuelles (VPN, Hyper-V, WSL) et demande un redémarrage | forums |
| Nettoyage du magasin de pilotes | Peut supprimer un pilote encore nécessaire | WinUtil |
| Désactiver le démarrage rapide (`powercfg /h off`) | Utile en double amorçage ou pour certaines pannes, mais change le comportement d'arrêt : à décider poste par poste | Microsoft Learn |
| Diagnostic mémoire (`mdsched`) | Redémarre le poste ; à lancer à la main | Microsoft Learn |
| Réglages de confidentialité fins (liste complète d'O&O ShutUp10++) | Beaucoup de réglages à l'effet mal documenté ; la télémétrie est couverte | O&O ShutUp10++ |
| Activation de Windows | Hors périmètre, contournement interdit | — |

## 9. Regroupement par problème (pour l'écran « Problèmes connus » et l'aide)

| Problème vécu | Écrans et actions à essayer, dans l'ordre |
|---|---|
| Windows Update bloqué | Réparation → Réparer Windows Update → Forcer la recherche ; Nettoyage → cache de Windows Update |
| Pas d'Internet | Réparations rapides → pile réseau ; Outils → cartes réseau, DNS |
| Impression bloquée | Réparations rapides → impression |
| PC lent | Diagnostic (espace, SMART, dernier démarrage) ; Nettoyage basique ; Optimisation → services (liste courte) |
| Applications Windows cassées | Optimisation → réenregistrer les applications ; Réparations rapides → Microsoft Store |
| Poste qui ne démarre plus | Problèmes connus → script de secours (WinRE) |
| Fichiers système suspects | Réparation basique, puis complète |

## Références documentaires

- Microsoft Learn : System File Checker, DISM, chkdsk, defrag, MBR2GPT, wevtutil, netsh, w32tm, Windows File Recovery, Update-MpSignature, UsoClient, politique d'exécution PowerShell, SrtTrail et dépannage du démarrage, `bcdboot`, réparation d'une image Windows.
- Microsoft Learn, page sur PxHlpa64.sys et la VBS (version 25H2, consultée le 2026-12-04).
- Windows release health (état des problèmes connus par version) : à relire à chaque nouvelle fiche.
