# FixIt (fork interne)

Outil en ligne de commande pour **réparer et nettoyer des postes Windows 10/11** : nettoyage rapide, vérification et réparation du système, outils réseau, réglages courants.

Ce dépôt est un fork de [Ec-25/FixIt](https://github.com/Ec-25/FixIt) (licence MIT, dernier commit upstream le 11/10/2024), repris et corrigé pour un **usage interne en entreprise**. Le nom définitif du projet reste à fixer.

> **État des tests : le code a été relu et vérifié statiquement, mais il n'a pas encore été exécuté sous Windows.** Avant tout déploiement chez un client, suivre la [checklist de test](docs/wiki/Checklist-de-test.md) sur une machine virtuelle.

## Installation

1. Copier le dossier `cli` sur le poste, dans un emplacement **permanent** (par exemple `C:\ProgramData\FixIt`). C'est obligatoire si vous créez les tâches planifiées.
2. Ouvrir une invite de commandes **en administrateur**.
3. Lancer `fixit.bat` ou `packet_handler.bat`.

Les fichiers sont en ASCII et en fins de ligne Windows (CRLF). Ne pas les enregistrer avec un autre encodage.

## fixit.bat

```
fixit.bat [-H] [-R | -C] [-B | -F] [-Y] [-L]
```

| Option | Effet |
|---|---|
| `-R` | Réparation |
| `-C` | Nettoyage |
| `-B` | Niveau basique (défaut) |
| `-F` | Niveau complet |
| `-Y` | Silencieux : aucune confirmation, aucune pause (tâches planifiées, RMM) |
| `-L` | Avec `-C -F` : efface aussi les journaux d'événements, après les avoir exportés |
| `-H` | Aide |

| Mode | Ce qui est exécuté |
|---|---|
| Réparation basique | `sfc /scannow`, `DISM /ScanHealth`, `DISM /CheckHealth` |
| Réparation complète | basique + `DISM /StartComponentCleanup`, `DISM /RestoreHealth`, optimisation du disque système (TRIM sur SSD, défragmentation sur HDD) |
| Nettoyage basique | fichiers temporaires de **tous les profils** et de `C:\Windows\Temp`, corbeille de tous les lecteurs, cache DNS |
| Nettoyage complet | basique + fichiers récents, rapports d'erreurs Windows, cache de téléchargement Windows Update, cache Delivery Optimization, `DISM /StartComponentCleanup` |

Le menu interactif (sans option) propose en plus : tâches planifiées mensuelles (compte SYSTEM), vérification de disque, conversion MBR vers GPT, outils DNS, affichage des clés Wi-Fi, nettoyage de l'historique Defender, effacement des journaux d'événements.

**Principes de sécurité** : les journaux d'événements ne sont jamais effacés par défaut ; quand on le demande, chaque journal est d'abord exporté dans `%ProgramData%\FixIt\logs`. L'explorateur Windows n'est plus tué. Les opérations destructives demandent confirmation, sauf avec `-Y`.

## packet_handler.bat

```
packet_handler.bat [-H] [-D | -S | -T | -U | -X | -M] [-Y] [-FORCE]
```

| Option | Effet |
|---|---|
| `-D` | Debloat : suppression des applications préinstallées et des fonctions « grand public » |
| `-S` | Désactive une courte liste de services inutiles (`Fax`, `MapsBroker`, `SNMPTRAP`, `RemoteRegistry`, `DiagTrack`, `dmwappushservice`) |
| `-T` | Télémétrie à 0 par stratégie, arrêt de `DiagTrack` et `dmwappushservice` |
| `-U` | Réparation de Windows Update (réinitialisation des composants, suppression des blocages posés par les anciennes versions) |
| `-X` | Restaure le démarrage par défaut des services que les anciennes versions avaient désactivés |
| `-M` | Outil de suppression de logiciels malveillants Microsoft |
| `-Y` | Silencieux |
| `-FORCE` | Autorise `-D` sur un poste joint à un domaine ou à Entra ID |

Le menu interactif donne aussi accès à 20 raccourcis d'outils Windows, à la récupération de fichiers (`winfr`), à des réglages système et à la gestion de paquets (via `winget`).

**Principes de sécurité** : point de restauration créé avant toute modification (l'opération s'arrête s'il échoue en mode silencieux) ; `-D` refuse de s'exécuter sur un poste géré (domaine ou Entra ID) sans `-FORCE` ; aucune modification du fichier `hosts`, du pare-feu ou de Windows Update.

## Journaux et codes de retour

- Journaux : `%ProgramData%\FixIt\logs` (un fichier par exécution).
- Codes de retour : `0` succès, `1` une étape a échoué, `2` option inconnue, `3` point de restauration impossible, `4` refusé sur poste géré, `5` droits administrateur manquants.

## Ce qui a changé par rapport au projet d'origine

Le détail complet (22 corrections de bugs, plus les suppressions, changements et ajouts) est dans le [CHANGELOG](CHANGELOG.md) et dans le wiki : [Changements et raisons](docs/wiki/Changements-et-raisons.md), [Analyse initiale](docs/wiki/Analyse-initiale.md). En résumé :

- **Corrigé** : conversion MBR vers GPT lancée en tapant « 0 » ; suppression du dossier OneDrive de l'utilisateur quand il n'est pas vide ; mot de passe affiché en clair ; tâches planifiées qui bouclaient indéfiniment ; point de restauration jamais créé en mode ligne de commande ; fonction DISM dupliquée ; dates cassées en locale française.
- **Supprimé** : effacement automatique des journaux d'événements, blocage de Windows Update, désactivation de `Netlogon`, `BITS` et d'autres services critiques, fichier `hosts` et règles de pare-feu « télémétrie », téléchargement d'un codec depuis un site tiers, installation d'Office « sans licence ».
- **Ajouté** : mode silencieux, codes de retour, journaux centralisés, garde-fou poste géré, restauration des services, réparation de Windows Update.

## Limites connues

- Non testé sous Windows (voir plus haut).
- Interface en anglais, comme l'original.
- Les tâches planifiées mensuelles ne rattrapent pas une exécution manquée si le poste est éteint à l'heure prévue.
- L'option « visionneuse de photos classique » n'est pas complète (associations de fichiers non ajoutées), comme dans l'original.

## Licence et crédits

MIT. Projet d'origine : © 2023 Ec-25, [Ec-25/FixIt](https://github.com/Ec-25/FixIt). La mention de copyright d'origine est conservée dans le fichier [LICENSE](LICENSE).
