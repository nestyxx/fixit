import { useState } from "react";
import { DialogueAction } from "./dialogue-action";
import { Icone } from "./icone";
import { grouper } from "./logique";
import type { Action, Famille, Infos } from "./types";
import { ACCENTS, BadgeRisque, Titre } from "./ui";

/** Écran « données » d'une famille d'actions : le catalogue (Rust) décide de ce qui s'affiche, le même composant sert pour toutes. */
export function EcranActions({ famille, module, titre, intro, actions, infos, onInfos }: { famille: Famille; module: keyof typeof ACCENTS; titre: string; intro: string; actions: Action[]; infos: Infos | null; onInfos: () => void }) {
  const [choisie, setChoisie] = useState<Action | null>(null);
  const [filtre, setFiltre] = useState("");
  const f = filtre.trim().toLowerCase();
  const groupes = grouper(
    actions.filter((a) => a.groupe !== "Problèmes connus" && (!f || `${a.libelle} ${a.description}`.toLowerCase().includes(f))),
    famille,
  );
  return (
    <>
      <Titre module={module} actions={<input type="search" className="champ-fin w-56" placeholder="Filtrer…" value={filtre} onChange={(e) => setFiltre(e.target.value)} aria-label="Filtrer les actions" />}>
        {titre}
      </Titre>
      <p className="mb-4 text-sm text-slate">{intro}</p>
      <div className="flex flex-col gap-6">
        {groupes.map((g) => (
          <section key={g.groupe} className="flex flex-col gap-2">
            <h3 className="font-display text-sm font-semibold text-ink">{g.groupe}</h3>
            <ul className="flex flex-col divide-y divide-slate-100 rounded-md border border-slate-200">
              {g.actions.map((a) => (
                <li key={a.id} className="flex items-center gap-3 px-3 py-2.5">
                  <div className="min-w-0 flex-1">
                    <div className="flex items-center gap-2">
                      <span className="text-sm font-medium text-ink">{a.libelle}</span>
                      <BadgeRisque risque={a.risque} />
                    </div>
                    <p className="mt-0.5 text-xs text-slate">{a.description}</p>
                  </div>
                  <button type="button" className="btn-secondaire btn-petit shrink-0" onClick={() => setChoisie(a)}>
                    <Icone nom="play_arrow" className="text-[16px]" /> Ouvrir
                  </button>
                </li>
              ))}
            </ul>
          </section>
        ))}
        {groupes.length === 0 && <p className="text-sm text-slate">Aucune action ne correspond au filtre.</p>}
      </div>
      {choisie && <DialogueAction action={choisie} infos={infos} onFermer={() => setChoisie(null)} onInfos={onInfos} />}
    </>
  );
}
