# Fixit

**Outil de nettoyage et de réparation pour Windows 11 de dernière génération.**

![Licence MIT](https://img.shields.io/badge/licence-MIT-green)
![Windows 11 25H2 et plus](https://img.shields.io/badge/Windows-11%2025H2%2B-blue)
![Version 2.3.0](https://img.shields.io/badge/version-2.3.0-informational)
[![Offrir un café sur Ko-fi](https://img.shields.io/badge/Ko--fi-offrir%20un%20caf%C3%A9-ff5e5b?logo=kofi&logoColor=white)](https://ko-fi.com/nestyx)

Fixit est une application Windows en français qui lance les réparations et les nettoyages courants d'un poste, avec des garde-fous : point de restauration, confirmation, journal complet, mode simulation.

**[Télécharger Fixit.exe](https://github.com/nestyxx/fixit/releases/latest/download/Fixit.exe)** : un seul fichier, sans installation.

> **Version 2.3.0.** Fixit est écrit en Rust (Tauri), sur le modèle de [MailBridge](https://github.com/nestyxx/mailbridge). Les réparations, nettoyages et optimisations ont été **exécutés en réel, en ligne de commande, sur un poste Windows 11 24H2 d'atelier** (compte rendu dans le [journal de test](docs/journal-de-nuit.md)). L'interface graphique a été parcourue à la main sur ce même poste. Restent à valider : la conversion MBR vers GPT, Microsoft 365, PowerToys et les scripts de secours WinRE. Sur un poste important, commencez par la **simulation**.

## Utiliser Fixit

1. Téléchargez `Fixit.exe` et double-cliquez dessus. Windows demande les droits administrateur : acceptez.
2. Choisissez un écran à gauche : **Réparation**, **Nettoyage**, **Optimisation**, **Réparations rapides**, **Outils**, **Problèmes connus**.
3. Ouvrez une action, lisez l'avertissement, cochez la confirmation, puis **Lancer**. Cochez **Simulation** pour voir ce qui serait fait sans rien exécuter.

L'**Accueil** propose un diagnostic en lecture seule (Windows, disques, mises à jour, Defender, pare-feu, chiffrement, derniers plantages), exportable en texte pour un ticket.

Fixit **ne vérifie pas les mises à jour et n'envoie rien sur Internet**. Pour une nouvelle version, reprenez le lien ci-dessus.

> **Fichier non signé ?** Si la release précise « non signé », Windows SmartScreen peut afficher un avertissement au premier lancement. Vérifiez que vous avez téléchargé le fichier depuis cette page.

## Aperçu

Captures du mode démonstration (données fictives).

![Accueil et diagnostic](docs/captures/accueil.png)

![Confirmation d'une action](docs/captures/action.png)

![Problèmes connus](docs/captures/problemes.png)

![Historique, thème sombre](docs/captures/historique-sombre.png)

## Versions de Windows prises en charge

Fixit est fait pour les **PC actuels : Windows 11 sur poste de travail**, dans une version encore maintenue par Microsoft. Il vérifie la version au démarrage et **refuse d'agir** sinon (code de retour `6`). Les règles sont dans [`crates/core/data/versions-windows.json`](crates/core/data/versions-windows.json), faciles à mettre à jour.

| Version | Build | Accepté ? | Fin de maintenance (Home et Pro) |
|---|---|---|---|
| 26H2 | 26300 | oui | 10 octobre 2028 |
| 26H1 (nouveaux PC) | 28000 | oui | 14 mars 2028 |
| 25H2 | 26200 | oui | 12 octobre 2027 |
| 24H2 | 26100 | **seulement en Entreprise et Éducation** | Home et Pro : terminée le 14 octobre 2026 ; Entreprise et Éducation : 12 octobre 2027 |
| Windows 10, 23H2 et antérieures, Windows Server | | non | |

**Mode atelier** : sur un Windows 11 poste de travail dont la version n'est plus maintenue (24H2 Home ou Pro, par exemple), cocher « Mode atelier » dans la fenêtre de confirmation (ou `--atelier` en ligne de commande) permet d'agir malgré le refus ; l'usage est inscrit au journal. Windows 10 et les serveurs restent refusés.

Les builds plus récentes sont acceptées. Sur un poste géré (domaine, Entra ID, Intune), les actions risquées sont refusées (code `4`) sauf `--forcer`.

## Ce que fait Fixit

| Écran | Contenu |
|---|---|
| Réparation | `sfc`, DISM, planification de `chkdsk`, réparation et recherche de Windows Update |
| Nettoyage | fichiers temporaires, corbeilles, caches ; **les journaux d'événements ne sont jamais effacés par défaut** (sauvegarde `.evtx` avant toute purge) |
| Optimisation | services superflus (liste courte), télémétrie, applications préinstallées, OneDrive et Office en options séparées avec avertissement ; **Windows Update n'est jamais bloqué** |
| Réparations rapides | réseau, Microsoft Store, impression, cache des icônes, heure, WMI, `chkdsk /scan`, signatures Defender |
| Outils | informations système, DNS et Wi-Fi, tâches planifiées, MBR vers GPT (confirmation renforcée), 21 raccourcis vers les outils Windows |
| Problèmes connus | 9 pannes documentées par Microsoft après des mises à jour de Windows 11 (démarrage impossible, erreur 0x800f0922, écran noir, audio USB, Bureau à distance…) ; détection en lecture seule par comparaison des KB installées, corrections réversibles, scripts de secours pour un poste qui ne démarre plus |
| Historique | toutes les actions, filtre, détail, export, accès au fichier journal |

Le détail, commande par commande, est dans l'[analyse des fonctionnalités](docs/wiki/Analyse-fonctionnalites.md).

## Ligne de commande

Les mêmes réparations restent disponibles sans fenêtre, pour une tâche planifiée ou un outil de supervision :

```
Fixit.exe --reparer --silencieux
Fixit.exe --nettoyer --complet --silencieux
Fixit.exe --action=rapide.reseau --simulation
Fixit.exe --diagnostic
Fixit.exe --problemes
Fixit.exe --diagnostic --json --origine=support
Fixit.exe --lister --json
Fixit.exe --action=preregalage.poste-lent --atelier --silencieux
Fixit.exe --lister
Fixit.exe --action=outils.dns-changer --param=interface=Ethernet --param=dns1=1.1.1.1 --param=dns2=9.9.9.9 --silencieux
Fixit.exe --aide
```

Pour un usage à distance (skill, supervision) : `--json` renvoie un document JSON pour `--lister`, `--diagnostic`, `--problemes`, `--version` et pour une action lancée avec `--silencieux` ; `--origine=<texte>` inscrit qui a demandé. Le registre des actions est publié avec chaque version (`catalogue.json`) : voir [docs/telecommande.md](docs/telecommande.md).

`Fixit.exe` est une application graphique : `cmd` et PowerShell ne l'attendent pas. Pour lire son code de retour, lancez-la avec `start /wait Fixit.exe ...` (cmd) ou `Start-Process .\Fixit.exe -ArgumentList '...' -Wait -PassThru` (PowerShell, puis `$p.ExitCode`).

Les anciennes options des scripts (`-R`, `-C`, `-B`, `-F`, `-Y`, `-L`, `-H`) sont conservées.

| Code | Sens |
|---|---|
| `0` | tout va bien |
| `1` | une étape a échoué |
| `2` | option invalide |
| `3` | point de restauration impossible (option `--sans-point-restauration` pour continuer) |
| `4` | poste géré : action refusée (option `--forcer`) |
| `5` | droits administrateur manquants |
| `6` | version de Windows non prise en charge |

Les **tâches planifiées** pointent vers `C:\ProgramData\Fixit\Fixit.exe` : l'application propose de s'y copier avant d'en créer une, et le dit clairement.

## Journal

Tout est écrit dans **`C:\fixit-log.txt`** (rotation à 10 Mo vers `fixit-log.old.txt`), une ligne par événement : `date | utilisateur@poste | composant | message`. Chaque action est journalisée **avant** d'être lancée ; si le journal est inaccessible, les actions à risque sont bloquées. Les mots de passe et clés Wi-Fi n'y figurent jamais. L'écran Historique ouvre ce fichier, et signale l'ancien `C:\@Arobase-Fixit.log` des scripts s'il existe (Fixit ne le supprime pas).

## Limites

- Windows 11 uniquement, version maintenue (voir plus haut).
- Les commandes système ont été validées en réel sur un seul poste (Windows 11 24H2) ; la [checklist de test](docs/wiki/Checklist-de-test.md) sert à les rejouer ailleurs.
- `Fixit.exe` n'est pas signé : SmartScreen peut avertir au premier lancement.
- Le poste qui ne démarre plus se traite hors de l'application : Fixit génère un script `.cmd` à lancer depuis l'environnement de récupération.
- Pas de mise à jour automatique, par choix.

## Documentation

- [Analyse des fonctionnalités](docs/wiki/Analyse-fonctionnalites.md)
- [Checklist de test](docs/wiki/Checklist-de-test.md)
- [Guide d'utilisation](docs/wiki/Guide-d-utilisation.md)
- [Fixit à distance : JSON et registre des actions](docs/telecommande.md)
- [Rétrospective et pistes d'amélioration](docs/retrospective-et-pistes.md)
- [Publier une version](docs/releasing.md) · [Contribuer](CONTRIBUTING.md) · [Sécurité](SECURITY.md) · [Licences tierces](THIRD-PARTY-NOTICES.md)

Les anciens scripts Batch sont conservés dans [`legacy/`](legacy/) jusqu'à validation complète de la parité.

## Soutenir le projet

Fixit est gratuit et le restera. Si l'outil vous fait gagner du temps, vous pouvez [offrir un café sur Ko-fi](https://ko-fi.com/nestyx).

## Licence

MIT. Fixit est issu du projet [Ec-25/FixIt](https://github.com/Ec-25/FixIt) (MIT, 2023), dont la mention de droits est conservée dans [LICENSE](LICENSE).
