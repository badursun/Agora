// Fluent comments begin in column one. Preserve the file header (the locale identity used by check-web-size),
// line boundaries and every indented continuation, including literal hashes in messages.
export function runtimeLocale(source: string): string {
  return source.replace(/^#[^\r\n]*/gm, (line, offset: number) => offset === 0 ? line : '');
}
