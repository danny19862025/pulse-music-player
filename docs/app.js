(() => {
  const SOURCES = {
    local: {
      accent: '#ff6b4a',
      badge: tr('Phase 1 · Native Rust Engine'),
      format: tr('FLAC 24-bit / 96 kHz'),
      title: 'Local Library',
      desc: tr('Multi-folder parallel incremental scanning with live folder watching, instant SQLite FTS5 accent-insensitive search, and sample-exact gapless playback through Rust (symphonia + rubato + cpal).'),
      bullets: [
        tr('Read-only library scanning — your music files are never modified'),
        tr('Bit-perfect WASAPI exclusive output on Windows; PipeWire / PulseAudio / ALSA on Linux'),
        tr('Playlists with M3U / M3U8 import & export, crossfade (never inside an album)'),
      ],
      track: 'Dawn Over Kyoto (Remastered)',
      sub: 'Local Library',
    },
    server: {
      accent: '#8b5cf6',
      badge: tr('Phase 4 · My Server'),
      format: tr('Original Quality Stream'),
      title: 'Jellyfin & Navidrome / Subsonic',
      desc: tr('Browse albums, artists, and playlists from your self-hosted Jellyfin, Navidrome, Gonic, or Airsonic server — streamed directly into Pulse’s Rust audio engine without transcoding.'),
      bullets: [
        tr('Gapless playback, ReplayGain, 10-band EQ & bit-perfect WASAPI (Windows) all apply'),
        tr('Separate server queue & player — automatically pauses local audio'),
        tr('Credentials stored strictly in your OS credential store (Windows Credential Manager or Linux Secret Service)'),
      ],
      track: 'Midnight Tape (Self-Hosted FLAC)',
      sub: 'Navidrome Server · Original Quality',
    },
    youtube: {
      accent: '#ff2d55',
      badge: tr('Phase 2 · Streaming'),
      format: tr('Official Web + Data API'),
      title: 'YouTube Music',
      desc: tr('Open the full YouTube Music website directly inside Pulse with your Google account, or browse your playlists, liked videos, and search driven by YouTube’s official player.'),
      bullets: [
        tr('Sign in straight away on the YouTube Music website section (Premium optional)'),
        tr('Optional Google Cloud Desktop OAuth for API playlists, liked videos & search'),
        tr('Keeps playing in the bottom bar while you explore other sections'),
      ],
      track: 'Velvet Horizon (Live Session)',
      sub: 'YouTube Music Section',
    },
    spotify: {
      accent: '#1db954',
      badge: tr('Phase 2 · Web API'),
      format: tr('Spotify Connect Control'),
      title: 'Spotify Workspace',
      desc: tr('Browse your library and remote-control the Spotify app on your PC or phone using Spotify’s official Web API with a free one-time developer Client ID setup.'),
      bullets: [
        tr('Uses official Web API + PKCE redirect (http://127.0.0.1:43821/callback)'),
        tr('Isolated Spotify queue and controls — never mixed with local audio'),
        tr('Tokens stored only in your OS credential store (Windows Credential Manager / Linux Secret Service)'),
      ],
      track: 'Afterglow Drive',
      sub: 'Spotify · Remote Control Active',
    },
    apple: {
      accent: '#fa233b',
      badge: tr('Phase 2 · Web Player'),
      format: tr('Official Apple Web Player'),
      title: 'Apple Music',
      desc: tr('Listen to Apple Music inside its own dedicated Pulse section using Apple’s official web player — sign in directly on Apple’s own page so Pulse never sees your password.'),
      bullets: [
        tr('Dedicated section with isolated WebView2 (Windows) / WebKitGTK overlay (Linux) session'),
        tr('Sign in directly with your Apple Account (note: Apple protected audio playback is Windows-only)'),
        tr('One-click sign-out clears saved webview data cleanly'),
      ],
      track: 'Glass Harbour (Spatial Mix)',
      sub: 'Apple Music Web Player',
    },
    soundcloud: {
      accent: '#ff5500',
      badge: tr('Phase 2 · Official Site'),
      format: tr('Web Section'),
      title: 'SoundCloud',
      desc: tr('Explore independent releases, remixes, and DJ sets inside SoundCloud’s dedicated Pulse section — free to listen immediately or sign in to access your likes.'),
      bullets: [
        tr('No account required for browsing and playback'),
        tr('Official SoundCloud website in its own conflict-free section'),
        tr('Fast switching back to Local Library or My Server anytime'),
      ],
      track: 'Warehouse Echoes (Live Set)',
      sub: 'SoundCloud Section',
    },
  };

  const shell = document.getElementById('studio-shell');
  const activeDsp = new Set(['wasapi', 'gapless', 'replaygain', 'eq']);
  let currentSource = 'local';

  function updateDspReadout() {
    const labels = [];
    if (activeDsp.has('wasapi')) labels.push('WASAPI Exclusive');
    if (activeDsp.has('gapless')) labels.push('Gapless');
    if (activeDsp.has('replaygain')) labels.push('ReplayGain');
    if (activeDsp.has('eq')) labels.push('10-Band EQ');

    const status = document.getElementById('engine-status');
    const sub = document.getElementById('src-sub');
    const src = SOURCES[currentSource];
    if (status) {
      status.textContent = labels.length ? `${labels.length} DSP active` : 'Direct output';
    }
    if (sub && src) {
      const usesEngine = currentSource === 'local' || currentSource === 'server';
      sub.textContent = usesEngine && labels.length
        ? `${src.sub} · ${labels.slice(0, 2).join(' · ')}`
        : src.sub;
    }
  }

  function renderSource(key) {
    const src = SOURCES[key];
    if (!src) return;
    currentSource = key;
    shell.style.setProperty('--st-accent', src.accent);
    document.querySelectorAll('.source-card').forEach((c) => {
      c.classList.toggle('active', c.dataset.source === key);
    });
    document.getElementById('src-badge').textContent = src.badge;
    document.getElementById('src-format').textContent = src.format;
    document.getElementById('src-title').textContent = src.title;
    document.getElementById('src-desc').textContent = src.desc;
    document.getElementById('src-track').textContent = src.track;
    document.getElementById('src-bullets').innerHTML = src.bullets.map((b) => `<li>${b}</li>`).join('');
    updateDspReadout();
  }

  document.querySelectorAll('.source-card').forEach((card) => {
    card.addEventListener('click', () => renderSource(card.dataset.source));
  });

  document.querySelectorAll('.theme-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      const theme = btn.dataset.theme;
      shell.dataset.theme = theme;
      document.querySelectorAll('.theme-btn').forEach((b) => b.classList.toggle('active', b === btn));
    });
  });

  document.querySelectorAll('.dsp-pill').forEach((pill) => {
    pill.addEventListener('click', () => {
      const key = pill.dataset.dsp;
      if (activeDsp.has(key)) {
        activeDsp.delete(key);
        pill.classList.remove('active');
      } else {
        activeDsp.add(key);
        pill.classList.add('active');
      }
      updateDspReadout();
    });
  });

  document.querySelectorAll('.copy-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      const txt = btn.dataset.copy || '';
      navigator.clipboard?.writeText(txt).catch(() => {});
      const old = btn.textContent;
      btn.textContent = tr('Copied!');
      setTimeout(() => { btn.textContent = old; }, 1600);
    });
  });

  renderSource('local');
})();
