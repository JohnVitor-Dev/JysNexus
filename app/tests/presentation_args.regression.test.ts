import { describe, expect, it } from 'vitest';
import { formatArgv, parseCommandInput } from '../src/lib/presentation';

describe('regression: formatArgv e parseCommandInput preservam argumentos com aspas e barras invertidas', () => {
  it('preserva argumentos em round-trip sem corromper aspas ou caminhos Windows', () => {
    const cases: string[][] = [
      ['-c', "print('hello')"],
      ['--json={"a":1}'],
      ['--msg', 'hello "world"'],
      ['--path', 'C:\\Program Files\\My App'],
      ['--flag="a b"'],
    ];

    for (const argv of cases) {
      const formatted = formatArgv(argv);
      expect(parseCommandInput(formatted)).toEqual(argv);
    }
  });
});
