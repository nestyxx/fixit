# Checklist de test

Le code n'a **jamais été exécuté sous Windows**. À faire sur machines virtuelles, avec un instantané avant chaque série.

## Machines de test

| Machine | Rôle |
|---|---|
| A | Windows 11, poste seul, compte local |
| B | Windows 11 24H2 Pro, poste seul (doit etre refuse, code 6) |
| C | Windows 11 joint à un domaine ou à Entra ID (pour tester le garde-fou) |
| D | VM en BIOS legacy avec disque MBR (uniquement pour tester la conversion GPT) |

## fixit.bat

| # | Test | Résultat attendu |
|---|---|---|
| 1 | `fixit.bat` sans droits administrateur | Message d'erreur, code `5` |
| 2 | `fixit.bat -H` | Aide affichée, pas de pause supplémentaire |
| 3 | `fixit.bat -X` | « flag not recognized », aide, code `2` |
| 4 | `fixit.bat -C -B -Y` depuis une console | Aucune question, temp, corbeille, DNS nettoyés, code `0` |
| 5 | Idem, vérifier un fichier créé avant dans le temp d'un **autre** profil | Fichier supprimé |
| 6 | `fixit.bat -C -F -Y` | Journaux d'événements **intacts** (compter les événements Security avant et après) |
| 7 | `fixit.bat -C -F -Y -L` | Fichiers `.evtx` exportés dans `%ProgramData%\FixIt\logs`, puis journaux effacés |
| 8 | `fixit.bat -R -B -Y` | `sfc`, `DISM` Scan et Check exécutés, journal créé, code `0` |
| 9 | Tâche planifiée créée depuis le menu, puis `schtasks /run /tn Fixit.AutoClean` | S'exécute sans fenêtre, journal créé, ne boucle pas |
| 10 | Menu, touche `c`, répondre `N` | Aucune suppression |
| 11 | Menu System Tools option 4 (chkdsk), répondre `Y` puis `N` au redémarrage | Vérification planifiée, pas de redémarrage |
| 12 | Machine D : option 5, taper `N` | **Aucune conversion** |
| 13 | Machine D : option 5, `Y`, un disque valide, puis `N` à la dernière question | Aucune conversion |
| 14 | Locale française : lancer `-C -Y` | Nom du journal correct (`fixit_AAAA-MM-JJ_HH-MM-SS.log`) |
| 15 | Option 7 (optimisation) sur SSD puis sur HDD | TRIM sur SSD, défragmentation sur HDD |
| 15b | Affichage des menus dans une console Windows en français | Textes lisibles, cadres alignés, aucun caractère déformé |
| 15c | Questions oui/non (par exemple le nettoyage) | `O` accepte, `N` refuse, `Y` est ignoré |
| 15d | Option 4 de System Tools (chkdsk) sur Windows en français | La vérification est planifiée sans rester bloquée sur la question de chkdsk |

## packet_handler.bat

| # | Test | Résultat attendu |
|---|---|---|
| 16 | `packet_handler.bat -H` | Aide, code `0` |
| 17 | `packet_handler.bat -S -Y` | Point de restauration créé, 6 services désactivés, `Netlogon` et `BITS` **inchangés** |
| 18 | `packet_handler.bat -S -Y` avec la protection système désactivée | Elle est activée et le point créé |
| 19 | `packet_handler.bat -D -Y` machine A | Applications supprimées, Windows Update et `hosts` **inchangés**, Capture d'écran et Appareil photo conservés |
| 20 | `packet_handler.bat -D -Y` machine C | Refusé, code `4` |
| 21 | `packet_handler.bat -D -Y -FORCE` machine C | S'exécute |
| 22 | Machine préparée avec l'ancienne version : `-U` | `NoAutoUpdate` supprimé, `MusNotification.exe` exécutable, Windows Update fonctionne |
| 23 | Même machine : `-X` | Services restaurés, vérifier avec `sc qc <service>` |
| 24 | Menu Réglages, option 10 | Mot de passe demandé de façon masquée |
| 25 | Menu Packages, option 4 (OneDrive) sur un profil avec fichiers dans `OneDrive` | Dossier **conservé** avec ses fichiers |
| 26 | Menu Packages, option 3 (Office) | Signature vérifiée, outil lancé, fichier supprimé |
| 27 | Menu Packages, option 7 | Page Microsoft Store du codec HEVC (vérifier l'identifiant) |
| 28 | Menu Packages, option 8 | `winget` propose Microsoft 365 Apps (vérifier l'identifiant) |
| 29 | Menu Réglages, option 6 | Chrome et Edge s'ouvrent sans extensions |

## À valider en particulier

- Identifiants : HEVC `9N4WGH0Z6VHQ`, `winget` `Microsoft.Office`.
- Valeurs par défaut restaurées par `-X`, sur Windows 11.
- `UsoClient` sur les versions de Windows des postes cibles.
- Options de `defrag` (`/O /U /V`) sur Windows 11.
- Comportement des codes de retour lancés depuis un RMM.
