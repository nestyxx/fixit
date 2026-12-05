# Publier une version de Fixit

Fixit n'a **pas de mise à jour automatique** et ne fait aucun appel réseau pour connaître sa version. L'utilisateur télécharge `Fixit.exe` depuis la page des versions. Le nom du fichier publié reste **toujours `Fixit.exe`**, pour que le lien `https://github.com/nestyxx/fixit/releases/latest/download/Fixit.exe` fonctionne.

## Éléments

| Élément | Emplacement |
|---|---|
| Signature de code (SmartScreen) | `scripts/signer.ps1` : Azure Artifact Signing via signtool. Configuration **hors dépôt** (`_secrets/azure-signing.json`, `.env`) ; sans elle, l'exécutable reste non signé. |
| Script de publication | `_deploy/publier_fixit.py`, **hors dépôt** (à côté du dépôt) : compile, signe si possible, calcule l'empreinte, crée la release avec `gh release create`. |
| Compilation d'essai | workflow manuel « Build Fixit.exe (test, non signé) » (onglet Actions) |
| Secrets | jamais dans le dépôt (`_secrets/` et `_deploy/` sont dans `.gitignore`) |

## Liste de contrôle

1. Même numéro de version dans `package.json`, `Cargo.toml` (`[workspace.package]`) et `src-tauri/tauri.conf.json`.
2. `CHANGELOG.md` : section `## [X.Y.Z]` rédigée ; README, CONTRIBUTING, SECURITY, THIRD-PARTY-NOTICES à jour ; aucun nom de client ni donnée personnelle.
3. Captures du README faites avec le mode démonstration (données fictives), relues.
4. Verts : `npx tsc`, `npm test`, `cargo test -p fixit-core`, `cargo clippy --workspace --all-targets -- -D warnings`.
5. `npx tauri build --no-bundle` produit `target\release\fixit.exe`. Vérifier : un seul fichier ; aucune DLL voisine ; le manifeste contient `requireAdministrator` ; le journal est `C:\fixit-log.txt`.
6. Ouvrir `Fixit.exe` **sur une machine virtuelle Windows 11** : l'invite UAC apparaît, l'interface s'affiche, la simulation fonctionne. Faire la `Checklist-de-test.md`.
7. Signer si la configuration existe ; sinon écrire en gras dans les notes : **non signé : SmartScreen peut avertir**.
8. Publier : `python _deploy/publier_fixit.py` (ou `gh release create vX.Y.Z Fixit.exe --notes-file notes.md`). Les notes viennent de la section du CHANGELOG. Joindre aussi `docs/catalogue.json` comme fichier `catalogue.json` (le script de publication le fait) : régénérer d'abord le registre avec `cargo run -q -p fixit-core --example exporter_contrat > docs/catalogue.json` (le test de fraîcheur échoue sinon).
9. Si un critère n'est pas satisfait, publier une **préversion** (`vX.Y.Z-beta.1`, marquée « pre-release ») et l'expliquer dans les notes.
10. Vérifier le lien de téléchargement direct de la dernière version.

## Règles

- Jamais de `git push --force` sur `main`, de suppression de release ou de réécriture de l'historique.
- Jamais de clé, jeton ou mot de passe dans un commit, un journal ou une note de release.
