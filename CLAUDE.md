# Fixit : instructions pour Claude Code

Fixit est une application Windows 11 en **français** (Tauri 2, Rust édition 2024, React 19, TypeScript, Tailwind 4) qui répare, nettoie et optimise un poste. Elle est livrée en un seul `Fixit.exe`, qui demande les droits administrateur par son manifeste. Lire aussi `README.md`, `CONTRIBUTING.md` et `docs/releasing.md`.

## Mode de travail : la personne décrit, Claude Code fait tout

Les personnes qui travaillent sur Fixit (trois, au total) **ne tapent aucune commande**. Elles décrivent en français ce qu'elles veulent (une correction, une option, une nouvelle fiche, une version) et **Claude Code fait tout le reste** :

1. **Préparer le poste, au premier lancement.** Si Git, Node.js (20 ou plus), Rust (rustup, avec les outils de génération C++ de Visual Studio) ou `gh` manquent, les installer (par `winget`), après l'accord de la personne. Lancer `npm install`. Si `gh` n'est pas connecté, lui demander de valider la connexion dans le navigateur (`gh auth login`) : c'est la seule étape qu'elle fait elle-même.
2. **Avant de modifier** : `git fetch --all --prune`, lire ce que les autres ont poussé depuis la dernière fois (`git log HEAD..origin/main`, le diff et le `CHANGELOG.md`), puis `git pull --rebase origin main` et `cargo test -p fixit-core`. **Comparer la version du code (`Cargo.toml`) avec la dernière release** (`gh release list -R nestyxx/fixit --limit 1`) : si le code est plus récent, le dire à la personne (« la version X.Y.Z est poussée mais pas publiée »). La signature et la publication se font uniquement depuis le poste du propriétaire (clé et script hors dépôt) : une version poussée sans release est normale ; ne la publier que sur demande, et un contributeur sans la clé ne publie jamais.
3. **Développer** la demande, avec les tests qui vont avec.
4. **Vérifier** : `npx tsc --noEmit`, `npm test`, `cargo test -p fixit-core`, `cargo clippy -p fixit-core --all-targets`. Ne rien pousser si un test échoue : corriger d'abord.
5. **Enregistrer et pousser** directement sur `main` (pas de branche, pas de pull request) : commit court en français, `git pull --rebase origin main`, `git push`. Pousser à chaque demande terminée, par petits commits, pour éviter les conflits.
6. **Conflit au rebase** : le résoudre en gardant le travail des autres, sans jamais écraser. En cas de doute, expliquer simplement la situation à la personne.
7. **Publier une version** quand la personne le demande (« publie la version X ») : suivre `docs/releasing.md` (numéro de version cohérent, `CHANGELOG.md`, tests verts, `npx tauri build --no-bundle`, puis `gh release create` avec l'asset `Fixit.exe` et les notes tirées du CHANGELOG ; écrire « non signé » en gras tant qu'aucune signature n'est configurée). Si un critère de la liste n'est pas satisfait, publier une préversion et l'expliquer. Ne publier que sur demande explicite.
8. **Rendre compte simplement** à la fin : ce qui a changé, ce qui a été poussé, ce qui n'a pas pu être vérifié (par exemple l'interface graphique, jamais cliquée sur un vrai poste).

Aucun `git push --force`, aucune réécriture d'historique, aucune suppression de branche ou de release, même si la personne le demande à la légère : expliquer le risque et demander confirmation.

## Règle à ne jamais oublier : `docs/catalogue.json`

`docs/catalogue.json` est le registre que lit le skill de support à distance (voir `docs/telecommande.md`). Il est **généré** : après tout changement d'une action, d'un préréglage, d'une fiche, d'un paramètre, d'un détecteur ou d'une option de la ligne de commande, le régénérer **avant de commiter** : `cargo run -q -p fixit-core --example exporter_contrat > docs/catalogue.json`. `cargo test -p fixit-core` échoue tant qu'il n'est pas à jour. Penser aussi à `src/demo-donnees.json` (même principe, voir « Architecture »). Si la **forme** du JSON change (champ retiré ou renommé), augmenter `SCHEMA` dans `crates/core/src/contrat.rs` et le dire dans le CHANGELOG.

## Règles absolues

- **Ne jamais lancer de vraie réparation, de vrai nettoyage ni d'action d'optimisation sur la machine de développement.** Utiliser `--simulation`, les tests automatiques, ou le poste de test de l'atelier (demander son accès au propriétaire du dépôt, ne jamais écrire d'adresse, de clé ni de mot de passe dans le dépôt).
- **Aucune action destructive dans les tests automatiques** : tout passe par `SystemeSimule` et `ExecuteurSimulation`.
- **Aucun secret** (mot de passe, clé Wi-Fi, jeton, nom de client) dans le journal, l'historique, les fiches, les captures ou les commits.
- Windows Update n'est jamais bloqué, Defender et le pare-feu ne sont jamais coupés, les services critiques ne sont jamais désactivés.
- Tout texte visible est en français correct, avec accents.
- Pas de `git push --force` sur `main`, pas de réécriture d'historique, pas de suppression de branche ou de release (voir « Mode de travail »).

## Commandes

