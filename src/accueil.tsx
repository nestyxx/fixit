import { useState } from "react";
import { appeler, enregistrerTexte } from "./api";
import { DialogueAction } from "./dialogue-action";
import { Icone } from "./icone";
import { messageVerdict } from "./logique";
import type { Action, Diagnostic, Infos } from "./types";
import { AvisBox, BoutonCopier, messageErreur, Titre, type Avis } from "./ui";

/** Accueil : verdict sur la version de Windows, raccourcis vers les deux grandes actions, diagnostic en lecture seule. */
export function Accueil({ infos, actions, onInfos }: { infos: Infos | null; actions: Action[]; onInfos: () => void }) {
  const [diag, setDiag] = useState<Diagnostic | null>(null);
  const [enCours, setEnCours] = useState(false);
  const [avis, setAvis] = useState<Avis>(null);
  const [choisie, setChoisie] = useState<Action | null>(null);
  const verdict = infos ? messageVerdict(infos.verdict) : null;
  const raccourci = (id: string) => actions.find((a) => a.id === id) ?? null;

  async function lancer() {
    setEnCours(true);
    setAvis(null);
    try {
      setDiag(await appeler<Diagnostic>("diagnostiquer"));
    } catch (e) {
      setAvis({ type: "erreur", texte: messageErreur(e) });
    } finally {
      setEnCours(false);
    }
  }

  async function exporter() {
    if (!diag) return;
    try {
      const chemin = await enregistrerTexte(`fixit-diagnostic-${infos?.poste ?? "poste"}.txt`, diag.texte);
      if (chemin) setAvis({ type: "ok", texte: `Diagnostic enregistré : ${chemin}` });
    } catch (e) {
      setAvis({ type: "erreur", texte: messageErreur(e) });
    }
  }

  const tuile = (id: string, icone: string, titre: string, texte: string) => {
    const a = raccourci(id);
    return (
      <button type="button" className="tuile flex-1" disabled={!a} onClick={() => a && setChoisie(a)}>
        <span className="puce-icone">
          <Icone nom={icone} className="text-[20px]" />
        </span>
        <span className="min-w-0">
          <span className="block text-sm font-medium text-ink">{titre}</span>
          <span className="block text-xs text-slate">{texte}</span>
        </span>
      </button>
    );
  };

  return (
    <>
      <Titre module="accueil" actions={diag && <><BoutonCopier valeur={diag.texte} libelle="Copier le diagnostic" /><button type="button" className="btn-secondaire btn-petit" onClick={() => void exporter()}><Icone nom="download" className="text-[16px]" /> Enregistrer</button></>}>
        Accueil
      </Titre>
      {verdict && (
        <p role="status" className={`mb-4 flex items-center gap-2 rounded-md p-3 text-sm ${verdict.ton === "erreur" ? "bg-red-50 text-red-700" : "bg-mint-50 text-ink"}`}>
          <Icone nom={verdict.ton === "erreur" ? "block" : "verified"} className="text-[20px]" />
          {verdict.texte}
        </p>
      )}
      {infos && (
        <p className="mb-4 text-sm text-slate">
          Poste <b className="font-medium text-ink">{infos.poste}</b> · session <b className="font-medium text-ink">{infos.utilisateur}</b> · journal <span className="font-mono text-xs">{infos.journal}</span>
        </p>
      )}
      <div className="mb-6 flex flex-wrap gap-3">
        {tuile("reparation.basique", "build", "Réparation basique", "Fichiers système, image Windows, disque")}
        {tuile("nettoyage.basique", "cleaning_services", "Nettoyage basique", "Temporaires et caches, sans rien d'irréversible")}
      </div>

      <section className="flex flex-col gap-3">
        <div className="flex items-center gap-3">
          <h3 className="flex-1 font-display text-sm font-semibold text-ink">Diagnostic du poste (lecture seule)</h3>
          <button type="button" className="btn-primaire btn-petit" disabled={enCours} onClick={() => void lancer()}>
            {enCours ? <span className="chargeur" /> : <Icone nom="stethoscope" className="text-[16px]" />}
            {diag ? "Relancer" : "Lancer le diagnostic"}
          </button>
        </div>
        <AvisBox avis={avis} />
        {!diag && !enCours && <p className="text-sm text-slate">État de Windows, disques, mises à jour, Defender, pare-feu, chiffrement et derniers plantages. Rien n'est modifié ; le résultat s'exporte en texte pour un ticket.</p>}
        {diag && (
          <div className="grid gap-3 md:grid-cols-2">
            {diag.rubriques.map((r) => (
              <article key={r.id} className="rounded-md border border-slate-200 p-3">
                <h4 className="mb-1 flex items-center gap-1.5 text-xs font-medium uppercase tracking-wide text-slate">
                  <span className={`point ${r.ok ? "point-ok" : "point-erreur"}`} />
                  {r.titre}
                </h4>
                <pre className="whitespace-pre-wrap font-mono text-xs text-ink">{r.texte}</pre>
              </article>
            ))}
          </div>
        )}
      </section>
      {choisie && <DialogueAction action={choisie} infos={infos} onFermer={() => setChoisie(null)} onInfos={onInfos} />}
    </>
  );
}
