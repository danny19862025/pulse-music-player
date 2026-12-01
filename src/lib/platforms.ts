// The platforms you can pick on the start page. Each is its own workspace:
// own pages, own colour, own search. The player bar is shared by all.
import type { IconName } from "./components/Icon.svelte";
import type { View } from "./state.svelte";

export type PlatformId = "local" | "server" | "youtube" | "spotify" | "apple" | "soundcloud";
export type NavItem = { label: string; icon: IconName; view: View };

export type Platform = {
  id: PlatformId;
  name: string;
  /** Workspace colour; null = your own accent (Settings → Appearance). */
  color: string | null;
  tagline: string;
  /** Placeholder for the search bar; null = no search in this workspace. */
  search: string | null;
  nav: NavItem[];
};

export const PLATFORMS: Platform[] = [
  {
    id: "local",
    name: "Local library",
    color: null,
    tagline: "Your own music files: gapless, bit-perfect, ReplayGain and EQ. Albums, artists, playlists and instant search.",
    search: "Search your library…",
    nav: [
      { label: "Albums", icon: "album", view: { kind: "albums" } },
      { label: "Artists", icon: "artist", view: { kind: "artists" } },
      { label: "Tracks", icon: "tracks", view: { kind: "tracks" } },
      { label: "Recently added", icon: "clock", view: { kind: "recent" } },
    ],
  },
  {
    id: "server",
    name: "My server",
    color: "#8b5cf6",
    tagline: "Stream your own Jellyfin or Navidrome server at original quality through Pulse's player.",
    search: "Search your server…",
    nav: [
      { label: "Albums", icon: "album", view: { kind: "source", id: "server", tab: "albums" } },
      { label: "Artists", icon: "artist", view: { kind: "source", id: "server", tab: "artists" } },
      { label: "Playlists", icon: "list", view: { kind: "source", id: "server", tab: "playlists" } },
      { label: "Search", icon: "search", view: { kind: "source", id: "server", tab: "search" } },
    ],
  },
  {
    id: "youtube",
    name: "YouTube Music",
    color: "#ff2d55",
    tagline: "Your YouTube playlists and liked videos, plus search, played in YouTube's official player inside Pulse.",
    search: "Search YouTube…",
    nav: [
      { label: "Playlists", icon: "list", view: { kind: "source", id: "youtube", tab: "playlists" } },
      { label: "Liked", icon: "heart", view: { kind: "source", id: "youtube", tab: "liked" } },
      { label: "Search", icon: "search", view: { kind: "source", id: "youtube", tab: "search" } },
      { label: "YouTube Music website", icon: "globe", view: { kind: "source", id: "youtube", tab: "website" } },
    ],
  },
  {
    id: "spotify",
    name: "Spotify",
    color: "#1db954",
    tagline: "Browse your playlists, albums and liked songs and control Spotify from Pulse (Premium).",
    search: "Search Spotify…",
    nav: [
      { label: "Playlists", icon: "list", view: { kind: "source", id: "spotify", tab: "playlists" } },
      { label: "Albums", icon: "album", view: { kind: "source", id: "spotify", tab: "albums" } },
      { label: "Liked songs", icon: "heart", view: { kind: "source", id: "spotify", tab: "liked" } },
      { label: "Search", icon: "search", view: { kind: "source", id: "spotify", tab: "search" } },
    ],
  },
  {
    id: "apple",
    name: "Apple Music",
    color: "#fa233b",
    tagline: "Apple's own Apple Music web player, inside Pulse. Sign in with your Apple ID.",
    search: null,
    nav: [{ label: "Apple Music", icon: "globe", view: { kind: "source", id: "apple" } }],
  },
  {
    id: "soundcloud",
    name: "SoundCloud",
    color: "#ff5500",
    tagline: "SoundCloud's own website inside Pulse: search tracks and remixes, your likes, playlists and feed.",
    search: null,
    nav: [{ label: "SoundCloud", icon: "globe", view: { kind: "source", id: "soundcloud" } }],
  },
];

export const platformById = (id: PlatformId | null) => PLATFORMS.find((p) => p.id === id) ?? null;

/** Which workspace a page belongs to (undefined = shared, e.g. Settings). */
export function platformOf(v: View): PlatformId | null | undefined {
  switch (v.kind) {
    case "home":
      return null;
    case "settings":
      return undefined;
    case "source":
      return v.id === "local" ? "local" : v.id;
    case "spotify-list":
      return "spotify";
    default:
      return "local";
  }
}

/** The first page of a workspace. */
export const startView = (id: PlatformId): View => platformById(id)!.nav[0].view;
