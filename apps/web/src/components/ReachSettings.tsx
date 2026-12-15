import { lazy, Suspense, useEffect, useState } from 'react';
import { t } from '../i18n';
import type { Reach } from '../net/hubReach';
import { visible } from '../net/view';
import { SettingsCard } from './SettingsCard';

const QrAddress = lazy(() => import('./QrAddress'));

// ADR-0067 Amendment A, A2: for the owner, read only: how this Agora can be reached from outside the machine. Nothing here changes it.
export function ReachSettings({ load, address }: { load: () => Promise<Reach | undefined>; address?: string }) {
  const [reach, setReach] = useState<Reach>();
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let live = true;
    void load().then((r) => { if (live) { setReach(r); setFailed(!r); } }, () => { if (live) setFailed(true); });
    return () => { live = false; };
  }, [load]);
  const ts = reach?.tailscale;
  const rows: [string, string, boolean?][] = reach ? [
    [t('reach-password'), t(reach.passwordSet ? 'reach-password-set' : 'reach-password-not-set')],
    [t('reach-listen'), reach.listen ? `${reach.listen.addr} · ${t(reach.listen.beyondLoopback ? 'reach-listen-beyond' : 'reach-listen-local')}` : t('reach-listen-none')],
    [t('reach-tailscale'), ts?.state === 'ok' ? t('reach-tailscale-ok', { name: visible(ts.name) }) : t(`reach-tailscale-${ts?.state ?? 'error'}`)],
    [t('reach-serve'), reach.serve ? `${visible(reach.serve.name)}:${reach.serve.port}` : t('reach-serve-none')],
    ...(reach.foreignServe ? [[t('reach-foreign'), t('reach-foreign-text'), true] as [string, string, boolean]] : []),
    ...(reach.funnel ? [[t('reach-funnel'), t('reach-funnel-text'), true] as [string, string, boolean]] : []),
    [t('reach-proxy'), reach.proxy.state === 'on' ? reach.proxy.hosts.map(visible).join(', ') : t(`reach-proxy-${reach.proxy.state}`)],
    ...(reach.names.length ? [[t('reach-names'), reach.names.map(visible).join(', ')] as [string, string]] : []),
  ] : [];
  return (
    <SettingsCard id="reach" icon="globe" title={t('reach-title')} description={t('reach-desc')}>
      {failed && !reach && <p role="alert" className="set-item__alert">{t('reach-load-failed')}</p>}
      {reach && (
        <ul className="set-list" data-reach>
          {rows.map(([label, value, warn]) => (
            <li key={label} className="set-item">
              <span className="set-item__main">
                <span className="set-item__name">{label}</span>
                <span className={warn ? 'set-item__meta text-danger' : 'set-item__meta'}><bdi>{value}</bdi></span>
              </span>
            </li>
          ))}
        </ul>
      )}
      {reach && address && (
        <div className="set-item" data-reach-open>
          <Suspense fallback={null}><QrAddress address={address} label={t('reach-qr-label', { address: visible(address) })} /></Suspense>
          <span className="set-item__main">
            <span className="set-item__name">{t('reach-qr')}</span>
            <span className="set-item__meta mono"><bdi>{visible(address)}</bdi></span>
          </span>
        </div>
      )}
      <p className="set-item__meta m-0">{t('reach-https-note')}</p>
    </SettingsCard>
  );
}
