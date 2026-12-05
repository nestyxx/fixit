# Contribuer à Fixit

Merci de l'intérêt porté au projet. Pour une évolution importante, ouvrez d'abord un ticket afin d'en discuter.

## Développement

Prérequis : Rust stable, Node 20+, [prérequis Tauri pour Windows](https://tauri.app/start/prerequisites/) (outils C++ de Visual Studio, WebView2).

```powershell
npm install
npm run web                    # interface seule dans un navigateur ; ajouter /?demo pour des données fictives
npm test                       # tests de l'interface (vitest)
npx tsc                        # typage
cargo test -p fixit-core       # tests du cœur
cargo clippy --workspace --all-targets -- -D warnings
npx tauri build --no-bundle    # Fixit.exe dans target\release\fixit.exe
```

`npm run dev` (application complète) exige un terminal **administrateur**, puisque l'exécutable réclame les droits d'administrateur.

**Ne lancez jamais les vraies réparations sur votre machine de développement.** Testez avec la case *Simulation*, avec les tests automatiques, ou sur une machine virtuelle Windows 11 (voir `docs/wiki/Checklist-de-test.md`).

## Structure

| Chemin | Contenu |
|---|---|
| `crates/core` | Toute la logique, testable sans Windows : actions (`action.rs`, `catalogue.rs`), moteur et garde-fous (`moteur.rs`), journal, historique, versions de Windows, problèmes connus, scripts de secours, diagnostic, ligne de commande. |
| `crates/core/data` | `versions-windows.json` (règles de versions) et `problemes-connus.json` (fiches). |
| `src-tauri` | Coque Tauri : commandes appelées par l'interface, mode console, manifeste administrateur. |
| `src` | Interface React / Tailwind 4 ; `demo.ts` sert les données fictives du mode démonstration. |
| `legacy` | Anciens scripts Batch, conservés jusqu'à la parité complète. |
| `docs` | Documentation ; `docs/journal-de-nuit.md` retrace les décisions de la version 2.0. |

Le cœur accède au système par deux interfaces (`Systeme` pour lire, `Executeur` pour agir) : les tests utilisent `SystemeSimule` et `ExecuteurSimulation`, jamais le vrai système.

## Règles

- **Aucune action destructive dans les tests automatiques.** Tout passe par la simulation ou par des réponses système simulées.
- Jamais de mot de passe, de clé Wi-Fi, de jeton ni de nom de client dans le journal, l'historique, les fiches ou les captures. Les données de démonstration sont fictives (`PC-ATELIER-01`, `technicien`).
- Windows Update n'est jamais bloqué, Defender et le pare-feu ne sont jamais coupés, les services critiques ne sont jamais désactivés : le catalogue a des tests qui le vérifient.
- Noms de fichiers et commentaires en français ; un commentaire explique *pourquoi*, pas *quoi*.
- Tests verts (`npx tsc`, `npm test`, `cargo test -p fixit-core`) et clippy sans avertissement avant toute proposition.

## Ajouter une action au catalogue

1. Dans `crates/core/src/catalogue.rs`, ajoutez une `Action::nouvelle(...)` : identifiant `famille.nom`, libellé français, risque honnête, commandes (programme et arguments, pas de ligne de commande libre).
2. Pour un risque moyen ou plus : `.avertit("ce qui change, et comment revenir en arrière")`. Si elle change le système : `.avec_point_restauration()`. Si elle doit être refusée sur un poste géré : `.refuse_poste_gere()`.
3. Les tests du catalogue vérifient les avertissements, l'unicité des identifiants et les règles de sécurité ; ajoutez un test si vous introduisez une nouvelle règle.
4. Régénérez les données de démonstration : `cargo run -q -p fixit-core --example exporter_catalogue > src/demo-donnees.json`.
5. Mentionnez l'action dans `docs/wiki/Analyse-fonctionnalites.md` (problème, commande, source, risque, réversibilité, priorité) et dans le CHANGELOG.

## Ajouter une fiche « Problème connu »

1. **Instruire** : lisez la source officielle (Windows release health, article Microsoft). Relevez versions, KB déclencheuses, symptômes, cause. Notez la date de consultation.
2. **Statut honnête** : `confirme` seulement si l'éditeur le confirme ; sinon `non_confirme` (affiché comme tel dans l'interface) ; `resolu` quand une mise à jour le corrige (avec `resolu_par`).
3. **Détecteur en lecture seule** : ajoutez une fonction `detecter_...` dans `crates/core/src/problemes.rs` et branchez-la dans `detecter`. Elle ne lit que ce que `Systeme` expose (fichier, PowerShell de lecture). Un état `non_verifiable` est préférable à une réponse fausse.
4. **Fiche** : ajoutez l'entrée dans `crates/core/data/problemes-connus.json` (identifiant, titre, symptômes, résumé, cause, versions, KB, détecteur, corrections, retour arrière, statut, sources avec `consulte_le`, `ajoute_le`, `version_fixit`).
5. **Corrections** : actions de `actions_de_correction()` avec leur risque, un point de restauration si elles modifient le système, **et un retour arrière** réel. Pour un poste qui ne démarre plus, ajoutez un script dans `secours.rs` : ASCII seulement, confirmation avant chaque commande, compte rendu sur la clé USB, mode simulation `FIXIT_SECOURS_SIMULATION=1` pour le tester sans risque.
6. **Tests** avec `SystemeSimule` : un cas « à risque », un « non concerné », un « corrigé » (ou « non vérifiable »).
7. Dans le CHANGELOG, ajoutez une ligne sous **Problèmes connus ajoutés**.

## Le registre `docs/catalogue.json`

Ajouter ou modifier une action, un préréglage, une fiche, un paramètre, un détecteur ou une option ? Régénérer le registre lu par le skill de support à distance, puis commiter le fichier avec le reste :

```powershell
cargo run -q -p fixit-core --example exporter_contrat > docs/catalogue.json
```

`cargo test -p fixit-core` échoue tant qu'il n'est pas à jour. Voir `docs/telecommande.md`.

## Fichiers d'atelier facultatifs

- `preregalages.json` : liste d'objets `id` (minuscules, chiffres, tirets), `libelle`, `description`, `actions` (identifiants du catalogue, sans paramètre ni confirmation écrite). Modèle : `crates/core/data/preregalages.json`.
- `problemes-connus.json` : même format que les fiches intégrées ; refusé en entier s'il ne passe pas `valider_pack`.
- Emplacements cherchés : variable `FIXIT_DONNEES_DIR`, dossier de `Fixit.exe`, `C:\ProgramData\Fixit`.
- Un nouveau détecteur s'ajoute dans `problemes.rs` (liste `DETECTEURS` et dispatch dans `detecter`).

## Publier une version

Voir [docs/releasing.md](docs/releasing.md), qui contient la liste de contrôle de publication.
