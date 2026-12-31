import { describe, expect, it } from 'vitest';
import { errorMessage, isCoreError } from '../src/lib/api';

describe('api: erros do core', () => {
  it('reconhece o payload { code, message }', () => {
    const payload = { code: 'program_not_found', message: 'programa não encontrado' };
    expect(isCoreError(payload)).toBe(true);
    expect(errorMessage(payload)).toBe('programa não encontrado');
  });

  it('trata Error, string e valores desconhecidos', () => {
    expect(errorMessage(new Error('falhou'))).toBe('falhou');
    expect(errorMessage('texto simples')).toBe('texto simples');
    expect(errorMessage(42)).toBe('Erro inesperado.');
    expect(isCoreError({ code: 1, message: 'x' })).toBe(false);
  });
});
