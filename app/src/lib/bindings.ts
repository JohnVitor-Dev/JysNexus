import { api, events } from './api';
import { mockApi, mockEvents } from './mock';

export interface AppBindings {
  api: typeof api;
  events: typeof events;
}

const inTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export const defaultBindings: AppBindings = inTauri
  ? { api, events }
  : { api: mockApi, events: mockEvents };
