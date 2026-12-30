# Software interface verification

## Synthetic CLI and API parity and independent replay

- UTC: 2026-12-30T18:38:15.169855+00:00
- Machine: Linux-7.0.0-44-generic-x86_64-with-glibc2.39, Python 3.12.3
- CLI SHA-256: `5759d51857921fe337d4e123539049f9230511e0f52e2a51746d3da914188bb2`
- Server SHA-256: `bd1b0b8f97d6342b54476382171b4e1459acfdc76881f8c260ef5b3fa988b5c2`
- Runner SHA-256: `787e71eb549466ba5e8f110f7c394d72573cc66faae0ffe37fed04c1f195ccd5`
- Source commit: `1c5d7f64a9817d02b3e9a84aebd9576425b21145`
- Toolchain: `rustc 1.93.1 (01f6ddf75 2026-02-11)`
- Engine provenance: `{"commit": "1c5d7f64a9817d02b3e9a84aebd9576425b21145", "machine": "linux x86_64 Intel(R) Core(TM) Ultra 7 155H", "precision": "f64", "threads": 1, "toolchain": "rustc 1.93.1 (01f6ddf75 2026-02-11)", "version": "0.1.0"}`
- Recorded CPU threads: 1
- Resolved study SHA-256: `5ded76cf6edc3200cc74d7deb3d9019d968c663e4f01d02b8c80ffe30dad9063`
- Negative study SHA-256: `9dde5a64fefacc3fce02a00e31ca76004714fc94f4c7cf3c5f3c9866557134e3`
- CLI/API manifests match except ID and timestamps; all inventory bytes verified.
- CLI and API comparisons returned zero; elevation +4 m produced differences of 1.0.
- Deliberately wrong zero comparison failed: `comparison differs: {'max_absolute_difference': 1.0, 'mean_absolute_difference': 1.0, 'name': 'dummy_signal', 'sample_count': 36, 'signed_bias': 1.0, 'unit': '1'}`
- Copied archive replayed after removing original source and run root; field hashes match.
- Duration: 0.588 s

| Field path | Original SHA-256 | Changed SHA-256 |
|---|---|---|
| `fields/dummy_east_component/c/0/0/0` | `db4627885ed9b6bd69a6315d4f91ec4d3d51e1dccc12577509be2b2e73388b9a` | `36cf5f4285d5ba20e942481ac587ccfc5e9732bcee09245bc95de2b8417214f7` |
| `fields/dummy_east_component/c/1/0/0` | `4d4e83246a976647656cf5d66199c3b992bbafaf0efa31700a3ac837e81dc4f2` | `c8fe2abca00a2be75a59dcce989c6dc10cffefd3b68ad02d6df2a22320e95a20` |
| `fields/dummy_east_component/c/2/0/0` | `6427a6c6fcd316afbaefebe79988174b1a088171fdb3112ea04106175f6a2082` | `e93d3bbead33213ad3a0605feb0ac53993a2b48652b9317135ae032e11b67000` |
| `fields/dummy_east_component/zarr.json` | `bdf19ad65db8f2b2080e477e5c3158d4506ea3bf12a2c68bdf5172631b5498e8` | `bdf19ad65db8f2b2080e477e5c3158d4506ea3bf12a2c68bdf5172631b5498e8` |
| `fields/dummy_north_component/c/0/0/0` | `43e7078243a7d1507cf84a1362b5ced189381b4855467480553405c0facd618c` | `c7240af1140107e1d8f291eea8898c86a851074f2d71c779b87615a9b663870e` |
| `fields/dummy_north_component/c/1/0/0` | `d8b6d909548b081ede7b025c23699d61575093e94ddabbc8b17ece027ce45492` | `93ba3664011121dc8e0f69f849473bf40e6838a46111ca37a934288c0b934e9b` |
| `fields/dummy_north_component/c/2/0/0` | `a7f6911342ff1e0abc49d0c0735174ade395fdfe5990a7aa26822d6366368b99` | `3925c465792208efabc70fc1b0b5d64e122519ad16723ae70d9b964e8597f791` |
| `fields/dummy_north_component/zarr.json` | `f7ded71eb907758e6e000b15c6ed3208bc172ad10b431beebb76fb53da3eb203` | `f7ded71eb907758e6e000b15c6ed3208bc172ad10b431beebb76fb53da3eb203` |
| `fields/dummy_signal/c/0/0/0` | `fed8a5711d863901aa684cc2f96de486d25535a7b92b564eb7dab6ab07c55490` | `a13b000ab8bcbcafdd770255facc1d7ff1fbe87dfe322bc00040c4d566b0afd1` |
| `fields/dummy_signal/c/1/0/0` | `80317df44bddb5a331671bbd8381f9b57ca628c64eb808723c807f94e71f9e4e` | `852d3481dc10ff303e07b35b62dd7cc1bf3ab77c46d89fc69c5f1048fce3f696` |
| `fields/dummy_signal/c/2/0/0` | `28139eeb4e5d89beb277a6ec2fbe500ec422a84b58079287abf08e4b756ea050` | `49191489a62c822cc3a832537e92d3a2e47c03c6cd42ed89425de01f1959c938` |
| `fields/dummy_signal/zarr.json` | `2c96ad4650e9989d497eea1b6bf73ef5f12efa935ac5e85930f8d75cc72d029e` | `2c96ad4650e9989d497eea1b6bf73ef5f12efa935ac5e85930f8d75cc72d029e` |
| `fields/zarr.json` | `08bbdcc16172fbec89c2e122c38764de7ecc742ad667302cc2e0845565776050` | `08bbdcc16172fbec89c2e122c38764de7ecc742ad667302cc2e0845565776050` |

