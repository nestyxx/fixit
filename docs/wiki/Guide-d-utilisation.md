# Guide d'utilisation

## Lancer Fixit

Téléchargez [`Fixit.exe`](https://github.com/nestyxx/fixit/releases/latest/download/Fixit.exe) et double-cliquez. Windows demande les droits administrateur. Il n'y a rien à installer.

## Les écrans

| Écran | À quoi il sert |
|---|---|
| **Accueil** | Vérifie que la version de Windows est prise en charge ; diagnostic en lecture seule ; raccourcis vers la réparation et le nettoyage basiques |
| **Réparation** | Fichiers système (`sfc`), image Windows (DISM), disque, Windows Update |
| **Nettoyage** | Temporaires, corbeilles, caches. Les journaux d'événements ne sont jamais effacés par défaut |
| **Optimisation** | Services superflus, télémétrie, applications préinstallées. OneDrive et Office : options séparées |
| **Réparations rapides** | Réseau, Microsoft Store, impression, icônes, heure, WMI, Defender |
| **Outils** | Informations système, DNS, Wi-Fi, tâches planifiées, MBR vers GPT, raccourcis vers les outils Windows |
| **Problèmes connus** | Pannes documentées, détection, corrections réversibles, script de secours |
| **Historique** | Tout ce qui a été lancé, avec la sortie complète |

Chaque action s'ouvre dans une boîte de dialogue : explication, **avertissement** (ce qui change et comment revenir en arrière), paramètres éventuels, puis **Lancer**. La case **Simulation** décrit les commandes sans les exécuter. Pendant l'exécution, la sortie défile en direct ; **Annuler l'action** arrête la commande en cours.

## Niveaux de risque

| Niveau | Ce que ça veut dire | Ce que Fixit exige |
|---|---|---|
| Lecture seule | Ne modifie rien | rien |
| Faible | Cache, file d'attente : sans conséquence durable | rien |
| Moyen | Change un réglage ou supprime des données | une case de confirmation |
| Élevé | Difficile à annuler | confirmation (texte à recopier pour la conversion de disque), point de restauration |

Avant une action qui change le système, Fixit crée un **point de restauration**. S'il est impossible, l'action est refusée, sauf si vous cochez « Continuer même si le point de restauration est impossible ».

## Poste géré

Sur un poste joint à un domaine, à Entra ID ou géré par Intune, les actions risquées (comme le débloat) sont refusées. « Forcer sur un poste géré » (ou `--forcer`) les autorise : à ne faire qu'en connaissance de cause.

## Ligne de commande

```
Fixit.exe --reparer --silencieux        # réparation basique, sans question
Fixit.exe --reparer --complet -Y        # réparation complète
Fixit.exe --nettoyer --silencieux       # nettoyage basique
Fixit.exe --action=rapide.impression --simulation
Fixit.exe --diagnostic
Fixit.exe --aide
```

Codes de retour : `0` réussi, `1` étape en échec, `2` option invalide, `3` point de restauration impossible, `4` poste géré, `5` droits administrateur manquants, `6` Windows non pris en charge. La liste des identifiants d'actions est dans l'[analyse des fonctionnalités](Analyse-fonctionnalites).

## Tâches planifiées

Les tâches (réparation et nettoyage mensuels, sous SYSTEM) lancent `C:\ProgramData\Fixit\Fixit.exe`. Fixit propose de s'y copier avant de créer une tâche. **Si vous téléchargez une nouvelle version, recopiez-la dans ProgramData** (écran À propos → « Copier dans ProgramData »), sinon les tâches continuent d'utiliser l'ancienne.

## Journal

`C:\fixit-log.txt` : une ligne par événement (date, utilisateur@poste, composant, message), avec chaque commande et sa sortie complète. Rotation à 10 Mo. Les mots de passe et les clés Wi-Fi n'y figurent jamais. Écran **Historique** → « Ouvrir le fichier journal ».

## Un poste qui ne démarre plus

Écran **Problèmes connus**, fiche concernée → « Script de secours (WinRE) » : enregistrez le fichier `.cmd` sur une clé USB, démarrez le poste en récupération (Invite de commandes), lancez le script. Il affiche ce qu'il compte faire, demande confirmation avant chaque commande et écrit un compte rendu sur la clé.
