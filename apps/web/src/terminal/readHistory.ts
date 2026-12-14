// ADR-0186. Only ADR-0100 kind 4 replay frames contain retained rows. The node
// emits wrapped runs without a separator, CRLF between logical lines, SGR for
// styles, and a final cursor move with padding feeds (agora-node/src/history.rs).
import { HISTORY_PENDING_MAX } from './frames';
import type { TerminalSource } from './source';

export function historyRows(history?: Uint8Array): string[] {
  if (!history?.length || history.length > HISTORY_PENDING_MAX) return [];
  const text = new TextDecoder().decode(history)
    .replace(/\x1b\[\d+;1H\n*$/, '')
    .replace(/\x1b(?:\[[0-9;?]*[a-zA-Z]|\(B)|\x0f/g, '')
    .replace(/\r\n$/, '');
  return text.trim() ? text.split('\r\n') : [];
}

// One snapshot per explicit request. Never type, resize, or retain the live screen.
export function readHistory(source: TerminalSource, historyLines: number, done: (rows?: string[]) => void) {
  let closed = false;
  const close = () => {
    if (closed) return;
    closed = true;
    clearTimeout(timer);
    session?.close();
  };
  const timer = setTimeout(() => { close(); done(); }, 10000);
  let session: ReturnType<TerminalSource['connect']> | undefined;
  try {
    session = source.connect(event => {
      if (event.type === 'data') event.done?.();
      if (closed || (event.type !== 'snapshot' && event.type !== 'exit')) return;
      close();
      done(event.type === 'snapshot' ? historyRows(event.history) : []);
    }, { historyLines });
    if (closed) session.close(); // A local source can answer synchronously.
  } catch {
    if (!closed) { close(); done(); }
  }
  return close;
}