## Hydraulic parity

- MCP binary SHA-256: `7d741f75d34d15640d3e31f43506e8620e2b1d9b275caddc46953d78cc90961c`
- The 48 × 48 study repeats the example bed and starts with its east half dry.
- At 4 s, 96 initially dry cells are wet.
- Separate run roots and distinct run IDs for all nine executions.
- All runs match field, series and maxima bytes and canonical manifest diagnostics.
- HTTP field downloads match their archive chunks. Both manifest worker counts match the study.

| Protocol | CPU threads | Run ID | Resolved study SHA-256 |
|---|---:|---|---|
| CLI | 1 | `run-18f61c01e329905e-3d3a67-0` | `e61e1ae9c74267a48957301fd4ee52ac8f8885a2f85ce009bea6745770a8d978` |
| HTTP | 1 | `run-18f61c01eab4e6c9-3d3a56-0` | `e61e1ae9c74267a48957301fd4ee52ac8f8885a2f85ce009bea6745770a8d978` |
| MCP | 1 | `run-18f61c01f5afc5c4-3d3a5b-0` | `e61e1ae9c74267a48957301fd4ee52ac8f8885a2f85ce009bea6745770a8d978` |
| CLI | 2 | `run-18f61c020999ef36-3d3a70-0` | `53253734c19aa368ad91b12619f73903db5bd97233de057061e622209c7b8159` |
| HTTP | 2 | `run-18f61c02110f761e-3d3a56-1` | `53253734c19aa368ad91b12619f73903db5bd97233de057061e622209c7b8159` |
| MCP | 2 | `run-18f61c021c22a5ed-3d3a5b-1` | `53253734c19aa368ad91b12619f73903db5bd97233de057061e622209c7b8159` |
| CLI | 8 | `run-18f61c02339df16b-3d3a81-0` | `36a139c2e7db6f7dc85feed68bdde57e301cceb22443a098736ff612912886a4` |
| HTTP | 8 | `run-18f61c023b366d6d-3d3a56-2` | `36a139c2e7db6f7dc85feed68bdde57e301cceb22443a098736ff612912886a4` |
| MCP | 8 | `run-18f61c0246b9539a-3d3a5b-2` | `36a139c2e7db6f7dc85feed68bdde57e301cceb22443a098736ff612912886a4` |

