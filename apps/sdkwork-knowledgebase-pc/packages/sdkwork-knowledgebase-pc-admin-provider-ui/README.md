# sdkwork-knowledgebase-pc-admin-provider-ui

Host-agnostic Provider administration workspace for the Knowledgebase admin
console and the CloudRouter storage center.

The package owns presentation, cursor paging, Provider default selection, and
the credential/binding/migration workflows. It receives a
`ProviderAdminServicePort` from its host; it never constructs an SDK client,
reads credentials, or decodes identities. The Knowledgebase and CloudRouter
hosts inject the generated Knowledgebase backend SDK through their own session
boundaries.

The package is intentionally independent of the Knowledgebase application
runtime so it can be mounted in another SDKWork admin shell without pulling in
the whole Knowledgebase workspace.
