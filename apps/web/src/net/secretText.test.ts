import { describe, expect, it } from 'vitest';
import { looksSecret } from './secretText';

// Evidence audit (T139, round 2026-12-13): shapes a person copies that ARE secrets. Public documentation examples and invented values only.
// The three provider keys below are put together here, so that no line of this file is itself shaped like a key (a repository's secret
// scanner reads the file, not the test).
const tail = 'abcdefghijklmnopqrstuvwx';
const stripeSecret = ['sk', 'live', tail].join('_');
const stripeRestricted = ['rk', 'live', tail].join('_');
const huggingFace = `hf${'_'}abcdefghijklmnopqrstuvwxyzABCDEFGH`;
describe('looksSecret', () => {
  it('flags the shapes of keys, tokens and passwords the Clipboard tab promises to mask', () => {
    for (const secret of [
      'sk-proj-abcdefghijklmnopqrstuvwx1234567890',
      'ghp_abcdefghijklmnopqrstuvwxyz0123456789',
      'AKIAIOSFODNN7EXAMPLE',
      'password = correct-horse-battery',
      'Authorization: Bearer abc123def456',
      '-----BEGIN OPENSSH PRIVATE KEY-----',
      // A Stripe secret or restricted key and a Hugging Face token have a provider prefix like the others.
      stripeSecret,
      stripeRestricted,
      huggingFace,
      // A PGP private key block is armoured like a PEM one, and ends in BLOCK.
      '-----BEGIN PGP PRIVATE KEY BLOCK-----',
      // Basic credentials in an Authorization header, as Bearer ones are.
      'Authorization: Basic dXNlcjpwYXNzd29yZA==',
      // A password in the userinfo of an address (a connection string, a remote with credentials).
      'postgres://admin:s3cr3tpass@db.example.com:5432/app',
      'https://user:hunter2@example.com/x.git',
    ]) expect(looksSecret(secret), secret).toBe(true);
  });

  it('leaves ordinary text, addresses and prose alone', () => {
    for (const plain of [
      'commit 3f2a9c1b7d4e5f60718293a4b5c6d7e8f9012345',
      'https://github.com/ersinkoc/Agora/pull/1280',
      'https://example.com:8080/path/to/page',
      'http://localhost:3000/@user/profile',
      'ssh://git@github.com:22/owner/repo.git',
      'git@github.com:owner/repo.git',
      'postgres://db.example.com:5432/app',
      'the password field is required',
      'token budget is 8000',
      'sk-learn is a library',
      'a pk_live_ key is publishable, an sk_ one is not',
      '-----BEGIN PGP MESSAGE-----',
      '/home/alice/projects/agora/src/main.rs',
      'hello world',
    ]) expect(looksSecret(plain), plain).toBe(false);
  });
});
