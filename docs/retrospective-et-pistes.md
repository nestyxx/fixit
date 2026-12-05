# Rétrospective et pistes d'amélioration (5 décembre 2026)

Relecture du code de la version 2.1.2 comme si elle venait de quelqu'un d'autre, puis idées pour un outil d'atelier de dépannage (MSP). Les pistes sont des propositions, rien n'est engagé. Les faits sur Microsoft marqués « à vérifier » doivent être recoupés avant toute fiche.

## Ce qui ne me satisfait pas dans l'existant

1. **Le catalogue d'actions est écrit en Rust** (`catalogue.rs`, 700 lignes). Ajouter une action oblige à toucher au Rust et à recompiler, alors que les fiches de problèmes sont déjà des données JSON. Passer le catalogue en JSON embarqué permettrait à chacun d'ajouter une action sans connaître Rust.
2. **Les tests ne couvrent que le simulé.** Les 106 tests Rust et les 13 tests de l'interface n'exécutent jamais Windows. Aucun test d'interface de bout en bout. Une tâche CI sur un exécuteur Windows pourrait au moins lancer les commandes en lecture seule (`--lister`, `--diagnostic`, `--problemes`).
3. **Les détecteurs de problèmes connus sont surtout des comparaisons de KB.** C'est fiable pour dire « le correctif est installé », moins pour dire « le poste est touché ». Plusieurs fiches reposent sur un résumé de page Microsoft et doivent être recoupées.
4. **Le refus pour version de Windows non maintenue est brutal dans l'interface.** En ligne de commande il existe `--forcer` ; dans la fenêtre, seul le message de refus apparaît, et il a dérouté pendant les tests visuels. Un atelier reçoit justement des postes en version ancienne : il faudrait un interrupteur explicite et visible (« Mode atelier : agir quand même »), avec avertissement, au lieu d'une variable d'environnement.
5. **Bruit dans les sorties** : `chkdsk /scan` écrit des centaines de lignes de progression dans le journal et dans l'écran de résultat.
6. **Pas de sortie lisible par une machine** (`--json`) : les codes de retour suffisent pour un script, pas pour un outil de supervision.
7. **Actions longues sans repère de durée** : DISM a pris 54 minutes ; l'écran montre l'étape mais pas le temps écoulé ni une durée habituelle.
8. **Jamais exécutés en réel** : conversion MBR vers GPT, Microsoft 365, PowerToys, Wi-Fi (pas de carte sur le poste de test), scripts de secours WinRE.

## Pistes pour un outil d'atelier

Classées par intérêt pour un atelier, avec l'effort estimé.

| # | Idée | Pourquoi | Effort |
|---|---|---|---|
| 1 | **Bilan d'intervention avant / après** : diagnostic avant, actions faites, diagnostic après (espace libéré, mises à jour, erreurs), exportable en texte ou HTML pour le ticket, sans nom de client | Ce que l'atelier remet ou colle dans le ticket ; aucun outil gratuit ne le fait proprement | moyen |
| 2 | **Programmes au démarrage et temps de démarrage** : liste, impact, désactivation réversible ; durée de démarrage lue dans le journal Diagnostics-Performance (événement 100) | « Le PC est lent » est la demande n° 1 ; c'est la fonction phare de CCleaner et d'Autoruns | moyen |
| 3 | **Préréglages d'atelier** : « Poste lent », « Après virus », « Avant restitution », qui enchaînent des actions en un clic, définis en JSON | Gain de temps réel, et chaque atelier règle les siens | faible |
| 4 | **Gros fichiers et dossiers (top 20)**, taille de `Windows.old`, caches OneDrive, Teams, Outlook | Les « disque plein » sont fréquents ; lecture seule, donc sans risque | faible |
| 5 | **Santé matérielle détaillée** : usure du SSD, secteurs réalloués (compteurs de fiabilité), rapport de batterie (`powercfg /batteryreport`) | Justifie un devis de remplacement avec des chiffres | faible |
| 6 | **Pack de fiches externe, facultatif** : un fichier `problemes-connus.json` placé à côté de l'exe est lu à la place de la version embarquée | Tient la règle « aucun appel réseau » tout en mettant les fiches à jour chaque mois sans republier ; l'atelier le diffuse par Teams ou clé USB | faible |
| 7 | **Contrôle Secure Boot et certificats** : état de Secure Boot, TPM, présence des certificats 2023. Les certificats Microsoft de 2011 arrivent à expiration en 2026 (à vérifier sur les pages Microsoft avant toute fiche) | Sujet d'actualité pour les ateliers, détectable en lecture seule | moyen |
| 8 | **Applications de bureau courantes** : réparation rapide d'Office, vidage du cache Teams, reconstruction de l'index de recherche Windows, analyse Defender hors ligne (`Start-MpWDOSScan`), réinitialisation du profil Outlook | Ce qui revient chaque semaine à l'atelier | moyen |
| 9 | **Audit en lecture seule des postes Windows 10** : prêt pour Windows 11 ou non, fin de maintenance, sans rien modifier (aujourd'hui l'outil refuse Windows 10 en bloc) | Les ateliers font encore des audits de migration ; le diagnostic seul ne présente aucun risque | moyen |
| 10 | **Sortie `--json` et dépôt du journal** vers un dossier réseau (option), pour la supervision | Utile dès qu'il y a un outil de supervision, pas avant | moyen |

## Ordre que je proposerais

1. Corriger le refus de version dans l'interface (point 4 ci-dessus) : c'est ce que les tests réels vont rencontrer en premier.
2. Bilan avant / après (idée 1), puis préréglages (idée 3) : ils se construisent sur l'existant et se voient tout de suite.
3. Gros fichiers (4) et santé matérielle (5) : lecture seule, rapides à faire.
4. Pack de fiches externe (6) avant les fiches de 2027, pour ne pas republier l'exe à chaque mise à jour.
5. Catalogue en JSON et CI Windows, avant que l'équipe à trois n'ajoute beaucoup d'actions.

## Outils de comparaison à regarder avant de décider

Tron (script de nettoyage complet), WinUtil de Chris Titus (réglages et installation), O&O ShutUp10++ (vie privée), Autoruns de Sysinternals (démarrage), AdwCleaner de Malwarebytes (logiciels indésirables), CrystalDiskInfo (santé des disques), les scripts des plateformes de supervision (Atera, NinjaOne, Datto). Je les connais de mémoire : un coup d'œil sur leurs pages actuelles s'impose avant de copier une fonction.
