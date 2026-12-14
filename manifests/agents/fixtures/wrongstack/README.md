# WrongStack fixture sources

The two 80×24 screens for [#1296](https://github.com/ersinkoc/Agora/issues/1296)
were reconstructed from the reported `Ready` header. The version label in the
examples is 1.8.8. Neither screen was captured from a running agent.

- `idle_ready@80x24.screen` shows an empty composer.
- `typed@80x24.screen` shows a composer with text already entered.

Both exercise idle detection. The second also checks that the composer is
recognized as occupied. Keep live captures separate so their provenance and
terminal dimensions remain clear.
