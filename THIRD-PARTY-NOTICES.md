# Licences tierces

## Polices

Intégrées dans `src/assets/fonts` (hébergées dans l'application, aucun CDN : Fixit fonctionne hors ligne).

| Police | Licence |
|---|---|
| Inter (The Inter Project Authors) | SIL Open Font License 1.1 |
| Space Grotesk (Florian Karsten) | SIL Open Font License 1.1 |
| JetBrains Mono (JetBrains) | SIL Open Font License 1.1 |
| Material Symbols Outlined (Google) | Apache License 2.0 |

## Dépendances

Les dépendances Rust (Tauri 2, serde, chrono…) et JavaScript (React, Vite, Tailwind CSS, vitest…) gardent leurs propres licences, libérales (MIT ou Apache 2.0) : voir `Cargo.lock` et `package-lock.json`.

## Projet d'origine

Fixit est issu de [Ec-25/FixIt](https://github.com/Ec-25/FixIt) (licence MIT, copyright 2023 Ec-25). La mention de droits est conservée dans `LICENSE`. Le code Batch d'origine est dans `legacy/`.

## Sources d'idées (aucun code repris)

Le catalogue d'actions a été établi à partir des anciens scripts, de la documentation Microsoft Learn et, pour les *idées* seulement, des outils ci-dessous. **Aucun code, texte ni liste de ces projets n'est copié** ; les commandes utilisées sont celles, publiques, de Windows. Les projets sous licence incompatible (GPL, propriétaire) n'ont servi qu'à repérer des problèmes courants.

| Projet | Licence | Usage |
|---|---|---|
| [WinUtil](https://github.com/ChrisTitusTech/winutil) (Chris Titus Tech) | MIT | idée de la liste des services et des applications préinstallées, réduite et revue |
| [Sophia Script](https://github.com/farag2/Sophia-Script-for-Windows) | MIT | idée de réglages Windows 11 (menu contextuel…) |
| [O&O ShutUp10++](https://www.oo-software.com/en/shutup10) | logiciel propriétaire gratuit | idée de la télémétrie ; liste de réglages fins non reprise |
| [BleachBit](https://www.bleachbit.org/) | GPL-3.0 | idée des familles de nettoyage ; aucun code |
| [Windows Repair Toolbox](https://windowsrepairtoolbox.com/) | logiciel propriétaire gratuit | idée des outils de diagnostic ; aucun code |
| [Sysinternals](https://learn.microsoft.com/sysinternals/) | licence Microsoft Sysinternals | référence ; aucun outil embarqué ni téléchargé |
| Microsoft Learn, KB et Windows release health | documentation Microsoft | commandes, procédures, problèmes connus (avec date de consultation dans chaque fiche) |
