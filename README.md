<p align="center"><img src="branding/icone.svg" alt="Fixit" width="112" height="112"></p>

<h1 align="center">Fixit</h1>

<p align="center"><strong>Réparer, nettoyer et optimiser un poste Windows 11, en français : un seul Fixit.exe, avec point de restauration, confirmation, simulation et journal complet.</strong></p>

<p align="center">
  <a href="https://github.com/nestyxx/fixit/releases/latest"><img alt="Dernière version" src="https://img.shields.io/github/v/release/nestyxx/fixit?label=version&color=E8543F"></a>
  <a href="https://github.com/nestyxx/fixit/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/nestyxx/fixit/ci.yml?branch=main&label=tests"></a>
  <a href="LICENSE"><img alt="Licence MIT" src="https://img.shields.io/badge/licence-MIT-E8543F"></a>
  <img alt="Windows 11" src="https://img.shields.io/badge/Windows-11%20(version%20maintenue)-E8543F">
  <a href="https://ko-fi.com/nestyx"><img alt="Offrir un café sur Ko-fi" src="https://img.shields.io/badge/Ko--fi-offrir%20un%20caf%C3%A9-ff5e5b?logo=kofi&logoColor=white"></a>
</p>

<p align="center"><img alt="Accueil de Fixit : diagnostic du poste" src="docs/captures/accueil.png" width="900"></p>

> Les captures montrent des données fictives (mode démonstration).

