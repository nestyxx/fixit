# Checklist de test manuelle (machine virtuelle Windows 11)

À faire **sur une machine virtuelle** (instantané avant de commencer) : jamais sur un poste de production. Les tests automatiques ne lancent aucune vraie réparation ; cette liste est le seul endroit où elles tournent pour de vrai. Cochez au fur et à mesure et notez les écarts.

Prérequis : Windows 11 25H2 ou plus récent, session administrateur, `Fixit.exe` copié sur la VM.

## 1. Lancement

- [ ] Double-clic : l'invite UAC s'affiche, puis la fenêtre s'ouvre (barre de titre intégrée, boutons réduire/agrandir/fermer).
- [ ] L'accueil indique « pris en charge » avec la bonne version de Windows.
- [ ] Le thème (auto, clair, sombre) change et se souvient du choix.
- [ ] `C:\fixit-log.txt` existe et contient une ligne `DEMARRAGE` avec votre session et le nom du poste.
- [ ] Aucun fichier à côté de `Fixit.exe` n'a été créé (hors `C:\fixit-log.txt` et `C:\ProgramData\Fixit\historique.jsonl`).

## 2. Diagnostic (lecture seule)

- [ ] « Lancer le diagnostic » remplit toutes les rubriques, sans erreur affichée.
- [ ] « Copier » et « Enregistrer » produisent un texte lisible, sans mot de passe ni clé.

## 3. Simulation

- [ ] Réparation → « Réparation complète » avec **Simulation** cochée : chaque commande est décrite, rien ne s'exécute (aucun `sfc` ni `DISM` dans le Gestionnaire des tâches).
- [ ] L'entrée apparaît dans l'Historique avec la mention « (simulation) ».

## 4. Actions sans risque (par ordre de prudence)

- [ ] Réparations rapides → Resynchroniser l'heure, Vérifier la base WMI, Analyser le disque sans redémarrage.
- [ ] Outils → Lister les cartes réseau, Lister les disques (diskpart).
- [ ] Nettoyage → Fichiers temporaires : l'espace libre augmente, rien d'autre n'est touché.
- [ ] Bouton **Annuler l'action** pendant une commande longue : la commande s'arrête, l'historique dit « Annulé ».

## 5. Réparation

- [ ] Réparation basique : SFC, DISM ScanHealth et CheckHealth se terminent, la sortie défile en direct, la barre de progression avance.
- [ ] Réparer Windows Update : un point de restauration est créé (vérifier dans « Restauration du système »), les dossiers `SoftwareDistribution` et `catroot2` sont renommés (`.old`), le service redémarre, la recherche de mises à jour fonctionne ensuite.

## 6. Garde-fous

- [ ] Une action à risque moyen ou plus n'est lançable qu'après avoir coché la confirmation.
- [ ] Sans protection du système activée, le point de restauration est tout de même créé (ou l'action est refusée avec un message clair, code 3).
- [ ] Optimisation → Débloat sur un poste joint à un domaine : refus (code 4), sauf avec « Forcer ». *(Si vous n'avez pas de VM de domaine, sautez ce test et notez-le.)*
- [ ] Outils → MBR vers GPT : le bouton reste grisé tant que le texte demandé n'est pas recopié exactement. **Ne convertissez pas un vrai disque.**
- [ ] Rendre `C:\fixit-log.txt` non inscriptible (attribut lecture seule) : une action à risque est refusée ; une action en lecture seule reste possible. Rétablir ensuite.

## 7. Nettoyage et journaux

- [ ] Nettoyage complet : les journaux d'événements **ne sont pas** effacés (Observateur d'événements inchangé).
- [ ] Journaux d'événements, avec confirmation : des `.evtx` sont d'abord enregistrés dans `%ProgramData%\Fixit\sauvegardes`, puis les journaux sont vidés.

## 8. Optimisation

- [ ] Services (liste courte) puis « Restaurer les services » : l'état des services revient à celui d'origine.
- [ ] OneDrive (sur un poste de test) : le dossier de l'utilisateur n'est pas supprimé s'il contient des fichiers.
- [ ] Menu contextuel : ancien menu puis retour au nouveau.

## 9. Tâches planifiées

- [ ] Créer la tâche de réparation : Fixit propose d'abord de se copier dans `C:\ProgramData\Fixit` et le dit clairement.
- [ ] `schtasks /query /tn Fixit.AutoRepair` montre une tâche sous SYSTEM qui pointe vers `C:\ProgramData\Fixit\Fixit.exe`.
- [ ] « Supprimer les deux tâches planifiées » les retire.

## 10. Problèmes connus

- [ ] « Analyser tout » : PxHlpa64 « non concerné » sur une VM propre ; 0xc0000001 « non vérifiable ».
- [ ] Enregistrer le script de secours PxHlpa64 : le fichier `.cmd` s'ouvre dans le Bloc-notes, en texte simple, sans accent.
- [ ] Créer un faux `PxHlpa64.sys` (copie d'un petit fichier dans `C:\Windows\System32\drivers`, **sur la VM seulement**) : la fiche passe « à risque » si la version du pilote est insuffisante ; « Renommer le pilote en .old » demande une confirmation forte, crée un point de restauration ; « Remettre le pilote en place » annule.
- [ ] Script de secours depuis WinRE (clé USB, démarrage de la VM en récupération) : il liste les lecteurs, demande une confirmation avant chaque commande, écrit son compte rendu sur la clé. Tester d'abord avec `set FIXIT_SECOURS_SIMULATION=1`.

## 11. Historique et journal

- [ ] L'Historique liste chaque exécution, le détail montre la sortie complète, l'export donne un texte.
- [ ] « Ouvrir le fichier journal » ouvre `C:\fixit-log.txt` ; chaque commande y figure avec son code de retour.
- [ ] La clé Wi-Fi affichée par Outils → Wi-Fi n'apparaît **ni dans le journal ni dans l'Historique**.
- [ ] Si `C:\@Arobase-Fixit.log` existe, l'Historique le signale sans le supprimer.

## 12. Ligne de commande

Dans une invite de commandes **administrateur** :

- [ ] `Fixit.exe --aide` affiche l'aide dans la console (accents corrects).
- [ ] `Fixit.exe --diagnostic` affiche le diagnostic.
- [ ] `Fixit.exe --reparer --simulation --silencieux` ; `echo %errorlevel%` affiche 0.
- [ ] `Fixit.exe --nimportequoi` : message d'erreur, code 2.
- [ ] Dans une invite **non** administrateur : le programme redemande l'élévation (UAC) avant de commencer.
- [ ] Version de Windows non prise en charge (VM Windows 10) : refus, code 6.

## 13. Fin

- [ ] Rien d'inattendu dans l'Observateur d'événements (journal Application) venant de Fixit.
- [ ] Restaurer l'instantané de la VM.

Notez les écarts dans un ticket en joignant les dernières lignes de `C:\fixit-log.txt` (sans nom de client).
