# Client data and realtime

**Status:** Active
**Last updated:** 2026-10-20

## Layers

| Layer | File |
|---|---|
| Domain interface | `domain/repository/<Name>Repository.kt` |
| Implementation | `data/repository/<Name>RepositoryImpl.kt` |
| Remote source | `data/source/<name>_remote_source/` |
| Local source | `data/source/<name>_local_source/` |
| Wire types | `data/dto/*Dto.kt` or `core/network/.../model/*Dto.kt` |

Repository interfaces return domain types. DTOs stay in `data/` (or `:core:network`) and map with `toModel()`.

### DTO Wire Naming Standard

- Every network request and response object used for network business **must** have the `Dto` suffix (e.g., `AuthResponseDto`, `CreateMessageRequestDto`, `OtpRequestDto`, `OtpResponseDto`, `ConfirmActionRequestDto`).
- Strictly adhere to one public/internal DTO class per file.

### Parameter Passing: Primitive-First Signatures

- Every function in network clients, remote sources, local persistence/datastores, and database communications that needs values to create, fill, or send an object in its body **must stop receiving container/request objects**.
- Instead, the function must receive the individual primitive/typed parameters it needs (e.g., `phone: String`, `code: String`, `content: String`, `actionId: String`, `inputs: Map<String, String>`).
- The function constructs and populates the internal request DTO or data entity within its own body. Passing pre-assembled container objects into function receivers across layer boundaries is strictly prohibited.

## Remote

- Features call the network facade (for example an `Api` interface in
  `:core:network`) with an explicit request policy; they never construct an
  `HttpClient` or import engine types.
- Backend errors are parsed as RFC 9457 Problem Details and mapped to typed domain
  failures.
- Retryable creates send an `Idempotency-Key` and keep it across ambiguous retries.
- Lists use cursor pagination.

## Local

- Encrypted datastore sources for auth state and settings; bounded caches with
  explicit invalidation.
- Identity-bound caches are cleared on sign-out and identity change.

## Realtime

- One supervised socket owns heartbeat, bounded jittered reconnect, desired
  subscriptions and bounded event-ID deduplication.
- Realtime events and push wakes are invalidation hints. Authoritative state comes
  from REST, so reconnect marks views stale and refetches.
- Outbound frames carry a strictly increasing connection-local sequence where the
  protocol requires it.

```mermaid
sequenceDiagram
  participant WS as Supervised socket
  participant Repo as Repository
  participant API as REST
  participant UI as ViewModel
  WS-->>Repo: event (invalidation hint)
  Repo->>Repo: drop duplicate event IDs
  Repo->>API: refetch the affected resource
  API-->>Repo: authoritative state
  Repo-->>UI: updated flow
  Note over WS,Repo: on reconnect, mark views stale and refetch
```

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Kotlin Multiplatform client](README.md)
- Documentation home: [Product Factory documentation](../../../README.md)
- Agent guide: [AGENTS.md](../../../../AGENTS.md)
<!-- documentation-routing:end -->
