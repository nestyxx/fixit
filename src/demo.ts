import type { Action, Analyse, Demande, Diagnostic, Evenement, Execution, Fiche, Infos, OrigineFiches, Resultat } from "./types";

/**
 * Mode démonstration (`npm run web`, puis `/?demo`) : données fictives pour relire l'interface et réaliser les
 * captures du README. Réservé au développement : le code est retiré de la version finale (aucune donnée de démonstration dans l'exe).
 */
export const demoActif = (): boolean => import.meta.env.DEV && typeof location !== "undefined" && new URLSearchParams(location.search).has("demo");

const ecouteurs = new Set<(e: unknown) => void>();
export function demoEcouter(rappel: (e: unknown) => void): () => void {
  ecouteurs.add(rappel);
  return () => ecouteurs.delete(rappel);
}
const emettre = (e: Evenement) => ecouteurs.forEach((f) => f(e));
const attendre = (ms: number) => new Promise((r) => setTimeout(r, ms));

const maintenant = Math.floor(Date.now() / 1000);
const HISTORIQUE: Execution[] = [
  { id: 8, debut: maintenant - 600, action_id: "reparation.basique", libelle: "Réparation basique", statut: "reussi", code: 0, duree_ms: 412_000, simulation: false, utilisateur: "technicien@PC-ATELIER-01", version_fixit: "2.1.0", sortie: "[1/4] Vérification des fichiers système\nSFC : aucune violation d'intégrité.\n[2/4] DISM CheckHealth\nAucune altération détectée.\n[3/4] chkdsk /scan\nWindows a analysé le système de fichiers : aucun problème.\n[4/4] Réinitialisation du cache DNS\nLe cache de résolution DNS a été vidé." },
  { id: 7, debut: maintenant - 3_600, action_id: "nettoyage.basique", libelle: "Nettoyage basique", statut: "reussi", code: 0, duree_ms: 38_000, simulation: false, utilisateur: "technicien@PC-ATELIER-01", version_fixit: "2.1.0", sortie: "Dossiers temporaires vidés : 1 842 fichiers.\nCorbeille vidée." },
  { id: 6, debut: maintenant - 7_200, action_id: "optimisation.debloat", libelle: "Retirer les applications préinstallées", statut: "refuse", code: 4, duree_ms: 12, simulation: false, utilisateur: "technicien@PC-ATELIER-01", version_fixit: "2.1.0", sortie: "Refusé : ce poste est géré (domaine). Utilisez --forcer si vous savez ce que vous faites." },
  { id: 5, debut: maintenant - 86_400, action_id: "rapide.reseau", libelle: "Réparer le réseau", statut: "reussi", code: 0, duree_ms: 9_000, simulation: false, utilisateur: "technicien@PC-ATELIER-01", version_fixit: "2.1.0", sortie: "Winsock réinitialisé.\nPile TCP/IP réinitialisée.\nUn redémarrage est conseillé." },
  { id: 4, debut: maintenant - 90_000, action_id: "reparation.windows-update", libelle: "Réinitialiser Windows Update", statut: "echec", code: 1, duree_ms: 61_000, simulation: false, utilisateur: "technicien@PC-ATELIER-01", version_fixit: "2.1.0", sortie: "Arrêt du service wuauserv…\nÉchec : accès refusé sur SoftwareDistribution\\Download." },
  { id: 3, debut: maintenant - 172_800, action_id: "nettoyage.complet", libelle: "Nettoyage complet", statut: "reussi", code: 0, duree_ms: 96_000, simulation: true, utilisateur: "technicien@PC-ATELIER-01", version_fixit: "2.1.0", sortie: "[SIMULATION] aucune commande exécutée." },
];

const RUBRIQUES = [
  { id: "windows", titre: "Windows", ok: true, texte: "Microsoft Windows 11 Pro - version 25H2 - build 26200.7019 - édition Professional\nInstallé le : 14/03/2026" },
  { id: "poste", titre: "Poste", ok: true, texte: "Dell Inc. OptiPlex 7020\nMémoire : 16 Go\nBIOS : 1.12.0 (2025-11-04)\nDomaine : WORKGROUP (joint à un domaine : False)" },
  { id: "demarrage", titre: "Dernier démarrage", ok: true, texte: "Dernier démarrage : 03/12/2026 08:12\nAllumé depuis : 1 jour(s)" },
  { id: "disques", titre: "Espace disque", ok: true, texte: "C: 128,4 Go libres sur 475,6 Go (NTFS)\nD: 801,2 Go libres sur 931,5 Go (NTFS)" },
  { id: "smart", titre: "Santé des disques (SMART)", ok: true, texte: "Samsung SSD 980 : Healthy / OK (SSD, 477 Go)" },
  { id: "maj-attente", titre: "Mises à jour en attente", ok: true, texte: "1 mise(s) à jour en attente :\n  - Mise à jour cumulative 2026-11 pour Windows 11" },
  { id: "defender", titre: "Windows Defender", ok: true, texte: "Antivirus : True - protection en temps réel : True\nSignatures du : 03/12/2026 06:40 (version 1.431.220.0)" },
  { id: "pare-feu", titre: "Pare-feu", ok: true, texte: "Domain : activé = True\nPrivate : activé = True\nPublic : activé = True" },
  { id: "chiffrement", titre: "Chiffrement (BitLocker)", ok: true, texte: "C: : protection On, FullyEncrypted" },
  { id: "plantages", titre: "Derniers plantages", ok: true, texte: "Aucun plantage récent dans le journal Système." },
];

