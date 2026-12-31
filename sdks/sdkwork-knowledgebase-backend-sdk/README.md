# sdkwork-knowledgebase-backend-sdk

Domain: intelligence
Capability: knowledgebase
Package type: sdk-family
Status: standardized

This README is the SDKWork module entrypoint for `sdkwork-knowledgebase-backend-sdk`. The machine-readable component contract is `specs/component.spec.json`; canonical standards are under `../../../sdkwork-specs/`.

## Public API

- `.`

## Required SDK Surface

- `SdkworkKnowledgebaseBackendClient`

## Configuration

Configuration keys, runtime entrypoints, and integration contracts are declared in `specs/component.spec.json`. Shared modules must receive configuration through typed bootstrap or service boundaries rather than reading host-local environment state directly.

## SaaS/Private/Local Behavior

This component follows the deployment and runtime rules referenced by its `canonicalSpecs` entries. SaaS, private, and local behavior must stay compatible with the relevant SDKWork specs before implementation changes are made.

## Security

Do not add secrets, live tokens, manual auth headers, or app-local credential handling to this module. Protected API and SDK access must use the generated SDK or approved service boundary declared in the component contract.

## Extension Points

Extension points are limited to public exports, runtime entrypoints, SDK clients, events, and config keys declared in `specs/component.spec.json`.

## Verification

- `node sdks/standardize-knowledgebase-sdk-family.mjs --check`
- `node sdks/test/verify-sdk-ownership-boundaries.test.mjs`
- `powershell -ExecutionPolicy Bypass -File tools/verify_openapi_operation_ids.ps1`

## Owner And Status

