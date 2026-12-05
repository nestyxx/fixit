/** Logique d'affichage pure (sans React), testée avec vitest. */
import type { Action, EtatConstat, Execution, Fiche, Risque, Statut, StatutFiche } from "./types";

export const RISQUES: Record<Risque, { libelle: string; classe: string }> = {
  lecture: { libelle: "Lecture seule", classe: "" },
  faible: { libelle: "Risque faible", classe: "badge-ok" },
  moyen: { libelle: "Risque moyen", classe: "badge-attente" },
  eleve: { libelle: "Risque élevé", classe: "badge-erreur" },
};

export const STATUTS: Record<Statut, { libelle: string; classe: string }> = {
  reussi: { libelle: "Réussi", classe: "badge-ok" },
  echec: { libelle: "Échec", classe: "badge-erreur" },
  annule: { libelle: "Annulé", classe: "badge-attente" },
  refuse: { libelle: "Refusé", classe: "badge-erreur" },
};

export const ETATS_CONSTAT: Record<EtatConstat, { libelle: string; classe: string }> = {
  a_risque: { libelle: "À risque", classe: "badge-erreur" },
  non_concerne: { libelle: "Non concerné", classe: "badge-ok" },
  corrige: { libelle: "Corrigé", classe: "badge-ok" },
  non_verifiable: { libelle: "Non vérifiable", classe: "badge-attente" },
};

export const STATUTS_FICHE: Record<StatutFiche, { libelle: string; classe: string }> = {
  confirme: { libelle: "Confirmé par Microsoft", classe: "badge-ok" },
  non_confirme: { libelle: "Non confirmé", classe: "badge-attente" },
  resolu: { libelle: "Résolu", classe: "badge-ok" },
};

const SYMPTOMES: Record<string, string> = {
  ne_demarre_plus: "Ne démarre plus",
  boucle_redemarrage: "Boucle de redémarrage",
  ecran_recuperation: "Écran de récupération",
  mise_a_jour_echouee: "Mise à jour échouée",
  windows_update: "Windows Update",
  reseau: "Réseau",
  impression: "Impression",
  lenteur: "Lenteur",
  ecran_noir: "Écran noir",
  affichage: "Affichage",
  audio: "Audio",
  bureau_a_distance: "Bureau à distance",
  compte_microsoft: "Compte Microsoft",
  messagerie: "Messagerie",
  domaine: "Domaine",
  connexion: "Connexion",
  secure_boot: "Secure Boot",
  demarrage_securise: "Démarrage sécurisé",
};

/** Libellé lisible d'une étiquette de symptôme (à défaut, l'étiquette mise en forme). */
export function libelleSymptome(s: string): string {
  return SYMPTOMES[s] ?? s.replace(/_/g, " ").replace(/^./, (c) => c.toUpperCase());
}

export interface GroupeActions {
  groupe: string;
  actions: Action[];
}

/** Regroupe les actions d'une famille par sous-titre, dans l'ordre du catalogue. */
export function grouper(actions: Action[], famille: Action["famille"]): GroupeActions[] {
  const res: GroupeActions[] = [];
  for (const a of actions) {
    if (a.famille !== famille) continue;
    let g = res.find((x) => x.groupe === a.groupe);
    if (!g) res.push((g = { groupe: a.groupe, actions: [] }));
    g.actions.push(a);
  }
  return res;
}

/** Une action demande-t-elle une confirmation avant de partir ? (risque moyen et au-delà, ou confirmation forte) */
export function exigeConfirmation(a: Action): boolean {
  return a.risque === "moyen" || a.risque === "eleve" || a.confirmation_forte !== null;
}

/** Identifiants des paramètres obligatoires encore vides. */
export function parametresManquants(a: Action, valeurs: Record<string, string>): string[] {
  return a.parametres.filter((p) => p.obligatoire && !(valeurs[p.id] ?? "").trim()).map((p) => p.id);
}

/** La confirmation forte doit être recopiée telle quelle (aux espaces de bord près). */
export function confirmationForteValide(a: Action, saisie: string): boolean {
  return a.confirmation_forte === null || saisie.trim() === a.confirmation_forte.trim();
}

export function formaterDuree(ms: number): string {
  if (ms < 1000) return `${ms} ms`;
  const s = Math.round(ms / 1000);
  if (s < 60) return `${s} s`;
  return `${Math.floor(s / 60)} min ${String(s % 60).padStart(2, "0")} s`;
}

export function formaterDate(secs: number): string {
  return new Date(secs * 1000).toLocaleString("fr-FR", { day: "2-digit", month: "2-digit", year: "2-digit", hour: "2-digit", minute: "2-digit" });
}

/** Filtre de l'historique : texte libre (libellé, identifiant, utilisateur) et statut. */
export function filtrerHistorique(liste: Execution[], texte: string, statut: Statut | "tous"): Execution[] {
  const t = texte.trim().toLowerCase();
  return liste.filter((e) => (statut === "tous" || e.statut === statut) && (!t || `${e.libelle} ${e.action_id} ${e.utilisateur}`.toLowerCase().includes(t)));
}

/** Export texte de l'historique, pour un ticket. La sortie complète n'est pas incluse (elle est dans le journal). */
export function exporterHistorique(liste: Execution[]): string {
  return liste
    .map((e) => `${formaterDate(e.debut)} | ${e.utilisateur} | ${e.libelle} (${e.action_id}) | ${STATUTS[e.statut].libelle}${e.simulation ? " (simulation)" : ""} | code ${e.code} | ${formaterDuree(e.duree_ms)}`)
    .join("\n");
}

/** Symptômes présents dans le catalogue, triés par libellé (pour les filtres). */
export function symptomesDisponibles(fiches: Fiche[]): string[] {
  return [...new Set(fiches.flatMap((f) => f.symptomes))].sort((a, b) => libelleSymptome(a).localeCompare(libelleSymptome(b), "fr"));
}

/** Fiches correspondant à tous les symptômes cochés (aucun coché : toutes). */
export function filtrerFiches(fiches: Fiche[], symptomes: string[], texte: string): Fiche[] {
  const t = texte.trim().toLowerCase();
  return fiches.filter((f) => symptomes.every((s) => f.symptomes.includes(s)) && (!t || `${f.titre} ${f.resume} ${f.kb_declencheur.join(" ")}`.toLowerCase().includes(t)));
}

/** Message d'accueil selon le verdict sur la version de Windows. */
export function messageVerdict(v: { etat: string; version?: string; avertissement?: string | null; raison?: string }): { ton: "ok" | "erreur" | "info"; texte: string } {
  if (v.etat === "refuse") return { ton: "erreur", texte: v.raison ?? "Cette version de Windows n'est pas prise en charge." };
  if (v.etat === "ignore") return { ton: "info", texte: "Contrôle de la version de Windows ignoré (mode test)." };
  return { ton: "ok", texte: `${v.version ?? "Windows 11"} : pris en charge.${v.avertissement ? " " + v.avertissement : ""}` };
}
