// Shared track actions used by every list (context menu + buttons).
import { api, type Track } from "./api";
import type { MenuItem } from "./components/ContextMenu.svelte";
import { ask } from "./components/Prompt.svelte";
import { attempt, library, nav, serverPlayer, toasts } from "./state.svelte";

export async function addToNewPlaylist(trackIds: number[]) {
  const name = await ask("New playlist", "", "Create");
  if (!name) return;
  const id = await attempt(api.playlistCreate(name, trackIds));
  if (id !== undefined) {
    await library.refreshPlaylists();
    toasts.show(trackIds.length ? `Added to “${name}”` : `Created “${name}”`);
  }
}

export async function addToPlaylist(id: number, name: string, trackIds: number[]) {
  await attempt(api.playlistAdd(id, trackIds));
  await library.refreshPlaylists();
  toasts.show(`Added ${trackIds.length === 1 ? "1 track" : `${trackIds.length} tracks`} to “${name}”`);
}

/**
 * Menu for `selection` (tracks acted on). `context` is the whole list the click
 * came from, so "Play" can queue the rest of the list after the clicked track.
 */
export function trackMenu(
  selection: Track[],
  opts: { context?: Track[]; index?: number; onRemove?: () => void } = {},
): MenuItem[] {
  const ids = selection.map((t) => t.id);
  const items: MenuItem[] = [
    {
      label: "Play",
      action: () =>
        opts.context && opts.index !== undefined
          ? api.playTracks(
              opts.context.map((t) => t.id),
              opts.index,
            )
          : api.playTracks(ids, 0),
    },
    { label: "Play next", action: () => api.enqueue(ids, true).then(() => toasts.show("Playing next")) },
    { label: "Add to queue", action: () => api.enqueue(ids, false).then(() => toasts.show("Added to queue")) },
    {
      label: "Add to playlist",
      submenu: [
        { label: "＋ New playlist…", action: () => addToNewPlaylist(ids) },
        ...library.playlists.map((p) => ({ label: p.name, action: () => addToPlaylist(p.id, p.name, ids) })),
      ],
    },
  ];
  if (selection.length === 1) {
    const t = selection[0];
    items.push({
      label: "Go to album",
      action: () => {
        const album = library.albums.find((a) => a.title === t.album && a.artist === t.albumArtist);
        if (album) nav.go({ kind: "album", album });
      },
    });
    items.push({ label: "Go to artist", action: () => nav.go({ kind: "artist", name: t.albumArtist }) });
  }
  if (opts.onRemove) items.push({ label: "Remove from playlist", action: opts.onRemove, danger: true });
  return items;
}

/** Menu for tracks from your media server: they only go into the server queue. */
export function serverTrackMenu(selection: Track[], opts: { context?: Track[]; index?: number } = {}): MenuItem[] {
  const ids = selection.map((t) => t.id);
  const c = serverPlayer.cmd;
  return [
    {
      label: "Play",
      action: () =>
        opts.context && opts.index !== undefined ? c.playTracks(opts.context.map((t) => t.id), opts.index) : c.playTracks(ids, 0),
    },
    { label: "Play next", action: () => c.enqueue(ids, true).then(() => toasts.show("Playing next")) },
    { label: "Add to queue", action: () => c.enqueue(ids, false).then(() => toasts.show("Added to queue")) },
  ];
}