| Verified output | SHA-256 |
|---|---|
| `fields/depth/c/0/0/0` | `b80ec19896b937b25e872c6e65276b6d82a82ff4fe30e20e70259a89b1f44b18` |
| `fields/depth/c/1/0/0` | `139ae8629c52027fa2ba4bbdc7d434f38a92edf13d48b1a7b5043f61c0784c70` |
| `fields/depth/c/2/0/0` | `00fc792899eea5ea453ab124bf312684d959419e5b9190413ab752cd761b8035` |
| `fields/depth/zarr.json` | `9af2e15dd7afe5597b2bad02e6445f8bdde1d867fd6e134703e13a1c636dda01` |
| `fields/velocity_east/c/0/0/0` | `ef998b91896919d555ba740564cd05c8669d5d6d2cc8d66422349216c83ade08` |
| `fields/velocity_east/c/1/0/0` | `e36e70cabeda7f27f88219913bfd84085cf8ca6d15f46f99aeb093c594624f74` |
| `fields/velocity_east/c/2/0/0` | `706f917b390aecbf4c67bf766e4bb076365cac4e5b9f6818bde3b6d424630ce7` |
| `fields/velocity_east/zarr.json` | `e96c1d19fb1d52305cb384b1ff221d920da7579f145303d8570fa70725c640c2` |
| `fields/velocity_north/c/0/0/0` | `ef998b91896919d555ba740564cd05c8669d5d6d2cc8d66422349216c83ade08` |
| `fields/velocity_north/c/1/0/0` | `0a29062db18b24ed3cbdb8bba342d73a7658a75d26128b6f1cae6152120facf7` |
| `fields/velocity_north/c/2/0/0` | `159c042c754de7c4270af960748c9661ec72efd6fdd98c1b8bec3f2564ca9385` |
| `fields/velocity_north/zarr.json` | `e96c1d19fb1d52305cb384b1ff221d920da7579f145303d8570fa70725c640c2` |
| `fields/zarr.json` | `d68fbabc4116f7338b3253294bc52de0fe5be82c7f9edfe142b6ea5957b1e42a` |
| `series.csv` | `78cef7748707b5198b73f8478cb6ae2c6d8d663b74c55b009e474c8cc6d9b357` |
| `diagnostics/maxima.json` | `039b7daa6a407d74b5112a43cc6c23a68deec6e57aa3b8fb254a02ee0d3f0ba4` |
| `manifest diagnostics` | `98e51bdbbb38c5e83abbe8f1896f75a8e0a10dd081fe8eebd5b8a0f2ee04eb58` |

## Model and document discovery

- CLI, HTTP and MCP return the same dummy and 2D model entries and document lists.
- CLI and HTTP return the exact document bytes. MCP records their SHA-256 and metadata.

| Document | Source | Bytes | SHA-256 |
|---|---|---:|---|
| `sheet` | [docs/science/models/shallow-water-2d.md](../../docs/science/models/shallow-water-2d.md) | 32002 | `30aa1780ac8cd8e42cbb9225d47f1511821c5618fe54669846fcafe9aadfdeee` |
| `limits` | [docs/science/limits.md](../../docs/science/limits.md) | 18865 | `88eb8d562a944e01dfba7c6363d79d39b1d5207d7d5ff0a3056755a7d4b37b3a` |
| `matrix` | [docs/science/validation.md](../../docs/science/validation.md) | 15812 | `5b92f46d81a6c54823abd84a0e9ba6ede68eaf57903710f712a40d4d2d8e3938` |
| `report` | [validation/reports/gates/d1/evidence/etendu.json](../../validation/reports/gates/d1/evidence/etendu.json) | 2061043 | `efdcff26f3f88e6a7444d8fee12d5d604f32ecb1a408628d5cb6d86da28a9053` |

## Terrain import parity

- Repeated CLI imports, HTTP and MCP matched synthetic artefact `b99a6f8e4d8e974298e0e482852b7c795385054075801ab56688f73a88b887c8`.
- Verified no-data location and decoded elevations.
- Rejected archive escapes, symlinks, oversized inputs, wrong chunk order and bad digests.

## Study preparation and interchange

Run `run-18f61c06866eee8b-3d4365-0` reproduced study `73dff7543434dd719989a21e5226a3f8f2b302e4e41e82f91e750f8fdf608f96`.
CLI, HTTP and MCP agreed on the variant digest and estimate. The original stayed byte-identical.
The 2,304-cell grid produced three frames, nine chunks and 165888 raw bytes plus 3104 metadata bytes.

| Quantity | Low | High | Observed | Within scenarios |
|---|---:|---:|---:|---|
| steps | 4 | 16 | 8 | yes |
| runtime_s | 0.0592399 | 0.13287 | 0.092234 | yes |
| peak_memory_bytes | 6.57373e+06 | 7.33754e+06 | 8273920 | no |
| output_bytes | 3284 | 169244 | 9361 | yes |

