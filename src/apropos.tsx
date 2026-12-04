import { useState } from "react";
import { appeler } from "./api";
import { Icone } from "./icone";
import type { PreferenceTheme } from "./theme";
import type { Infos } from "./types";
import { AvisBox, BoutonCopier, Groupe, messageErreur, ouvrirLien, Titre, type Avis } from "./ui";

const DEPOT = "https://github.com/nestyxx/fixit";
const THEMES: { id: PreferenceTheme; libelle: string }[] = [
  { id: "auto", libelle: "Automatique (suit Windows)" },
  { id: "clair", libelle: "Clair" },
  { id: "sombre", libelle: "Sombre" },
];

/** À propos : version, liens, emplacement de l'exécutable, thème. Aucune vérification de mise à jour (pas d'appel réseau). */
export function APropos({ infos, theme, setTheme, onInfos }: { infos: Infos | null; theme: PreferenceTheme; setTheme: (t: PreferenceTheme) => void; onInfos: () => void }) {
  const [avis, setAvis] = useState<Avis>(null);

  async function copier() {
    try {
      const chemin = await appeler<string>("copier_vers_programdata");
      onInfos();
      setAvis({ type: "ok", texte: `Fixit a été copié dans ${chemin}.` });
    } catch (e) {
      setAvis({ type: "erreur", texte: messageErreur(e) });
    }
  }
  const lien = (url: string, libelle: string, icone: string) => (
    <button type="button" className="btn-secondaire btn-petit" onClick={() => ouvrirLien(url)}>
      <Icone nom={icone} className="text-[16px]" /> {libelle}
    </button>
  );

  return (
    <>
      <Titre module="apropos">À propos</Titre>
      <div className="flex flex-col gap-5">
        <Groupe titre="Fixit" icone="build">
          <p className="text-sm text-ink">
            Outil de nettoyage et de réparation pour Windows 11. Version <b className="font-medium">{infos?.version ?? "…"}</b>.
          </p>
          <p className="text-sm text-slate">Fixit ne vérifie pas les mises à jour et n'envoie rien sur Internet. Pour une nouvelle version, téléchargez-la depuis la page des versions.</p>
          <div className="flex flex-wrap gap-2">
            {lien(`${DEPOT}/releases`, "Page des versions", "new_releases")}
            {lien(DEPOT, "Code source", "code")}
            {lien("https://ko-fi.com/nestyx", "Soutenir sur Ko-fi", "favorite")}
          </div>
        </Groupe>
        <Groupe titre="Apparence" icone="palette">
          <select className="champ-fin w-64" value={theme} onChange={(e) => setTheme(e.target.value as PreferenceTheme)} aria-label="Thème">
            {THEMES.map((t) => (
              <option key={t.id} value={t.id}>
                {t.libelle}
              </option>
            ))}
          </select>
        </Groupe>
        <Groupe titre="Cet exécutable" icone="folder">
          {infos && (
            <>
              <p className="break-all font-mono text-xs text-ink">{infos.exe_actuel}</p>
              <p className="text-sm text-slate">
                {infos.est_copie_permanente
                  ? "C'est la copie permanente : les tâches planifiées pointent vers cet exécutable."
                  : infos.copie_permanente
                    ? `Une copie permanente existe dans ${infos.exe_permanent}. Pour la remplacer par cette version, copiez à nouveau.`
                    : `Aucune copie permanente. Les tâches planifiées en ont besoin : Fixit peut se copier dans ${infos.exe_permanent}.`}
              </p>
              <div className="flex gap-2">
                {!infos.est_copie_permanente && (
                  <button type="button" className="btn-secondaire btn-petit" onClick={() => void copier()}>
                    <Icone nom="file_copy" className="text-[16px]" /> Copier dans ProgramData
                  </button>
                )}
                <BoutonCopier valeur={infos.exe_actuel} libelle="Copier le chemin" />
              </div>
              <AvisBox avis={avis} />
            </>
          )}
        </Groupe>
        <Groupe titre="Versions de Windows prises en charge" icone="verified">
          <ul className="list-inside list-disc text-sm text-ink">
            <li>Windows 11 25H2 (build 26200), 26H1 (28000), 26H2 (26300) et suivantes.</li>
            <li>Windows 11 24H2 (build 26100) : éditions Entreprise et Éducation seulement.</li>
          </ul>
          <p className="text-sm text-slate">Les autres versions sont refusées avec un message clair. Les actions risquées sont aussi refusées sur un poste géré (domaine, Entra ID, Intune).</p>
        </Groupe>
        <Groupe titre="Journal" icone="description">
          <p className="text-sm text-slate">
            Chaque action est écrite dans <span className="font-mono text-xs">{infos?.journal ?? "C:\\fixit-log.txt"}</span> avant d'être lancée. Si l'écriture est impossible, les actions risquées sont bloquées. Les mots de passe et clés Wi-Fi n'y figurent jamais.
          </p>
        </Groupe>
      </div>
    </>
  );
}
