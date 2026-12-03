/** Logo Fixit : carré arrondi turquoise (palette des icônes Arobase) et clé à molette blanche. Même dessin que branding/icone.svg. */
export function Logo({ taille = 20 }: { taille?: number }) {
  return (
    <svg width={taille} height={taille} viewBox="0 0 1133.9 1133.9" role="img" aria-label="Fixit" className="shrink-0">
      <path d="M865.5,1074.3c-199,13.3-398.1,13.3-597.1,0c-112-7.5-201.3-96.7-208.8-208.8c-13.3-199-13.3-398.1,0-597.1c7.5-112,96.7-201.3,208.8-208.8c199-13.3,398.1-13.3,597.1,0c112,7.5,201.3,96.7,208.8,208.8c13.3,199,13.3,398.1,0,597.1C1066.8,977.5,977.5,1066.8,865.5,1074.3z" fill="#0D9488" />
      <g fill="none" stroke="#fff" strokeWidth="86" strokeLinecap="round" strokeLinejoin="round">
        <path d="M770 250a190 190 0 0 0-248 248L260 760a82 82 0 0 0 116 116l262-262a190 190 0 0 0 248-248l-126 126-98-28-28-98z" />
      </g>
    </svg>
  );
}
