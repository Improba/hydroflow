# D1 order trial error and kernel cost

Numerical screen **unfavourable**.

| Case | Fine O1 | Coarse O2 | Observable | O1 | O2 | O2 / O1 | Criterion |
|---|---:|---:|---|---:|---:|---:|---|
| A12 | 400 | 200 | depth L1 (m²) | 0.02299872 | 0.005525426 | 0.2402493 | pass |
| A12 | 400 | 200 | Median kernel (ms) | 12.21573 | 15.74412 | 1.28884 | fail |
| A12 | 800 | 400 | depth L1 (m²) | 0.01205141 | 0.001479904 | 0.1227992 | pass |
| A12 | 800 | 400 | Median kernel (ms) | 50.07271 | 72.82239 | 1.454333 | fail |
| L10 | 32 | 16 | depth L1 (m³) | 0.5453865 | 0.3482767 | 0.638587 | pass |
| L10 | 32 | 16 | discharge-x L1 (m⁴/s) | 3.141296 | 0.4889787 | 0.1556615 | pass |
| L10 | 32 | 16 | discharge-y L1 (m⁴/s) | 4.283838 | 0.8610668 | 0.2010036 | pass |
| L10 | 32 | 16 | Median kernel (ms) | 1.772384 | 1.477711 | 0.833742 | pass |
| L10 | 64 | 32 | depth L1 (m³) | 0.2722992 | 0.06609752 | 0.2427385 | pass |
| L10 | 64 | 32 | discharge-x L1 (m⁴/s) | 1.588749 | 0.09169144 | 0.05771297 | pass |
| L10 | 64 | 32 | discharge-y L1 (m⁴/s) | 2.180336 | 0.1330752 | 0.06103427 | pass |
| L10 | 64 | 32 | Median kernel (ms) | 14.44234 | 12.20194 | 0.8448727 | pass |
| Córdoba startup | 996 × 27 | 332 × 9 | Median kernel (ms) | 71.35658 | 45.40964 | 0.6363764 | pass |

## Observed convergence

| Case | Method | Quantity | Errors from coarse to fine | Adjacent slopes | Minimum |
|---|---|---|---|---|---:|
| A12 | O1 | depth | 0.04233875, 0.02299872, 0.01205141 | 0.8804251, 0.9323514 | 0.8 |
| A12 | O2 | depth | 0.005525426, 0.001479904, 0.0003746212 | 1.900582, 1.981999 | 1.8 |
| L10 | O1 | depth | 1.085638, 0.5453865, 0.2722992 | 0.9931928, 1.002086 | 0.8 |
| L10 | O1 | discharge-x | 6.134549, 3.141296, 1.588749 | 0.9655973, 0.9834685 | 0.8 |
| L10 | O1 | discharge-y | 8.271212, 4.283838, 2.180336 | 0.9491948, 0.9743533 | 0.8 |
| L10 | O2 | depth | 0.3482767, 0.06609752, 0.01302531 | 2.397566, 2.343278 | 1.8 |
| L10 | O2 | discharge-x | 0.4889787, 0.09169144, 0.01762277 | 2.414913, 2.379347 | 1.8 |
| L10 | O2 | discharge-y | 0.8610668, 0.1330752, 0.02308439 | 2.693883, 2.527252 | 1.8 |

## Córdoba experiment 1 startup

Steady stage score unavailable.

| Configuration | Bed MAE (m) | Maximum bed error (m) | Mass residual (m³) |
|---|---:|---:|---:|
| cordoba-first-channel-996 | 0.0002012403 | 0.002494905 | 8.326673e-17 |
| cordoba-second-channel-332 | 0.0002008054 | 0.002502767 | 7.077672e-16 |
| cordoba-first-channel-1992 | 0.000202065 | 0.002494513 | 2.414735e-15 |

| Final field comparison | Grid | Depth (m) | X discharge (m²/s) | Y discharge (m²/s) |
|---|---:|---:|---:|---:|
| O1 vs reference restricted by 2 | 996 × 27 | 0.001497362 | 0.002333504 | 0 |
| O2 vs reference restricted by 6 | 332 × 9 | 0.001438583 | 0.002849261 | 0 |
| O1 restricted by 3 vs reference restricted by 6 | 332 × 9 | 0.001494837 | 0.00231169 | 0 |
| O2 vs O1 restricted by 3 | 332 × 9 | 0.002822938 | 0.004836935 | 0 |

The reference uses the 1992 × 54 first-order numerical solution.
The four field comparisons report maximum absolute differences.
Córdoba bed ordinates and forcing derive from the [ROLLER v.2 dataset](https://doi.org/10.5281/zenodo.10581318) by Francisco Nicolás Cantero-Chinchilla and Óscar Castro-Orgaz under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

## Findings

- a12 400 to 200: O2 slower than O1
- a12 800 to 400: O2 slower than O1