Runtime covers the blocking CLI invocation. GNU time measures worker peak RSS.
Coverage is not guaranteed. See the [method](../../docs/contracts/study-estimate.md).

- Interrupted run `run-18f61c068c1b01dc-3d4369-0` was marked partial by CLI, HTTP and MCP.
- HTTP delivered all three CLI exports byte for byte. MCP agreed on the CSV reference.
- Missing and modified chunks each prevented export after a successful download.
- pandas 3.1.2 read 65 rows. Probe and section checks passed.
- Zarr Python 3.5.0 and zarrs 0.23.15 matched all 20736 binary64 values, SHA-256 `1f43608d03cf160eae51bbd27e0a38715ca9fec7b14edad28beaf7f88e8edf7e`.
- Offline replay `run-18f61c06f4e7b816-1-0` in `ubuntu@sha256:541f4bc68ba6724c7bbf055e3f8e9fd1be134f690a5521a22e7904249ed82f09` matched all 13 field hashes.

## Campaign parity

- The offline A03-derived case uses a 64 by 64 grid and a four-second release.
- Manning coefficients are 0.03 and 0.04. Runs use two threads with a concurrency cap of one.
- All three surfaces rejected the malformed second study before any run or snapshot appeared.
- All six archives verified. Ordered results, resolved study and field hashes agree by entry.
- Wall time and allocated thread-seconds match each run manifest. Run intervals respect the cap.
- Frozen A03 case SHA-256 `3e92dc710d4e8aff4818258f8dbc11d59a60d00f84387ffefde70c4579c2e40e`.
- Campaign JSON SHA-256 `54f85085301d73bdd5b5bc7d1f647834172c847fab663602734b0b4c9fdf7ae2`.
- Worker binary SHA-256 `787e71eb549466ba5e8f110f7c394d72573cc66faae0ffe37fed04c1f195ccd5`.

| Entry | Source study SHA-256 | Resolved study SHA-256 | Field inventory SHA-256 |
|---|---|---|---|
| baseline | `f34ee923b28f1dbad877e0296e50215642dfbc66afd07c99c6512e1d68b540e7` | `9fe5532b3358917603e03f1734571b67a1bc66e979ef879d9a4c7290bc51be08` | `a43362f9451f6e16d8970c4f0f758340c1b32d9e370558aac029613f17b212c4` |
| rougher | `23820d154b0bfaa02462d29a31c4eed0e52bc8eb94a059f161c697f7475511c1` | `b1698b208dbc251a56c813702af8ff2629ba4c2bb3fee7d5a846f0e57c3ddb6f` | `2a07363243e5a8087258eb7f4fc3e02e8a739def17dba01c7227ba2e3153d7da` |

| Surface | Entry | Run archive | Wall time (s) | Compute cost (thread-s) |
|---|---|---|---:|---:|
| CLI | baseline | `run-18f61c07101f6117-3d4444-1` | 0.038 | 0.076 |
| CLI | rougher | `run-18f61c0716f1ec8f-3d4444-2` | 0.038 | 0.076 |
| HTTP | baseline | `run-18f61c0720afa5d9-3d4439-1` | 0.042 | 0.084 |
| HTTP | rougher | `run-18f61c0727eceb76-3d4439-2` | 0.041 | 0.082 |
| MCP | baseline | `run-18f61c073b3dee2c-3d443e-1` | 0.041 | 0.082 |
| MCP | rougher | `run-18f61c07421b35a7-3d443e-2` | 0.038 | 0.076 |

## Local Slurm campaign

- Verified the local workflow on `1c5d7f64a9817d02b3e9a84aebd9576425b21145` in 144.451 s.
- Scheduler image `sha256:b6030eebaa55c8fb30ecd71e60b1dacb36bc0717ff33735a8074b3f5433398b9`.
- Machine report SHA-256 `2338a1b6d99b71b80c09da0be34a4f1a9f94f9804f59257e035c5357ff29f534`.
- Real cluster trial was not run.

## Studio example replay

Runtime covers Studio launch to archive completion. GNU time measured peak worker RSS
during CLI replay. Bridge CLI runs used a container with networking disabled.
The MCP replay covers the original of each pair. The browser denied external requests.

