import { t } from '../i18n';
import { Icon } from './Icon';
import { Tooltip } from './kit';

/** The (i) after a choice in the start window: what it means, for a pointer, the keyboard and a tap. `about` names the choice. */
export function StartInfo({ about, text }: { about: string; text: string }) {
  return <Tooltip text={text}><button type="button" className="start-info" aria-label={t('start-about', { name: about })}><Icon name="info" className="size-4" /></button></Tooltip>;
}
