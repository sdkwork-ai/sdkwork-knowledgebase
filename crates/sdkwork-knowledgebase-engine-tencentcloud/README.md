# sdkwork-knowledgebase-engine-tencentcloud

Independent external knowledge engine adapter for the SDKWork Knowledgebase
KnowledgeEngine SPI. Vendor access, authentication, error mapping, and response
normalization stay inside this crate; handlers and services never call the cloud
API directly.

The adapter publishes search, read, and health capabilities through the shared
KnowledgeEngine SPI and requires an active binding-scoped credential and remote
knowledge-base resource id. List, ingest, and source sync stay unsupported at
adapter tier and continue to be managed in the vendor console.

Verification: `cargo test -p sdkwork-knowledgebase-engine-tencentcloud`.
