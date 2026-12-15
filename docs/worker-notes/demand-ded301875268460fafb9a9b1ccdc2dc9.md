The merged batch API exceeds the 400-line budget by 73 lines.
I will inspect the implementation and reduce repeated code while preserving behavior.
I will keep fixture data unchanged and verify batch tests before the full gate.
The final check must end with GATE GREEN.
Inspected the batch API and cumulative additions; repeated regression setup and lane checks can be shared without dropping coverage.
Focused batch and documentation tests pass. Shared lane assertions and in-memory checker regression remove 60 lines; shared report replay removes the remaining excess.
