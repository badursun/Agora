import { useEffect, useLayoutEffect, useRef, type ReactNode } from 'react';
import type { TerminalSource } from '../terminal/source';

// ADR-0072: removing the last relay of the smallest viewer grows the terminal for
// everyone else. Bridge a view change before TerminalView's passive cleanup, and
// close after its new subscription. No renderer, keyboard, clipboard or DOM behind
// Conversation. Opening directly on a conversation needs no bridge.
export function TerminalSurface({ source, reading, children }: { source?: TerminalSource; reading: boolean; children: ReactNode }) {
  const previous = useRef<TerminalSource | undefined>(undefined);
  const relay = useRef<ReturnType<TerminalSource['connect']> | undefined>(undefined);
  useLayoutEffect(() => {
    const bridge = reading && source && previous.current === source;
    previous.current = reading ? undefined : source;
    if (!bridge) return;
    relay.current = source.connect(event => { if (event.type === 'data') event.done?.(); });
  }, [source, reading]);
  useEffect(() => {
    const session = relay.current;
    relay.current = undefined;
    if (session) return () => { queueMicrotask(() => session.close()); };
  }, [source, reading]);
  return children;
}
