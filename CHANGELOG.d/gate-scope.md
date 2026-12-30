# Gate scope

- A review (SKYBUILD_REVIEW_BASE set) runs only the gate steps of the languages that the change touched, via tools/gate_scope.py; a failing short step makes the whole gate run. The merge gate is unchanged.
