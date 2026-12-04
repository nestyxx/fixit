import { useEffect, useState, type CSSProperties, type ReactNode } from "react";
import { dansTauri } from "./api";
import { Icone } from "./icone";
import { RISQUES } from "./logique";
import type { Risque } from "./types";

/** Couleur de chaque module (menu, filet d'en-tête) : la palette des autres applications Arobase. */
export const ACCENTS: Record<string, string> = {
  accueil: "#0D9488",
  reparation: "#2563EB",
  nettoyage: "#0D9488",
  optimisation: "#7C3AED",
  rapides: "#D97706",
  outils: "#64748B",
  problemes: "#E11D48",
  historique: "#2563EB",
  apropos: "#64748B",
};

/** En-tête de page collant : titre avec un court filet de la couleur du module, actions à droite. */
export function Titre({ children, module, actions }: { children: ReactNode; module: keyof typeof ACCENTS; actions?: ReactNode }) {
  return (
    <header className="entete-page" style={{ "--accent": ACCENTS[module] } as CSSProperties}>
      <h2>{children}</h2>
      <div className="flex items-center gap-2">{actions}</div>
    </header>
  );
}

/** Groupe de réglages : intitulé et contenu, séparé du suivant par un filet clair. */
export function Groupe({ titre, icone, children }: { titre: string; icone?: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-3 border-b border-slate-100 pb-5 last:border-b-0">
      <h3 className="flex items-center gap-1.5 font-display text-sm font-semibold text-ink">
        {icone && <Icone nom={icone} className="text-[18px] text-slate" />}
        {titre}
      </h3>
      {children}
    </section>
  );
}

export type Avis = { type: "ok" | "erreur"; texte: string } | null;

/** Message en ligne (confirmation ou erreur). */
export function AvisBox({ avis }: { avis: Avis }) {
  if (!avis) return null;
  return (
    <p role="alert" className={`rounded-md p-3 text-sm ${avis.type === "ok" ? "border border-mint-700/40 bg-mint-50 text-ink" : "bg-red-50 text-red-700"}`}>
      {avis.texte}
    </p>
  );
}

export function BadgeRisque({ risque }: { risque: Risque }) {
  const r = RISQUES[risque];
  return <span className={`badge ${r.classe}`}>{r.libelle}</span>;
}

/** Bouton « Copier » avec une courte confirmation. */
export function BoutonCopier({ valeur, libelle = "Copier" }: { valeur: string; libelle?: string }) {
  const [ok, setOk] = useState(false);
  return (
    <button
      type="button"
      className="btn-secondaire btn-petit"
      onClick={() => {
        void navigator.clipboard.writeText(valeur).then(() => {
          setOk(true);
          setTimeout(() => setOk(false), 1500);
        });
      }}
    >
      <Icone nom={ok ? "check" : "content_copy"} className="text-[16px]" />
      {ok ? "Copié" : libelle}
    </button>
  );
}

export function messageErreur(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : "Erreur inconnue";
}

/** Ouvre un lien dans le navigateur du système (plugin opener, restreint par le fichier de capacités). */
export function ouvrirLien(url: string): void {
  if (dansTauri()) void import("@tauri-apps/plugin-opener").then((m) => m.openUrl(url));
  else window.open(url, "_blank", "noopener");
}

/** Appelle `fermer` quand on appuie sur Échap (boîtes de dialogue). */
export function useEchap(actif: boolean, fermer: () => void): void {
  useEffect(() => {
    if (!actif) return;
    const h = (e: KeyboardEvent) => e.key === "Escape" && fermer();
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, [actif, fermer]);
}
