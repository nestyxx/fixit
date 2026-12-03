# Guide d'utilisation

## Avant de commencer

- Windows 11 25H2 ou plus récent (24H2 seulement en Enterprise ou Education), session **administrateur**. Sinon les scripts refusent de s'exécuter (code 6).
- Copier le dossier `cli` dans un emplacement permanent, par exemple `C:\ProgramData\FixIt`.
- Les journaux sont écrits dans `%ProgramData%\FixIt\logs`, un fichier par exécution.
- Un code de retour est renvoyé : `0` succès, `1` une étape a échoué, `2` option inconnue, `3` point de restauration impossible, `4` refusé sur poste géré, `5` pas administrateur.

## Cas d'usage courants

| Besoin | Commande |
|---|---|
| Nettoyage rapide (celui utilisé au quotidien) | menu de `fixit.bat`, touche `c` ; ou `fixit.bat -C -F` |
| Nettoyage minimal sans confirmation (RMM) | `fixit.bat -C -B -Y` |
| Réparation complète | `fixit.bat -R -F` (long : `sfc` et `DISM`) |
| Réparation légère | `fixit.bat -R -B` |
| Nettoyage + effacement des journaux (rare) | `fixit.bat -C -F -L` : chaque journal est exporté avant d'être effacé |
| Réparer Windows Update | `packet_handler.bat -U` |
| Poste touché par une ancienne version de FixIt | `packet_handler.bat -U` puis `packet_handler.bat -X`, puis redémarrer |
| Debloat d'un poste isolé (hors domaine) | `packet_handler.bat -D` |
| Debloat d'un poste géré | `packet_handler.bat -D -FORCE` (à éviter, voir ci-dessous) |

## Ce que fait chaque niveau de nettoyage

**Basique** : fichiers temporaires de tous les profils, `C:\Windows\Temp`, corbeille de tous les lecteurs, cache DNS.

**Complet** : basique + fichiers récents de l'utilisateur courant, rapports d'erreurs Windows, cache de téléchargement Windows Update, cache Delivery Optimization, nettoyage du magasin de composants (`DISM /StartComponentCleanup`).

Les journaux d'événements ne sont **jamais** effacés sans l'option `-L` (ou le choix explicite du menu).

## Tâches planifiées

Menu de `fixit.bat` puis touche `t`. Les tâches `Fixit.AutoRepair` et `Fixit.AutoClean` tournent le 1er de chaque mois à 12:00, sous le compte SYSTEM, en mode silencieux (`-B -Y`). Si le poste est éteint à ce moment, l'exécution est perdue. `fixit.bat` doit rester à son emplacement : déplacer le dossier casse les tâches (les supprimer et les recréer).

## Debloat et postes gérés

Le debloat (`-D`) supprime des applications préinstallées pour tous les utilisateurs. Sur un poste **joint à un domaine ou à Entra ID**, il est refusé (code `4`), car les stratégies de l'organisation prennent le dessus. `-FORCE` lève ce garde-fou : à n'utiliser que sur un poste précis, en connaissance de cause.

Le debloat ne désactive pas Windows Update, ne modifie pas le fichier `hosts`, n'ajoute pas de règle de pare-feu et ne supprime pas OneDrive. La suppression d'OneDrive est une option distincte (menu Packages, option 4), à ne **jamais** utiliser sur un poste qui synchronise SharePoint ou OneDrive Entreprise.

Applications volontairement conservées : Capture d'écran, Appareil photo, Enregistreur vocal, Alarmes, OneNote, Contacts, Courrier et Calendrier, Lien avec le téléphone, Dolby Access, Keeper.

## Annuler

- **Point de restauration** : créé avant toute modification de `packet_handler.bat` (Windows : Restauration du système).
- **Applications supprimées** : menu Packages, option 5 (ré-enregistrer toutes les applications) ou Microsoft Store.
- **Services** : `packet_handler.bat -X`.
- **OneDrive** : `winget install Microsoft.OneDrive`, puis supprimer la valeur `DisableFileSyncNGSC` de `HKLM\SOFTWARE\Policies\Microsoft\Windows\OneDrive`.
- **SmartScreen** : menu Réglages système, option 8, choix 2.
- **Politique d'exécution PowerShell** : menu Réglages système, option 7, choix 3.

## Déploiement par RMM

Utiliser toujours `-Y` (sinon le script attend une saisie) et lire le code de retour. Exemple :

```
C:\ProgramData\FixIt\fixit.bat -C -B -Y
C:\ProgramData\FixIt\fixit.bat -R -B -Y
```

Le dossier `cli` doit déjà être présent sur le poste.
