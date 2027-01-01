import { fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter, useLocation } from 'react-router-dom';
import { describe, expect, it, vi } from 'vitest';
import CliSettings from './CliSettings';

vi.mock('../../api/tauri-bridge', () => ({
  tauriBridge: { detectCli: () => Promise.resolve(null) },
}));
vi.mock('../../context/TauriContext', () => ({
  useTauri: () => ({ appInfo: { cliVersion: 'v0.23.0', cliSource: 'homebrew' } }),
}));
const updates = vi.hoisted(() => ({
  cli: 'v0.24.0' as string | null,
  app: null,
  cliError: null as string | null,
  versionsChecked: true,
}));
vi.mock('../../hooks/useUpdates', () => ({ useVersionResults: () => updates }));

function LocationProbe() {
  return <span data-testid="location">{useLocation().search}</span>;
}

describe('CliSettings', () => {
  it('sends a newer CLI to the Updates tab instead of upgrading here', () => {
    render(
      <MemoryRouter>
        <CliSettings />
        <LocationProbe />
      </MemoryRouter>
    );
    fireEvent.click(screen.getByRole('button', { name: 'v0.24.0 available' }));
    expect(screen.getByTestId('location')).toHaveTextContent('?tab=updates');
  });

  it('does not say latest before any check', () => {
    updates.cli = null;
    updates.versionsChecked = false;
    render(
      <MemoryRouter>
        <CliSettings />
      </MemoryRouter>
    );
    expect(screen.getByText('Not checked')).toBeInTheDocument();
  });

  it('does not say latest after a failed check', () => {
    updates.cli = null;
    updates.cliError = 'rate limit';
    render(
      <MemoryRouter>
        <CliSettings />
      </MemoryRouter>
    );
    expect(screen.getByText('Couldn’t check')).toBeInTheDocument();
  });
});