**[Télécharger Fixit.exe](https://github.com/nestyxx/fixit/releases/latest/download/Fixit.exe)** : un seul fichier, signé (Arobase SAS), sans installation.

## Pourquoi Fixit ?

Réparer un poste Windows, c'est enchaîner à la main `sfc`, DISM, des nettoyages, des corrections de pannes introduites par une mise à jour… avec le risque d'oublier un point de restauration ou de supprimer trop. Fixit rassemble ces opérations courantes derrière des **garde-fous** :

- un **point de restauration** avant les actions qui changent le système ;
- une **confirmation** explicite, et un texte à recopier pour les actions les plus lourdes (conversion MBR vers GPT) ;
- une **simulation** qui montre les commandes sans rien exécuter ;
- un **journal complet**, écrit avant chaque action ;
- un refus sur les **postes gérés** (domaine, Entra ID, Intune) et sur une **version de Windows non maintenue**.

Fixit est issu du projet [Ec-25/FixIt](https://github.com/Ec-25/FixIt) (scripts Batch, MIT), réécrit en Rust (Tauri), sur le modèle de [MailBridge](https://github.com/nestyxx/mailbridge).

## Installation

Téléchargez `Fixit.exe` (lien ci-dessus) et placez-le où vous voulez. Il n'y a rien à installer. Fixit **ne vérifie pas les mises à jour et n'envoie rien sur Internet** : pour une nouvelle version, reprenez le lien.

Pour vérifier le fichier : sa signature (clic droit, Propriétés, Signatures numériques) doit indiquer Arobase SAS, et son SHA-256 figure dans les notes de chaque version.

## Utilisation

1. Double-cliquez sur `Fixit.exe`. Windows demande les droits administrateur : acceptez.
2. Choisissez un écran à gauche : **Réparation**, **Nettoyage**, **Optimisation**, **Réparations rapides**, **Outils**, **Problèmes connus**.
3. Ouvrez une action, lisez l'avertissement, cochez la confirmation, puis **Lancer**. Cochez **Simulation** pour voir ce qui serait fait sans rien exécuter.

L'**Accueil** propose un diagnostic en lecture seule (Windows, disques, mises à jour, Defender, pare-feu, chiffrement, derniers plantages), exportable en texte pour un ticket, et des **préréglages d'atelier** (enchaînements d'actions) avec un bilan d'intervention.

### Ce que fait Fixit

| Écran | Contenu |
|---|---|
| Réparation | `sfc`, DISM, planification de `chkdsk`, réparation et recherche de Windows Update |
| Nettoyage | fichiers temporaires, corbeilles, caches ; **les journaux d'événements ne sont jamais effacés par défaut** (sauvegarde `.evtx` avant toute purge) |
| Optimisation | services superflus (liste courte), télémétrie, applications préinstallées, OneDrive et Office en options séparées avec avertissement ; **Windows Update n'est jamais bloqué** |
| Réparations rapides | réseau, Microsoft Store, impression, cache des icônes, heure, WMI, `chkdsk /scan`, signatures Defender |
| Outils | informations système, DNS et Wi-Fi, tâches planifiées, MBR vers GPT (confirmation renforcée), 21 raccourcis vers les outils Windows |
| Problèmes connus | pannes documentées par Microsoft après des mises à jour de Windows 11 (démarrage impossible, erreur 0x800f0922, écran noir, audio USB, Bureau à distance…) ; détection en lecture seule par comparaison des KB installées, corrections réversibles, scripts de secours pour un poste qui ne démarre plus |
| Historique | toutes les actions, filtre, détail, export, accès au fichier journal |

Le détail, commande par commande, est dans l'[analyse des fonctionnalités](docs/wiki/Analyse-fonctionnalites.md).

### Versions de Windows prises en charge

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

### Ligne de commande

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

### Journal

Tout est écrit dans **`C:\fixit-log.txt`** (rotation à 10 Mo vers `fixit-log.old.txt`), une ligne par événement : `date | utilisateur@poste | composant | message`. Chaque action est journalisée **avant** d'être lancée ; si le journal est inaccessible, les actions à risque sont bloquées. Les mots de passe et clés Wi-Fi n'y figurent jamais. L'écran Historique ouvre ce fichier, et signale l'ancien `C:\@Arobase-Fixit.log` des scripts s'il existe (Fixit ne le supprime pas).

## Sécurité

- `Fixit.exe` demande les droits administrateur au lancement : traitez-le comme un outil d'administration.
- Aucun appel réseau de Fixit lui-même ; aucune donnée envoyée.
- Les actions sont des programmes avec arguments, jamais une ligne passée à un interpréteur ; les valeurs saisies sont validées par type.
- Windows Update n'est jamais bloqué, Defender et le pare-feu ne sont jamais coupés, les services critiques ne sont jamais désactivés.
- Le détail et le signalement d'une faille : [SECURITY.md](SECURITY.md).

## Dépannage

| Symptôme | Cause et solution |
|---|---|
| Code de retour `6`, « version de Windows non prise en charge » | Windows 10, version non maintenue ou serveur. Sur un poste de travail Windows 11 d'atelier, le mode atelier permet d'agir (voir plus haut). |
| Code `4`, poste géré | Le poste dépend d'un domaine, d'Entra ID ou d'Intune : Fixit refuse les actions risquées. `--forcer` est une décision du responsable, jamais un réflexe. |
| Code `5` | Droits administrateur manquants : relancer en administrateur. |
| Code `3` | Point de restauration impossible (protection du système désactivée, par exemple). `--sans-point-restauration` permet de continuer en connaissance de cause. |
| SmartScreen avertit au premier lancement | Vérifiez que le fichier vient bien de la page des versions et que la signature indique Arobase SAS. Une version de test peut ne pas être signée : la note de version le dit. |
| Aucun code de retour visible en ligne de commande | Fixit est une application graphique : lancez-la avec `start /wait` ou `Start-Process -Wait -PassThru`. |
| Une action s'est mal passée | Ouvrez l'écran **Historique** ou `C:\fixit-log.txt` : chaque étape y est consignée, avec sa sortie. |
| Un poste ne démarre plus | Se traite hors de l'application : Fixit génère un script `.cmd` à lancer depuis l'environnement de récupération (WinRE). |

## Limites connues

- Windows 11 uniquement, version maintenue (voir plus haut).
- Les commandes système ont été exécutées en réel, en ligne de commande, sur des postes d'atelier (Windows 11 24H2, puis 26H2 pour la ligne de commande JSON) ; le compte rendu est dans le [journal de test](docs/journal-de-nuit.md). **Restent à valider en réel** : la conversion MBR vers GPT, Microsoft 365, PowerToys et les scripts de secours WinRE. Sur un poste important, commencez par la **simulation** ; la [checklist de test](docs/wiki/Checklist-de-test.md) sert à rejouer les essais.
- Pas de mise à jour automatique, par choix.

## Organisation du dépôt

| Chemin | Contenu |
|---|---|
| `crates/core/` | logique pure en Rust : catalogue d'actions, moteur et garde-fous, problèmes connus, ligne de commande, contrat JSON |
| `crates/core/data/` | règles de versions de Windows et fiches de problèmes connus, embarquées dans l'exécutable |
| `src-tauri/` | coque de l'application (commandes Tauri, mode console, manifeste administrateur) |
| `src/` | interface React et TypeScript ; mode démonstration (`demo.ts`) |
| `docs/` | documentation : [télécommande et JSON](docs/telecommande.md), [publier une version](docs/releasing.md), analyses, journal de test ; `docs/captures/` pour les images ; `docs/catalogue.json` (généré) |
| `branding/` | icône |
| `scripts/` | signature de l'exécutable (`signer.ps1`) |
| `legacy/` | scripts Batch d'origine (Ec-25), conservés pour la mention de droits |
| `.github/` | modèles de tickets et workflows (CI, construction de test) |

Pour contribuer : [CONTRIBUTING.md](CONTRIBUTING.md). Licences tierces : [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). Notes de version : [CHANGELOG.md](CHANGELOG.md).

## Documentation

- [Analyse des fonctionnalités](docs/wiki/Analyse-fonctionnalites.md) · [Checklist de test](docs/wiki/Checklist-de-test.md) · [Guide d'utilisation](docs/wiki/Guide-d-utilisation.md)
- [Fixit à distance : JSON et registre des actions](docs/telecommande.md)
- [Rétrospective et pistes d'amélioration](docs/retrospective-et-pistes.md)

## Soutenir le projet

Fixit est gratuit et le restera. Si l'outil vous fait gagner du temps, vous pouvez [offrir un café sur Ko-fi](https://ko-fi.com/nestyx).

## Licence

MIT. Fixit est issu du projet [Ec-25/FixIt](https://github.com/Ec-25/FixIt) (MIT, 2023), dont la mention de droits est conservée dans [LICENSE](LICENSE).
