import { describe, expect, it } from "vitest";
import { espaceLibre, formaterGo, genererBilan, misesAJourEnAttente, type Instantane } from "./bilan";
import type { Execution, RubriqueDiagnostic } from "./types";

const r = (id: string, titre: string, texte: string): RubriqueDiagnostic => ({ id, titre, ok: true, texte });
const exec = (p: Partial<Execution>): Execution => ({ id: 1, debut: 1_700_000_100, action_id: "x", libelle: "Action x", statut: "reussi", code: 0, duree_ms: 1500, simulation: false, utilisateur: "u@p", version_fixit: "2.2.0", sortie: "", ...p });

const AVANT: Instantane = {
  debut: 1_700_000_000,
  poste: "PC-ATELIER-01",
  dernier_id: 10,
  rubriques: [
    r("disques", "Espace disque", "C: 128,4 Go libres sur 475,6 Go (NTFS)\nD: 801,2 Go libres sur 931,5 Go (NTFS)"),
    r("maj-attente", "Mises à jour en attente", "3 mise(s) à jour en attente :\n  - a\n  - b\n  - c"),
    r("defender", "Windows Defender", "Antivirus : True\nSignatures du : 03/12/2026 06:40"),
    r("pare-feu", "Pare-feu", "Public : activé = True"),
    r("demarrage", "Dernier démarrage", "Allumé depuis : 1 jour(s)"),
  ],
};
const APRES = [
  r("disques", "Espace disque", "C: 134,0 Go libres sur 475,6 Go (NTFS)\nD: 801,2 Go libres sur 931,5 Go (NTFS)"),
  r("maj-attente", "Mises à jour en attente", "Aucune mise à jour en attente."),
  r("defender", "Windows Defender", "Antivirus : True\nSignatures du : 05/12/2026 09:00"),
  r("pare-feu", "Pare-feu", "Public : activé = True"),
  r("demarrage", "Dernier démarrage", "Allumé depuis : 2 jour(s)"),
];

describe("lecture des rubriques du diagnostic", () => {
  it("lit l'espace libre de chaque lecteur, virgule ou point", () => {
    expect(espaceLibre("C: 128,4 Go libres sur 475,6 Go (NTFS)\nd: 1 801,2 Go libres sur 931,5 Go (NTFS)")).toEqual({ C: 128.4, D: 1801.2 });
    expect(espaceLibre("C: 409.9 Go libres sur 464.8 Go (NTFS)")).toEqual({ C: 409.9 });
    expect(espaceLibre("rien")).toEqual({});
  });
  it("lit le nombre de mises à jour en attente", () => {
    expect(misesAJourEnAttente("6 mise(s) à jour en attente :\n  - x")).toBe(6);
    expect(misesAJourEnAttente("Aucune mise à jour en attente.")).toBe(0);
    expect(misesAJourEnAttente("erreur PowerShell")).toBeNull();
  });
  it("formate les Go à la française", () => {
    expect(formaterGo(5.6)).toBe("5,6 Go");
  });
});

describe("bilan d'intervention", () => {
  const executions = [
    exec({ id: 9, libelle: "Ancienne action", debut: 1_699_999_000 }),
    exec({ id: 11, libelle: "Nettoyage complet", debut: 1_700_000_200, duree_ms: 96_000 }),
    exec({ id: 12, libelle: "Réparer Windows Update", debut: 1_700_000_300, statut: "echec", code: 1 }),
    exec({ id: 13, libelle: "Nettoyage basique", debut: 1_700_000_400, simulation: true }),
  ];
  const texte = genererBilan(AVANT, APRES, executions, 1_700_000_600);

  it("liste seulement les actions faites pendant l'intervention", () => {
    expect(texte).toContain("Actions réalisées (3)");
    expect(texte).toContain("Nettoyage complet : Réussi");
    expect(texte).toContain("Réparer Windows Update : Échec, code 1");
    expect(texte).toContain("Nettoyage basique : Réussi (simulation)");
    expect(texte).not.toContain("Ancienne action");
    expect(texte).toContain("Réussies : 1 · en échec : 1 · refusées : 0 · simulations : 1");
  });
  it("donne le gain d'espace disque et l'évolution des mises à jour", () => {
    expect(texte).toContain("Espace libre C: 128,4 Go → 134,0 Go (+5,6 Go)");
    expect(texte).toContain("Espace libre D: 801,2 Go → 801,2 Go (±0,0 Go)");
    expect(texte).toContain("Mises à jour en attente : 3 → 0");
  });
  it("signale ce qui a changé et ce qui est resté pareil, sans commenter la durée d'allumage", () => {
    expect(texte).toContain("Windows Defender : modifié");
    expect(texte).toContain("Après : Antivirus : True / Signatures du : 05/12/2026 09:00");
    expect(texte).toContain("Inchangé : Pare-feu");
    expect(texte).not.toContain("Dernier démarrage");
  });
  it("indique le poste et la durée, sans autre donnée", () => {
    expect(texte).toContain("Poste : PC-ATELIER-01");
    expect(texte).toContain("Durée : 10 min 00 s");
  });
  it("dit quand rien n'a été lancé", () => {
    expect(genererBilan(AVANT, APRES, [], 1_700_000_600)).toContain("Aucune action lancée pendant l'intervention.");
  });
  it("une perte d'espace est signée d'un moins", () => {
    const moins = genererBilan(AVANT, [r("disques", "Espace disque", "C: 100,0 Go libres sur 475,6 Go (NTFS)")], [], 1_700_000_600);
    expect(moins).toContain("(−28,4 Go)");
  });
});