```powershell
npm install
npm run web                      # interface seule dans un navigateur ; /?demo pour des données fictives
npm test                         # vitest
npx tsc --noEmit                 # typage
cargo test -p fixit-core         # logique (106 tests)
cargo clippy -p fixit-core --all-targets
npm run tauri build -- --no-bundle   # target\release\fixit.exe
```

`npm run dev` exige un terminal administrateur. Les exécutables de test de la coque `src-tauri` sont désactivés (le manifeste administrateur empêche de les lancer) : toute la logique testable est dans `crates/core`.

## Architecture

- `crates/core` : logique pure. `catalogue.rs` (actions, données), `action.rs`, `moteur.rs` (garde-fous dans l'ordre : journal, paramètres, version de Windows code 6, droits admin 5, poste géré 4, confirmation, prérequis, point de restauration 3, commandes), `executeur.rs`, `problemes.rs` (fiches et détecteurs), `secours.rs` (scripts WinRE ; mode atelier : `Demande.mode_atelier`, levé seulement par `versions::contournable`), `cli.rs`, `contrat.rs` (sorties `--json` et `catalogue.json`), `diagnostic.rs`, `decodage.rs`.
- Le cœur lit le système par `Systeme` et agit par `Executeur` ; chacun a une version réelle et une version simulée pour les tests.
- Une action est une **donnée** (identifiant, libellé, risque, commandes, paramètres), pas du code.
- `crates/core/data/versions-windows.json` et `problemes-connus.json` : règles de versions et fiches, embarquées dans l'exe.
- `src-tauri` : coque (commandes Tauri, mode console, manifeste). `src` : interface ; `demo.ts` + `demo-donnees.json` servent le mode démonstration (dev uniquement). `catalogue_atelier.rs` (outils lecture seule, démarrage, Secure Boot) et `preregalages.rs` (enchaînements en données) complètent le catalogue ; `src/bilan.ts` produit le bilan d'intervention. Après avoir changé le catalogue ou les fiches, régénérer : `cargo run -q -p fixit-core --example exporter_catalogue > src/demo-donnees.json`.
- Codes de retour de la ligne de commande : 0 réussi, 1 étape en échec, 2 option invalide, 3 point de restauration impossible, 4 poste géré, 5 droits administrateur manquants, 6 Windows non pris en charge. L'exe est une application graphique : pour lire le code, `Start-Process -Wait -PassThru`.
- Ligne de commande pilotable par une machine : `--json` (avec `--lister`, `--diagnostic`, `--problemes`, `--version`, ou une action avec `--silencieux`) et `--origine=<texte>` ; contrat dans `docs/telecommande.md`.
- Variables de test : `FIXIT_ALLOW_UNSUPPORTED_OS=1`, `FIXIT_SKIP_RESTORE_POINT=1`, `FIXIT_SECOURS_SIMULATION=1` (scripts de secours).

## Ajouter ou modifier

- **Une action** : l'ajouter dans `catalogue.rs` avec son niveau de risque, un retour arrière si elle change l'état du poste, et `.tolere()` seulement sur les étapes dont l'échec est normal. Une action à paramètres se lance par `--param=nom=valeur` (l'identifiant du paramètre est celui d'`avec_parametre`).
- **Un problème connu** : une fiche dans `problemes-connus.json` (statut `confirme`, `non_confirme` ou `resolu`, KB d'origine `kb_declencheur`, KB de correction `kb_correctif`, sources avec date de consultation), un détecteur (`kb` suffit souvent, sinon une fonction dans `problemes.rs`), des corrections qui existent dans le catalogue, et un test. Ne jamais présenter comme confirmé ce qui ne vient pas de Microsoft ; une fiche fondée sur un résumé de page le dit.
- Détection en lecture seule uniquement (le test `la_detection_ne_lance_que_des_lectures` le vérifie).

## Pièges connus

- Dans les chaînes Rust contenant des chemins Windows, doubler les barres obliques inverses ou utiliser `r#"..."#`. Vérifier à la compilation.
- La sortie des outils Windows est en UTF-8, cp850 ou cp1252 (`chkdsk`) ; voir `decodage.rs`.
- `UsoClient` renvoie parfois un code d'erreur sans gravité. `netsh`, `reg` et `sc` écrivent en cp850.
- `start` (programmes à ouvrir) peut rester bloqué sur une boîte de dialogue si le programme est absent : l'exécuteur limite l'attente à 15 s.
- Le niveau de risque `Moyen` et au-delà exige une confirmation ; certaines actions demandent un point de restauration (`avec_point_restauration`).

## Livrer

Version cohérente dans `package.json`, `Cargo.toml` (workspace), `src-tauri/tauri.conf.json` et `package-lock.json`. Mettre à jour `CHANGELOG.md` (français, avec une section « Corrigé » et « Problèmes connus ajoutés » quand c'est le cas). Vérifier `npx tsc --noEmit`, `npm test`, `cargo test -p fixit-core`, clippy, puis construire l'exe. La publication (asset `Fixit.exe`, nom stable, signé par `scripts/signer.ps1` quand la configuration existe) est décrite dans `docs/releasing.md` ; elle se fait sur demande explicite de la personne (voir « Mode de travail »).

## Style

Commits en français, à l'impératif ou au passé simple et factuels. Pas de dépendance ajoutée sans raison ; aucune dépendance à un service en ligne (l'application ne fait aucun appel réseau de mise à jour).
