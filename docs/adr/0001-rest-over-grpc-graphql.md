# REST/JSON with OpenAPI, not gRPC or GraphQL

The clients are a Tauri webview and a static website. Browsers can't speak native gRPC without gRPC-Web and a proxy, and GraphQL adds caching and N+1 complexity a CRUD marketplace doesn't need. We use REST/JSON on Rust axum with a generated OpenAPI spec and typed TypeScript client: CDN-cacheable, simple, and easy for AI agents to implement correctly.
