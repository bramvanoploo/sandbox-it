import { describe, expect, it } from 'vitest';
import { serializeParameters } from './profiles';

describe('serializeParameters', () => {
  it('serializes flag+value pairs and standalone flags while trimming whitespace', () => {
    expect(
      serializeParameters([
        { flag: ' --port ', value: ' 8080 ' },
        { flag: '--verbose', value: null },
        { flag: '--empty-val', value: '   ' },
        { flag: '   ', value: 'ignored' },
      ]),
    ).toEqual(['--port', '8080', '--verbose', '--empty-val']);
  });
});
