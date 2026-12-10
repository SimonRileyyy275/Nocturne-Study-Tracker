(() => {
  const AUTH_STORAGE_KEY = "nocturne_spotify_auth_v1";
  const PENDING_STORAGE_KEY = "nocturne_spotify_pending_v1";
  const CLIENT_ID_STORAGE_KEY = "nocturne_spotify_client_id_v1";

  const MOBILE_REDIRECT_URI = "com.nocturne.study://spotify-callback";
  const DESKTOP_REDIRECT_URI = "http://127.0.0.1:43821/callback";

  const SCOPES = [
    "user-read-private",
    "user-read-email",
    "user-read-playback-state",
    "user-modify-playback-state",
    "user-read-currently-playing",
    "playlist-read-private",
    "playlist-read-collaborative",
    "user-library-read",
  ].join(" ");

  const listeners = new Set();

  function getPlatform() {
    if (window.Capacitor && typeof window.Capacitor.isNativePlatform === "function" && window.Capacitor.isNativePlatform()) {
      return "mobile";
    }
    if (window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === "function") {
      return "desktop";
    }
    return "web";
  }

  function getRedirectUri() {
    const platform = getPlatform();
    if (platform === "mobile") return MOBILE_REDIRECT_URI;
    if (platform === "desktop") return DESKTOP_REDIRECT_URI;
    return `${window.location.origin}${window.location.pathname}`;
  }

  function getClientId() {
    try {
      return (localStorage.getItem(CLIENT_ID_STORAGE_KEY) || "").trim();
    } catch {
      return "";
    }
  }

  function setClientId(clientId) {
    try {
      const cleaned = (clientId || "").trim();
      if (cleaned) {
        localStorage.setItem(CLIENT_ID_STORAGE_KEY, cleaned);
      } else {
        localStorage.removeItem(CLIENT_ID_STORAGE_KEY);
      }
    } catch {
      // Ignore storage errors
    }
  }

  function loadAuth() {
    try {
      const raw = localStorage.getItem(AUTH_STORAGE_KEY);
      if (!raw) return null;
      return JSON.parse(raw);
    } catch {
      return null;
    }
  }

  function saveAuth(auth) {
    try {
      localStorage.setItem(AUTH_STORAGE_KEY, JSON.stringify(auth));
    } catch {
      // Ignore storage errors
    }
    notifyListeners(auth);
  }

  function clearAuth() {
    try {
      localStorage.removeItem(AUTH_STORAGE_KEY);
      localStorage.removeItem(PENDING_STORAGE_KEY);
    } catch {
      // Ignore storage errors
    }
    notifyListeners(null);
  }

  function notifyListeners(auth) {
    listeners.forEach((fn) => {
      try {
        fn(auth);
      } catch {
        // Ignore listener errors
      }
    });
  }

  function onAuthChange(fn) {
    listeners.add(fn);
    return () => listeners.delete(fn);
  }

  function isConnected() {
    const auth = loadAuth();
    return Boolean(auth && (auth.accessToken || auth.refreshToken));
  }

  function randomString(length) {
    const chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~";
    const bytes = new Uint8Array(length);
    if (window.crypto && typeof window.crypto.getRandomValues === "function") {
      window.crypto.getRandomValues(bytes);
    } else {
      for (let i = 0; i < length; i++) {
        bytes[i] = Math.floor(Math.random() * 256);
      }
    }
    let out = "";
    for (let i = 0; i < length; i++) {
      out += chars[bytes[i] % chars.length];
    }
    return out;
  }

  // Pure-JS SHA-256 fallback for contexts without crypto.subtle
  function sha256Fallback(ascii) {
    const rightRotate = (value, amount) => (value >>> amount) | (value << (32 - amount));
    const mathPow = Math.pow;
    const maxWord = mathPow(2, 32);
    let result = "";
    const words = [];
    const asciiBitLength = ascii.length * 8;
    const hash = (sha256Fallback.h = sha256Fallback.h || []);
    const k = (sha256Fallback.k = sha256Fallback.k || []);
    let primeCounter = k.length;
    const isComposite = {};
    for (let candidate = 2; primeCounter < 64; candidate++) {
      if (!isComposite[candidate]) {
        for (let i = 0; i < 313; i += candidate) {
          isComposite[i] = candidate;
        }
        hash[primeCounter] = (mathPow(candidate, 0.5) * maxWord) | 0;
        k[primeCounter++] = (mathPow(candidate, 1 / 3) * maxWord) | 0;
      }
    }
    ascii += "\x80";
    while ((ascii.length % 64) - 56) ascii += "\x00";
    for (let i = 0; i < ascii.length; i++) {
      const j = ascii.charCodeAt(i);
      words[i >> 2] |= j << (((3 - i) % 4) * 8);
    }
    words[words.length] = (asciiBitLength / maxWord) | 0;
    words[words.length] = asciiBitLength;

    const h = hash.slice(0, 8);
    for (let j = 0; j < words.length; ) {
      const w = words.slice(j, (j += 16));
      const oldHash = h.slice(0);
      for (let i = 0; i < 64; i++) {
        const w15 = w[i - 15];
        const w2 = w[i - 2];
        const a = h[0];
        const e = h[4];
        const temp1 =
          h[7] +
          (rightRotate(e, 6) ^ rightRotate(e, 11) ^ rightRotate(e, 25)) +
          ((e & h[5]) ^ (~e & h[6])) +
          k[i] +
          (w[i] =
            i < 16
              ? w[i]
              : (w[i - 16] +
                  (rightRotate(w15, 7) ^ rightRotate(w15, 18) ^ (w15 >>> 3)) +
                  w[i - 7] +
                  (rightRotate(w2, 17) ^ rightRotate(w2, 19) ^ (w2 >>> 10))) |
                0);
        const temp2 =
          (rightRotate(a, 2) ^ rightRotate(a, 13) ^ rightRotate(a, 22)) +
          ((a & h[1]) ^ (a & h[2]) ^ (h[1] & h[2]));
        h.unshift((temp1 + temp2) | 0);
        h[4] = (h[4] + temp1) | 0;
        h.pop();
      }
      for (let i = 0; i < 8; i++) {
        h[i] = (h[i] + oldHash[i]) | 0;
      }
    }
    const bytes = new Uint8Array(32);
    for (let i = 0; i < 8; i++) {
      bytes[i * 4] = (h[i] >>> 24) & 255;
      bytes[i * 4 + 1] = (h[i] >>> 16) & 255;
      bytes[i * 4 + 2] = (h[i] >>> 8) & 255;
      bytes[i * 4 + 3] = h[i] & 255;
    }
    void result;
    return bytes;
  }

  function base64UrlEncode(bytes) {
    let binary = "";
    for (let i = 0; i < bytes.length; i++) {
      binary += String.fromCharCode(bytes[i]);
    }
    return btoa(binary).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
  }

  async function generateCodeChallenge(verifier) {
    if (window.crypto && window.crypto.subtle && typeof window.crypto.subtle.digest === "function") {
      const data = new TextEncoder().encode(verifier);
      const digest = await window.crypto.subtle.digest("SHA-256", data);
      return base64UrlEncode(new Uint8Array(digest));
    }
    return base64UrlEncode(sha256Fallback(verifier));
  }

  async function buildAuthorizeRequest(clientId) {
    const cleanedId = (clientId || getClientId()).trim();
    if (!/^[a-zA-Z0-9]{20,64}$/.test(cleanedId)) {
      throw new Error("Enter a valid Spotify Client ID from developer.spotify.com");
    }
    setClientId(cleanedId);

    const verifier = randomString(64);
    const state = randomString(24);
    const challenge = await generateCodeChallenge(verifier);
    const redirectUri = getRedirectUri();

    localStorage.setItem(
      PENDING_STORAGE_KEY,
      JSON.stringify({
        clientId: cleanedId,
        verifier,
        state,
        redirectUri,
        createdAt: Date.now(),
      })
    );

    const params = new URLSearchParams({
      response_type: "code",
      client_id: cleanedId,
      scope: SCOPES,
      redirect_uri: redirectUri,
      state,
      code_challenge_method: "S256",
      code_challenge: challenge,
    });

    return {
      authUrl: `https://accounts.spotify.com/authorize?${params.toString()}`,
      redirectUri,
    };
  }

  async function startLogin(clientId) {
    const { authUrl } = await buildAuthorizeRequest(clientId);
    const platform = getPlatform();

    if (platform === "mobile") {
      const Browser = window.Capacitor?.Plugins?.Browser;
      if (Browser && typeof Browser.open === "function") {
        await Browser.open({ url: authUrl, presentationStyle: "popover" });
      } else {
        window.open(authUrl, "_blank");
      }
      return { started: true, platform };
    }

    if (platform === "desktop") {
      const invoke = window.__TAURI__.core.invoke;
      await invoke("start_spotify_oauth", { authUrl });
      return { started: true, platform };
    }

    window.location.assign(authUrl);
    return { started: true, platform };
  }

  async function exchangeToken(paramsObj) {
    const body = new URLSearchParams(paramsObj);
    const res = await fetch("https://accounts.spotify.com/api/token", {
      method: "POST",
      headers: { "Content-Type": "application/x-www-form-urlencoded" },
      body: body.toString(),
    });
    const data = await res.json().catch(() => ({}));
    if (!res.ok) {
      throw new Error(data.error_description || data.error || `Spotify token error (${res.status})`);
    }
    return data;
  }

  async function apiRequest(path, options = {}) {
    const token = await ensureValidToken();
    const res = await fetch(`https://api.spotify.com/v1${path}`, {
      ...options,
      headers: {
        Authorization: `Bearer ${token}`,
        ...(options.body ? { "Content-Type": "application/json" } : {}),
        ...(options.headers || {}),
      },
    });

    if (res.status === 204) return null;

    if (res.status === 401) {
      // Try one refresh before failing
      const refreshed = await refreshToken(true);
      if (refreshed) {
        const retry = await fetch(`https://api.spotify.com/v1${path}`, {
          ...options,
          headers: {
            Authorization: `Bearer ${refreshed}`,
            ...(options.body ? { "Content-Type": "application/json" } : {}),
            ...(options.headers || {}),
          },
        });
        if (retry.status === 204) return null;
        const retryJson = await retry.json().catch(() => null);
        if (!retry.ok) {
          const err = new Error(retryJson?.error?.message || `Spotify API error (${retry.status})`);
          err.status = retry.status;
          throw err;
        }
        return retryJson;
      }
    }

    const json = await res.json().catch(() => null);
    if (!res.ok) {
      const err = new Error(json?.error?.message || `Spotify API error (${res.status})`);
      err.status = res.status;
      err.reason = json?.error?.reason;
      throw err;
    }
    return json;
  }

  async function refreshToken(force = false) {
    const auth = loadAuth();
    if (!auth || !auth.refreshToken || !auth.clientId) return null;
    if (!force && auth.accessToken && Date.now() < (auth.expiresAt || 0) - 60_000) {
      return auth.accessToken;
    }
    try {
      const data = await exchangeToken({
        client_id: auth.clientId,
        grant_type: "refresh_token",
        refresh_token: auth.refreshToken,
      });
      const updated = {
        ...auth,
        accessToken: data.access_token,
        refreshToken: data.refresh_token || auth.refreshToken,
        expiresAt: Date.now() + (data.expires_in || 3600) * 1000,
        scope: data.scope || auth.scope,
      };
      saveAuth(updated);
      return updated.accessToken;
    } catch {
      clearAuth();
      return null;
    }
  }

  async function ensureValidToken() {
    const auth = loadAuth();
    if (!auth) throw new Error("Spotify account not connected");
    if (auth.accessToken && Date.now() < (auth.expiresAt || 0) - 60_000) {
      return auth.accessToken;
    }
    const token = await refreshToken(true);
    if (!token) throw new Error("Spotify session expired. Please reconnect.");
    return token;
  }

  async function handleCallbackUrl(rawUrl) {
    let url;
    try {
      url = new URL(rawUrl);
    } catch {
      return { handled: false };
    }

    const code = url.searchParams.get("code");
    const state = url.searchParams.get("state");
    const error = url.searchParams.get("error");
    if (!code && !error) return { handled: false };

    let pending = null;
    try {
      pending = JSON.parse(localStorage.getItem(PENDING_STORAGE_KEY) || "null");
    } catch {
      pending = null;
    }

    if (error) {
      localStorage.removeItem(PENDING_STORAGE_KEY);
      throw new Error(error === "access_denied" ? "Spotify sign-in cancelled" : `Spotify auth error: ${error}`);
    }

    if (!pending || !pending.verifier || pending.state !== state) {
      throw new Error("Spotify login state mismatch. Please try connecting again.");
    }

    localStorage.removeItem(PENDING_STORAGE_KEY);

    const tokenData = await exchangeToken({
      client_id: pending.clientId,
      grant_type: "authorization_code",
      code,
      redirect_uri: pending.redirectUri,
      code_verifier: pending.verifier,
    });

    const nextAuth = {
      clientId: pending.clientId,
      accessToken: tokenData.access_token,
      refreshToken: tokenData.refresh_token || "",
      expiresAt: Date.now() + (tokenData.expires_in || 3600) * 1000,
      scope: tokenData.scope || SCOPES,
      profile: null,
    };
    saveAuth(nextAuth);

    try {
      const profile = await fetchProfile();
      nextAuth.profile = profile;
      saveAuth(nextAuth);
    } catch {
      // Profile fetch optional; token still saved
    }

    if (getPlatform() === "mobile") {
      try {
        await window.Capacitor?.Plugins?.Browser?.close?.();
      } catch {
        // Ignore browser close errors
      }
    }

    return { handled: true, auth: loadAuth() };
  }

  async function checkWebRedirectCallback() {
    if (getPlatform() !== "web") return { handled: false };
    const params = new URLSearchParams(window.location.search);
    if (!params.get("code") && !params.get("error")) return { handled: false };
    try {
      const result = await handleCallbackUrl(window.location.href);
      return result;
    } finally {
      window.history.replaceState({}, document.title, window.location.pathname);
    }
  }

  async function fetchProfile() {
    const data = await apiRequest("/me");
    const auth = loadAuth();
    if (auth && data) {
      saveAuth({ ...auth, profile: data });
    }
    return data;
  }

  async function fetchPlaybackState() {
    return apiRequest("/me/player");
  }

  async function fetchUserPlaylists(limit = 20) {
    const data = await apiRequest(`/me/playlists?limit=${limit}`);
    return Array.isArray(data?.items) ? data.items : [];
  }

  async function controlPlayback(action) {
    if (action === "next") {
      await apiRequest("/me/player/next", { method: "POST" });
      return true;
    }
    if (action === "prev") {
      await apiRequest("/me/player/previous", { method: "POST" });
      return true;
    }
    if (action === "play") {
      await apiRequest("/me/player/play", { method: "PUT" });
      return true;
    }
    if (action === "pause") {
      await apiRequest("/me/player/pause", { method: "PUT" });
      return true;
    }
    if (action === "toggle") {
      const state = await fetchPlaybackState();
      if (state && state.is_playing) {
        await apiRequest("/me/player/pause", { method: "PUT" });
      } else {
        await apiRequest("/me/player/play", { method: "PUT" });
      }
      return true;
    }
    return false;
  }

  async function playContext(spotifyUri) {
    if (!spotifyUri) return false;
    const isTrack = spotifyUri.startsWith("spotify:track:");
    const body = isTrack ? { uris: [spotifyUri] } : { context_uri: spotifyUri };
    await apiRequest("/me/player/play", {
      method: "PUT",
      body: JSON.stringify(body),
    });
    return true;
  }

  window.NocturneSpotify = {
    getPlatform,
    getRedirectUri,
    getClientId,
    setClientId,
    loadAuth,
    clearAuth,
    isConnected,
    onAuthChange,
    startLogin,
    handleCallbackUrl,
    checkWebRedirectCallback,
    fetchProfile,
    fetchPlaybackState,
    fetchUserPlaylists,
    controlPlayback,
    playContext,
  };
})();
