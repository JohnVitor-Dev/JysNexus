import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import App from '../src/App.svelte';
import { mockApi, mockEvents, resetMock } from '../src/lib/mock';
import type { AppBindings } from '../src/lib/bindings';

function makeBindings(overrides: Partial<AppBindings['api']> = {}): AppBindings {
  return {
    api: { ...mockApi, ...overrides },
    events: mockEvents,
  };
}

describe('JysNexus v0.3.0 — fluxos de usabilidade', () => {
  beforeEach(() => {
    resetMock();
  });

  it('alterna projeto de destino em Onde está ativo e restaura padrão', async () => {
    const pickFolder = vi.fn().mockResolvedValue('C:/projetos/meu-app');
    render(App, { props: { bindings: makeBindings({ pickFolder }) } });

    await screen.findByText('Exemplo CLI');
    await userEvent.click(screen.getByRole('button', { name: 'Onde está ativo' }));

    await screen.findByText('Projeto de destino');
    await userEvent.click(screen.getByRole('button', { name: /Trocar projeto/i }));

    await waitFor(() => expect(screen.getByText('Personalizado')).toBeInTheDocument());
    expect(screen.getAllByText('C:/projetos/meu-app').length).toBeGreaterThanOrEqual(1);

    await userEvent.click(screen.getByRole('button', { name: /Usar padrão/i }));
    await waitFor(() => expect(screen.getByText('Padrão')).toBeInTheDocument());
  });

  it('aplica presets de editor e terminal em Preferências sem digitar JSON', async () => {
    render(App, { props: { bindings: makeBindings() } });
    await screen.findByText('Exemplo CLI');

    await userEvent.click(screen.getByRole('button', { name: 'Preferências' }));
    const dialog = await screen.findByRole('dialog', { name: 'Preferências' });

    await userEvent.click(within(dialog).getByRole('button', { name: 'VS Code' }));
    await userEvent.click(within(dialog).getByRole('button', { name: 'Windows Terminal' }));

    const editorInput = within(dialog).getByLabelText('Argumentos do editor (JSON)') as HTMLInputElement;
    const terminalInput = within(dialog).getByLabelText('Argumentos do terminal (JSON)') as HTMLInputElement;
    expect(editorInput.value).toBe('["code","{path}"]');
    expect(terminalInput.value).toBe('["wt","-d","{path}"]');
  });

  it('preserva filtro do catálogo ao abrir uma ferramenta e voltar', async () => {
    render(App, { props: { bindings: makeBindings() } });
    await screen.findByText('Exemplo CLI');

    const filterInput = screen.getByPlaceholderText('Filtrar nesta visão…') as HTMLInputElement;
    await fireEvent.input(filterInput, { target: { value: 'CLI' } });
    expect(filterInput.value).toBe('CLI');

    await userEvent.click(screen.getByRole('button', { name: /Abrir Exemplo CLI/i }));
    await screen.findByRole('heading', { name: /Exemplo CLI/ });

    await userEvent.click(screen.getByRole('button', { name: 'Catálogo' }));
    const restoredInput = (await screen.findByPlaceholderText('Filtrar nesta visão…')) as HTMLInputElement;
    expect(restoredInput.value).toBe('CLI');
  });

  it('oferece Copiar jys.json no menu de opções da ferramenta', async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.assign(navigator, { clipboard: { writeText } });

    render(App, { props: { bindings: makeBindings() } });
    await screen.findByText('Exemplo CLI');

    await userEvent.click(screen.getByRole('button', { name: /Abrir Exemplo CLI/i }));
    await screen.findByRole('heading', { name: /Exemplo CLI/ });

    await userEvent.click(screen.getByRole('button', { name: 'Mais opções' }));
    await userEvent.click(screen.getByRole('menuitem', { name: /Copiar jys\.json/i }));

    await waitFor(() => expect(writeText).toHaveBeenCalledTimes(1));
    expect(writeText.mock.calls[0][0]).toContain('"id": "exemplo-cli"');
  });
});
