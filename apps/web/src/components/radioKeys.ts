import { useRef, type KeyboardEvent } from 'react';

/** The keys of a radio group drawn as cards: one tab stop, the arrows move and choose (mirrored in a right-to-left page), Home and End go
 * to the ends, and a choice that is off is passed over. `at` is the chosen one, -1 when none is. */
export function useRadioKeys(count: number, at: number, choose: (i: number) => void, off: (i: number) => boolean = () => false) {
  const refs = useRef<(HTMLButtonElement | null)[]>([]);
  const free = [...Array(count).keys()].filter((i) => !off(i));
  const stop = free.includes(at) ? at : free[0] ?? 0;
  const onKeyDown = (e: KeyboardEvent<HTMLElement>) => {
    if (!free.length) return;
    const rtl = getComputedStyle(e.currentTarget).direction === 'rtl';
    const step = { ArrowRight: rtl ? -1 : 1, ArrowLeft: rtl ? 1 : -1, ArrowDown: 1, ArrowUp: -1 }[e.key];
    const from = free.indexOf(at);
    const to = step !== undefined ? ((from >= 0 ? from : step > 0 ? -1 : 0) + step + free.length) % free.length : e.key === 'Home' ? 0 : e.key === 'End' ? free.length - 1 : undefined;
    if (to === undefined) return;
    e.preventDefault();
    const i = free[to]!;
    choose(i);
    refs.current[i]?.focus();
  };
  return { onKeyDown, item: (i: number) => ({ ref: (el: HTMLButtonElement | null) => { refs.current[i] = el; }, tabIndex: i === stop ? 0 : -1 }) };
}