Owner and lifecycle status are tracked in `specs/component.spec.json`. Update that contract before changing public integration behavior.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=a41ba07446cfff1a41eba5fab07ae05db18b25b8a0378496aa9dd529c9b4b0d1 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Knowledgebase Backend API SDK |
| SDK family | `sdkwork-knowledgebase-backend-sdk` |
| SDK owner | `sdkwork-knowledgebase` |
| API authority | `sdkwork-knowledgebase-backend-api` |
| Surface | `backend-api` |
| API prefix | `/backend/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `SdkworkKnowledgebaseBackendClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `knowledge.compliance.auditEvents.anonymizeActor` | `create` | `POST /backend/v3/api/knowledge/compliance/audit_events/anonymize_actor` | dual-token | `knowledge.compliance.auditEvents.anonymizeActor.create` | Anonymize audit events for a subject |
| `knowledge.compliance.auditEvents.export` | `create` | `POST /backend/v3/api/knowledge/compliance/audit_events/export` | dual-token | `knowledge.compliance.auditEvents.export.create` | Export knowledge audit events for a subject |
| `knowledge.group.launch` | `list` | `GET /backend/v3/api/knowledge/group_launch_capability` | dual-token | `knowledge.group.launch.list` | Retrieve the group knowledgebase launch capability state for the runtime deployment |
| `knowledge.indexes` | `list` | `GET /backend/v3/api/knowledge/indexes` | dual-token | `knowledge.indexes.list` | List knowledge indexes |
| `knowledge.indexes` | `create` | `POST /backend/v3/api/knowledge/indexes` | dual-token | `knowledge.indexes.create` | Create a knowledge index |
| `knowledge.indexes` | `retrieve` | `GET /backend/v3/api/knowledge/indexes/{indexId}` | dual-token | `knowledge.indexes.retrieve` | Retrieve a knowledge index |
| `knowledge.indexes` | `rebuild` | `POST /backend/v3/api/knowledge/indexes/{indexId}/rebuild` | dual-token | `knowledge.indexes.rebuild` | Rebuild a knowledge index |
| `knowledge.okf.bundle.files` | `list` | `GET /backend/v3/api/knowledge/okf/bundle/files` | dual-token | `knowledge.okf.bundle.files.list` | List OKF bundle files |
| `knowledge.okf.candidates` | `list` | `GET /backend/v3/api/knowledge/okf/candidates` | dual-token | `knowledge.okf.candidates.list` | List OKF candidates |
| `knowledge.okf.candidates` | `approve` | `POST /backend/v3/api/knowledge/okf/candidates/{candidateId}/approve` | dual-token | `knowledge.okf.candidates.approve` | Approve an OKF candidate |
| `knowledge.okf.candidates` | `reject` | `POST /backend/v3/api/knowledge/okf/candidates/{candidateId}/reject` | dual-token | `knowledge.okf.candidates.reject` | Reject an OKF candidate |
| `knowledge.okf.compileJobs` | `create` | `POST /backend/v3/api/knowledge/okf/compile_jobs` | dual-token | `knowledge.okf.compileJobs.create` | Create an OKF compile job |
| `knowledge.okf.concepts` | `publish` | `POST /backend/v3/api/knowledge/okf/concepts/{conceptId}/publish` | dual-token | `knowledge.okf.concepts.publish` | Publish an OKF concept |
| `knowledge.okf.evalRuns` | `create` | `POST /backend/v3/api/knowledge/okf/eval_runs` | dual-token | `knowledge.okf.evalRuns.create` | Create an OKF eval run |
| `knowledge.okf.bundle.export` | `create` | `POST /backend/v3/api/knowledge/okf/exports` | dual-token | `knowledge.okf.bundle.export.create` | Create an OKF bundle export |
| `knowledge.okf.bundle.export` | `retrieve` | `GET /backend/v3/api/knowledge/okf/exports/{exportId}` | dual-token | `knowledge.okf.bundle.export.retrieve` | Retrieve an OKF bundle export |
| `knowledge.okf.bundle.import` | `create` | `POST /backend/v3/api/knowledge/okf/imports` | dual-token | `knowledge.okf.bundle.import.create` | Import an OKF bundle from drive staging |
| `knowledge.okf.bundle.index` | `rebuild` | `POST /backend/v3/api/knowledge/okf/index/rebuild` | dual-token | `knowledge.okf.bundle.index.rebuild` | Rebuild the OKF bundle index |
| `knowledge.okf.lintRuns` | `create` | `POST /backend/v3/api/knowledge/okf/lint_runs` | dual-token | `knowledge.okf.lintRuns.create` | Create an OKF lint run |
| `knowledge.okf.log.entries` | `create` | `POST /backend/v3/api/knowledge/okf/log_entries` | dual-token | `knowledge.okf.log.entries.create` | Create an OKF log entry |
| `knowledge.okf.profile` | `create` | `POST /backend/v3/api/knowledge/okf/profile` | dual-token | `knowledge.okf.profile.create` | Create an OKF profile |
| `knowledge.okf.profile` | `update` | `PATCH /backend/v3/api/knowledge/okf/profile/{profileId}` | dual-token | `knowledge.okf.profile.update` | Update an OKF profile |
| `knowledge.providerCredentialReferences` | `list` | `GET /backend/v3/api/knowledge/provider_credential_references` | dual-token | `knowledge.providerCredentialReferences.list` | List Provider credential references |
| `knowledge.providerCredentialReferences` | `create` | `POST /backend/v3/api/knowledge/provider_credential_references` | dual-token | `knowledge.providerCredentialReferences.create` | Create a Provider credential reference |
| `knowledge.providerCredentialReferences` | `retrieve` | `GET /backend/v3/api/knowledge/provider_credential_references/{credentialReferenceId}` | dual-token | `knowledge.providerCredentialReferences.retrieve` | Retrieve a Provider credential reference |
| `knowledge.providerCredentialReferences` | `revoke` | `POST /backend/v3/api/knowledge/provider_credential_references/{credentialReferenceId}/revoke` | dual-token | `knowledge.providerCredentialReferences.revoke` | Revoke a Provider credential reference |
| `knowledge.providerCredentialReferences` | `rotate` | `POST /backend/v3/api/knowledge/provider_credential_references/{credentialReferenceId}/rotate` | dual-token | `knowledge.providerCredentialReferences.rotate` | Rotate a Provider credential reference |
| `knowledge.providerHealth` | `list` | `GET /backend/v3/api/knowledge/provider_health` | dual-token | `knowledge.providerHealth.list` | Retrieve provider health status |
| `knowledge.retrievalProfiles` | `create` | `POST /backend/v3/api/knowledge/retrieval_profiles` | dual-token | `knowledge.retrievalProfiles.create` | Create a retrieval profile |
| `knowledge.retrievalProfiles` | `retrieve` | `GET /backend/v3/api/knowledge/retrieval_profiles/{profileId}` | dual-token | `knowledge.retrievalProfiles.retrieve` | Retrieve a retrieval profile |
| `knowledge.retrievalProfiles` | `update` | `PATCH /backend/v3/api/knowledge/retrieval_profiles/{profileId}` | dual-token | `knowledge.retrievalProfiles.update` | Update a retrieval profile |
| `knowledge.retrievalTraces` | `list` | `GET /backend/v3/api/knowledge/retrieval_traces` | dual-token | `knowledge.retrievalTraces.list` | List retrieval traces |
| `knowledge.retrievalTraces` | `retrieve` | `GET /backend/v3/api/knowledge/retrieval_traces/{traceId}` | dual-token | `knowledge.retrievalTraces.retrieve` | Retrieve a retrieval trace |
| `knowledge.sources` | `list` | `GET /backend/v3/api/knowledge/sources` | dual-token | `knowledge.sources.list` | List knowledge sources |
| `knowledge.sources` | `create` | `POST /backend/v3/api/knowledge/sources` | dual-token | `knowledge.sources.create` | Create a knowledge source |
| `knowledge.spaces` | `list` | `GET /backend/v3/api/knowledge/spaces` | dual-token | `knowledge.spaces.list` | List knowledge spaces |
| `knowledge.spaces` | `create` | `POST /backend/v3/api/knowledge/spaces` | dual-token | `knowledge.spaces.create` | Create a knowledge space |
| `knowledge.spaces.members` | `list` | `GET /backend/v3/api/knowledge/spaces/{spaceId}/members` | dual-token | `knowledge.spaces.members.list` | List knowledge space members |
| `knowledge.spaces.providerBindings` | `list` | `GET /backend/v3/api/knowledge/spaces/{spaceId}/provider_bindings` | dual-token | `knowledge.spaces.providerBindings.list` | List Provider bindings for a knowledge space |
| `knowledge.spaces.providerBindings` | `create` | `POST /backend/v3/api/knowledge/spaces/{spaceId}/provider_bindings` | dual-token | `knowledge.spaces.providerBindings.create` | Create a Provider binding for a knowledge space |
| `knowledge.spaces.providerBindings` | `retrieve` | `GET /backend/v3/api/knowledge/spaces/{spaceId}/provider_bindings/{bindingId}` | dual-token | `knowledge.spaces.providerBindings.retrieve` | Retrieve a Provider binding |
| `knowledge.spaces.providerBindings` | `update` | `PATCH /backend/v3/api/knowledge/spaces/{spaceId}/provider_bindings/{bindingId}` | dual-token | `knowledge.spaces.providerBindings.update` | Update a draft Provider binding |
| `knowledge.spaces.providerBindings` | `activate` | `POST /backend/v3/api/knowledge/spaces/{spaceId}/provider_bindings/{bindingId}/activate` | dual-token | `knowledge.spaces.providerBindings.activate` | Activate a Provider binding |
| `knowledge.spaces.providerBindings` | `disable` | `POST /backend/v3/api/knowledge/spaces/{spaceId}/provider_bindings/{bindingId}/disable` | dual-token | `knowledge.spaces.providerBindings.disable` | Disable a Provider binding |
| `knowledge.spaces.providerBindings` | `test` | `POST /backend/v3/api/knowledge/spaces/{spaceId}/provider_bindings/{bindingId}/test` | dual-token | `knowledge.spaces.providerBindings.test` | Test a Provider binding |
| `knowledge.spaces.providerMigrations` | `list` | `GET /backend/v3/api/knowledge/spaces/{spaceId}/provider_migrations` | dual-token | `knowledge.spaces.providerMigrations.list` | List Provider migration operations for a knowledge space |
| `knowledge.spaces.providerMigrations` | `create` | `POST /backend/v3/api/knowledge/spaces/{spaceId}/provider_migrations` | dual-token | `knowledge.spaces.providerMigrations.create` | Create a recoverable Provider migration operation |
| `knowledge.spaces.providerMigrations` | `retrieve` | `GET /backend/v3/api/knowledge/spaces/{spaceId}/provider_migrations/{migrationOperationId}` | dual-token | `knowledge.spaces.providerMigrations.retrieve` | Retrieve a Provider migration operation |
| `knowledge.spaces.providerMigrations` | `rollback` | `POST /backend/v3/api/knowledge/spaces/{spaceId}/provider_migrations/{migrationOperationId}/rollback` | dual-token | `knowledge.spaces.providerMigrations.rollback` | Request rollback of a Provider migration operation |
| `knowledge.tenants.current` | `list` | `GET /backend/v3/api/knowledge/tenants/current` | dual-token | `knowledge.tenants.current.list` | Retrieve current tenant knowledgebase status |
| `knowledge.compliance.auditLegalHolds` | `list` | `GET /backend/v3/api/knowledge/compliance/audit_legal_holds` | dual-token | `knowledge.compliance.auditLegalHolds.list` | List active audit legal holds |
| `knowledge.compliance.auditLegalHolds` | `create` | `POST /backend/v3/api/knowledge/compliance/audit_legal_holds` | dual-token | `knowledge.compliance.auditLegalHolds.create` | Create an audit legal hold |
| `knowledge.compliance.auditLegalHolds.release` | `create` | `POST /backend/v3/api/knowledge/compliance/audit_legal_holds/{holdId}/release` | dual-token | `knowledge.compliance.auditLegalHolds.release.create` | Release an audit legal hold |
| `knowledge.providerDefault` | `retrieve` | `GET /backend/v3/api/knowledge/provider_default` | dual-token | `knowledge.providerDefault.retrieve` | Retrieve the default knowledge Provider |
| `knowledge.providerDefault` | `update` | `PUT /backend/v3/api/knowledge/provider_default` | dual-token | `knowledge.providerDefault.update` | Update the default knowledge Provider |
| `knowledge.providerCatalog` | `retrieve` | `GET /backend/v3/api/knowledge/provider_catalog` | dual-token | `knowledge.providerCatalog.retrieve` | Retrieve registered knowledge Provider implementations |
| `knowledge.spaces` | `retrieve` | `GET /backend/v3/api/knowledge/spaces/{spaceId}` | dual-token | `knowledge.spaces.retrieve` | Retrieve a knowledge space |
| `knowledge.spaces.browser` | `list` | `GET /backend/v3/api/knowledge/spaces/{spaceId}/browser` | dual-token | `knowledge.spaces.browser.list` | List knowledge browser view |
| `knowledge.documents.content` | `list` | `GET /backend/v3/api/knowledge/documents/{documentId}/content` | dual-token | `knowledge.documents.content.list` | Retrieve authoritative knowledge document content |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/knowledgebase-backend-sdk` | `npm install @sdkwork/knowledgebase-backend-sdk` | `sdkwork-knowledgebase-backend-sdk-typescript` | materialized |
| Rust | `sdkwork-knowledgebase-backend-sdk` | `cargo add sdkwork-knowledgebase-backend-sdk` | `sdkwork-knowledgebase-backend-sdk-rust` | materialized |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-iam-backend-sdk` | appbase-backend-management-capability | `sdkwork-iam-backend-api` | `/backend/v3/api` | go: github.com/sdkwork/sdkwork-iam-backend-sdk; java: com.sdkwork:sdkwork-iam-backend-sdk; python: sdkwork-iam-backend-sdk; rust: sdkwork-iam-backend-sdk; ty... |
| `sdkwork-drive-backend-sdk` | drive-backend-management-capability | `sdkwork-drive.backend` | `/backend/v3/api` | go: github.com/sdkwork/sdkwork-drive-backend-sdk; java: com.sdkwork:sdkwork-drive-backend-sdk; python: sdkwork-drive-backend-sdk; rust: sdkwork-drive-backend... |
| `sdkwork-memory-backend-sdk` | memory-backend-management-capability | `sdkwork-memory.backend` | `/backend/v3/api` | go: github.com/sdkwork/sdkwork-memory-backend-sdk; java: com.sdkwork:sdkwork-memory-backend-sdk; python: sdkwork-memory-backend-sdk; rust: sdkwork-memory-bac... |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [knowledgebase-backend-sdk-integration/SKILL.md](skills/knowledgebase-backend-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-knowledgebase-backend-sdk-typescript/generated/server-openapi/README.md`, `sdkwork-knowledgebase-backend-sdk-rust/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
