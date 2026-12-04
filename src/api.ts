import { demoActif, demoAppel, demoEcouter } from "./demo";

/**
 * Fine couche au-dessus des commandes Tauri. Hors de l'application (navigateur simple, `npm run web`), les appels sont
 * refusés, sauf en mode démonstration (`/?demo`) qui sert des données fictives pour relire et capturer l'interface.
 */
export const dansTauri = () => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export async function appeler<T>(commande: string, args?: Record<string, unknown>): Promise<T> {
  if (!dansTauri()) {
    if (demoActif()) return demoAppel(commande, args) as Promise<T>;
    throw new Error("Hors de l'application");
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(commande, args);
}

/** Écoute les événements d'exécution (`fixit://evenement`). Renvoie la fonction qui arrête l'écoute. */
export async function ecouterEvenements<T>(rappel: (e: T) => void): Promise<() => void> {
  if (!dansTauri()) return demoActif() ? demoEcouter(rappel as (e: unknown) => void) : () => {};
  const { listen } = await import("@tauri-apps/api/event");
  return listen<T>("fixit://evenement", (e) => rappel(e.payload));
}

/** Boîte « Enregistrer sous » puis écriture du fichier (le Rust n'accepte que .txt et .cmd). */
export async function enregistrerTexte(nomSuggere: string, contenu: string): Promise<string | null> {
  if (!dansTauri()) {
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([contenu], { type: "text/plain" }));
    a.download = nomSuggere;
    a.click();
    return nomSuggere;
  }
  const { save } = await import("@tauri-apps/plugin-dialog");
  const ext = nomSuggere.split(".").pop() ?? "txt";
  const chemin = await save({ defaultPath: nomSuggere, filters: [{ name: ext.toUpperCase(), extensions: [ext] }] });
  if (!chemin) return null;
  await appeler("enregistrer_texte", { chemin, contenu });
  return chemin;
}
