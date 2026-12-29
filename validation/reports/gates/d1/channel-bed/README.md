# MacDonald channel bed

The A08 reference CSV contains cell averages of depth and discharge. The bed input
contains 200 point elevations, ordered upstream to downstream and encoded as
little-endian binary64 metres. The downstream boundary stage uses the bed at
the physical outlet, where the analytical convention is zero.

Reproduce from the repository root with the science environment (Python 3.12.3,
NumPy 2.6.0 and SciPy 1.18.1). The project analytical module
`validation/references/analytic/macdonald.py` has SHA-256
`bece5736e4afc4c87ae0798339cf81b6783964ec30017356042c8a39a08e12dd`.
Its default for `jump_100` recomputes the downstream coefficient from the jump relation.

```sh
../conception/essais/science/.venv/bin/python -B - <<'PY'
import sys
import numpy as np
sys.path.insert(0, "validation/references/analytic")
from macdonald import bed
centers = (np.arange(200) + 0.5) * 0.5
output = "validation/reports/gates/d1/channel-bed/macdonald-center.f64le"
bed(centers, "jump_100").astype("<f8").tofile(output)
PY
```

The expected SHA-256 of `macdonald-center.f64le` is
`121f7dc0f1ffb769d2f81350a4bc83b75dc738e0357826937cbc8a01cfba655f`.
