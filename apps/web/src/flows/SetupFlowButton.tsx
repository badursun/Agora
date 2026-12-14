import { useState } from 'react';
import { Icon } from '../components/Icon';
import { Button } from '../components/kit';
import { t } from '../i18n';
import type { FlowSource, ProjectFlow } from './flowSource';

/** Set up a flow… (or Change…, Set up again…) as a button with its dialog, for the owner where this window can enable a flow. */
export function SetupFlowButton({ source, flowKey, current, label, variant = 'secondary', size = 'sm' }: {
  source: FlowSource; flowKey: string; current?: ProjectFlow; label: string; variant?: 'primary' | 'secondary' | 'ghost'; size?: 'sm' | 'md';
}) {
  const [Dialog, setDialog] = useState<typeof import('./SetupFlow').SetupFlowDialog>();
  const [loading, setLoading] = useState(false);
  const [failed, setFailed] = useState(false);
  const open = async () => {
    setFailed(false);
    setLoading(true);
    try {
      const { SetupFlowDialog } = await import('./SetupFlow');
      setDialog(() => SetupFlowDialog);
    } catch {
      setFailed(true);
    } finally {
      setLoading(false);
    }
  };
  if (!source.owner(flowKey)) return null;
  return <>
    <Button size={size} variant={variant} data-flow-setup-open="" aria-busy={loading} disabled={loading} onClick={() => void open()}><Icon name={current ? 'pencil' : 'flow'} className="size-3.5" />{label}</Button>
    {failed && <span role="alert" className="text-caption text-danger">{t('flow-setup-failed')}</span>}
    {Dialog && <Dialog source={source} flowKey={flowKey} current={current} onClose={() => setDialog(undefined)} />}
  </>;
}
