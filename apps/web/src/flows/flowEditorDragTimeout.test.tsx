// @vitest-environment jsdom
// Replay of the shared-folder pile: dragging a wait's timeout way onto a step gives it its time limit with the way, as choosing the step in the select does
// (a timeout without `seconds` is a flow the reader refuses).
import { act, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { afterEach, describe, expect, it } from 'vitest';
import { commandWords, FlowEditor, hasComment, wholeNumber } from './FlowEditor';
import { readFlow } from './flowRead';
import { LEAD_DEV_REVIEW_TOML } from './flowTemplate';

const enc = new TextEncoder();
// A branch whose two ways meet again (flowEdit.test.ts): `yes` and `no` can change places.
const FORK = `format = 1
name = "fork"

[[steps]]
id = "take"
kind = "take"
next = "c"

[[steps]]
id = "c"
kind = "check"
argv = ["true"]
next = "b"

[[steps]]
id = "b"
kind = "branch"
if_true = "yes"
if_false = "no"

[[steps]]
id = "yes"
kind = "message"
to = "leader"
text = "yes"
next = "end"

[[steps]]
id = "no"
kind = "message"
to = "person"
text = "no"
next = "end"

[[steps]]
id = "end"
kind = "move"
column = "doing"
next = "take"
`;
let host: HTMLDivElement;
let latest = '';
/** The editor as Set up holds it: the text is the state, read again on every change. */
function Holder({ start }: { start: string }) {
  const [text, setText] = useState(start);
  latest = text;
  const r = readFlow(enc.encode(text));
  return r.ok ? <FlowEditor flow={r.flow} text={text} onChange={setText} /> : <p data-unread="">{r.error.code}</p>;
}
const mount = (text = LEAD_DEV_REVIEW_TOML) => {
  host = document.createElement('div'); document.body.append(host);
  act(() => createRoot(host).render(<Holder start={text} />));
};
const q = <E extends Element = HTMLElement>(s: string) => document.querySelector<E>(s);
const qa = (s: string) => Array.from(document.querySelectorAll<HTMLElement>(s));
const click = (el: Element | null) => act(() => { (el as HTMLElement).click(); });
const choose = (el: HTMLSelectElement | null, value: string) => act(() => {
  Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value')!.set!.call(el, value);
  el!.dispatchEvent(new Event('change', { bubbles: true }));
});
const type = (el: HTMLInputElement | null, value: string) => {
  act(() => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(el, value);
    el!.dispatchEvent(new Event('input', { bubbles: true }));
  });
  act(() => { el!.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })); });
};
const order = () => qa('[data-flow-step]').map((li) => li.dataset.flowStep);
afterEach(() => { host?.remove(); document.body.innerHTML = ''; });


describe('dragging a wait\'s timeout way (replay)', () => {
  it('gives it its time limit with the way, so the flow still reads', () => {
    mount();
    click(q('[data-flow-edit-step="2"]'));
    expect(q('[data-flow-edit-way="timeout"] [data-flow-edit-field="seconds"]')).toBeNull();
    // Rows are 40 px apart; the step with index 8 is the one the way is dropped on.
    const original = HTMLElement.prototype.getBoundingClientRect;
    HTMLElement.prototype.getBoundingClientRect = function (this: HTMLElement) {
      const i = Number(this.dataset.flowEditStep ?? NaN);
      const top = Number.isFinite(i) ? i * 40 : 0;
      return { top, bottom: top + 40, left: 0, right: 100, width: 100, height: 40, x: 0, y: top, toJSON() {} } as DOMRect;
    };
    try {
      const dot = q('[data-flow-edit-end="timeout"]')!;
      const fire = (type: string, y: number) => act(() => { dot.dispatchEvent(Object.assign(new MouseEvent(type, { bubbles: true, cancelable: true, button: 0, clientY: y }), { pointerId: 1 })); });
      fire('pointerdown', 8 * 40 + 20);
      fire('pointermove', 8 * 40 + 20);
      fire('pointerup', 8 * 40 + 20);
    } finally {
      HTMLElement.prototype.getBoundingClientRect = original;
    }
    expect(q('[data-unread]')).toBeNull();
    expect(latest).toContain('seconds = 600');
    expect(latest).toContain('timeout = "tell-leader"');
  });
});
