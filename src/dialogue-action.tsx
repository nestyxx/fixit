import { useEffect, useRef, useState } from "react";
import { appeler, ecouterEvenements } from "./api";
import { Icone } from "./icone";
import { confirmationForteValide, exigeConfirmation, formaterDuree, parametresManquants, STATUTS } from "./logique";
import type { Action, Demande, Evenement, Infos, Resultat } from "./types";
import { AvisBox, BadgeRisque, messageErreur, useEchap, type Avis } from "./ui";

type Phase = "preparation" | "en_cours" | "termine";

/**
 * Boîte de dialogue d'une action : explications et avertissement, paramètres, confirmation (forte si besoin),
 * puis suivi en direct de l'exécution avec bouton Annuler. Rien ne part sans le clic sur « Lancer ».
 */
export function DialogueAction({ action, infos, onFermer, onInfos }: { action: Action; infos: Infos | null; onFermer: () => void; onInfos: () => void }) {
  const [phase, setPhase] = useState<Phase>("preparation");
  const [valeurs, setValeurs] = useState<Record<string, string>>({});
  const [compris, setCompris] = useState(false);
  const [saisie, setSaisie] = useState("");
  const [simulation, setSimulation] = useState(false);
  const [sansPoint, setSansPoint] = useState(false);
  const [forcer, setForcer] = useState(false);
  const [atelier, setAtelier] = useState(false);
  const [lignes, setLignes] = useState<string[]>([]);
  const [etape, setEtape] = useState<{ index: number; total: number; libelle: string } | null>(null);
  const [resultat, setResultat] = useState<Resultat | null>(null);
  const [avis, setAvis] = useState<Avis>(null);
  const sortie = useRef<HTMLPreElement>(null);

  useEchap(phase !== "en_cours", onFermer);
  useEffect(() => {
    if (sortie.current) sortie.current.scrollTop = sortie.current.scrollHeight;
  }, [lignes]);

  const confirmationRequise = exigeConfirmation(action);
  const manquants = parametresManquants(action, valeurs);
  // Version de Windows refusée, mais utilisable en mode atelier (Windows 11 non maintenu) : les lectures seules n'en ont pas besoin.
  const atelierProposable = infos?.verdict.etat === "refuse" && infos.atelier_possible && action.risque !== "lecture";
  const besoinCopie = action.prerequis.includes("exe_permanent") && infos !== null && !infos.copie_permanente;
  const pret = manquants.length === 0 && (!confirmationRequise || compris) && confirmationForteValide(action, saisie) && !besoinCopie;

  async function lancer() {
    const demande: Demande = {
      action_id: action.id,
      parametres: valeurs,
      confirme: confirmationRequise ? compris : true,
      confirmation_texte: action.confirmation_forte ? saisie : null,
      simulation,
      forcer,
      sans_point_restauration: sansPoint,
      mode_atelier: atelier,
    };
    setPhase("en_cours");
    setLignes([]);
    setAvis(null);
    const arreter = await ecouterEvenements<Evenement>((e) => {
      if (e.type === "ligne") setLignes((l) => [...l, e.texte]);
      else if (e.type === "etape") setEtape({ index: e.index, total: e.total, libelle: e.libelle });
    });
    try {
      setResultat(await appeler<Resultat>("executer_action", { demande }));
    } catch (e) {
      setAvis({ type: "erreur", texte: messageErreur(e) });
    } finally {
      arreter();
      setPhase("termine");
    }
  }

  async function copier() {
    try {
      await appeler<string>("copier_vers_programdata");
      onInfos();
      setAvis({ type: "ok", texte: "Fixit a été copié dans C:\\ProgramData\\Fixit." });
    } catch (e) {
      setAvis({ type: "erreur", texte: messageErreur(e) });
    }
  }

  const champ = "champ-fin w-full";
  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4" role="dialog" aria-modal="true" aria-label={action.libelle}>
      <div className="flex max-h-full w-full max-w-2xl flex-col gap-4 overflow-y-auto rounded-lg border border-slate-200 bg-white p-5">
        <div className="flex items-start gap-3">
          <div className="min-w-0 flex-1">
            <h3 className="font-display text-lg font-semibold text-ink">{action.libelle}</h3>
            <p className="mt-1 text-sm text-slate">{action.description}</p>
          </div>
          <BadgeRisque risque={action.risque} />
        </div>

        {phase === "preparation" && (
          <>
            {action.avertissement && (
              <p className="flex gap-2 rounded-md bg-red-50 p-3 text-sm text-ink">
                <Icone nom="warning" className="text-[20px] text-red-700" />
                <span>{action.avertissement}</span>
              </p>
            )}
            <ul className="flex flex-col gap-1 text-sm text-slate">
              {action.point_restauration && (
                <li className="flex gap-2">
                  <Icone nom="restore" className="text-[18px]" />
                  Un point de restauration sera créé avant l'action. Sans lui, l'action est refusée.
                </li>
              )}
              {action.redemarrage_conseille && (
                <li className="flex gap-2">
                  <Icone nom="restart_alt" className="text-[18px]" />
                  Un redémarrage sera conseillé ensuite.
                </li>
              )}
              {action.refuse_si_gere && (
                <li className="flex gap-2">
                  <Icone nom="domain" className="text-[18px]" />
                  Refusée sur un poste géré (domaine, Entra ID, Intune), sauf si vous le forcez.
                </li>
              )}
            </ul>

            {besoinCopie && infos && (
              <div className="flex flex-col gap-2 rounded-md bg-brand-50 p-3 text-sm">
                <span>
                  Les tâches planifiées pointent vers une copie permanente de Fixit. Fixit va se copier dans <b className="font-mono font-medium">{infos.exe_permanent}</b> (sa version actuelle reste là où vous l'avez téléchargée).
                </span>
                <button type="button" className="btn-secondaire btn-petit self-start" onClick={() => void copier()}>
                  <Icone nom="file_copy" className="text-[16px]" /> Copier Fixit dans ProgramData
                </button>
              </div>
            )}

            {action.parametres.map((p) => (
              <label key={p.id} className="flex flex-col gap-1">
                <span className="text-xs text-slate">
                  {p.libelle}
                  {p.obligatoire ? " *" : ""}
                </span>
                <input className={champ} value={valeurs[p.id] ?? ""} placeholder={p.exemple} onChange={(e) => setValeurs({ ...valeurs, [p.id]: e.target.value })} />
                {p.aide && <span className="text-xs text-slate">{p.aide}</span>}
              </label>
            ))}

            {action.confirmation_forte && (
              <label className="flex flex-col gap-1">
                <span className="text-sm text-ink">
                  Pour confirmer, recopiez exactement : <b className="font-mono font-medium">{action.confirmation_forte}</b>
                </span>
                <input className={champ} value={saisie} onChange={(e) => setSaisie(e.target.value)} autoComplete="off" />
              </label>
            )}

            <div className="flex flex-col gap-2 text-sm">
              {confirmationRequise && (
                <label className="flex items-center gap-2">
                  <input type="checkbox" checked={compris} onChange={(e) => setCompris(e.target.checked)} /> J'ai lu l'avertissement et je confirme cette action.
                </label>
              )}
              <label className="flex items-center gap-2" title="Décrit chaque commande dans la sortie et le journal, sans rien exécuter">
                <input type="checkbox" checked={simulation} onChange={(e) => setSimulation(e.target.checked)} /> Simulation : ne rien exécuter, seulement décrire
              </label>
              {action.point_restauration && (
                <label className="flex items-center gap-2">
                  <input type="checkbox" checked={sansPoint} onChange={(e) => setSansPoint(e.target.checked)} /> Continuer même si le point de restauration est impossible
                </label>
              )}
              {atelierProposable && (
                <label className="flex items-start gap-2 rounded-md bg-brand-50 p-2" title="Lève le refus pour une version de Windows 11 qui n'est plus maintenue ; journalisé">
                  <input type="checkbox" className="mt-0.5" checked={atelier} onChange={(e) => setAtelier(e.target.checked)} />
                  <span>
                    <b className="font-medium">Mode atelier</b> : agir malgré la version de Windows non maintenue. Réservé aux postes à réparer ; la version du poste est refusée par défaut.
                  </span>
                </label>
              )}
              {action.refuse_si_gere && (
                <label className="flex items-center gap-2">
                  <input type="checkbox" checked={forcer} onChange={(e) => setForcer(e.target.checked)} /> Forcer sur un poste géré
                </label>
              )}
            </div>
            <AvisBox avis={avis} />
            <div className="flex justify-end gap-2">
              <button type="button" className="btn-secondaire" onClick={onFermer}>
                Annuler
              </button>
              <button type="button" className="btn-primaire" disabled={!pret} onClick={() => void lancer()}>
                <Icone nom={simulation ? "science" : "play_arrow"} className="text-[18px]" />
                {simulation ? "Lancer la simulation" : "Lancer"}
              </button>
            </div>
          </>
        )}

        {phase !== "preparation" && (
          <>
            {etape && (
              <div className="flex flex-col gap-1">
                <div className="flex justify-between text-xs text-slate">
                  <span>{etape.libelle}</span>
                  <span className="tabular-nums">
                    {etape.index} / {etape.total}
                  </span>
                </div>
                <div className="h-1.5 overflow-hidden rounded-full bg-slate-100">
                  <div className="h-full bg-brand transition-all" style={{ width: `${Math.round(((phase === "termine" && resultat?.statut === "reussi" ? etape.total : etape.index - 1 + 0.5) / etape.total) * 100)}%` }} />
                </div>
              </div>
            )}
            <pre ref={sortie} className="max-h-72 min-h-32 overflow-auto whitespace-pre-wrap rounded-md bg-slate-50 p-3 font-mono text-xs text-ink" aria-live="polite">
              {lignes.length ? lignes.join("\n") : "En attente de la première ligne…"}
            </pre>
            <AvisBox avis={avis} />
            {resultat && (
              <p className="flex items-center gap-2 text-sm">
                <span className={`badge ${STATUTS[resultat.statut].classe}`}>{STATUTS[resultat.statut].libelle}</span>
                <span className="flex-1 text-ink">{resultat.message}</span>
                <span className="text-xs text-slate">code {resultat.code_retour} · {formaterDuree(resultat.duree_ms)}</span>
              </p>
            )}
            <div className="flex justify-end gap-2">
              {phase === "en_cours" ? (
                <button type="button" className="btn-secondaire btn-danger" onClick={() => void appeler("annuler")}>
                  <Icone nom="stop_circle" className="text-[18px]" /> Annuler l'action
                </button>
              ) : (
                <button type="button" className="btn-primaire" onClick={onFermer}>
                  Fermer
                </button>
              )}
            </div>
          </>
        )}
      </div>
    </div>
  );
}
