/** Logo Fixit : carré arrondi turquoise (même style que les icônes Escale et MailBridge), clé à molette blanche et étincelle. Même dessin que branding/icone.svg. */
export function Logo({ taille = 20 }: { taille?: number }) {
  return (
    <svg width={taille} height={taille} viewBox="0 0 1134 1134" role="img" aria-label="Fixit" className="shrink-0">
      <rect width="1134" height="1134" rx="250" fill="#0D9488" />
      <g transform="translate(-40 24) translate(567 567) scale(1.14) translate(-567 -567) rotate(45 567 567) translate(0 30)">
        <circle cx="567" cy="350" r="190" fill="#fff" />
        <rect x="507" y="400" width="120" height="480" rx="60" fill="#fff" />
        <path d="M505 140H629V350H505Z" fill="#0D9488" />
        <circle cx="567" cy="350" r="62" fill="#0D9488" />
        <circle cx="567" cy="822" r="30" fill="#0D9488" />
      </g>
      <path d="M300 270L322 338L390 360L322 382L300 450L278 382L210 360L278 338Z" fill="#fff" transform="translate(-20 -20)" />
    </svg>
  );
}
