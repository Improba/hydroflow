# Contract generation

**Status** Proposed for E4 (O5). Independently reviewed for planning at `8822827`. No second provider was available. See `validation/reports/gates/r0/e4-contrats.json`.

**Question.** Can one Rust definition generate a consistent study schema, OpenAPI description, TypeScript types and MCP tools? **Yes for structure and field bounds**, provided each constraint belongs to a type. Cross-field rules still require code.

**Candidates.** One study section, 27 paths compared and 41 documents checked at every entry point.
| Toolchain | Output discrepancies | Documents with inconsistent outcomes | Dependencies |
|---|---|---|---|
| A. schemars, constrained types, custom operation registry, openapi-typescript | 0 | 2 | 80 |
| B. Plain types, utoipa and schemars | 7 in OpenAPI, 3 in TypeScript (11 with ts-rs) | 16 | 89 |
| C. A's types, aide for OpenAPI | 0 | 2 | 87 |

**Choose A.** Declare each operation once in a registry that generates its HTTP route, OpenAPI 3.1 description and MCP tool (263 lines in the prototype). The MCP SDK already requires schemars. B duplicates bounds and lets serde accept input that the schema rejects. C needs a prerelease of aide to read schemars 1. Keep C as a fallback if the registry grows.

1. Encode bounds, units, lengths and patterns in types that validate on deserialization and emit their schema. Never attach a bound attribute to a plain type. Always cap the length of values checked by a pattern.
2. Use `deny_unknown_fields` throughout. Write an empty variant as `Wall {}`, since `Wall` accepts an unknown field.
3. Cap integers at 2^53 - 1. Encode larger values as fixed-length hexadecimal strings. Use explicit three-state deserialization for missing, null and present fields. Test all three through JSON, HTTP and MCP.
4. Enable `float_roundtrip` in `serde_json`. Without it, 7.9% of sampled floating-point values change on a write-read cycle, breaking replay.
5. Pass `--default-non-nullable=false` to `openapi-typescript`. Separate input and output types.
6. In CI, regenerate and compare with tracked files (about 1.1 s excluding compilation), then check the document set at every entry point (3.7 s).

**MCP.** Target the tested stateless revision 2026-07-28 with rmcp pinned to 3.17.1. **Keep the earlier revisions supported by the SDK.** Restricting support to 2026-07-28 rejects the official TypeScript client at 1.32.3 and at 2.6.0 with default settings. Long runs return a `run_id` immediately for later polling. The Tasks extension was outside the trial.

**Checks still needed.** Implement cross-field rules (`verifier`). Test the validator and schema for each new constrained type with boundary inputs, since comparing generated files misses this error. Two discrepancies remain. Schema validators including Ajv accept `42.0` for an integer, while Serde, HTTP and MCP reject it. HTTP rejects duplicate keys and MCP accepts them.

**Unmeasured.** All three build passes suffered interference (51 to 107 s cold for A), so they cannot rank the toolchains. E7 measured only one configuration. Binary sizes were incomparable. Binary routes, events, real agent MCP clients, typeshare and specta remain untested.

**Revisit** if the registry exceeds 500 lines, aide releases a stable version supporting schemars 1, or the MCP SDK changes its schema generator.
