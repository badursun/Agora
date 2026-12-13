// The start window's ways to a folder, one at a time: the known folders, the machine's folders, a repository to clone.
import { t } from '../i18n';
import type { IconName } from './Icon';
import { StartTabs } from './StartTabs';

export type FolderTab = 'known' | 'browse' | 'clone';
const WORDS: Record<FolderTab, { label: string; title: string; icon: IconName }> = {
  known: { label: 'start-way-known', title: 'ide-folder-known', icon: 'history' },
  browse: { label: 'start-way-browse', title: 'start-browse', icon: 'folder' },
  clone: { label: 'start-clone-open', title: 'start-clone-open', icon: 'download' },
};

export function FolderTabs({ tabs, value, disabled, onChange }: { tabs: readonly FolderTab[]; value: FolderTab; disabled?: boolean; onChange: (tab: FolderTab) => void }) {
  return <StartTabs label={t('start-folder-ways')} value={value} disabled={disabled} onChange={onChange}
    tabs={tabs.map((tab) => ({ value: tab, label: t(WORDS[tab].label), title: t(WORDS[tab].title), icon: WORDS[tab].icon }))} />;
}
