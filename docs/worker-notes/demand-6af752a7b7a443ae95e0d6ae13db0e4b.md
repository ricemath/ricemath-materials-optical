Continue retained number-form implementation without changing its plan.
Check generated-form readers and reproduce retained review failures.
Fix scoped reader omissions; regenerate affected language pages.
Run focused tests with mw-test; leave whole gate to merge tests.
Reproduced Swift missing-words failure; extending existing Rust regression to test Swift/PHP readers and preserve handwritten-form coverage. Initial mw-test path selection collected zero tests; retrying explicit cargo targets.
Swift/PHP reader regression failed before fix; readers now exclude only generated declarations. Regenerated PHP, Swift and Kotlin outputs; running focused coverage and numerical tests.
Focused number-form/list tests passed (14); sverif passed (30), including retained report-coverage failure. Generated form comparisons passed (40). Number-form/citation/language generator checks and fixture manifest all pass.
Plain API signature/bit pins, fixtures, Rust user docs and API-name checks pass. Workspace fmt/clippy and lint-standard checks pass; verifying C examples and citation regression tests next.
