# Excel XLL optical functions

The XLL registers worksheet functions in the `MATOPTICAL` namespace.

| Worksheet function | Result |
| --- | --- |
| `=MATOPTICAL.VERSION()` | Version of the loaded C library, as text |

`VERSION` takes no arguments and uses the same thread-local result storage as
other worksheet functions. The C harness checks registration, text encoding,
and repeated calls against `rm_materialsoptical_version()` without a fixed
version string. Version has no numerical reference rows.
See [the XLL guide](../docs/excel-xll.md) for installation and the other functions.
