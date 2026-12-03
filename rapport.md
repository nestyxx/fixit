# Resultats des tests Fixit

Poste : runnervmadfh8 - Microsoft Windows Server 2025 Datacenter - 2026-12-03 23:07
Tests : 65, echecs : 0

| Id | Test | Statut | Detail |
|---|---|---|---|
| T00 | Execution en administrateur | OK |  |
| S01 | fixit.bat : ASCII uniquement | OK | 0 octets non ASCII |
| S02 | fixit.bat : fins de ligne CRLF | OK | 0 LF seuls |
| S03 | fixit.bat : cadres des menus alignes | OK | longueurs 95,99 |
| S01 | packet_handler.bat : ASCII uniquement | OK | 0 octets non ASCII |
| S02 | packet_handler.bat : fins de ligne CRLF | OK | 0 LF seuls |
| S03 | packet_handler.bat : cadres des menus alignes | OK | longueurs 95 |
| O01 | fixit : controle de version, code attendu 6 | OK | code 6, build 26100 |
| O02 | refus journalise (Windows non pris en charge) | OK |  |
| O03 | packet_handler : meme refus, code 6 | OK | code 6 |
| F01 | fixit -H : aide, code 0 | OK | code 0 |
| F02 | journal @Arobase-Fixit.log cree a la racine | OK | C:\@Arobase-Fixit.log |
| F03 | fixit -Z : option inconnue, code 2 | OK | code 2 |
| F04 | code 2 present dans le journal | OK |  |
| F05 | menus fixit : tous les ecrans s'ouvrent et se ferment | OK | code 0 |
| F06 | choix de menu journalises | OK |  |
| F10 | fixit -C -B -Y : code 0 | OK | code 0 |
| F11 | fichier temporaire temoin supprime | OK | C:\Users\RUNNER~1\AppData\Local\Temp\fixit_test_temoin.txt |
| F12 | actions du nettoyage journalisees | OK |  |
| F20 | fixit -C -F -Y : code 0 | OK | code 0 |
| F21 | journaux d'evenements conserves sans -L | OK | avant 1091, apres 1108 |
| F22 | fixit -C -F -L -Y : code 0 | OK | code 0 |
| F23 | journaux exportes avant effacement (3 fichiers) | OK | 3 fichiers dans C:\ProgramData\Fixit\sauvegardes |
| F40 | menu sans entree : sortie propre (code 1), pas de boucle infinie | OK | code 1 |
| F41 | sortie du menu journalisee | OK |  |
| P05 | packet_handler sans entree : sortie propre (code 1), pas de boucle infinie | OK | code 1 |
| F48 | sous-menu sans entree : pas de boucle infinie | OK | code 1 |
| F42 | menu 4, option 5 : resynchronisation de l'heure lancee | OK |  |
| F43 | menu 4, option 6 : verification WMI lancee | OK |  |
| F44 | menu 4, option 7 : analyse chkdsk /scan lancee | OK | delai depasse (disque lent), commande lancee |
| F45 | menu 4, option 4 : cache des icones reconstruit | OK |  |
| F46 | menu 4, option 3 puis O : file d'impression videe | OK |  |
| F47 | spouleur d'impression de nouveau actif | OK | Running |
| F30 | fixit -R -B -Y termine | OK | code 0 |
| F31 | sortie de sfc et de DISM dans le journal | OK |  |
| F32 | sfc lisible dans le journal (pas de caracteres nuls) | OK |  |
| P01 | packet_handler -H : aide, code 0 | OK | code 0 |
| P02 | packet_handler -Z : option inconnue, code 2 | OK | code 2 |
| P03 | menus packet_handler : tous les ecrans s'ouvrent et se ferment | OK | code 0 |
| P04 | choix de menu packet_handler journalises | OK |  |
| P10 | packet_handler -S -Y : code 0, ou 3 si point de restauration impossible | OK | code 3 |
| P12 | point de restauration journalise | OK |  |
| P13 | refus propre sans point de restauration (code 3, rien modifie) | OK |  |
| P10b | packet_handler -S -Y avec FIXIT_SKIP_RESTORE_POINT=1 : code 0 | OK | code 0 |
| P11 | service Fax desactive | OK |  |
| P20 | packet_handler -X -Y : code 0 | OK | code 0 |
| P21 | SysMain remis en demarrage automatique | OK |  |
| P30 | packet_handler -T -Y : code 0 ou 3 | OK | code 0 |
| P31 | strategie AllowTelemetry = 0 | OK | valeur 0 |
| P40 | packet_handler -U -Y : code 0 | OK | code 0 |
| P41 | service Windows Update present et pas desactive | OK | Manual |
| P50 | packet_handler -D -Y : code 0 ou 3 | OK | code 0 |
| P51 | fonctions grand public desactivees | OK | valeur 1 |
| P52 | Windows Update toujours actif apres -D | OK |  |
| P53 | fichier hosts non modifie par -D | OK |  |
| I01 | Installer-Fixit.bat -Y : code 0 | OK | code 0 |
| I02 | scripts copies dans ProgramData\Fixit | OK | C:\ProgramData\Fixit |
| I03 | deux raccourcis crees sur le Bureau public | OK | C:\Users\Public\Desktop |
| I04 | raccourci marque Executer en tant qu'administrateur | OK |  |
| I05 | le raccourci pointe vers fixit.bat installe | OK | C:\ProgramData\Fixit\fixit.bat |
| I06 | fixit.bat installe fonctionne depuis ProgramData | OK | code 0 |
| I07 | desinstallation : raccourcis et scripts supprimes | OK | code 0 |
| L01 | chaque DEMARRAGE a un FIN | OK | ecart 1 (processus arrete apres delai chkdsk) |
| L02 | journal : utilisateur et poste sur chaque ligne | OK |  |
| L03 | aucune cle Wi-Fi ni mot de passe dans le journal | OK |  |