### Offline bridge

Input preparation 0.000 s. Browser 14.645 s, including a 1097 ms comparison. MCP replay `run-18f61c37512e2699-3d591d-0`.

**Original**. Studio `run-18f61c3406fdcbca-3d57ab-0` and CLI `run-18f61c36f3b048dc-1-0` matched on 187 field files. CLI elapsed 0.878 s.
Setup 2237 ms, display 944 ms. Archive 1993241 bytes.
Studio met the 60 s execution target.

| Quantity | Low | High | Observed | Within scenarios |
|---|---:|---:|---:|---|
| steps | 360 | 1320 | 776 | yes |
| runtime_s | 0.127743 | 2.35781 | 0.765 | yes |
| peak_memory_bytes | 6.54608e+06 | 7.08192e+06 | 5255168 | no |
| output_bytes | 6749 | 2.11546e+06 | 1752577 | yes |

**Variant**. Studio `run-18f61c35aa3b6e34-3d57ab-1` and CLI `run-18f61c372751e900-1-0` matched on 187 field files. CLI elapsed 0.805 s.
Setup 660 ms, display 143 ms. Archive 1816295 bytes.
Studio met the 60 s execution target.

| Quantity | Low | High | Observed | Within scenarios |
|---|---:|---:|---:|---|
| steps | 360 | 1320 | 730 | yes |
| runtime_s | 0.127743 | 2.35781 | 0.777 | yes |
| peak_memory_bytes | 6.54608e+06 | 7.08192e+06 | 5427200 | no |
| output_bytes | 6749 | 2.11546e+06 | 1582338 | yes |

### Fictional gorge release

Input preparation 4.036 s. Browser 158.502 s, including a 3887 ms comparison. MCP replay `run-18f61c7b837bc393-3d5c20-0`.

**Original**. Studio `run-18f61c3993078567-3d5944-0` and CLI `run-18f61c5d9a289fc6-3d5b4f-0` matched on 97 field files. CLI elapsed 63.062 s.
Setup 3444 ms, display 2029 ms. Archive 55498179 bytes.
Studio exceeded the 60 s execution target.

| Quantity | Low | High | Observed | Within scenarios |
|---|---:|---:|---:|---|
| steps | 14250 | 56940 | 30383 | yes |
| runtime_s | 50.6288 | 290.382 | 63.483 | yes |
| peak_memory_bytes | 1.418e+07 | 8.4311e+07 | 102842368 | no |
| output_bytes | 4984 | 1.7862e+08 | 32426960 | yes |

**Variant**. Studio `run-18f61c4bcb8c803d-3d5944-1` and CLI `run-18f61c6c65f591a7-3d5bb9-0` matched on 97 field files. CLI elapsed 63.283 s.
Setup 3052 ms, display 2028 ms. Archive 55160833 bytes.
Studio exceeded the 60 s execution target.

| Quantity | Low | High | Observed | Within scenarios |
|---|---:|---:|---:|---|
| steps | 14250 | 56940 | 29956 | yes |
| runtime_s | 50.6288 | 290.382 | 62.312 | yes |
| peak_memory_bytes | 1.418e+07 | 8.4311e+07 | 102547456 | no |
| output_bytes | 4984 | 1.7862e+08 | 32096007 | yes |

## Optional CUDA execution

- 20 CLI and HTTP controls passed on `1c5d7f64a9817d02b3e9a84aebd9576425b21145`.
- R02-x through both targets, manifest checks and pre-queue refusals.
- Machine report SHA-256 `7fc14c78081d643579d856a0d765228351565188b58888ce2adb14271d99cf52`.

## Software profile

Run `scripts/validate.sh logiciel` with locked dependencies and local Docker.
The hydraulic runs check software reproducibility. See the [validation matrix](../../docs/science/validation.md) for accuracy.

- Build passed in 24.724 s.
- Isolated Git cleanup passed in 1.232 s.
- Docker lot cleanup passed in 1.018 s.
- Docker phase cleanup passed in 0.844 s.
- Offline Studio install passed in 3.174 s.
- Offline browser harness install passed in 0.520 s.
- Studio build passed in 3.251 s.
- Studio journeys in Chrome with and without WebGL passed in 200.996 s.
- Total time including parity was 857.930 s.
