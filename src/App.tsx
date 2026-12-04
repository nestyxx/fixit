import { useCallback, useEffect, useState, type CSSProperties } from "react";
import { Accueil } from "./accueil";
import { APropos } from "./apropos";
import { appeler } from "./api";
import { BarreTitre } from "./barre-titre";
import { EcranActions } from "./ecran-actions";
import { Historique } from "./historique";
import { Icone } from "./icone";
import { Infobulles } from "./infobulle";
import { Logo } from "./logo";
import { Problemes } from "./problemes";
import { useTheme, type PreferenceTheme } from "./theme";
import type { Action, Famille, Infos } from "./types";
import { ACCENTS } from "./ui";

type Section = "accueil" | "reparation" | "nettoyage" | "optimisation" | "rapides" | "outils" | "problemes" | "historique" | "apropos";

const ENTREES: { id: Section; libelle: string; icone: string }[] = [
  { id: "accueil", libelle: "Accueil", icone: "home" },
  { id: "reparation", libelle: "Réparation", icone: "build" },
  { id: "nettoyage", libelle: "Nettoyage", icone: "cleaning_services" },
  { id: "optimisation", libelle: "Optimisation", icone: "tune" },
  { id: "rapides", libelle: "Réparations rapides", icone: "bolt" },
  { id: "outils", libelle: "Outils", icone: "construction" },
  { id: "problemes", libelle: "Problèmes connus", icone: "bug_report" },
  { id: "historique", libelle: "Historique", icone: "history" },
];

const CLE_MENU = "fixit.menu-reduit";
const THEMES: { id: PreferenceTheme; libelle: string; icone: string }[] = [
  { id: "auto", libelle: "Thème : auto", icone: "brightness_auto" },
  { id: "clair", libelle: "Thème : clair", icone: "light_mode" },
  { id: "sombre", libelle: "Thème : sombre", icone: "dark_mode" },
];

/** Navigation de gauche, construite comme celle de MailBridge : fond gris clair, entrées de 36 px, icône colorée au survol, réductible aux icônes. */
function Navigation({ section, onChoisir, theme, setTheme, infos }: { section: Section; onChoisir: (s: Section) => void; theme: PreferenceTheme; setTheme: (t: PreferenceTheme) => void; infos: Infos | null }) {
  const [reduit, setReduit] = useState(() => {
    try {
      return localStorage.getItem(CLE_MENU) === "1";
    } catch {
      return false;
    }
  });
  const basculer = () => {
    setReduit(!reduit);
    try {
      localStorage.setItem(CLE_MENU, reduit ? "0" : "1");
    } catch {
      /* stockage indisponible */
    }
  };
  const prochain = THEMES[(THEMES.findIndex((t) => t.id === theme) + 1) % THEMES.length];
  const courant = THEMES.find((t) => t.id === theme)!;
  const refuse = infos?.verdict.etat === "refuse";

  const lien = (id: string, libelle: string, icone: string, actif: boolean, onClick: () => void, titre?: string) => (
    <button
      key={id}
      type="button"
      onClick={onClick}
      title={titre ?? (reduit ? libelle : undefined)}
      aria-label={libelle}
      aria-current={actif ? "page" : undefined}
      className={`lien-nav${actif ? " actif" : ""}${reduit ? " reduit" : ""}`}
      style={{ "--accent": ACCENTS[id] ?? "#64748B" } as CSSProperties}
    >
      <Icone nom={icone} className="text-[20px]" />
      {!reduit && <span className="truncate">{libelle}</span>}
    </button>
  );

  return (
    <aside className={`flex shrink-0 flex-col overflow-y-auto overflow-x-hidden border-r border-slate-100 bg-slate-50 px-3 py-4 ${reduit ? "nav-reduit" : "w-56"}`}>
      <div className={`mb-4 flex h-9 items-center gap-2 ${reduit ? "justify-center" : "px-2"}`}>
        <Logo taille={24} />
        {!reduit && <span className="font-display text-[15px] font-semibold leading-none text-ink">Fixit</span>}
      </div>
      <nav className="flex flex-1 flex-col gap-0.5">{ENTREES.map((e) => lien(e.id, e.libelle, e.icone, section === e.id, () => onChoisir(e.id)))}</nav>
      <nav className="flex flex-col gap-0.5 border-t border-slate-200 pt-2">
        {lien("theme", courant.libelle, courant.icone, false, () => setTheme(prochain.id), `${courant.libelle} (cliquer pour : ${prochain.id})`)}
        {lien("menu", reduit ? "Déplier le menu" : "Réduire le menu", reduit ? "left_panel_open" : "left_panel_close", false, basculer)}
        {lien("apropos", "À propos", "info", section === "apropos", () => onChoisir("apropos"))}
      </nav>
      <div className="mt-3 border-t border-slate-200 pt-3" title={refuse ? "Version de Windows non prise en charge" : "Version de Windows prise en charge"}>
        <div className={`flex items-center gap-2 ${reduit ? "justify-center" : "px-1.5"}`}>
          <span className={`point ${refuse ? "point-erreur" : "point-ok"}`} />
          {!reduit && <span className="truncate text-xs text-slate">{infos ? `Fixit ${infos.version}` : "Chargement…"}</span>}
        </div>
      </div>
    </aside>
  );
}

