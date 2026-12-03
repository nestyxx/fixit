# Fixit

**Outil de nettoyage et de réparation pour Windows 11 de dernière génération.**

![Licence MIT](https://img.shields.io/badge/licence-MIT-green)
![Windows 11 25H2 et plus](https://img.shields.io/badge/Windows-11%2025H2%2B-blue)
![Version 1.0.0](https://img.shields.io/badge/version-1.0.0-informational)
[![Offrir un café sur Ko-fi](https://img.shields.io/badge/Ko--fi-offrir%20un%20caf%C3%A9-ff5e5b?logo=kofi&logoColor=white)](https://ko-fi.com/nestyx)

> **Version 1.0.0.** Les scripts sont testés automatiquement sur Windows Server à chaque modification. Lancez `tests\Test-Fixit.ps1` sur une machine virtuelle Windows 11 avant tout usage sur un poste important.

## Pourquoi ce fork ?

Fixit est un petit outil en Batch qui lance les réparations et les nettoyages courants d'un poste Windows. Le projet d'origine, [Ec-25/FixIt](https://github.com/Ec-25/FixIt), n'a plus bougé depuis octobre 2024.

Ce fork le reprend pour en faire un outil sûr à utiliser sur des postes de production :

- **Un nettoyage qui ne détruit rien.** Les journaux d'événements ne sont plus effacés par défaut.
- **Des réglages qui ne cassent pas les postes.** Plus de blocage de Windows Update, plus de services critiques désactivés.
- **Un usage automatisable.** Mode silencieux, codes de retour, journaux dans un dossier fixe.
- **Une interface en français.**

Le détail des corrections est dans le [CHANGELOG](CHANGELOG.md).

## Versions de Windows prises en charge

Fixit est fait pour les **PC actuels : Windows 11 sur poste de travail**, dans une version encore maintenue par Microsoft. Les scripts vérifient la version au démarrage et **refusent de s'exécuter** (code de retour `6`) sinon.

| Version | Build | Accepté ? | Fin de maintenance (Home et Pro) |
|---|---|---|---|
| 26H2 | 26300 | oui | 10 octobre 2028 |
| 26H1 (nouveaux PC) | 28000 | oui | 14 mars 2028 |
| 25H2 | 26200 | oui | 12 octobre 2027 |
| 24H2 | 26100 | **seulement en Enterprise et Education** | terminée le 13 octobre 2026 (Enterprise et Education : 12 octobre 2027) |
| Windows 10, 23H2 et antérieures, Windows Server | | non | |

Les builds plus récentes sont acceptées. Pour une machine de test qui n'est pas un Windows 11 à jour, la variable d'environnement `FIXIT_ALLOW_UNSUPPORTED_OS=1` ignore ce contrôle (l'ignorance est écrite dans le journal).

## Installer

1. Téléchargez la [dernière version](../../releases) (ou le dépôt en ZIP) et décompressez-la.
2. Double-cliquez sur **`Installer-Fixit.bat`** : il demande les droits administrateur, copie les scripts dans `C:\ProgramData\Fixit` et crée **deux raccourcis sur le Bureau** de tous les utilisateurs : **Fixit** et **Fixit - Win Tools**. Les deux raccourcis se lancent déjà en administrateur.
3. Pour désinstaller : `Installer-Fixit.bat -U` (le journal est conservé).

Sans installateur, copiez le dossier `cli` dans un emplacement **permanent** et lancez les scripts depuis une invite de commandes en administrateur. C'est indispensable si vous créez des tâches planifiées.

Les fichiers sont en ASCII avec des fins de ligne Windows (CRLF). Ne les enregistrez pas avec un autre encodage.

## Premiers pas

Lancez `fixit.bat` sans option pour ouvrir le menu :

```
fixit.bat
```

La touche `c` lance le **nettoyage rapide**, la touche `s` la **réparation rapide**.

Pour un usage sans écran (outil de supervision, tâche planifiée), ajoutez `-Y` : aucune question n'est posée.

```
fixit.bat -C -F -Y
fixit.bat -R -B -Y
```

Chaque exécution renvoie un code de retour : `0` tout va bien, `1` une étape a échoué, `2` option inconnue, `5` droits administrateur manquants, `6` Windows non pris en charge. Tout est écrit dans le [journal `@Arobase-Fixit.log`](#journal).

## Fonctions utiles

### fixit.bat : réparer et nettoyer

- **`-R` : réparation.** Niveau basique (`-B`, par défaut) : `sfc /scannow`, `DISM /ScanHealth` et `DISM /CheckHealth`. Niveau complet (`-F`) : en plus, `DISM /StartComponentCleanup`, `DISM /RestoreHealth` et l'optimisation du disque système (TRIM sur SSD, défragmentation sur disque dur).
- **`-C` : nettoyage.** Niveau basique : fichiers temporaires de **tous les profils** et de `C:\Windows\Temp`, corbeille de tous les lecteurs, cache DNS. Niveau complet : en plus, fichiers récents, rapports d'erreurs Windows, cache de téléchargement de Windows Update, cache Delivery Optimization et nettoyage du magasin de composants.
- **`-L` : journaux d'événements.** Avec `-C -F`, efface aussi les journaux Application, System et Security, après avoir exporté chacun dans le dossier des journaux.
- **`-Y` : silencieux.** Aucune confirmation, aucune pause.
- **Tâches planifiées.** Le menu crée une réparation et un nettoyage mensuels, exécutés sous le compte SYSTEM.
- **Réparations rapides** (menu 4) : réinitialisation de la pile réseau, du Microsoft Store, de l'impression (file bloquée), du cache des icônes et miniatures, resynchronisation de l'heure, vérification de la base WMI, analyse du disque sans redémarrage, mise à jour des signatures Defender.
- **Outils système.** Vérification des fichiers et de l'image Windows, vérification du disque au prochain redémarrage, mises à jour forcées, conversion MBR vers GPT.
- **Outils réseau.** Vidage du cache DNS, test et changement des serveurs DNS, affichage des mots de passe Wi-Fi enregistrés.

### packet_handler.bat : réglages, services et applications

```
packet_handler.bat [-H] [-D | -S | -T | -U | -X | -M] [-Y] [-FORCE]
```

- **`-D` : debloat.** Supprime les applications préinstallées et désactive les fonctions « grand public » de Windows. Un point de restauration est créé avant. Les applications utiles (Capture d'écran, Appareil photo, OneNote, Courrier et Calendrier, Keeper, etc.) sont conservées.
- **`-S` : services.** Désactive une courte liste de services sans risque : `Fax`, `MapsBroker`, `SNMPTRAP`, `RemoteRegistry`, `DiagTrack`, `dmwappushservice`.
- **`-T` : télémétrie.** Met la télémétrie à 0 par stratégie et arrête les services associés.
- **`-U` : réparer Windows Update.** Réinitialise les composants et retire les blocages posés par les anciennes versions de Fixit.
- **`-X` : restaurer les services.** Remet le démarrage par défaut des services que les anciennes versions avaient désactivés.
- **`-M` : outil de suppression de logiciels malveillants** de Microsoft.
- **Menu interactif.** Vingt raccourcis vers les outils Windows, récupération de fichiers supprimés, réglages système (UAC, SmartScreen, stratégie d'exécution PowerShell), désinstallation d'applications et de Microsoft Office, installation de Microsoft 365 Apps avec `winget`.

## Journal

Chaque action des deux scripts est écrite dans **un seul fichier, à la racine du lecteur système : `C:\@Arobase-Fixit.log`**. Le `@` dans le nom le rend facile à repérer sur un poste.

- **Une ligne par événement** : date, heure, `DOMAINE\utilisateur@POSTE`, script (`fixit` ou `packet_handler`), message.
- **Chaque lancement** commence par un bloc `DEMARRAGE` (version, arguments, utilisateur, poste, version de Windows) et finit par `FIN ... code de retour`.
- **Tout est enregistré** : menus choisis, réponses aux questions, fonctions exécutées, messages affichés, et la sortie complète des commandes (`sfc`, `DISM`, `reg`, `sc`, `net`, etc.).
- **Le fichier se complète, il n'est jamais écrasé.** Au-delà de 10 Mo, l'ancien fichier devient `C:\@Arobase-Fixit.old.log`.
- **Les secrets restent dehors** : ni mot de passe Windows, ni clé Wi-Fi n'y est écrit.

Les sauvegardes des journaux d'événements Windows (option `-L`) sont dans `%ProgramData%\Fixit\sauvegardes`.

## Sécurité

- **Les journaux sont préservés.** Aucun journal d'événements n'est effacé sans `-L` ou sans un choix explicite dans le menu, et chaque journal est d'abord exporté.
- **Rien ne touche à Windows Update.** Ni blocage, ni modification du fichier `hosts`, ni règle de pare-feu. L'option `-U` fait même l'inverse.
- **Les postes gérés sont protégés.** Le debloat refuse de s'exécuter sur un poste joint à un domaine ou à Entra ID, sauf avec `-FORCE`.
- **Tout est annulable.** Point de restauration avant les modifications de `packet_handler.bat`, option `-X` pour les services, option 5 du menu Paquets pour les applications.
- **Les téléchargements sont vérifiés.** L'outil de désinstallation d'Office est téléchargé depuis Microsoft et sa signature est contrôlée avant exécution.

## Limites à connaître

- **Testé automatiquement sur Windows Server 2022 et 2025 (GitHub Actions), pas encore sur un poste Windows 11 réel.** Voir la [checklist de test](docs/wiki/Checklist-de-test.md) et `tests\Test-Fixit.ps1`.
- **Les tâches planifiées ne rattrapent pas une exécution manquée** si le poste est éteint à l'heure prévue.
- **La désinstallation d'OneDrive est à proscrire sur un poste qui synchronise SharePoint ou OneDrive Entreprise.** Elle reste dans le menu, avec un avertissement.
- **`AllSigned` bloque les scripts PowerShell non signés**, y compris vos propres scripts. Préférez `RemoteSigned`.
- **L'interface est en français sans accents**, pour éviter les problèmes d'encodage de l'invite de commandes.

## Documentation

- [Guide d'utilisation](docs/wiki/Guide-d-utilisation.md) : cas d'usage, tâches planifiées, déploiement, annulation.
- [Changements et raisons](docs/wiki/Changements-et-raisons.md) : ce qui a été retiré ou modifié, et pourquoi.
- [Analyse initiale](docs/wiki/Analyse-initiale.md) : ce que faisait réellement le projet d'origine.
- [Checklist de test](docs/wiki/Checklist-de-test.md) : les tests à faire sur machine virtuelle, et le script `tests/Test-Fixit.ps1` qui en automatise la plupart.
- [CHANGELOG](CHANGELOG.md) : liste complète des modifications.

## Soutenir mes projets

Fixit est **gratuit et le restera** : pas de publicité, pas de compte, pas de version payante. Il fait partie des petits outils libres que je développe sur mon temps libre. Si l'outil vous est utile et que vous avez envie de m'encourager, vous pouvez [m'offrir un café sur Ko-fi](https://ko-fi.com/nestyx) : c'est libre, sans contrepartie, et cela m'aide à consacrer du temps aux corrections et aux nouveautés. Un ticket, une idée ou une étoile sur le dépôt aident tout autant. Merci !

## Contribuer

Les signalements et propositions sont les bienvenus dans les [issues](../../issues). Gardez les fichiers `.bat` en ASCII avec des fins de ligne CRLF, et testez sur une machine virtuelle avant de proposer un changement.

## Licence et remerciements

Ce projet est sous licence MIT. Il repose sur le travail d'**Ec-25**, auteur de [FixIt](https://github.com/Ec-25/FixIt), dont la mention de copyright est conservée dans le fichier [LICENSE](LICENSE). Merci pour ce projet simple et utile.
