# Pinned SERGHEI-SWE image (R-B3)

These project-owned image definitions and scripts run SERGHEI-SWE (BSD 3-Clause) in a container without network access. The build downloads the external source at a pinned revision.

| File | Role |
|---|---|
| `Dockerfile` | Image `hydroflow-oracle-serghei:2.1.0`, with a Debian 12 base pinned by digest, SERGHEI at tag `v2.1.0` and the authors' benchmark cases at a pinned commit |
| `Dockerfile.v1.0` | Image `hydroflow-oracle-serghei:1.0`, corresponding to the paper, built from a checksum-verified Zenodo archive |
| `lancer.sh`, `lancer-v1.0.sh` | Run the container without network access and apply the project labels. Set the work directory with `SERGHEI_WORKDIR`. |
| `generer.py` | Write dam-break inputs from published parameters |
| `erreurs.py` | Compute error metrics and write the qualification report |
| `sensibilites.sh` | Run exploratory variants for CFL, dry depth and boundaries |

SERGHEI-SWE remains unqualified. Its output serves as supporting evidence only. See [ADR 0011](../../../../docs/architecture/adr/0011-code-tiers-oracle.md) and the [qualification report](../../../reports/gates/r0/code-tiers/serghei/RAPPORT-QUALIFICATION.md).

The agent implementing the engine works without access to the third-party source or its detailed output.
