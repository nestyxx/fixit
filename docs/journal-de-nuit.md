# Journal de nuit - Fixit 2.0.0 puis 2.1.0

## Campagne de test sur poste réel (2026-12-05, version 2.1.0)

Poste d'atelier DEV8 (Windows 11 Pro 24H2, build 26100.9711, machine physique), piloté en SSH ; l'interface graphique a été vérifiée par capture d'écran, sans clic.

- **Exécuté en réel, code 0** : réparation (sfc, DISM analyse et restauration en 54 minutes, `chkdsk /scan`, optimisation du disque, réinitialisation de Windows Update), nettoyages (temporaires, corbeille, récents, Defender, cache de mises à jour, Delivery Optimization, composants, rapports d'erreurs, journaux d'événements avec sauvegarde `.evtx`), optimisation (services, télémétrie, débloat, OneDrive, UAC, menu contextuel, politique d'exécution, SmartScreen, visionneuse, GodMode), outils (DNS changé puis remis, cartes réseau, disques, redémarrage 60 s puis annulation, planification de chkdsk puis annulation).
- **Non exécuté volontairement** : installation de PowerToys et de Microsoft 365, désinstallation d'Office, conversion MBR vers GPT, mise à jour winget de toutes les applications, outils Wi-Fi (poste sans carte Wi-Fi), ouverture de Chrome (absent), scripts de secours WinRE en réel (testés en simulation uniquement).
- **Défauts trouvés et corrigés dans la 2.1.0** : voir le CHANGELOG (paramètres en ligne de commande, accents de `chkdsk`, `catroot2`, heure, dates, planification de chkdsk, `UsoClient`, programmes introuvables).
- **Réenregistrement d'une application Windows** : refusé par Windows (0x80070005) dans une session SSH, y compris avec la commande PowerShell brute ; à vérifier depuis une session ouverte sur le bureau.
- **Restes connus** : `chkdsk /scan` écrit beaucoup de lignes de progression ; l'outil de suppression de logiciels malveillants ne s'ouvre pas dans une session SSH (pas de bureau), à vérifier à la main.
- **Retours à l'état initial sur DEV8** : DNS statiques d'origine (1.1.1.1 et 9.9.9.9) remis ; vérification de disque planifiée annulée ; services restaurés par l'action prévue ; l'état du débloat, de OneDrive et des journaux d'événements n'est pas annulable (journaux sauvegardés dans `C:\ProgramData\Fixit\sauvegardes`).


## Rapport final (2026-12-04)

- **Version visée : 2.0.0** (publication normale, pas une préversion : les cinq critères vérifiables ici sont remplis).
- **Vérifié** : `npx tsc`, `npm test` (13 tests), `cargo test -p fixit-core` (101 tests) verts ; clippy sans avertissement ; `npx tauri build --no-bundle` produit un `fixit.exe` d'environ 5,9 Mo : un seul fichier, uniquement des DLL système importées, manifeste `requireAdministrator` présent, chemin `C:ixit-log.txt` présent. Rendu de l'interface contrôlé dans un navigateur (mode démonstration).
- **Non vérifié, à faire par vous sur une VM Windows 11** (`docs/wiki/Checklist-de-test.md`) : lancement réel de l'exe (invite UAC), écriture réelle du journal, **toutes** les commandes système (SFC, DISM, chkdsk, netsh, Appx, winget, schtasks, wevtutil, mbr2gpt, diskpart…), point de restauration, détection domaine/Entra, les deux scripts de secours dans un vrai WinRE, mode console depuis une invite (AttachConsole), rendu dans WebView2 (la fenêtre sans cadre, le glisser-déposer de la barre de titre).
- **Signature** : aucune configuration Azure trouvée sur cette machine : `Fixit.exe` est publié **non signé**, SmartScreen peut avertir (écrit en gras dans la release).
- **Publication** : release **v2.0.0** publiée (non signée, asset `Fixit.exe`, lien direct vérifié) : https://github.com/nestyxx/fixit/releases/tag/v2.0.0. Description et topics du dépôt mis à jour.

## Décisions que vous pouvez avoir à corriger

1. **Changement de mot de passe local** : remplacé par l'ouverture de `lusrmgr.msc` (aucun mot de passe ne passe par Fixit).
2. **Fiche 0xc0000001** : marquée « non confirmé ». La commande `DISM /RevertPendingActions` dans le script de secours vient de la documentation générale de DISM et de procédures d'atelier ; elle n'a pas été confirmée par un bulletin Microsoft. À valider avant de s'y fier.
3. **Fiche PxHlpa64** : statut « confirmé » pour la cause et la VBS (page Microsoft consultée le 2026-12-04) ; KB5132061 et KB5127653 viennent de la presse et du terrain, pas de Microsoft (c'est écrit dans la fiche).
4. **Pas d'exécutable de test pour la coque Tauri** : le manifeste administrateur empêche de lancer un binaire de test sans élévation ; toute la logique testable est dans `fixit-core`.
5. **Dépendances Tauri npm alignées sur 2.13** (le crate résolu était plus récent que les paquets de MailBridge).
6. **Analyse des fonctionnalités** : les sources d'idées (WinUtil, Sophia Script, O&O ShutUp10++, BleachBit, Windows Repair Toolbox) sont citées comme inspiration ; je n'ai copié aucun code. Le tableau « autres problèmes récents » est une **liste de travail non vérifiée** dans Windows release health.
7. **Mode démonstration** retiré de la version finale (`import.meta.env.DEV`).
8. **Anciens fichiers** : `fixit.ico` et le dossier `data/` vide à la racine n'ont pas été touchés.
9. **Scripts `legacy/`** conservés ; aucune parité vérifiée sur Windows.
10. Pas de connecteur Outline utilisé : le document Outline reste à mettre à jour par vous (voir plus bas).

## À mettre à jour par vous

- Document Outline `22e100fe-8fba-46ca-a39f-d84d2a6ac1ac` : non modifié (hors du périmètre de ce que j'ai fait cette nuit).

## Plan

1. Squelette : workspace Rust (`crates/core` logique pure, `src-tauri` coque), exe autonome en administrateur.
2. Journal `C:\fixit-log.txt`, historique JSONL.
3. Moteur d'actions (données + garde-fous + simulation).
4. Analyse des fonctionnalités (`docs/wiki/Analyse-fonctionnalites.md`).
5. Actions par famille, problèmes connus, scripts de secours WinRE.
6. Interface (React, identité MailBridge).
7. Signature, compilation, publication.

## Décisions (là où le cahier des charges disait « demande-moi »)

- Conversion du mot de passe local : remplacée par l'ouverture de `lusrmgr.msc` (aucun mot de passe ne transite par Fixit).
- Journaux d'événements : jamais effacés par défaut ; sauvegarde `.evtx` avant toute purge demandée (`-L`).
- Actions à risque élevé : confirmation explicite, point de restauration, refus sur poste géré sauf `--forcer`.
- Variables de test conservées des anciens scripts : `FIXIT_ALLOW_UNSUPPORTED_OS=1`, `FIXIT_SKIP_RESTORE_POINT=1`.

## À valider à la main sur une VM Windows 11

- Rendu réel de l'interface, élévation UAC, comportement des commandes système (aucune n'a été lancée pour de vrai ici).
- Source de `DISM /RevertPendingActions` dans la fiche 0xc0000001 (fiche marquée « non confirmé »).
- Signature et SmartScreen.

## Avancement

- Cœur Rust : 101 tests verts. Coque Tauri, interface, documentation, CI : faits. Exe compilé.
