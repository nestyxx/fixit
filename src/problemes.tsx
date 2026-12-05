import { useEffect, useState } from "react";
import { appeler, enregistrerTexte } from "./api";
import { DialogueAction } from "./dialogue-action";
import { Icone } from "./icone";
import { ETATS_CONSTAT, filtrerFiches, libelleSymptome, STATUTS_FICHE, symptomesDisponibles } from "./logique";
import type { Action, Analyse, Constat, Fiche, Infos, OrigineFiches } from "./types";
import { AvisBox, BoutonCopier, messageErreur, ouvrirLien, Titre, type Avis } from "./ui";

/** Catalogue « Problèmes connus » : symptômes, détection en lecture seule, corrections réversibles, script de secours WinRE. */
export function Problemes({ infos, actions, onInfos }: { infos: Infos | null; actions: Action[]; onInfos: () => void }) {
  const [fiches, setFiches] = useState<Fiche[]>([]);
  const [analyse, setAnalyse] = useState<Analyse | null>(null);
  const [enCours, setEnCours] = useState(false);
  const [symptomes, setSymptomes] = useState<string[]>([]);
  const [texte, setTexte] = useState("");
  const [ouverte, setOuverte] = useState<string | null>(null);
  const [choisie, setChoisie] = useState<Action | null>(null);
  const [avis, setAvis] = useState<Avis>(null);
  const [origine, setOrigine] = useState<OrigineFiches | null>(null);

  useEffect(() => {
    appeler<OrigineFiches>("problemes_origine").then(setOrigine, () => setOrigine(null));
    appeler<Fiche[]>("problemes_lister").then(setFiches, (e) => setAvis({ type: "erreur", texte: messageErreur(e) }));
  }, []);

  const constat = (id: string): Constat | undefined => analyse?.constats.find((c) => c.id === id);
  const visibles = filtrerFiches(fiches, symptomes, texte);

  async function analyser() {
    setEnCours(true);
    setAvis(null);
    try {
      setAnalyse(await appeler<Analyse>("problemes_analyser"));
    } catch (e) {
      setAvis({ type: "erreur", texte: messageErreur(e) });
    } finally {
      setEnCours(false);
    }
  }

  async function exporterSecours(id: string) {
    try {
      const s = await appeler<{ nom_fichier: string; contenu: string }>("script_secours", { id });
      const chemin = await enregistrerTexte(s.nom_fichier, s.contenu);
      if (chemin) setAvis({ type: "ok", texte: `Script enregistré : ${chemin}. Copiez-le sur une clé USB pour l'utiliser depuis l'environnement de récupération.` });
    } catch (e) {
      setAvis({ type: "erreur", texte: messageErreur(e) });
    }
  }

  const bascule = (s: string) => setSymptomes((l) => (l.includes(s) ? l.filter((x) => x !== s) : [...l, s]));
  const nombreARisque = analyse?.constats.filter((c) => c.etat === "a_risque").length ?? 0;

  return (
    <>
      <Titre
        module="problemes"
        actions={
          <>
            {analyse && <BoutonCopier valeur={analyse.rapport} libelle="Copier le rapport" />}
            <button type="button" className="btn-primaire btn-petit" disabled={enCours} onClick={() => void analyser()}>
              {enCours ? <span className="chargeur" /> : <Icone nom="radar" className="text-[16px]" />} Analyser tout
            </button>
          </>
        }
      >
        Problèmes connus
      </Titre>
      <p className="mb-3 text-sm text-slate">Pannes documentées après des mises à jour de Windows. L'analyse ne modifie rien : elle indique si ce poste est concerné. Les fiches « non confirmées » sont des pistes, pas des certitudes.</p>
      <AvisBox avis={avis} />
      {origine && origine.type === "externe" && <p className="mb-3 text-xs text-slate">Pack de fiches de l'atelier : {origine.nombre} fiches lues dans <span className="font-mono">{origine.chemin}</span>.</p>}
      {origine && origine.type === "refusee" && <p className="mb-3 rounded-md bg-red-50 p-3 text-xs text-red-700">Pack de fiches de l'atelier refusé ({origine.raison}) : les fiches intégrées à Fixit sont utilisées. Fichier : <span className="font-mono">{origine.chemin}</span></p>}
      {analyse && <p className={`mb-3 rounded-md p-3 text-sm ${nombreARisque ? "bg-red-50 text-red-700" : "bg-mint-50 text-ink"}`}>{analyse.rapport.split("\n")[0]}</p>}

      <div className="mb-4 flex flex-wrap items-center gap-2">
        <input type="search" className="champ-fin w-56" placeholder="Rechercher (titre, KB…)" value={texte} onChange={(e) => setTexte(e.target.value)} aria-label="Rechercher un problème" />
        {symptomesDisponibles(fiches).map((s) => (
          <button key={s} type="button" aria-pressed={symptomes.includes(s)} className={`badge cursor-pointer ${symptomes.includes(s) ? "badge-attente" : ""}`} onClick={() => bascule(s)}>
            {libelleSymptome(s)}
          </button>
        ))}
      </div>

      <div className="flex flex-col gap-3">
        {visibles.map((f) => {
          const c = constat(f.id);
          const ouv = ouverte === f.id;
          const sf = STATUTS_FICHE[f.statut];
          return (
            <article key={f.id} className="rounded-md border border-slate-200">
              <button type="button" className="flex w-full items-start gap-3 p-3 text-left" aria-expanded={ouv} onClick={() => setOuverte(ouv ? null : f.id)}>
                <Icone nom={ouv ? "expand_less" : "expand_more"} className="mt-0.5 text-[20px] text-slate" />
                <span className="min-w-0 flex-1">
                  <span className="flex flex-wrap items-center gap-2">
                    <span className="text-sm font-medium text-ink">{f.titre}</span>
                    <span className={`badge ${sf.classe}`}>{sf.libelle}</span>
                    {c && <span className={`badge ${ETATS_CONSTAT[c.etat].classe}`}>{ETATS_CONSTAT[c.etat].libelle}</span>}
                  </span>
                  <span className="mt-1 block text-xs text-slate">{f.resume}</span>
                  {c && <span className="mt-1 block text-xs text-ink">{c.resume}</span>}
                </span>
              </button>
              {ouv && (
                <div className="flex flex-col gap-3 border-t border-slate-100 p-3 text-sm">
                  <dl className="grid gap-x-4 gap-y-1 text-xs md:grid-cols-[9rem_1fr]">
                    <dt className="text-slate">Cause</dt>
                    <dd className="text-ink">{f.cause}</dd>
                    <dt className="text-slate">Versions de Windows</dt>
                    <dd className="text-ink">{f.versions_windows.join(", ")}</dd>
                    {f.kb_declencheur.length > 0 && (
                      <>
                        <dt className="text-slate">Mises à jour en cause</dt>
                        <dd className="font-mono text-ink">{f.kb_declencheur.join(", ")}</dd>
                      </>
                    )}
                    <dt className="text-slate">Retour arrière</dt>
                    <dd className="text-ink">{f.retour_arriere}</dd>
                    <dt className="text-slate">Statut</dt>
                    <dd className="text-ink">
                      {f.statut_detail} <span className="text-slate">({f.date_statut})</span>
                    </dd>
                    <dt className="text-slate">Ajoutée</dt>
                    <dd className="text-ink">
                      {f.ajoute_le}, Fixit {f.version_fixit}
                    </dd>
                  </dl>
                  {c && c.details.length > 0 && <pre className="whitespace-pre-wrap rounded-md bg-slate-50 p-2 font-mono text-xs text-ink">{c.details.join("\n")}</pre>}
                  <div className="flex flex-wrap gap-2">
                    {f.corrections.map((k) => {
                      const a = actions.find((x) => x.id === k.action_id);
                      return (
                        <button key={k.action_id} type="button" className="btn-secondaire btn-petit" disabled={!a} onClick={() => a && setChoisie(a)}>
                          <Icone nom="build" className="text-[16px]" /> {k.libelle}
                        </button>
                      );
                    })}
                    {f.scripts_secours.map((sc) => (
                      <button key={sc.id} type="button" className="btn-secondaire btn-petit" onClick={() => void exporterSecours(sc.id)} title="Fichier .cmd à copier sur une clé USB, pour un poste qui ne démarre plus">
                        <Icone nom="usb" className="text-[16px]" /> {sc.libelle}
                      </button>
                    ))}
                  </div>
                  <ul className="flex flex-col gap-0.5 text-xs">
                    {f.sources.map((s) => (
                      <li key={s.url}>
                        <button type="button" className="text-brand underline" onClick={() => ouvrirLien(s.url)}>
                          {s.titre}
                        </button>{" "}
                        <span className="text-slate">consulté le {s.consulte_le}</span>
                      </li>
                    ))}
                  </ul>
                </div>
              )}
            </article>
          );
        })}
        {visibles.length === 0 && <p className="text-sm text-slate">Aucune fiche ne correspond.</p>}
      </div>
      {choisie && <DialogueAction action={choisie} infos={infos} onFermer={() => setChoisie(null)} onInfos={onInfos} />}
    </>
  );
}
