import { qrPath } from '../net/qr';

// ADR-0067 Amendment A, A5.4: a QR code of an address (the address only, never a token or a code), drawn as one SVG path. It is
// loaded on demand, so the first load of the window does not carry the encoder. Nothing for an address too long to encode.
export default function QrAddress({ address, label }: { address: string; label: string }) {
  const q = qrPath(address);
  if (!q) return null;
  return (
    <svg role="img" aria-label={label} viewBox={`0 0 ${q.size} ${q.size}`} shapeRendering="crispEdges" width="144" height="144" className="reach-qr" data-qr>
      <rect width={q.size} height={q.size} fill="#fff" />
      <path d={q.d} fill="#000" />
    </svg>
  );
}
