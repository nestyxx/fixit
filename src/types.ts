/** Types du JSON échangé avec le cœur Rust (crates/core). Les noms suivent les `serde` côté Rust. */

export type Famille = "reparation" | "nettoyage" | "optimisation" | "rapides" | "outils";
export type Risque = "lecture" | "faible" | "moyen" | "eleve";
export type Statut = "reussi" | "echec" | "annule" | "refuse";

export type GenreParametre = "texte" | "entier" | "ip" | "interface" | "identifiant" | "lecteur" | "dossier";

export interface Parametre {
  id: string;
  libelle: string;
  aide: string;
  genre: GenreParametre;
  obligatoire: boolean;
  exemple: string;
}

export interface Commande {
  libelle: string;
  type: "exe" | "power_shell" | "vider_dossier" | "lancer" | "info";
}

export interface Action {
  id: string;
  famille: Famille;
  groupe: string;
  libelle: string;
  description: string;
  risque: Risque;
  avertissement: string | null;
  confirmation_forte: string | null;
  commandes: Commande[];
  parametres: Parametre[];
  prerequis: "exe_permanent"[];
  point_restauration: boolean;
  refuse_si_gere: boolean;
  redemarrage_conseille: boolean;
  sortie_sensible: boolean;
}

export interface Demande {
  action_id: string;
  parametres: Record<string, string>;
  confirme: boolean;
  confirmation_texte: string | null;
  simulation: boolean;
  forcer: boolean;
  sans_point_restauration: boolean;
  mode_atelier: boolean;
}

export type Evenement =
  | { type: "debut"; action_id: string; libelle: string; total: number; simulation: boolean }
  | { type: "etape"; index: number; total: number; libelle: string }
  | { type: "ligne"; texte: string }
  | { type: "fin"; statut: Statut; code: number };

export interface Resultat {
  statut: Statut;
  code_retour: number;
  message: string;
  duree_ms: number;
  execution_id: number | null;
}

export interface Execution {
  id: number;
  debut: number;
  action_id: string;
  libelle: string;
  statut: Statut;
  code: number;
  duree_ms: number;
  simulation: boolean;
  utilisateur: string;
  version_fixit: string;
  sortie: string;
}

export type Verdict = { etat: "accepte"; version: string; avertissement: string | null } | { etat: "refuse"; raison: string } | { etat: "ignore" };

export interface Infos {
  version: string;
  windows: { build: number; type_produit: number; edition: string } | null;
  verdict: Verdict;
  /** Le mode atelier peut-il lever le refus de version de ce poste ? */
  atelier_possible: boolean;
  utilisateur: string;
  poste: string;
  exe_actuel: string;
  exe_permanent: string;
  copie_permanente: boolean;
  est_copie_permanente: boolean;
  journal: string;
  ancien_journal: boolean;
}

/** D'où viennent les fiches : intégrées à Fixit, pack externe valide, ou pack externe refusé. */
export type OrigineFiches = { type: "embarquees" } | { type: "externe"; chemin: string; nombre: number } | { type: "refusee"; chemin: string; raison: string };

export type StatutFiche = "confirme" | "non_confirme" | "resolu";
export type EtatConstat = "a_risque" | "non_concerne" | "corrige" | "non_verifiable";

export interface Fiche {
  id: string;
  titre: string;
  symptomes: string[];
  resume: string;
  cause: string;
  versions_windows: string[];
  kb_declencheur: string[];
  detecteur: string;
  corrections: { action_id: string; libelle: string }[];
  retour_arriere: string;
  kb_correctif: string[];
  scripts_secours: { id: string; libelle: string }[];
  statut: StatutFiche;
  resolu_par: string | null;
  statut_detail: string;
  date_statut: string;
  sources: { titre: string; url: string; consulte_le: string }[];
  ajoute_le: string;
  version_fixit: string;
}

export interface Constat {
  id: string;
  etat: EtatConstat;
  resume: string;
  details: string[];
}

export interface Analyse {
  constats: Constat[];
  rapport: string;
}

export interface RubriqueDiagnostic {
  id: string;
  titre: string;
  ok: boolean;
  texte: string;
}

export interface Diagnostic {
  rubriques: RubriqueDiagnostic[];
  texte: string;
}
