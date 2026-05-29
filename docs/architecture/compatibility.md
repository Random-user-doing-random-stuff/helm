# Compatibility Matrix

Agents and the server are versioned independently. The server **must** accept agents up to N-2 minor versions back.

| Server version | Accepts agent versions | Notes               |
| -------------- | ---------------------- | ------------------- |
| 0.1.x          | 0.1.x                  | initial             |
| 0.2.x          | 0.1.x, 0.2.x           |                     |
| 0.3.x          | 0.1.x, 0.2.x, 0.3.x    | drop 0.1.x in 0.4.x |

## Protocol versioning rules

- API version is encoded in the proto package (`helm.v1`).
- Breaking changes go in `helm.v2`; the server hosts both for at least 2 releases.
- The agent's `Hello` message includes `agent_version`; the server may refuse very-old or future versions with a clear error.

## Database schema versioning

- Forward-only migrations in production.
- A column made unused in release N is dropped in release N+2 at the earliest.
- Hypertable chunk shape changes require offline migration windows — document in `docs/runbooks/`.
