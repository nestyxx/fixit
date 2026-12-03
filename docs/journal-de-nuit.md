# Journal de nuit - Fixit 2.0.0

> Rapport final : à écrire en tête de ce fichier à la fin du travail.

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

- Cœur Rust : 101 tests verts (2026-12-04).
