import { describe, expect, it } from 'vitest';

import { size } from './size';

describe('file size', () => {
    it('shows bytes below one kilobyte', () => {
        expect(size(0)).toBe('0 B');
        expect(size(1023)).toBe('1023 B');
    });

    it('shows larger sizes in German with one decimal', () => {
        expect(size(1024)).toBe('1 KB');
        expect(size(1536)).toBe('1,5 KB');
        expect(size(10 * 1024 * 1024)).toBe('10 MB');
        expect(size(1024 ** 4)).toBe('1.024 GB');
    });
});
