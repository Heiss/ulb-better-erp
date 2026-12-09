import { createHmac } from 'node:crypto';

// The code of an authenticator app (TOTP, RFC 6238: SHA-1, 30 s, 6 digits), as
// crates/core/src/zone.rs checks it; the V3 E2E tests pass the second factor with it.

const BASE32 = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';

function fromBase32(text: string): Buffer {
    const bytes: number[] = [];
    let buffer = 0;
    let count = 0;
    for (const char of text.toUpperCase()) {
        const value = BASE32.indexOf(char);
        if (value < 0) throw new Error(`not Base32: ${char}`);
        buffer = ((buffer << 5) | value) & 0xffff;
        count += 5;
        if (count >= 8) {
            count -= 8;
            bytes.push((buffer >> count) & 0xff);
        }
    }
    return Buffer.from(bytes);
}

export function totp(secret: string, unixSeconds = Date.now() / 1000): string {
    const step = Buffer.alloc(8);
    step.writeBigUInt64BE(BigInt(Math.floor(unixSeconds / 30)));
    const digest = createHmac('sha1', fromBase32(secret)).update(step).digest();
    const offset = digest[digest.length - 1] & 0x0f;
    const value = digest.readUInt32BE(offset) & 0x7fffffff;
    return String(value % 1_000_000).padStart(6, '0');
}
