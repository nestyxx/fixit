# Fixit à distance : le contrat lisible par une machine

Ce document décrit ce que Fixit publie pour être piloté sans interface : par un skill Claude connecté en SSH à un poste, ou par un outil de supervision. Il ne change rien à l'usage normal de l'application.

## En bref

1. **`docs/catalogue.json`** (joint à chaque version comme fichier `catalogue.json`) : le registre des actions, des fiches de problèmes connus, des options et des codes de retour. Il décrit ce que **cette version** de Fixit sait faire.
2. **`--json`** sur la ligne de commande : les mêmes données et les résultats sur la sortie standard, un seul document JSON par appel.
3. **`--version --json`** : permet de vérifier que le `Fixit.exe` installé correspond au `catalogue.json` lu.

> **Règle de maintenance.** `docs/catalogue.json` est **généré**. Dès qu'une action, un préréglage, une fiche, un paramètre, un détecteur ou une option change, régénérer le fichier :
>
> ```powershell
> cargo run -q -p fixit-core --example exporter_contrat > docs/catalogue.json
> ```
>
> `cargo test -p fixit-core` échoue tant que le fichier n'est pas à jour (test `le_catalogue_json_du_depot_est_a_jour`). Un changement de la **forme** du JSON (champ retiré ou renommé) augmente `SCHEMA` dans `crates/core/src/contrat.rs` et se note dans le CHANGELOG ; ajouter un champ n'y change rien.

## Commandes

| Commande | Sortie JSON |
|---|---|
| `Fixit.exe --version --json` | `{ "schema", "fixit_version" }` |
| `Fixit.exe --lister --json` | le catalogue complet (même contenu que `catalogue.json`, avec les préréglages d'atelier locaux éventuels) |
| `Fixit.exe --diagnostic --json` | `{ "poste", "utilisateur", "date", "rubriques": [{ "id", "titre", "ok", "texte" }] }` |
| `Fixit.exe --problemes --json` | `{ "resume", "constats": [{ "id", "etat", "resume", "details" }] }` |
| `Fixit.exe --action=<id> [--param=…] --silencieux --json` | `{ "code", "simulation", "origine", "resultats": [{ "action_id", "libelle", "statut", "code", "message", "duree_ms", "execution_id", "sortie" }] }` |
| option invalide | `{ "erreur", "code": 2 }` |

Toutes les sorties portent `schema` et `fixit_version`. Avec `--json`, **aucune question n'est posée** : lancer une action réelle exige `--silencieux` (la simulation peut s'en passer). Le code de retour du processus est inchangé (0 à 6) et reprend le champ `code`.

`--origine=<texte>` (lettres, chiffres, point, tiret, souligné, 40 caractères au plus) inscrit au journal `C:\fixit-log.txt` la ligne « Origine de la demande » et la renvoie dans le JSON. Un skill l'utilise avec `--origine=support` pour que le journal distingue ce qui a été lancé à distance de ce qu'un technicien a cliqué.

## Le catalogue

Chaque action du tableau `actions` contient notamment :

- `id`, `libelle`, `description`, `famille`, `groupe` ;
- `risque` : `lecture`, `faible`, `moyen`, `eleve` ; `lecture_seule` ; `demande_confirmation` ; `confirmation_ecrite` (vrai : l'action ne se lance **pas** avec `--silencieux`, seulement au clavier) ;
- `avertissement`, `point_restauration`, `refuse_si_gere`, `redemarrage_conseille`, `prerequis`, `sortie_sensible` ;
- `parametres` : `id`, `libelle`, `genre`, `obligatoire`, `exemple` (à passer en `--param=id=valeur`) ;
- `etapes` : les libellés des étapes ;
- `commandes` : le script ou le programme exact, **seulement pour les actions en lecture seule**.

Les `fiches` résument les problèmes connus (statut, KB, détecteur, corrections). `detecteurs` liste ceux que Fixit sait appeler.

## Comment s'en servir (règles pour un skill)

1. **Lire** `catalogue.json` de la version voulue, puis `Fixit.exe --version --json` sur le poste : si les versions diffèrent, ne pas supposer qu'une action existe.
2. **Les lectures seules** (`lecture_seule: true`) peuvent être jouées directement en PowerShell à partir de `commandes`, sans rien installer.
3. **Tout ce qui modifie le poste passe par `Fixit.exe --action=<id>`** : garde-fous (version de Windows, poste géré, confirmation, point de restauration), journal et historique restent actifs. Ne jamais rejouer soi-même les commandes d'une réparation.
4. **Ordre** : `--diagnostic --json`, `--problemes --json`, puis `--action=<id> --simulation --silencieux --json`, puis l'action réelle seulement avec l'accord explicite du responsable.
5. **Jamais** `--forcer` (poste géré par un domaine, Entra ID ou Intune) ni `--atelier` (Windows 11 non maintenu) sans décision explicite du responsable.
6. Les actions avec `confirmation_ecrite` ou `sortie_sensible` demandent un technicien présent : ne pas les lancer à distance.
7. Les sorties contiennent le nom du poste et des noms de logiciels, jamais de secret. Résumer plutôt que recopier en entier dans une discussion.

## Récupérer le bon exécutable

`https://github.com/nestyxx/fixit/releases/latest/download/Fixit.exe` (signé) et `…/catalogue.json`. Pour une version précise : `…/releases/download/vX.Y.Z/…`. Le SHA-256 de `Fixit.exe` figure dans les notes de la version.
