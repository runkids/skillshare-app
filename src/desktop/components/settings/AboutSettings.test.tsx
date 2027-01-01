import { fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router-dom';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { check } from '@tauri-apps/plugin-updater';
import { openUrl } from '@tauri-apps/plugin-opener';
import AboutSettings from './AboutSettings';
import { resetAppUpdateForTests } from '../../hooks/useAppUpdate';
import { resetUpdatePolicyForTests } from '../../hooks/useUpdatePolicy';
import { tauriBridge } from '../../api/tauri-bridge';

vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => true }));
vi.mock('@tauri-apps/api/app', () => ({ getVersion: () => Promise.resolve('0.0.12') }));
vi.mock('@tauri-apps/plugin-updater', () => ({ check: vi.fn() }));
vi.mock('@tauri-apps/api/event', () => ({ listen: () => Promise.resolve(() => {}) }));
vi.mock('@tauri-apps/plugin-opener', () => ({ openUrl: vi.fn() }));
vi.mock('../../context/TauriContext', () => ({ useTauri: () => ({ appInfo: null }) }));
const updates = vi.hoisted(() => ({
  cli: null,
  app: null,
  cliError: null as string | null,
  versionsChecked: true,
}));
vi.mock('../../hooks/useUpdates', () => ({ useVersionResults: () => updates }));
vi.mock('../../api/tauri-bridge', () => ({
  tauriBridge: {
    openLogsFolder: vi.fn(),
    exportDiagnostics: vi.fn(),
    getUpdatePolicy: () =>
      Promise.resolve({ enabled: true, configured: true, envOverride: false, supported: true }),
  },
}));

function renderAbout() {
  return render(
    <MemoryRouter>
      <AboutSettings />
    </MemoryRouter>
  );
}

beforeEach(() => {
  resetAppUpdateForTests();
  resetUpdatePolicyForTests();
  vi.mocked(check).mockResolvedValue(null);
  updates.cliError = null;
  updates.versionsChecked = true;
});

describe('AboutSettings status', () => {
  it('does not say up to date after a failed CLI check', () => {
    updates.cliError = 'rate limit';
    renderAbout();
    expect(screen.getByText('Couldn’t check')).toBeInTheDocument();
  });

  it('does not say up to date before any check', () => {
    updates.versionsChecked = false;
    renderAbout();
    expect(screen.getByText('Not checked')).toBeInTheDocument();
  });

  it('does not say up to date after a failed app check', async () => {
    vi.mocked(check).mockRejectedValue(new Error('network down'));
    renderAbout();
    expect(await screen.findByText('Couldn’t check')).toBeInTheDocument();
  });
});

describe('AboutSettings links', () => {
  it('opens the release notes for the running version in the system browser', async () => {
    renderAbout();
    fireEvent.click(await screen.findByRole('link', { name: /Release notes\s*v0\.0\.12/ }));
    expect(openUrl).toHaveBeenCalledWith(
      'https://github.com/runkids/skillshare-app/releases/tag/v0.0.12'
    );
  });

  it('points the GitHub row at the app repository', () => {
    renderAbout();
    expect(screen.getByRole('link', { name: /App repository/ })).toHaveAttribute(
      'href',
      'https://github.com/runkids/skillshare-app'
    );
  });
});

describe('AboutSettings diagnostics', () => {
  it('reports where the diagnostics file was saved', async () => {
    vi.mocked(tauriBridge.exportDiagnostics).mockResolvedValue('~/Downloads/diag.txt');
    renderAbout();
    fireEvent.click(screen.getByRole('button', { name: 'Export diagnostics' }));
    expect(await screen.findByText('Saved to ~/Downloads/diag.txt')).toBeInTheDocument();
  });

  it('shows the error when the export fails', async () => {
    vi.mocked(tauriBridge.exportDiagnostics).mockRejectedValue('Disk full');
    renderAbout();
    fireEvent.click(screen.getByRole('button', { name: 'Export diagnostics' }));
    expect(await screen.findByText('Disk full')).toBeInTheDocument();
  });
});
