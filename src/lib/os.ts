/** Which desktop the app is running on, read from the web view (no IPC needed). */
const ua = typeof navigator === "undefined" ? "" : navigator.userAgent;
export const isWindows = /Windows/i.test(ua);
export const isMac = !isWindows && /Mac OS X|Macintosh/i.test(ua);
export const isLinux = !isWindows && !isMac;

/** Where sign-ins are kept, in the system's own words. */
export const credentialStore = isWindows
  ? "Windows Credential Manager"
  : isMac
    ? "the macOS Keychain"
    : "your system keyring (Secret Service)";

/** Bit-perfect exclusive output is built on WASAPI, so it's Windows only for now. */
export const hasExclusiveMode = isWindows;
