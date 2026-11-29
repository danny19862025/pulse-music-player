// Shared flag: true while the Shortcuts editor records a key, so the global
// shortcut handler doesn't act on the keys being assigned.
export const capturingShortcut = $state({ active: false });
