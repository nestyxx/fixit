import { useState } from "react";
import { CLE_BILAN, genererBilan, type Instantane } from "./bilan";
import { appeler, enregistrerTexte } from "./api";
import { DialogueAction } from "./dialogue-action";
import { Icone } from "./icone";
import { messageVerdict } from "./logique";
import type { Action, Diagnostic, Execution, Infos } from "./types";
import { AvisBox, BoutonCopier, messageErreur, Titre, type Avis } from "./ui";

/** Accueil : verdict sur la version de Windows, raccourcis vers les deux grandes actions, diagnostic en lecture seule. */
export function Accueil({ infos, actions, onInfos }: { infos: Infos | null; actions: Action[]; onInfos: () => void }) {
  const [diag, setDiag] = useState<Diagnostic | null>(null);
  const [enCours, setEnCours] = useState(false);
  const [avis, setAvis] = useState<Avis>(null);
  const [choisie, setChoisie] = useState<Action | null>(null);
  const [bilan, setBilan] = useState<Instantane | null>(() => {
    try {
      const t = localStorage.getItem(CLE_BILAN);
      return t ? (JSON.parse(t) as Instantane) : null;
    } catch {
      return null;
    }
  });
  const [texteBilan, setTexteBilan] = useState<string | null>(null);
  const [bilanEnCours, setBilanEnCours] = useState(false);
  const preregalages = actions.filter((a) => a.id.startsWith("preregalage."));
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

  async function demarrerBilan() {
    setBilanEnCours(true);
    setAvis(null);
    try {
      const d = await appeler<Diagnostic>("diagnostiquer");
      setDiag(d);
      const hist = await appeler<Execution[]>("historique_lister", { limite: 500 });
      const inst: Instantane = { debut: Math.floor(Date.now() / 1000), poste: infos?.poste ?? "poste", rubriques: d.rubriques, dernier_id: hist.reduce((m, e) => Math.max(m, e.id), 0) };
      localStorage.setItem(CLE_BILAN, JSON.stringify(inst));
      setBilan(inst);
      setTexteBilan(null);
    } catch (e) {
      setAvis({ type: "erreur", texte: messageErreur(e) });
    } finally {
      setBilanEnCours(false);
    }
  }

  async function terminerBilan() {
    if (!bilan) return;
    setBilanEnCours(true);
    setAvis(null);
    try {
      const d = await appeler<Diagnostic>("diagnostiquer");
      setDiag(d);
      const hist = await appeler<Execution[]>("historique_lister", { limite: 500 });
      setTexteBilan(genererBilan(bilan, d.rubriques, hist, Math.floor(Date.now() / 1000)));
    } catch (e) {
      setAvis({ type: "erreur", texte: messageErreur(e) });
    } finally {
      setBilanEnCours(false);
    }
  }

  function abandonnerBilan() {
    localStorage.removeItem(CLE_BILAN);
    setBilan(null);
    setTexteBilan(null);
  }

  async function exporterBilan() {
    if (!texteBilan) return;
    try {
      const chemin = await enregistrerTexte(`fixit-bilan-${infos?.poste ?? "poste"}.txt`, texteBilan);
      if (chemin) setAvis({ type: "ok", texte: `Bilan enregistré : ${chemin}` });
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
      {infos && infos.verdict.etat === "refuse" && infos.atelier_possible && (
        <p className="mb-4 rounded-md bg-brand-50 p-3 text-sm text-ink">
          Mode atelier : cette version de Windows n'est plus maintenue, mais Fixit peut quand même agir si vous le cochez dans la fenêtre de confirmation de chaque action. L'usage est inscrit au journal.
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

      {preregalages.length > 0 && (
        <section className="mb-6 flex flex-col gap-3">
          <h3 className="font-display text-sm font-semibold text-ink">Préréglages d'atelier</h3>
          <div className="flex flex-wrap gap-3">
            {preregalages.map((a) => (
              <button key={a.id} type="button" className="tuile flex-1 basis-64" onClick={() => setChoisie(a)}>
                <span className="puce-icone">
                  <Icone nom="bolt" className="text-[20px]" />
                </span>
                <span className="min-w-0">
                  <span className="block text-sm font-medium text-ink">{a.libelle}</span>
                  <span className="block text-xs text-slate">{a.description}</span>
                </span>
              </button>
            ))}
          </div>
        </section>
      )}

      <section className="mb-6 flex flex-col gap-3">
        <div className="flex flex-wrap items-center gap-3">
          <h3 className="flex-1 font-display text-sm font-semibold text-ink">Bilan d'intervention (avant / après)</h3>
          {!bilan && (
            <button type="button" className="btn-secondaire btn-petit" disabled={bilanEnCours} onClick={() => void demarrerBilan()}>
              {bilanEnCours ? <span className="chargeur" /> : <Icone nom="stethoscope" className="text-[16px]" />} Démarrer l'intervention
            </button>
          )}
          {bilan && (
            <>
              <button type="button" className="btn-primaire btn-petit" disabled={bilanEnCours} onClick={() => void terminerBilan()}>
                {bilanEnCours ? <span className="chargeur" /> : <Icone nom="verified" className="text-[16px]" />} Terminer et générer le bilan
              </button>
              <button type="button" className="btn-secondaire btn-petit" disabled={bilanEnCours} onClick={abandonnerBilan}>Abandonner</button>
            </>
          )}
        </div>
        {!bilan && <p className="text-sm text-slate">Enregistre l'état du poste maintenant ; à la fin, Fixit rédige un texte pour le ticket : actions faites, espace récupéré, mises à jour restantes. Rien n'est envoyé : tout reste sur ce poste.</p>}
        {bilan && !texteBilan && <p className="text-sm text-slate">Intervention commencée à {new Date(bilan.debut * 1000).toLocaleTimeString("fr-FR", { hour: "2-digit", minute: "2-digit" })}. Faites vos réparations, puis terminez ici.</p>}
        {texteBilan && (
          <div className="flex flex-col gap-2">
            <pre className="whitespace-pre-wrap rounded-md border border-slate-200 p-3 font-mono text-xs text-ink">{texteBilan}</pre>
            <div className="flex gap-2">
              <BoutonCopier valeur={texteBilan} libelle="Copier le bilan" />
              <button type="button" className="btn-secondaire btn-petit" onClick={() => void exporterBilan()}><Icone nom="download" className="text-[16px]" /> Enregistrer</button>
              <button type="button" className="btn-secondaire btn-petit" onClick={abandonnerBilan}>Nouvelle intervention</button>
            </div>
          </div>
        )}
      </section>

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