async function donnees(): Promise<{ actions: Action[]; fiches: Fiche[] }> {
  return (await import("./demo-donnees.json")).default as unknown as { actions: Action[]; fiches: Fiche[] };
}

export async function demoAppel(commande: string, args?: Record<string, unknown>): Promise<unknown> {
  switch (commande) {
    case "infos":
      return {
        version: "2.3.1",
        windows: { build: 26200, type_produit: 1, edition: "Professional" },
        verdict: { etat: "accepte", version: "Windows 11 25H2", avertissement: null },
        utilisateur: "technicien",
        poste: "PC-ATELIER-01",
        exe_actuel: "C:\\Users\\technicien\\Downloads\\Fixit.exe",
        exe_permanent: "C:\\ProgramData\\Fixit\\Fixit.exe",
        copie_permanente: false,
        est_copie_permanente: false,
        journal: "C:\\fixit-log.txt",
        ancien_journal: true,
        atelier_possible: false,
      } satisfies Infos;
    case "lister_actions":
      return (await donnees()).actions;
    case "problemes_lister":
      return (await donnees()).fiches;
    case "problemes_origine":
      return { type: "embarquees" } satisfies OrigineFiches;
    case "problemes_analyser":
      return {
        constats: [
          { id: "windows-ne-demarre-plus", etat: "non_concerne", resume: "Aucun signe de ce problème sur ce poste (pilote PxHlpa64.sys et rapport de Réparation automatique).", details: ["PxHlpa64.sys : le pilote n'est pas installé."] },
          { id: "maj-0x800f0922-partition-efi", etat: "non_concerne", resume: "Aucun échec 0x800f0922 récent dans le journal Windows Update.", details: [] },
          { id: "ecran-noir-apres-connexion", etat: "corrige", resume: "Le correctif KB5127648 est installé : le problème est corrigé sur ce poste.", details: [] },
          { id: "audio-usb-code-10", etat: "a_risque", resume: "Un périphérique est en erreur « Code 10 » (ne peut pas démarrer).", details: ["Périphérique : Casque USB | code 10 | MEDIA"] },
        ],
        rapport: "Problèmes connus : 1 à risque, 1 corrigé, 2 non concernés.",
      } satisfies Analyse;
    case "diagnostiquer":
      return { rubriques: RUBRIQUES, texte: RUBRIQUES.map((r) => `== ${r.titre} ==\n${r.texte}`).join("\n\n") } satisfies Diagnostic;
    case "historique_lister":
      return HISTORIQUE.map((e) => ({ ...e, sortie: "" }));
    case "historique_detail":
      return HISTORIQUE.find((e) => e.id === args?.id) ?? null;
    case "script_secours":
      return { nom_fichier: `Fixit-secours-${args?.id}.cmd`, contenu: "@echo off\r\nrem Script de secours (démonstration)\r\n" };
    case "executer_action": {
      const d = args?.demande as Demande;
      const a = (await donnees()).actions.find((x) => x.id === d.action_id);
      const etapes = a?.commandes.slice(0, 6) ?? [];
      emettre({ type: "debut", action_id: d.action_id, libelle: a?.libelle ?? d.action_id, total: etapes.length, simulation: d.simulation });
      for (let i = 0; i < etapes.length; i++) {
        emettre({ type: "etape", index: i + 1, total: etapes.length, libelle: etapes[i].libelle });
        await attendre(350);
        emettre({ type: "ligne", texte: d.simulation ? "[SIMULATION] commande non exécutée." : "Opération terminée." });
      }
      emettre({ type: "fin", statut: "reussi", code: 0 });
      return { statut: "reussi", code_retour: 0, message: d.simulation ? "Simulation terminée." : "Action terminée.", duree_ms: etapes.length * 350, execution_id: null } satisfies Resultat;
    }
    default:
      return null;
  }
}