const TEXTES: Record<Exclude<Famille, never>, { titre: string; intro: string; module: keyof typeof ACCENTS }> = {
  reparation: { titre: "Réparation", intro: "Répare Windows : fichiers système, image, disque, Windows Update. Un point de restauration est créé avant les actions qui modifient le système.", module: "reparation" },
  nettoyage: { titre: "Nettoyage", intro: "Libère de l'espace. Les journaux d'événements ne sont jamais effacés par défaut ; une sauvegarde .evtx est faite avant toute purge demandée.", module: "nettoyage" },
  optimisation: { titre: "Optimisation et débloat", intro: "Réglages et applications préinstallées. OneDrive et Office sont des options séparées, avec leurs avertissements. Windows Update n'est jamais bloqué.", module: "optimisation" },
  rapides: { titre: "Réparations rapides", intro: "Les petites pannes courantes : réseau, Microsoft Store, impression, icônes, heure, WMI, Defender.", module: "rapides" },
  outils: { titre: "Outils", intro: "Informations système, tâches planifiées, conversion MBR vers GPT (confirmation renforcée) et raccourcis vers les outils Windows.", module: "outils" },
};

export default function App() {
  const [section, setSection] = useState<Section>("accueil");
  const [theme, setTheme] = useTheme();
  const [infos, setInfos] = useState<Infos | null>(null);
  const [actions, setActions] = useState<Action[]>([]);
  const chargerInfos = useCallback(() => {
    appeler<Infos>("infos").then(setInfos, () => {});
  }, []);
  useEffect(() => {
    chargerInfos();
    appeler<Action[]>("lister_actions").then(setActions, () => {});
  }, [chargerInfos]);

  const famille = (f: Famille) => <EcranActions famille={f} {...TEXTES[f]} actions={actions} infos={infos} onInfos={chargerInfos} />;
  return (
    <div className="flex h-full flex-col bg-white">
      <Infobulles />
      <BarreTitre />
      <div className="flex min-h-0 flex-1">
        <Navigation section={section} onChoisir={setSection} theme={theme} setTheme={setTheme} infos={infos} />
        <main className="flex min-w-0 flex-1 flex-col overflow-y-auto px-5 pb-5 pt-0">
          <div className="flex w-full flex-1 flex-col">
            {section === "accueil" && <Accueil infos={infos} actions={actions} onInfos={chargerInfos} />}
            {(section === "reparation" || section === "nettoyage" || section === "optimisation" || section === "rapides" || section === "outils") && famille(section)}
            {section === "problemes" && <Problemes infos={infos} actions={actions} onInfos={chargerInfos} />}
            {section === "historique" && <Historique infos={infos} />}
            {section === "apropos" && <APropos infos={infos} theme={theme} setTheme={setTheme} onInfos={chargerInfos} />}
          </div>
        </main>
      </div>
    </div>
  );
}
