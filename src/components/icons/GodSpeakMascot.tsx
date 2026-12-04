/** Mascote do GodSpeak: um microfone simpático. O contorno e o rosto seguem o tema (`mascot-line`). */
const GodSpeakMascot = ({ className = "" }: { className?: string }) => {
  return (
    <svg
      viewBox="0 0 151 165"
      className={className}
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      aria-hidden="true"
    >
      {/* suporte, haste e base */}
      <path
        d="M28 74C28 110 50 128 75.5 128C101 128 123 110 123 74"
        className="stroke-mascot-line"
        strokeWidth="9"
        strokeLinecap="round"
      />
      <path
        d="M75.5 128V150M48 152H103"
        className="stroke-mascot-line"
        strokeWidth="9"
        strokeLinecap="round"
      />
      {/* cápsula do microfone */}
      <rect
        x="47"
        y="8"
        width="57"
        height="93"
        rx="28.5"
        className="fill-logo-primary stroke-mascot-line"
        strokeWidth="7"
      />
      {/* rosto */}
      <circle cx="64" cy="46" r="4.5" className="fill-mascot-line" />
      <circle cx="87" cy="46" r="4.5" className="fill-mascot-line" />
      <path
        d="M63 62C68 72 83 72 88 62"
        className="stroke-mascot-line"
        strokeWidth="5"
        strokeLinecap="round"
      />
    </svg>
  );
};

export default GodSpeakMascot;
