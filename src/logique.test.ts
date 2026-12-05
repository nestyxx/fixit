import { describe, expect, it } from "vitest";
import donnees from "./demo-donnees.json";
import { confirmationForteValide, exigeConfirmation, exporterHistorique, filtrerFiches, filtrerHistorique, formaterDuree, grouper, libelleSymptome, messageVerdict, parametresManquants, symptomesDisponibles } from "./logique";
import type { Action, Execution, Fiche } from "./types";

const actions = donnees.actions as unknown as Action[];
const fiches = donnees.fiches as unknown as Fiche[];
const action = (id: string) => actions.find((a) => a.id === id)!;

const exec = (p: Partial<Execution>): Execution => ({ id: 1, debut: 1_700_000_000, action_id: "x", libelle: "Action x", statut: "reussi", code: 0, duree_ms: 1500, simulation: false, utilisateur: "u@p", version_fixit: "2.0.0", sortie: "", ...p });

describe("catalogue (données du cœur Rust)", () => {
  it("contient les cinq familles", () => {
    for (const f of ["reparation", "nettoyage", "optimisation", "rapides", "outils"] as const) expect(grouper(actions, f).length).toBeGreaterThan(0);
  });
  it("regroupe sans perdre d'action", () => {
    const total = (["reparation", "nettoyage", "optimisation", "rapides", "outils"] as const).flatMap((f) => grouper(actions, f)).reduce((n, g) => n + g.actions.length, 0);
    expect(total).toBe(actions.length);
  });
  it("les actions à risque élevé exigent une confirmation", () => {
    for (const a of actions.filter((x) => x.risque === "eleve")) expect(exigeConfirmation(a)).toBe(true);
  });
  it("la conversion MBR vers GPT exige un texte recopié", () => {
    const a = actions.find((x) => x.confirmation_forte);
    expect(a).toBeDefined();
    expect(confirmationForteValide(a!, "")).toBe(false);
    expect(confirmationForteValide(a!, `  ${a!.confirmation_forte}  `)).toBe(true);
  });
  it("les paramètres obligatoires manquants sont signalés", () => {
    const a = actions.find((x) => x.parametres.some((p) => p.obligatoire))!;
    const id = a.parametres.find((p) => p.obligatoire)!.id;
    expect(parametresManquants(a, {})).toContain(id);
    expect(parametresManquants(a, { [id]: "valeur" })).not.toContain(id);
  });
  it("les raccourcis de l'accueil existent", () => {
    expect(action("reparation.basique")).toBeDefined();
    expect(action("nettoyage.basique")).toBeDefined();
  });
});

describe("problèmes connus", () => {
  it("filtre par symptôme et par texte", () => {
    expect(filtrerFiches(fiches, [], "")).toHaveLength(fiches.length);
    expect(filtrerFiches(fiches, ["ne_demarre_plus", "boucle_redemarrage"], "").map((f) => f.id)).toEqual(["windows-ne-demarre-plus"]);
    expect(filtrerFiches(fiches, [], "0xc0000001").map((f) => f.id)).toContain("windows-ne-demarre-plus");
    expect(filtrerFiches(fiches, [], "introuvable")).toHaveLength(0);
  });
  it("liste les symptômes avec un libellé lisible", () => {
    const s = symptomesDisponibles(fiches);
    expect(s).toContain("ne_demarre_plus");
    expect(libelleSymptome("ne_demarre_plus")).toBe("Ne démarre plus");
    expect(libelleSymptome("truc_inconnu")).toBe("Truc inconnu");
  });
  it("chaque fiche a au moins une source et un statut", () => {
    for (const f of fiches) {
      expect(f.sources.length).toBeGreaterThan(0);
      expect(["confirme", "non_confirme", "resolu"]).toContain(f.statut);
    }
  });
});

describe("historique", () => {
  const liste = [exec({ id: 1, libelle: "Nettoyage basique" }), exec({ id: 2, libelle: "Réparer le réseau", statut: "echec" }), exec({ id: 3, utilisateur: "marie@PC2" })];
  it("filtre par texte et par statut", () => {
    expect(filtrerHistorique(liste, "réseau", "tous").map((e) => e.id)).toEqual([2]);
    expect(filtrerHistorique(liste, "", "echec").map((e) => e.id)).toEqual([2]);
    expect(filtrerHistorique(liste, "marie", "tous").map((e) => e.id)).toEqual([3]);
  });
  it("exporte une ligne par exécution, sans la sortie complète", () => {
    const t = exporterHistorique([exec({ sortie: "secret de sortie", simulation: true })]);
    expect(t.split("\n")).toHaveLength(1);
    expect(t).toContain("(simulation)");
    expect(t).not.toContain("secret de sortie");
  });
  it("formate les durées", () => {
    expect(formaterDuree(250)).toBe("250 ms");
    expect(formaterDuree(42_000)).toBe("42 s");
    expect(formaterDuree(125_000)).toBe("2 min 05 s");
  });
});

describe("verdict sur Windows", () => {
  it("décrit les trois cas", () => {
    expect(messageVerdict({ etat: "refuse", raison: "Windows 10 n'est pas pris en charge." })).toEqual({ ton: "erreur", texte: "Windows 10 n'est pas pris en charge." });
    expect(messageVerdict({ etat: "ignore" }).ton).toBe("info");
    expect(messageVerdict({ etat: "accepte", version: "Windows 11 25H2", avertissement: null }).texte).toBe("Windows 11 25H2 : pris en charge.");
  });
});
