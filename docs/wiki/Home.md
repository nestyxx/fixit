# Fixit - documentation

Application Windows en français qui répare et nettoie les postes Windows 11 (25H2, 26H1, 26H2 et suivantes), avec des garde-fous : point de restauration, confirmation, journal, simulation. Fork de [Ec-25/FixIt](https://github.com/Ec-25/FixIt) (MIT), réécrit en Rust sur le modèle de [MailBridge](https://github.com/nestyxx/mailbridge).

| Page | Contenu |
|---|---|
| [Guide d'utilisation](Guide-d-utilisation) | Utiliser l'application, la ligne de commande, les tâches planifiées |
| [Analyse des fonctionnalités](Analyse-fonctionnalites) | Chaque action : problème, commande, source, risque, réversibilité, priorité ; ce qui est volontairement exclu |
| [Checklist de test](Checklist-de-test) | Tests à faire sur machine virtuelle avant tout usage |
| [Changements et raisons](Changements-et-raisons) | *Historique des scripts* : ce qui a été retiré ou corrigé et pourquoi |
| [Analyse initiale](Analyse-initiale) | *Historique des scripts* : ce que faisait le projet d'origine |

**État** : la logique est testée automatiquement ; **les réparations n'ont pas encore été exécutées sur un vrai Windows 11**.

Version 2.0.0. Détail dans le [CHANGELOG](https://github.com/nestyxx/fixit/blob/main/CHANGELOG.md).
