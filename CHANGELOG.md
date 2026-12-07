# Changelog

Fork de [Ec-25/FixIt](https://github.com/Ec-25/FixIt). Base : commit `626ee42` du 11/10/2024 (`fixit.bat` 2.2.1, `packet_handler.bat` 1.1.4).

## [Non publié]

### Modifié
- `CLAUDE.md` : au début de chaque reprise, récupérer et lire ce que les autres ont poussé, et signaler si la version du code est plus récente que la dernière release.

## [2.3.2] - 2026-12-07

Correction de l'ouverture des programmes.

### Corrigé
- **Ouverture des programmes** : toutes les actions qui ouvrent un programme (navigateurs sans extensions, outils Windows, Nettoyage de disque, page du Microsoft Store…) affichaient « Impossible de trouver '\\' ». Le titre vide de `start` était mal transmis à `cmd` ; la ligne de commande est maintenant écrite telle quelle, avec un test.

### Modifié
- Captures d'écran du README refaites en mode démonstration, avec la nouvelle icône et la version 2.3.1.

## [2.3.1] - 2026-12-05

Nouvelle icône, rangement du dépôt ; aucun changement de comportement.

### Modifié
- **Nouvelle icône** : carré arrondi turquoise, clé à molette blanche pleine et étincelle, dans le même style que les icônes d'Escale et de MailBridge. Elle remplace l'ancienne clé en contour : exécutable, favicon, logo de l'interface, `branding/icone.svg`.
- README refondu sur le modèle de MailBridge (icône, badges, « Pourquoi », « Sécurité », « Dépannage », « Limites connues », organisation du dépôt) ; l'encadré « non signé » périmé est retiré.
- Rangement du dépôt : le dossier vide `data/` est archivé hors suivi dans `_archives/`, qui est ignoré par git.

## [2.3.0] - 2026-12-05

Fixit devient pilotable par une machine (skill de support à distance), sans changer l'usage en fenêtre.

### Ajouté
- **`--json`** : sortie JSON pour `--lister` (catalogue complet), `--diagnostic`, `--problemes`, `--version`, et pour le résultat d'une action lancée avec `--silencieux` (statut, code, message, durée, lignes de sortie). Aucune question n'est posée en sortie JSON ; une option invalide renvoie `{ "erreur", "code": 2 }`.
- **`catalogue.json`** (`docs/catalogue.json`, joint à chaque version) : registre généré des actions (risque, paramètres, prérequis, étapes ; commandes exactes pour les lectures seules), des fiches, des options et des codes de retour. Un test échoue s'il n'est pas à jour ; à régénérer à chaque changement du catalogue (voir `docs/telecommande.md`).
- **`--origine=<texte>`** : inscrit au journal et au JSON qui a demandé l'opération (par exemple `support`).
- `docs/telecommande.md` : le contrat et les règles d'usage pour un skill.

### Corrigé
- Fiche Secure Boot : un poste dont Secure Boot est désactivé est « non concerné » (il était « non vérifiable » à cause des certificats illisibles). Constaté sur un poste réel (DEV8).

## [2.2.0] - 2026-12-05

Fonctions d'atelier issues de la rétrospective (`docs/retrospective-et-pistes.md`).

### Ajouté
- **Mode atelier** (case à cocher dans la confirmation, option `--atelier`) : lève le refus de version de Windows pour un Windows 11 poste de travail non maintenu. Jamais pour Windows 10 ni pour un serveur ; consigné au journal.
- **Préréglages d'atelier** : cinq enchaînements prêts à lancer (poste lent, après un virus, avant restitution, réseau en panne, bilan de santé en lecture seule), définis dans `preregalages.json`. Un atelier peut poser son propre fichier à côté de `Fixit.exe` ou dans `C:\ProgramData\Fixit` ; un fichier invalide est ignoré.
- **Bilan d'intervention** (Accueil) : état du poste au début et à la fin, actions réalisées, espace récupéré, mises à jour restantes, en texte à coller dans le ticket. Rien n'est envoyé ni stocké hors du poste.
- **Outils en lecture seule** : plus gros dossiers et fichiers, santé détaillée des disques (usure, température, SMART), batterie, programmes au démarrage avec durée de démarrage.
- **Programmes au démarrage** : désactivation et réactivation réversibles d'une entrée (sans la supprimer).
- **Pack de fiches externe** facultatif (`problemes-connus.json` à côté de l'exe ou dans `C:\ProgramData\Fixit`) : validé strictement (sources https datées, détecteurs et corrections connus) ; refusé en entier s'il est invalide, avec la raison affichée dans « Problèmes connus ».

### Problèmes connus ajoutés
- **Secure Boot : certificats de 2011 qui expirent** : détecteur dédié (état de Secure Boot, certificats 2023 dans db et KEK) ; fiche à recouper avec Microsoft avant de la tenir pour confirmée sur les parties registre.

## [2.1.2] - 2026-12-05

Corrections issues des premiers tests visuels sur un poste Windows 11 24H2.

### Corrigé
- Les champs de recherche et de filtre ne sont plus collés au filet sous le titre de chaque écran.
- Diagnostic : la rubrique Windows Defender n'affiche plus d'erreur PowerShell quand Defender est inactif ou remplacé par un autre antivirus ; elle indique l'antivirus déclaré à Windows.
- Diagnostic : les tailles (disques, mémoire) utilisent la virgule décimale française.
- Problèmes connus : un journal Windows Update vide (effacé, poste neuf) n'est plus signalé « illisible » pour la fiche 0x800f0922.

## [2.1.1] - 2026-12-05

### Ajouté
- **`Fixit.exe` est signé** (Azure Artifact Signing) : SmartScreen n'avertit plus d'un éditeur inconnu une fois la réputation du certificat établie.
- Captures du README refaites (écran « Problèmes connus » avec les 9 fiches), README à jour, `CLAUDE.md` décrivant le mode de travail à trois.

Aucun changement de comportement par rapport à la 2.1.0.

## [2.1.0] - 2026-12-05

Première version testée sur un vrai poste Windows 11 (atelier, 24H2 build 26100.9711, en SSH) : plus de 60 actions exécutées en réel, sans la restauration complète ni les actions irréversibles.

### Problèmes connus ajoutés
- **Fiche unique « Windows 11 ne démarre plus »** : les anciennes fiches PxHlpa64.sys et 0xc0000001 sont réunies. Le détecteur regarde d'abord le pilote (cause confirmée par Microsoft), puis `SrtTrail.txt`. Deux scripts de secours WinRE restent proposés.
- **Huit fiches issues des pages Microsoft « release health »** (consultées le 5 décembre 2026) : erreur 0x800f0922 de mai 2026 (partition EFI), écran noir après connexion, fond d'écran et souris réinitialisés, audio USB en Code 10, Bureau à distance 0xC000000D, connexion au compte Microsoft sans Internet, applications bloquées sur stockage cloud (.pst dans OneDrive), relation d'approbation de domaine rompue. Chaque fiche porte son statut, la KB d'origine, la KB de correction et ses sources.
- **Détecteur par KB** : compare les mises à jour installées à la KB d'origine et à la KB de correction de la fiche (à risque, corrigé, non concerné). Détecteurs dédiés : périphériques en Code 10, canal sécurisé du domaine, échecs 0x800f0922 dans le journal Windows Update.
- Nouvelles actions de correction : relancer l'explorateur, lister les périphériques en erreur, contournement EFI (`EspPaddingPercent`) et son retour arrière, tester le canal sécurisé, lire la stratégie de protection de l'administrateur, chercher les .pst dans OneDrive.

### Ligne de commande
- `--param=nom=valeur` : paramètres des actions (DNS, carte réseau, applications...). Jusque-là, les actions à paramètres étaient inutilisables en ligne de commande.
- `--lister` (catalogue des actions) et `--problemes` (analyse des problèmes connus, lecture seule).
- Le message de refus n'est plus affiché deux fois.

### Corrigé
- Sortie de `chkdsk` illisible (accents) : détection de la page ANSI cp1252 en plus d'UTF-8 et cp850.
- « Réparer Windows Update » ne renommait pas `catroot2` (le service de chiffrement redémarrait aussitôt) : arrêt des services, nouvelles tentatives, et message d'avertissement si le dossier reste verrouillé.
- « Resynchroniser l'heure » annonçait « Terminé » malgré un échec de `w32tm`.
- Dates du diagnostic au format américain : format français.
- « Lister les réseaux Wi-Fi » ne remonte plus d'échec sur un poste sans carte Wi-Fi.
- « Planifier une vérification complète du disque » échouait (code 3) : la réponse à la question de `chkdsk` dépend maintenant de la langue de Windows, et le retour arrière « Annuler la vérification du disque planifiée » (`chkntfs /d`) est ajouté.
- « Forcer la recherche de mises à jour » : le code d'erreur de `UsoClient` quand il n'y a rien à télécharger n'est plus compté comme un échec.
- Les actions qui ouvrent un programme (Chrome, Edge, outil de suppression de logiciels malveillants) ne restent plus bloquées si le programme est introuvable : 15 secondes au plus, puis un message clair.

## [2.0.0] - 2026-12-04

Fixit devient une **application Windows en français** (Rust, Tauri 2, React), livrée en un seul fichier `Fixit.exe`. Elle remplace les scripts Batch, conservés dans `legacy/` jusqu'à validation de la parité.

**Ces changements n'ont pas encore été exécutés sur un vrai Windows 11** : voir `docs/wiki/Checklist-de-test.md`.

### Ajouts
- **Application graphique** : écrans Accueil (diagnostic), Réparation, Nettoyage, Optimisation, Réparations rapides, Outils, Problèmes connus, Historique, À propos ; thème clair ou sombre ; identité visuelle de MailBridge.
- **`Fixit.exe` autonome** : aucun installateur, interface embarquée, demande les droits administrateur au lancement (manifeste `requireAdministrator`).
- **Actions décrites comme des données** (identifiant, libellé français, risque, commandes, prérequis) : affichées, journalisées et testées sans être exécutées. Sortie en direct, progression, bouton Annuler.
- **Mode simulation** : chaque commande est décrite et journalisée, rien n'est exécuté (interface : case « Simulation » ; ligne de commande : `--simulation`).
- **Niveaux de risque** avec confirmation explicite ; texte à recopier pour la conversion MBR vers GPT ; point de restauration automatique avant les actions qui changent le système (refus si impossible, sauf option explicite).
- **Diagnostic en lecture seule**, exportable en texte pour un ticket.
- **Problèmes connus** : catalogue embarqué (aucun appel réseau), filtre par symptôme, badges « à risque / non concerné / corrigé / non vérifiable », bouton « Analyser tout », fiches avec statut (confirmé, non confirmé, résolu) et sources.
- **Fiche PxHlpa64.sys et VBS** : détection, identification du logiciel, renommage réversible du pilote, script de secours autonome `.cmd` pour l'environnement de récupération.
- **Fiche 0xc0000001 (Réparation automatique en échec)** : procédure guidée depuis une clé USB, avec contrôle des pièges courants (barre oblique, lettre de lecteur, `/ScratchDir`). Fiche marquée **non confirmée**.
- **Journal unique `C:\fixit-log.txt`** (date, utilisateur@poste, composant, message), rotation à 10 Mo vers `fixit-log.old.txt`, écrit avant chaque action ; si l'écriture échoue, les actions à risque sont bloquées. L'ancien `C:\@Arobase-Fixit.log` est signalé dans l'historique, jamais supprimé.
- **Historique structuré** : liste, détail avec la sortie complète, filtre, export, bouton « Ouvrir le fichier journal ».
- **Ligne de commande conservée** : `--reparer`, `--nettoyer`, `--complet`, `--basique`, `--journaux`, `--action=<id>`, `--diagnostic`, `--silencieux`, `--simulation`, `--forcer`, `--sans-point-restauration` ; anciennes options `-R -C -B -F -Y -L -H` conservées. Codes de retour 0, 1, 2, 3, 4, 5, 6.
- **Règles de versions de Windows dans un fichier de données** (`crates/core/data/versions-windows.json`).
- **Copie dans `C:\ProgramData\Fixit`** proposée avant la création d'une tâche planifiée.
- **Tests** : 101 tests Rust (`cargo test`), tests vitest de la logique d'affichage, intégration continue (typecheck, `npm test`, `cargo test`, clippy). Aucune action destructive dans les tests automatiques.

### Changé
- Les fonctions des scripts deviennent des écrans. Dates de maintenance mises à jour : 24H2 Home et Pro terminée le 14 octobre 2026, 25H2 Entreprise et Éducation jusqu'au 10 octobre 2028.
- Le changement de mot de passe ne se fait plus dans Fixit : l'outil ouvre `lusrmgr.msc`.

### Supprimé
- Le workflow GitHub sur Windows Server et `tests/Test-Fixit.ps1` (remplacés par les tests Rust et vitest).
- Aucune des corrections de sécurité de la 1.0.0 n'est perdue : journaux d'événements conservés, Windows Update jamais bloqué, services critiques jamais désactivés, OneDrive facultatif et dossier supprimé seulement s'il est vide, `UsoClient` à la place de `wuauclt`, etc. Chacune est vérifiée par un test du catalogue.

### Problèmes connus ajoutés
- PxHlpa64.sys et sécurité basée sur la virtualisation (statut : confirmé par Microsoft).
- Écran « Réparation automatique » en échec, code 0xc0000001 (statut : non confirmé).

### Non signé
Si la release l'indique, `Fixit.exe` n'est **pas signé** : SmartScreen peut avertir au premier lancement.

## 1.0.0 - 2026-12-03

Première version du fork, numérotée 1.0.0 pour les deux scripts (les numéros 2.3.0 et 1.2.0 de la phase de développement disparaissent).

### Ajouts de la 1.0.0
- **Journal unique `C:\@Arobase-Fixit.log`** à la racine du lecteur système : une ligne par événement (date, utilisateur, poste, script), menus et réponses, fonctions exécutées, messages affichés et sortie complète des commandes. Rotation à 10 Mo. Les mots de passe et clés Wi-Fi n'y sont jamais écrits.
- **Windows 11 uniquement** : contrôle de version au démarrage (25H2, 26H1, 26H2 et suivantes ; 24H2 seulement en Enterprise et Education). Sinon refus, code de retour 6. `FIXIT_ALLOW_UNSUPPORTED_OS=1` ignore le contrôle (machines de test).
- **`Installer-Fixit.bat`** : installe dans `C:\ProgramData\Fixit` et crée deux raccourcis administrateur sur le Bureau (`-U` pour désinstaller).
- **Menu Réparations rapides** : pile réseau, Microsoft Store, impression, cache des icônes, heure, WMI, chkdsk `/scan`, signatures Defender.
- **Tests automatiques** `tests/Test-Fixit.ps1`, exécutés à chaque modification sur Windows Server 2022 et 2025 (GitHub Actions). `FIXIT_SKIP_RESTORE_POINT=1` permet de tester `packet_handler.bat` sans point de restauration.
- Les menus ne tournent plus indéfiniment si l'entrée standard est vide (sortie avec le code 1).

### Détail des corrections (ancienne numérotation fixit.bat 2.3.0 / packet_handler.bat 1.2.0)

### Corrections de bugs graves

1. **Conversion MBR vers GPT lancée en tapant « 0 »** (`fixit.bat`) : la condition était inversée (`neq "0"`). Désormais seule la confirmation explicite lance `mbr2gpt /convert`.
2. **Test UEFI faux dans la conversion MBR vers GPT** : la propriété `BootMode` n'existe pas, le test échouait toujours. Il refusait aussi un poste démarré en BIOS, qui est pourtant le cas à convertir. Le test est supprimé, `mbr2gpt /validate` fait foi.
3. **Redémarrage automatique après conversion** supprimé : le poste doit passer en UEFI dans le firmware avant de redémarrer.
4. **Suppression du dossier OneDrive de l'utilisateur quand il n'était pas vide** (`packet_handler.bat`) : la logique du test (`count`) était inversée. Le dossier n'est plus supprimé que s'il est vide, sans option récursive.
5. **Mot de passe affiché en clair** (`packet_handler.bat`, changement de mot de passe) : remplacé par `net user <nom> *`, saisie masquée par Windows.
6. **Tâches planifiées inutilisables** (`fixit.bat`) : le script attendait une saisie au clavier et bouclait indéfiniment sans console. Ajout du mode silencieux `-Y`, tâches créées sous `SYSTEM` avec `/rl HIGHEST` au lieu d'une tâche liée à une session ouverte.
7. **Point de restauration jamais créé en ligne de commande** (`-S`, `-T`) : la variable n'était pas initialisée. La commande `Checkpoint-Computer` utilisait en plus des guillemets imbriqués invalides. Remplacée par une fonction unique : active la protection système, contourne la limite de 24 h, signale l'échec.
8. **Libellé `:DISM_Restore` défini deux fois** : doublon supprimé.
9. **Dates des journaux fausses en locale française** (`%date:~4%`) : horodatage obtenu via PowerShell, indépendant de la langue.
10. **`-D` (debloat) exécuté sans aucune confirmation** : confirmation ajoutée, sauf avec `-Y`.
11. **Clé de stratégie OneDrive écrite au mauvais endroit** (`Wow6432Node`) : écrite dans la clé native.
12. **Tâches OneDrive jamais supprimées** (`schtasks /tn "OneDrive*"` n'accepte pas de joker) : remplacé par `Get-ScheduledTask | Unregister-ScheduledTask`.
13. **Option 6 « sans extensions »** : chemins de Chrome et d'Edge en `Program Files (x86)` incorrects pour les versions 64 bits. Remplacés par `start chrome` et `start msedge`.
14. **`RemoteRegistry start= disable`** : valeur invalide, corrigée.
15. **`wuauclt /detectnow /updatenow`** (obsolète) remplacé par `UsoClient`.
16. **`cleanmgr /sagerun:65535`** sans `/sageset` préalable ne faisait rien d'utile : remplacé par un nettoyage explicite (voir « Changé »).
17. **`chkdsk /F /R` suivi d'un `shutdown /r` immédiat** : chkdsk attendait une réponse manuelle au milieu du script, puis le poste redémarrait aussitôt. Réponse automatique après confirmation (Y pour Windows en anglais, O pour Windows en français), redémarrage en 60 s annulable (`shutdown /a`).
18. **`Set-ExecutionPolicy Unrestricted` puis `Restricted`** autour de commandes qui n'en dépendent pas : supprimé (écrasait la politique existante).
19. **Visionneuse de photos classique** : la commande ouverte pour les images lançait `cmd /c` sur une DLL. Remplacée par la commande `rundll32` standard.
20. **Ligne de commande `WMIC product`** (désinstallation d'applications) : lente, déclenche la reconfiguration des paquets MSI, supprimée de Windows 11 24H2. Remplacée par `winget`.
21. **Récupération de fichiers (`winfr`)** : la logique O/N mélangeait les langues et ne détectait pas l'outil. Détection par `where winfr`.
22. **Défragmentation systématique** (`defrag C: /U /V`) : remplacée par `defrag /O` (TRIM sur SSD, défragmentation sur HDD).

### Supprimé (risque pour un poste de production)

- **Effacement automatique des journaux d'événements** Application, Security et System dans Quick Clean et dans le nettoyage complet. Reste disponible avec `-L` ou dans le menu, après export de chaque journal dans `%ProgramData%\Fixit\logs`.
- **Désactivation de services critiques** : `Netlogon` (authentification de domaine), `BITS` (Windows Update, Intune, Defender), `defragsvc` (nécessaire à `defrag`), `TapiSrv` (téléphonie), `RmSvc` (radio Wi-Fi et Bluetooth), `SysMain`, `PcaSvc`, `BDESVC` (BitLocker), `CertPropSvc`, `SharedAccess` (partage de connexion, hotspot, NAT Hyper-V et WSL), `WbioSrvc` (Windows Hello), `TrkWks`, `RemoteAccess`, `ndu`.
- **Option « Désactiver Windows Update »** (`NoAutoUpdate`, arrêt de `wuauserv`, `icacls /deny` sur `MusNotification.exe`) : remplacée par une option de **réparation** de Windows Update.
- **Fichier `hosts` (≈ 250 entrées) et règles de pare-feu par adresse IP** « télémétrie » : pouvaient casser des services Microsoft légitimes et n'avaient aucune option d'annulation.
- **Désactivation des tâches planifiées Application Experience** (Compatibility Appraiser, etc.) : peut bloquer les évaluations de compatibilité des mises à jour de fonctionnalités et la migration vers Windows 11.
- **`AutoDownload=2` du Microsoft Store** : empêchait la mise à jour automatique des applications du Store.
- **Téléchargement du codec HEVC depuis `free-codecs.com`** : source tierce non vérifiable. Remplacé par l'ouverture de la page Microsoft Store.
- **Installation d'Office 2021 « sans licence »** : remplacée par l'installation de Microsoft 365 Apps via `winget`, qui nécessite une licence.
- **Suppression d'OneDrive dans le debloat** : désormais séparée, uniquement par l'option 4 du menu Packages, avec avertissement et confirmation.
- **Applications Appx conservées** (retirées de la liste de suppression) : Capture d'écran (`Microsoft.ScreenSketch`), Appareil photo, Enregistreur vocal, Alarmes, OneNote, Contacts, Courrier et Calendrier, Lien avec le téléphone, Dolby Access, gestionnaire de mots de passe Keeper.
- **Arrêt systématique de `explorer.exe`** : plus de relance de l'explorateur sauf pour les options qui en ont besoin (OneDrive, menu contextuel Windows 11).

### Changé

- **Nettoyage basique** (`-C`) : temp de tous les profils utilisateurs (avant : seulement celui de l'administrateur), `C:\Windows\Temp`, corbeille de tous les lecteurs (via `Clear-RecycleBin`, avant : `rd C:\$Recycle.Bin`), cache DNS (`ipconfig /flushdns`).
- **Nettoyage complet** (`-C -F` et Quick Clean) : basique + fichiers récents, rapports WER, cache de téléchargement Windows Update (service arrêté puis relancé seulement s'il tournait), cache Delivery Optimization, `DISM /StartComponentCleanup`.
- **Journaux** : `%ProgramData%\Fixit\logs`, un fichier par exécution (avant : dossier du script).
- **Analyse des options** : les options peuvent être combinées dans n'importe quel ordre (`-C -F -Y`, `-Y -R`).
- **Services** : liste « courte et sûre » (`Fax`, `MapsBroker`, `SNMPTRAP`, `RemoteRegistry`, `DiagTrack`, `dmwappushservice`).
- **Politique d'exécution PowerShell** : trois choix (`RemoteSigned` recommandé, `AllSigned`, retour au défaut). `AllSigned` casse les scripts non signés.
- **SmartScreen** : l'option désactiver demande un choix explicite et une option réactiver existe.
- **Désinstallation d'Office** : l'outil de scrub Microsoft est téléchargé dans `%TEMP%`, sa signature Authenticode est vérifiée avant exécution, puis il est supprimé.
- **GodMode** : dossier créé sur le Bureau de l'utilisateur (avant : dossier courant).
- **Debloat** : liste de services réduite à `diagnosticshub.standardcollector.service`, `DiagTrack`, `dmwappushservice`, `lfsvc`, `MapsBroker`, `NetTcpPortSharing`, `RemoteRegistry`, `WMPNetworkSvc`, `XblAuthManager`, `XblGameSave`, `XboxNetApiSvc`. Une seule invocation PowerShell pour les applications Appx (avant : 2 par application).
- **Paquets `winget`** : options `--accept-package-agreements --accept-source-agreements`, source explicite.
- **Interface en français**, sans accents (ASCII) pour éviter les problèmes d'encodage de `cmd`. Les questions oui/non attendent `O` ou `N` (`choice /c ON`). Les options de ligne de commande restent inchangées.
- **Fichiers** : ASCII uniquement, fins de ligne CRLF forcées par `.gitattributes`.

### Ajouté

- Mode silencieux `-Y` (aucune confirmation, aucune pause) et codes de retour documentés (`0`, `1`, `2`, `3`, `4`, `5`).
- Option `-L` dans `fixit.bat` : efface les journaux d'événements après export.
- Options `-U` (réparation de Windows Update), `-X` (restauration des services désactivés par les anciennes versions) et `-FORCE` dans `packet_handler.bat`.
- **Garde-fou poste géré** : `-D` refuse de s'exécuter sur un poste joint à un domaine ou à Entra ID sans `-FORCE`.
- Création et suppression des tâches planifiées depuis le menu de `fixit.bat`.
- Documentation : `README.md`, `CHANGELOG.md`, pages wiki dans `docs/wiki/`.

### Points à vérifier lors des tests

- Identifiant Microsoft Store de l'extension HEVC (`9N4WGH0Z6VHQ`) et identifiant `winget` `Microsoft.Office` (Microsoft 365 Apps).
- Valeurs par défaut des services restaurés par `-X` sur Windows 11.
- Comportement de `UsoClient` sur la version de Windows des postes cibles.
