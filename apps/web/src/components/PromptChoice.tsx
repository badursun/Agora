import { useEffect, useState } from 'react';
import { t } from '../i18n';
import { visible } from '../net/hidden';
import { sharedRevision } from '../net/share';
import type { PromptSelection, SharedItem, SharedSource } from '../net/share';

export function PromptChoice({ source, project, kind, value, change, disabled }: {
  source: SharedSource; project: string; kind: string; value?: PromptSelection;
  change: (choice?: PromptSelection) => void; disabled: boolean;
}) {
  const [items, setItems] = useState<SharedItem[]>();
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let active = true;
    source.list().then(rows => {
      if (active) setItems(rows.filter(x => x.kind === 'system_prompt' && x.systemPrompt
        && (!x.scope.projectId || x.scope.projectId === project) && (!x.scope.kinds.length || x.scope.kinds.includes(kind))));
    }, () => { if (active) setFailed(true); });
    return () => { active = false; };
  }, [source, project, kind]);
  const shared = value?.edit === undefined ? value?.item : undefined;
  const [revision, setRevision] = useState<{item: SharedItem; id: string}>();
  useEffect(() => {
    let active = true;
    if (shared) void sharedRevision(shared).then(id => {
      if (active) setRevision({item: shared, id});
    }, () => { if (active) setRevision(undefined); });
    return () => { active = false; };
  }, [shared]);
  if (failed) return <p role="status">{t('shared-load-failed')}</p>;
  if (!items?.length) return null;
  const text = value?.edit ?? value?.item.systemPrompt?.text ?? '';
  return <div className="grid min-w-0 gap-2 text-sm">
    <label className="grid gap-1">{t('shared-prompt')}
      <select className="min-w-0" disabled={disabled} value={value?.item.name ?? ''} onChange={event => {
        const item = items.find(x => x.name === event.target.value);
        change(item ? { item } : undefined);
      }}>
        <option value="">{t('prompt-none')}</option>
        {items.map(x => <option key={x.name} value={x.name}>{visible(x.name)}</option>)}
      </select>
    </label>
    {value && <>
      <span className="break-words text-muted">{visible(value.item.systemPrompt?.description ?? '')}{shared && revision?.item === shared && <bdi> · {revision.id.slice(0,10)}</bdi>}</span>
      <details>
        <summary className="cursor-pointer break-words">{visible(text.slice(0,96))}{text.length > 96 ? '…' : ''}</summary>
        <pre className="max-h-48 overflow-auto whitespace-pre-wrap break-words">{visible(text)}</pre>
      </details>
      <label className="flex items-center gap-2">
        <input type="checkbox" checked={value.edit !== undefined} disabled={disabled}
          onChange={e => change(e.target.checked ? {item: value.item, edit: text} : {item: value.item})} />
        {t('prompt-private')}
      </label>
      {value.edit !== undefined && <textarea aria-label={t('shared-instructions')} disabled={disabled} rows={5} value={value.edit}
        onChange={e => change({item: value.item, edit: e.target.value})} />}
      <span className="text-muted">{t('prompt-snapshot')}</span>
    </>}
  </div>;
}
