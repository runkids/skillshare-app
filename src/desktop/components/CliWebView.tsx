import { useState, useEffect, useEffectEvent, useRef, useCallback, useMemo } from 'react';
import { useLocation, useNavigate } from 'react-router-dom';
import { isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { AlertTriangle, Check, Loader2, RotateCw, Unplug } from 'lucide-react';
import Button from '../../components/Button';
import { useProjects } from '../context/ProjectContext';
import { tauriBridge } from '../api/tauri-bridge';
import { useTauri } from '../context/TauriContext';
import { useTheme } from '../../context/useTheme';
import {
  encodeCustomTheme,
  readCustomTheme,
  sameCustomTheme,
  type SavedCustomTheme,
} from '../../context/customTheme';
import { formatVersion } from './settings/update-steps';

const HEALTH_POLL_INTERVAL = 30_000;
// While the server shows as down, probe more often, so the view comes back soon after it answers.
const DOWN_POLL_INTERVAL = 5_000;
const HEALTH_FAIL_THRESHOLD = 3;
// How long after an iframe load (or the CLI UI's `theme-init`) its theme reports still describe
// how the CLI UI started.
const STARTUP_REPORT_MS = 2000;
// Names the theme the CLI UI shows, to tell a report of it from a change.
function keyOf(style: string, mode: string, custom: SavedCustomTheme | null) {
  return `${style}/${mode}/${custom ? JSON.stringify(custom.custom) : ''}`;
}
// The language the user picked in the CLI UI. The iframe's own storage does not survive a relaunch
// (WebKit keeps no storage for a cross-origin frame), so the shell keeps it and passes `?lang=`.
const CLI_LOCALE_KEY = 'skillshare-app:cli-locale';

function readCliLocale(): string | null {
  try {
    return localStorage.getItem(CLI_LOCALE_KEY);
  } catch {
    return null;
  }
}

// `stopped`: the supervisor gave up on the server (`server-stopped`), so a passing probe does
// not bring the view back. `server-down`: probes failed, and one that passes does.
type Status = 'loading' | 'ready' | 'error' | 'server-down' | 'stopped';

const WRAP = 'w-full max-w-[520px] flex flex-col motion-safe:animate-[fadeInUp_200ms_ease-out]';
const HEADING = 'm-0 text-[var(--ink)]';
const H1_STYLE = { font: 'var(--h1)', letterSpacing: 'var(--h1-track)' };
const LIST =
  'm-0 p-0 list-none overflow-hidden bg-[var(--surface)] [border:var(--frame)] rounded-[var(--r-box)] shadow-[var(--sh-box)]';
const STEP_ROW =
  'flex items-center gap-3.5 min-h-12 px-4 [border-top:var(--sep)] first:[border-top:0]';
const BADGE = 'w-6 h-6 shrink-0 rounded-full flex items-center justify-center';

function StartingCard({
  title,
  cliVersion,
  scope,
}: {
  title: string;
  cliVersion?: string | null;
  scope?: string;
}) {
  return (
    <section aria-label="Starting" aria-busy="true" className={`${WRAP} gap-5`}>
      <div className="flex flex-col gap-2">
        <div className="text-[12.5px] font-semibold text-[var(--ink-3)]">Launching</div>
        <h1 className={HEADING} style={H1_STYLE}>
          {title}
        </h1>
      </div>
      <ol className={LIST}>
        <li className={STEP_ROW}>
          <span className={`${BADGE} bg-[var(--ok-bg)] text-[var(--ok)]`}>
            <Check size={13} />
          </span>
          <span className="flex-1 font-semibold">Found CLI</span>
          {cliVersion && (
            <span className="font-mono text-xs text-[var(--ink-3)]">
              {formatVersion(cliVersion)}
            </span>
          )}
        </li>
        <li className={STEP_ROW}>
          <span className={`${BADGE} bg-[var(--accent-bg)] text-[var(--accent)]`}>
            <Loader2 size={13} className="motion-safe:animate-spin" />
          </span>
          <span className="flex-1 font-semibold">Starting local server</span>
          {scope && <span className="font-mono text-xs text-[var(--ink-3)]">{scope}</span>}
        </li>
        <li className={`${STEP_ROW} text-[var(--ink-2)]`}>
          <span className={`${BADGE} border-2 border-[var(--line-2)]`} />
          <span className="flex-1 font-semibold">Loading dashboard</span>
        </li>
      </ol>
    </section>
  );
}

export default function CliWebView() {
  const navigate = useNavigate();
  const location = useLocation();
  const { appInfo, refresh: refreshAppInfo } = useTauri();
  const { switching, activeProject, reloadKey } = useProjects();
  const { style, setStyle, customTheme, setCustomTheme, resolvedMode, setModePreference } =
    useTheme();
  const [status, setStatus] = useState<Status>('loading');
  const [iframeUrl, setIframeUrl] = useState<string | null>(null);
  const [iframeKey, setIframeKey] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const [restarting, setRestarting] = useState(false);
  const iframeRef = useRef<HTMLIFrameElement>(null);
  const loadedIframeRef = useRef<HTMLIFrameElement | null>(null);
  const startedAtRef = useRef(0);
  const failCount = useRef(0);
  const pollRef = useRef<ReturnType<typeof setInterval> | undefined>(undefined);
  const startAttempted = useRef(false);
  // The page the CLI UI last reported (CLI versions that post `route-change`).
  const framePathRef = useRef<string | null>(null);
  // A reload reopens that page; `mount` is the iframe key it applies to.
  const [reopen, setReopen] = useState<{ mount: string; path: string } | null>(null);

  // Derive CLI theme from shell's style + mode
  // CLI values: dark, light, playful, clean. A custom theme maps to its base style, which is what
  // a CLI UI without custom themes shows.
  const custom = style === 'custom' ? customTheme : null;
  const cliTheme = useMemo(() => {
    if (style === 'playful' || custom?.custom.base === 'playful') return 'playful';
    return resolvedMode === 'dark' ? 'dark' : 'clean';
  }, [style, custom, resolvedMode]);

  // The theme the CLI UI shows, as far as the shell knows: what it last reported or was pushed.
  // A change that came from the CLI UI is not pushed back to it: while the user drags a colour
  // picker, an echo of an earlier report would undo the newer colour.
  const themeKey = useMemo(() => keyOf(style, resolvedMode, custom), [style, resolvedMode, custom]);
  const frameThemeRef = useRef<string | null>(null);

  const pushTheme = useCallback(() => {
    frameThemeRef.current = themeKey;
    iframeRef.current?.contentWindow?.postMessage(
      { type: 'theme-push', mode: resolvedMode, style, ...(custom && { custom: custom.custom }) },
      '*'
    );
  }, [themeKey, resolvedMode, style, custom]);

  // Listen for theme changes from CLI UI (iframe postMessage)
  useEffect(() => {
    const handler = (event: MessageEvent) => {
      const frame = iframeRef.current;
      if (!frame || event.source !== frame.contentWindow) return;
      // Newer CLI UIs announce each page start, which also covers a reload inside the iframe
      // whose first reports arrive before the load event.
      if (event.data?.type === 'theme-init') startedAtRef.current = Date.now();
      if (event.data?.type !== 'theme-change') return;
      const theme = event.data.theme;
      const isStyle = theme === 'playful' || theme === 'clean' || theme === 'custom';
      if (!isStyle && theme !== 'dark' && theme !== 'light') return;
      const reported =
        theme === 'custom' ? readCustomTheme(event.data.custom, event.data.vars) : null;
      if (theme === 'custom' && !reported) return;
      if (reported && custom && sameCustomTheme(reported, custom)) {
        // The same theme, with the colours the running CLI derives for it, which can change with
        // a CLI upgrade.
        if (JSON.stringify(reported.vars) !== JSON.stringify(custom.vars)) {
          setCustomTheme(reported);
        }
        return;
      }
      if (!reported && theme === (isStyle ? style : resolvedMode)) return;
      // A CLI UI that has just loaded reports the theme it started with. That is not the
      // user's choice when its storage was lost (WebKitGTK), so push ours instead of saving it.
      const starting =
        loadedIframeRef.current !== frame || Date.now() - startedAtRef.current < STARTUP_REPORT_MS;
      // Custom picked in the app before it has a theme of its own: the CLI UI's is the one to keep.
      const adopt = reported && style === 'custom' && !custom;
      if (starting && !adopt) {
        pushTheme();
        return;
      }
      // The CLI sends style and mode independently. Preserve the other axis.
      frameThemeRef.current = isStyle
        ? keyOf(theme, resolvedMode, reported)
        : keyOf(style, theme, custom);
      if (reported) setCustomTheme(reported);
      else if (isStyle) setStyle(theme);
      else setModePreference(theme);
    };
    window.addEventListener('message', handler);
    return () => window.removeEventListener('message', handler);
  }, [setStyle, setCustomTheme, setModePreference, resolvedMode, style, custom, pushTheme]);

  // The CLI UI reports its route, so a reload can reopen the page instead of the shell route.
  useEffect(() => {
    const handler = (event: MessageEvent) => {
      if (event.data?.type !== 'route-change') return;
      if (event.source !== iframeRef.current?.contentWindow) return;
      const path = event.data.path;
      if (typeof path === 'string' && path.startsWith('/') && !path.startsWith('//')) {
        framePathRef.current = path;
      }
    };
    window.addEventListener('message', handler);
    return () => window.removeEventListener('message', handler);
  }, []);

  // The CLI UI reports the language the user picks, so the next launch can open in it.
  const cliLocaleRef = useRef(readCliLocale());
  useEffect(() => {
    const handler = (event: MessageEvent) => {
      if (event.data?.type !== 'locale-change') return;
      if (event.source !== iframeRef.current?.contentWindow) return;
      const locale = event.data.locale;
      if (typeof locale !== 'string' || !/^[A-Za-z]{2,3}(-[A-Za-z0-9]{2,8})*$/.test(locale)) return;
      cliLocaleRef.current = locale;
      try {
        localStorage.setItem(CLI_LOCALE_KEY, locale);
      } catch {
        // The choice still applies until the app quits.
      }
    };
    window.addEventListener('message', handler);
    return () => window.removeEventListener('message', handler);
  }, []);

  // Push each axis independently, including Playful light/dark changes, unless the CLI UI
  // already shows the theme.
  useEffect(() => {
    if (loadedIframeRef.current !== iframeRef.current) return;
    if (frameThemeRef.current !== themeKey) pushTheme();
  }, [themeKey, pushTheme]);

  // Ref to capture the current theme for the initial URL without re-triggering server start.
  // `theme` is all an older CLI UI reads; `mode` and `style` carry both axes to a newer one, and
  // `custom-theme` the saved custom theme, which the CLI UI's own storage may have lost. It goes
  // along under any style, so the CLI UI's editor opens on it rather than its default.
  const themeParamsRef = useRef({
    theme: cliTheme,
    mode: resolvedMode,
    style,
    custom: customTheme,
  });
  themeParamsRef.current = { theme: cliTheme, mode: resolvedMode, style, custom: customTheme };

  // A shell path other than "/" (e.g. /skills?tab=updates) opens that CLI UI page.
  const webPath = location.pathname === '/' ? '' : location.pathname;
  const webSearch = webPath ? location.search : '';
  // Remount on every navigation to a page, so it reopens even if the iframe moved on.
  const navKey = webPath ? location.key : '';
  const mountKey = `${iframeUrl}-${iframeKey}-${navKey}`;

  // Read the theme each time the iframe (re)mounts. A stale ?theme= would make the
  // reloaded CLI UI restore the old style and post it back, undoing the user's choice.
  const iframeSrc = useMemo(() => {
    if (!iframeUrl) return null;
    // Only the remount a reload caused reopens the CLI page; a switch or shell navigation does not.
    const [path, search = ''] =
      reopen?.mount === mountKey ? reopen.path.split(/\?(.*)/s) : [webPath, webSearch];
    const params = new URLSearchParams(search);
    const { custom: handed, ...theme } = themeParamsRef.current;
    Object.entries(theme).forEach(([key, value]) => params.set(key, value));
    if (handed) params.set('custom-theme', encodeCustomTheme(handed));
    if (cliLocaleRef.current) params.set('lang', cliLocaleRef.current);
    return `${iframeUrl}${path === '/' ? '' : path}?${params}`;
    // eslint-disable-next-line react-hooks/exhaustive-deps -- iframeKey and navKey mark a remount
  }, [iframeUrl, iframeKey, navKey, webPath, webSearch, reopen, mountKey]);

  // Try to start server if no port available on mount
  useEffect(() => {
    if (!isTauri()) return;
    if (appInfo?.serverPort) {
      setIframeUrl(`http://localhost:${appInfo.serverPort}`);
      setStatus('ready');
      failCount.current = 0;
      startAttempted.current = false;
      return;
    }

    // No port — try starting the server (only once)
    if (startAttempted.current || switching) return;
    startAttempted.current = true;

    (async () => {
      try {
        const cliPath = await tauriBridge.detectCli();
        if (!cliPath) {
          setError('CLI not found. Please reinstall.');
          setStatus('error');
          return;
        }
        const projectDir = activeProject?.path;
        const port = await tauriBridge.startServer(cliPath, projectDir);
        setIframeUrl(`http://localhost:${port}`);
        setStatus('ready');
        await refreshAppInfo();
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err);
        setError(msg);
        setStatus('error');
      }
    })();
  }, [appInfo?.serverPort, switching, activeProject, refreshAppInfo]);

  // Reload the iframe at the page the CLI UI last reported.
  const reopenFrame = useEffectEvent(() => {
    failCount.current = 0;
    setError(null);
    setStatus('ready');
    const path = framePathRef.current;
    setReopen(path ? { mount: `${iframeUrl}-${iframeKey + 1}-${navKey}`, path } : null);
    setIframeKey((k) => k + 1);
  });

  // Health check polling. It goes on while the server shows as down: a server that stops
  // answering without exiting can answer again, and then the view comes back (issue #155).
  useEffect(() => {
    if ((status !== 'ready' && status !== 'server-down') || !iframeUrl) return;
    const down = status === 'server-down';
    let live = true;
    pollRef.current = setInterval(
      async () => {
        const healthy = await tauriBridge.healthCheck().catch(() => false);
        // A probe that answers after the status moved on (e.g. to `stopped`) must not override it.
        if (!live) return;
        if (!healthy) {
          failCount.current++;
          if (failCount.current >= HEALTH_FAIL_THRESHOLD) setStatus('server-down');
        } else if (down) {
          reopenFrame();
        } else {
          failCount.current = 0;
        }
      },
      down ? DOWN_POLL_INTERVAL : HEALTH_POLL_INTERVAL
    );
    return () => {
      live = false;
      clearInterval(pollRef.current);
    };
  }, [status, iframeUrl]);

  // The backend restarts a server that exited on its own, possibly on another port,
  // and gives up when it keeps exiting.
  useEffect(() => {
    if (!isTauri()) return;
    const restarted = listen<number>('server-restarted', (e) => {
      setIframeUrl(`http://localhost:${e.payload}`);
      setIframeKey((k) => k + 1);
      setError(null);
      setStatus('ready');
      failCount.current = 0;
      void refreshAppInfo();
    });
    const stopped = listen('server-stopped', () => {
      setError('The server kept exiting, so it was not restarted again. See server.log.');
      setStatus('stopped');
    });
    return () => {
      void restarted.then((off) => off());
      void stopped.then((off) => off());
    };
  }, [refreshAppInfo]);

  // Force iframe reload when switching completes
  const prevSwitching = useRef(false);
  useEffect(() => {
    if (prevSwitching.current && !switching) {
      startAttempted.current = false; // allow re-attempt if port changed
      refreshAppInfo();
      setIframeKey((k) => k + 1);
    }
    prevSwitching.current = switching;
  }, [switching, refreshAppInfo]);

  const handleRestart = useCallback(async () => {
    setRestarting(true);
    setError(null);
    try {
      // Stop any existing server first
      await tauriBridge.stopServer().catch(() => {});
      const cliPath = await tauriBridge.detectCli();
      if (!cliPath) throw new Error('CLI not found');
      const projectDir = activeProject?.path;
      const port = await tauriBridge.startServer(cliPath, projectDir);
      setIframeUrl(`http://localhost:${port}`);
      setStatus('ready');
      failCount.current = 0;
      await refreshAppInfo();
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setError(msg);
      setStatus('error');
    } finally {
      setRestarting(false);
    }
  }, [activeProject, refreshAppInfo]);

  // Header reload: reload the page when the server is healthy, otherwise restart it.
  const prevReloadKey = useRef(reloadKey);
  useEffect(() => {
    if (prevReloadKey.current === reloadKey) return;
    prevReloadKey.current = reloadKey;
    (async () => {
      const healthy = await tauriBridge.healthCheck().catch(() => false);
      if (!healthy) {
        await handleRestart();
        return;
      }
      await refreshAppInfo();
      reopenFrame();
    })();
  }, [reloadKey, handleRestart, refreshAppInfo]);

  if (!isTauri()) {
    return (
      <div className="flex-1 flex flex-col items-center justify-center gap-3 bg-paper">
        <p className="text-pencil font-medium">Browser preview</p>
        <p className="text-pencil-light text-sm">Desktop features require the Tauri app.</p>
      </div>
    );
  }

  // Switching state
  if (switching) {
    return (
      <div className="flex-1 flex items-center justify-center p-8 bg-[var(--bg)]">
        <StartingCard
          title={`Switching to ${activeProject?.name || 'project'}…`}
          cliVersion={appInfo?.cliVersion}
          scope={activeProject?.name}
        />
      </div>
    );
  }

  // Loading state
  if (status === 'loading') {
    return (
      <div className="flex-1 flex items-center justify-center p-8 bg-[var(--bg)]">
        <StartingCard
          title="Getting skillshare ready…"
          cliVersion={appInfo?.cliVersion}
          scope={activeProject?.name}
        />
      </div>
    );
  }

  // Error or server-down state
  if (status === 'error' || status === 'server-down' || status === 'stopped') {
    const down = status !== 'error';
    return (
      <div className="flex-1 flex items-center justify-center p-8 bg-[var(--bg)]">
        <section
          role="alert"
          aria-label={down ? 'Disconnected' : 'Failed to start'}
          className={`${WRAP} gap-5`}
        >
          <span className="w-11 h-11 rounded-[var(--r-ctl)] bg-[var(--bad-bg)] text-[var(--bad)] flex items-center justify-center">
            {down ? <Unplug size={24} /> : <AlertTriangle size={24} />}
          </span>
          <div className="flex flex-col gap-2">
            <h1 className={HEADING} style={H1_STYLE}>
              {down ? 'The server stopped' : 'Server failed to start'}
            </h1>
            <p className="m-0 text-[15px] leading-[1.55] text-[var(--ink-2)]">
              {down
                ? 'The local skillshare server stopped answering health checks.'
                : 'The local skillshare server could not be started.'}{' '}
              Your skills and config are safe on disk.
            </p>
          </div>
          <div className="flex items-center gap-3">
            <Button size="lg" onClick={handleRestart} loading={restarting}>
              {!restarting && <RotateCw size={16} />}
              {down ? 'Restart server' : 'Retry'}
            </Button>
            <Button size="lg" variant="secondary" onClick={() => navigate('/settings?tab=cli')}>
              CLI settings
            </Button>
          </div>
          {error && (
            <details className="rounded-[var(--r-box)] bg-[#1E1D1B] px-3.5 py-3">
              <summary className="text-[13px] font-semibold cursor-pointer text-[#F7F6F3]">
                Technical details
              </summary>
              <pre className="mt-2.5 font-mono text-xs text-[#E9E6DF] whitespace-pre-wrap">
                {error}
              </pre>
            </details>
          )}
        </section>
      </div>
    );
  }

  return (
    <iframe
      ref={iframeRef}
      key={mountKey}
      src={iframeSrc!}
      className="flex-1 w-full border-0"
      onLoad={() => {
        loadedIframeRef.current = iframeRef.current;
        startedAtRef.current = Date.now();
        pushTheme();
      }}
      allow="clipboard-write"
      title="skillshare UI"
    />
  );
}
