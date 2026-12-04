# Politique de sécurité

## Conception

- **Droits administrateur** : `Fixit.exe` les demande au lancement (manifeste `requireAdministrator`). Il agit sur le système : traitez-le comme un outil d'administration.
- **Aucun appel réseau de Fixit lui-même** : Fixit ne vérifie pas les mises à jour et n'envoie aucune donnée. Les seules sorties sont les liens (page des versions, Ko-fi) ouverts dans votre navigateur, restreints par les capacités de l'application. Les actions « winget » et « Office » téléchargent par les outils Microsoft, à la demande de l'utilisateur.
- **Pas d'injection** : les actions sont des programmes avec arguments, jamais une ligne passée à un interpréteur ; les valeurs saisies sont validées par type (adresse IP, interface, lecteur, identifiant, dossier) et, dans un script PowerShell, insérées entre apostrophes doublées.
- **Garde-fous** : journal écrit avant l'action ; point de restauration avant les actions qui changent le système ; confirmation explicite ; texte à recopier pour la conversion de disque ; refus sur poste géré ; refus sur une version de Windows non prise en charge.
- **Aucun secret dans le journal ni dans l'historique** : les clés Wi-Fi sont affichées à l'écran mais jamais écrites. Fixit ne demande ni ne stocke aucun mot de passe (le changement de mot de passe ouvre `lusrmgr.msc`).
- **Windows Update n'est jamais bloqué, Defender et le pare-feu ne sont jamais coupés**, et les services critiques ne sont jamais désactivés.
- **Écriture de fichiers** : la commande d'enregistrement de l'interface n'accepte que les extensions `.txt` et `.cmd`.
- **Signature** : selon la release, `Fixit.exe` peut ne pas être signé ; la release l'indique en gras.

## Signaler une vulnérabilité

N'ouvrez pas de ticket public. Utilisez le signalement privé de GitHub (onglet « Security » du dépôt) avec une description et les étapes pour reproduire. N'incluez aucune donnée réelle de client.
