import { useCallback, useEffect, useState } from "react";
import { appeler, enregistrerTexte } from "./api";
import { Icone } from "./icone";
import { exporterHistorique, filtrerHistorique, formaterDate, formaterDuree, STATUTS } from "./logique";
import type { Execution, Infos, Statut } from "./types";
import { AvisBox, BoutonCopier, messageErreur, Titre, type Avis } from "./ui";

/** Historique des actions : liste filtrable, détail avec la sortie complète, export, accès au fichier journal. */
export function Historique({ infos }: { infos: Infos | null }) {
  const [liste, setListe] = useState<Execution[]>([]);
  const [texte, setTexte] = useState("");
  const [statut, setStatut] = useState<Statut | "tous">("tous");
  const [detail, setDetail] = useState<Execution | null>(null);
  const [avis, setAvis] = useState<Avis>(null);

  const charger = useCallback(() => {
    appeler<Execution[]>("historique_lister", { limite: 500 }).then(setListe, (e) => setAvis({ type: "erreur", texte: messageErreur(e) }));
  }, []);
  useEffect(charger, [charger]);

  const visibles = filtrerHistorique(liste, texte, statut);

  async function voir(id: number) {
    try {
      setDetail(await appeler<Execution | null>("historique_detail", { id }));
    } catch (e) {
      setAvis({ type: "erreur", texte: messageErreur(e) });
    }
  }
  async function ouvrir(ancien: boolean) {
    try {
      await appeler("journal_ouvrir", { ancien });
    } catch (e) {
      setAvis({ type: "erreur", texte: messageErreur(e) });
    }
  }
  async function exporter() {
    try {
      const chemin = await enregistrerTexte("fixit-historique.txt", exporterHistorique(visibles));
      if (chemin) setAvis({ type: "ok", texte: `Historique enregistré : ${chemin}` });
    } catch (e) {
      setAvis({ type: "erreur", texte: messageErreur(e) });
    }
  }

  return (
    <>
      <Titre
        module="historique"
        actions={
          <>
            <button type="button" className="btn-secondaire btn-petit" onClick={() => void ouvrir(false)}>
              <Icone nom="description" className="text-[16px]" /> Ouvrir le fichier journal
            </button>
            <button type="button" className="btn-secondaire btn-petit" disabled={visibles.length === 0} onClick={() => void exporter()}>
              <Icone nom="download" className="text-[16px]" /> Exporter
            </button>
          </>
        }
      >
        Historique
      </Titre>
      <AvisBox avis={avis} />
      {infos?.ancien_journal && (
        <p className="mb-3 flex items-center gap-2 rounded-md bg-brand-50 p-3 text-sm">
          <Icone nom="info" className="text-[20px] text-brand" />
          <span className="flex-1">Un ancien journal des scripts (<span className="font-mono text-xs">C:\@Arobase-Fixit.log</span>) existe sur ce poste. Fixit ne le supprime pas.</span>
          <button type="button" className="btn-secondaire btn-petit" onClick={() => void ouvrir(true)}>
            Ouvrir
          </button>
        </p>
      )}
      <div className="mb-3 flex flex-wrap items-center gap-2">
        <input type="search" className="champ-fin w-64" placeholder="Rechercher (action, utilisateur…)" value={texte} onChange={(e) => setTexte(e.target.value)} aria-label="Rechercher dans l'historique" />
        <select className="champ-fin" value={statut} onChange={(e) => setStatut(e.target.value as Statut | "tous")} aria-label="Filtrer par statut">
          <option value="tous">Tous les statuts</option>
          {(Object.keys(STATUTS) as Statut[]).map((s) => (
            <option key={s} value={s}>
              {STATUTS[s].libelle}
            </option>
          ))}
        </select>
      </div>
      <div className="flex min-h-0 flex-1 gap-4">
        <ul className="flex min-w-0 flex-1 flex-col divide-y divide-slate-100 self-start rounded-md border border-slate-200">
          {visibles.map((e) => (
            <li key={e.id}>
              <button type="button" className={`flex w-full items-center gap-3 px-3 py-2 text-left hover:bg-slate-50 ${detail?.id === e.id ? "bg-slate-50" : ""}`} onClick={() => void voir(e.id)}>
                <span className="min-w-0 flex-1">
                  <span className="block truncate text-sm text-ink">
                    {e.libelle}
                    {e.simulation && <span className="ml-2 text-xs text-slate">(simulation)</span>}
                  </span>
                  <span className="block truncate text-xs text-slate">
                    {formaterDate(e.debut)} · {e.utilisateur} · {formaterDuree(e.duree_ms)}
                  </span>
                </span>
                <span className={`badge ${STATUTS[e.statut].classe}`}>{STATUTS[e.statut].libelle}</span>
              </button>
            </li>
          ))}
          {visibles.length === 0 && <li className="p-3 text-sm text-slate">Aucune exécution pour le moment.</li>}
        </ul>
        {detail && (
          <aside className="flex w-[22rem] shrink-0 flex-col gap-2 self-start rounded-md border border-slate-200 p-3">
            <div className="flex items-start gap-2">
              <h3 className="flex-1 font-display text-sm font-semibold text-ink">{detail.libelle}</h3>
              <button type="button" className="bouton-rond" aria-label="Fermer le détail" onClick={() => setDetail(null)}>
                <Icone nom="close" className="text-[18px]" />
              </button>
            </div>
            <p className="text-xs text-slate">
              <span className="font-mono">{detail.action_id}</span> · code {detail.code} · Fixit {detail.version_fixit}
            </p>
            <pre className="max-h-96 overflow-auto whitespace-pre-wrap rounded-md bg-slate-50 p-2 font-mono text-xs text-ink">{detail.sortie || "(aucune sortie conservée)"}</pre>
            <BoutonCopier valeur={detail.sortie} libelle="Copier la sortie" />
          </aside>
        )}
      </div>
    </>
  );
}
