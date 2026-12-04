Plan: inspect the existing gate and prerequisite tests, then add the missing release metadata and CI workflow.
Keep owner identifiers blank and preserve the existing citation text.
Add failing release validation tests first, implement one gate step, then run focused tests and the project gate.
Inspection: the existing CI prerequisite tests extract individual gate steps; release tests will use the same isolation pattern.
CITATION.cff has a reference DOI that must remain unchanged; blank-field checks will apply to release and owner metadata.
