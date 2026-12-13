import { useEffect, useState } from 'react';

/** How much shorter the visible page gets before it is a keyboard and not a browser's own bar sliding in. */
const KEYBOARD = 120;

/** The part of the page a touch keyboard leaves in view, while one is open; undefined without one. iOS lays the keyboard over the page and
 *  moves the view inside it, Android makes the page shorter: both show as a shorter visual viewport than this width had before. */
export function useKeyboardRoom(): { top: number; height: number } | undefined {
  const [room, setRoom] = useState<{ top: number; height: number } | undefined>();
  useEffect(() => {
    const view = window.visualViewport;
    if (!view) return;
    let width = 0, full = 0;
    const read = () => {
      // Pinching makes the view shorter too: measured as if it were not zoomed, and left alone while it is.
      const height = view.height * view.scale, wide = Math.round(view.width * view.scale);
      if (wide !== width) { width = wide; full = height; }
      full = Math.max(full, height);
      const open = full - height > KEYBOARD && view.scale < 1.05;
      setRoom((was) => (!open ? undefined : was && was.top === view.offsetTop && was.height === height ? was : { top: view.offsetTop, height }));
    };
    read();
    view.addEventListener('resize', read);
    view.addEventListener('scroll', read);
    return () => { view.removeEventListener('resize', read); view.removeEventListener('scroll', read); };
  }, []);
  return room;
}
