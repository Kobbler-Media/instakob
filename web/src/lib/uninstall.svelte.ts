import { post } from './api';
import { wizard } from './wizard.svelte';

/** What the Removed screen reports back, set by the uninstall that sent people there. */
export const removal = $state({ deletedData: false, exiting: true });

export async function uninstall(deleteData: boolean) {
	const r = await post<{ exiting: boolean }>('/api/uninstall', { delete_data: deleteData });
	removal.deletedData = deleteData;
	removal.exiting = r?.exiting ?? true;
	wizard.view = 'removed';
}
