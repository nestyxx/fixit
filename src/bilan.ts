/**
 * Bilan d'intervention : l'état du poste au début, puis à la fin, avec les actions faites entre les deux.
 * Logique pure (sans React), testée avec vitest. Le texte produit sert au ticket : il ne contient ni nom de client
 * ni donnée personnelle (le nom du poste, déjà dans le diagnostic, est le seul identifiant).
 */
import { formaterDate, formaterDuree, STATUTS } from "./logique";
import type { Execution, RubriqueDiagnostic } from "./types";

/** État enregistré au début de l'intervention. */
export interface Instantane {
  /** Début, en secondes depuis 1970. */
  debut: number;
  poste: string;
  rubriques: RubriqueDiagnostic[];
  /** Plus grand identifiant d'historique au début : seules les actions suivantes figurent au bilan. */
  dernier_id: number;
}

/** Clé de stockage local (propre à ce poste et à cette session Windows ; ne quitte jamais l'ordinateur). */
export const CLE_BILAN = "fixit-bilan-v1";

const nombre = (t: string): number => Number(t.replace(/\s/g, "").replace(",", "."));

/** Go formaté à la française : `134,0 Go`. */
export function formaterGo(n: number): string {
  return `${n.toFixed(1).replace(".", ",")} Go`;
}

/** Espace libre par lecteur, lu dans la rubrique « Espace disque » (`C: 409,9 Go libres sur 464,8 Go (NTFS)`). */
export function espaceLibre(texte: string): Record<string, number> {
  const res: Record<string, number> = {};
  for (const l of texte.split("\n")) {
    const m = /^\s*([A-Za-z]):\s+([\d\s.,]+?)\s+Go libres/.exec(l);
    if (m) res[m[1].toUpperCase()] = nombre(m[2]);
  }
  return res;
}

/** Nombre de mises à jour en attente, lu dans la rubrique du même nom (`null` si illisible). */
export function misesAJourEnAttente(texte: string): number | null {
  if (/^\s*Aucune mise à jour/i.test(texte)) return 0;
  const m = /^\s*(\d+)\s+mise\(s\)/.exec(texte);
  return m ? Number(m[1]) : null;
}

const signe = (n: number) => (n > 0 ? "+" : n < 0 ? "−" : "±");

/** Rubriques comparées mot à mot (les autres, comme la durée d'allumage, changent toujours et n'apprennent rien). */
const COMPAREES = ["windows", "smart", "defender", "pare-feu", "chiffrement", "vbs", "plantages", "reseau", "maj"];

const heure = (secs: number) => new Date(secs * 1000).toLocaleTimeString("fr-FR", { hour: "2-digit", minute: "2-digit" });

/** Texte du bilan, prêt à coller dans un ticket. `fin` : fin de l'intervention, en secondes depuis 1970. */
export function genererBilan(avant: Instantane, apres: RubriqueDiagnostic[], executions: Execution[], fin: number): string {
  const rub = (liste: RubriqueDiagnostic[], id: string) => liste.find((r) => r.id === id)?.texte ?? "";
  const faites = executions.filter((e) => e.id > avant.dernier_id).sort((a, b) => a.debut - b.debut || a.id - b.id);
  const sortie: string[] = [];
  sortie.push("Bilan d'intervention Fixit");
  sortie.push(`Poste : ${avant.poste}`);
  sortie.push(`Début : ${formaterDate(avant.debut)} · Fin : ${formaterDate(fin)} · Durée : ${formaterDuree(Math.max(0, fin - avant.debut) * 1000)}`);
  sortie.push("");
  sortie.push(`Actions réalisées (${faites.length})`);
  if (faites.length === 0) sortie.push("  Aucune action lancée pendant l'intervention.");
  for (const e of faites) {
    sortie.push(`  ${heure(e.debut)}  ${e.libelle} : ${STATUTS[e.statut].libelle}${e.simulation ? " (simulation)" : ""}${e.code !== 0 ? `, code ${e.code}` : ""}, ${formaterDuree(e.duree_ms)}`);
  }
  const reussies = faites.filter((e) => e.statut === "reussi" && !e.simulation).length;
  const echecs = faites.filter((e) => e.statut === "echec").length;
  const refus = faites.filter((e) => e.statut === "refuse").length;
  if (faites.length > 0) sortie.push(`  Réussies : ${reussies} · en échec : ${echecs} · refusées : ${refus} · simulations : ${faites.filter((e) => e.simulation).length}`);

  sortie.push("");
  sortie.push("Évolution du poste");
  const libreAvant = espaceLibre(rub(avant.rubriques, "disques"));
  const libreApres = espaceLibre(rub(apres, "disques"));
  let ligne = false;
  for (const lecteur of Object.keys(libreApres)) {
    if (!(lecteur in libreAvant)) continue;
    const delta = Math.round((libreApres[lecteur] - libreAvant[lecteur]) * 10) / 10;
    sortie.push(`  Espace libre ${lecteur}: ${formaterGo(libreAvant[lecteur])} → ${formaterGo(libreApres[lecteur])} (${signe(delta)}${formaterGo(Math.abs(delta))})`);
    ligne = true;
  }
  const majAvant = misesAJourEnAttente(rub(avant.rubriques, "maj-attente"));
  const majApres = misesAJourEnAttente(rub(apres, "maj-attente"));
  if (majAvant !== null && majApres !== null) {
    sortie.push(`  Mises à jour en attente : ${majAvant} → ${majApres}`);
    ligne = true;
  }
  const inchangees: string[] = [];
  for (const id of COMPAREES) {
    const a = rub(avant.rubriques, id).trim();
    const b = rub(apres, id).trim();
    const titre = apres.find((r) => r.id === id)?.titre ?? avant.rubriques.find((r) => r.id === id)?.titre ?? id;
    if (!a && !b) continue;
    if (a === b) {
      inchangees.push(titre);
      continue;
    }
    sortie.push(`  ${titre} : modifié`);
    sortie.push(`    Avant : ${a.split("\n").join(" / ") || "(vide)"}`);
    sortie.push(`    Après : ${b.split("\n").join(" / ") || "(vide)"}`);
    ligne = true;
  }
  if (inchangees.length) sortie.push(`  Inchangé : ${inchangees.join(", ")}`);
  else if (!ligne) sortie.push("  Aucune différence lisible.");
  return sortie.join("\n");
}
