# Main Server Specification

This directory documents the main server API that the client connects to on startup.

**The server is NOT implemented here.** This directory contains:
- `openapi.yaml` — machine-readable API spec
- `stub/` — a minimal Go mock server for local development

## Architecture (server-side responsibilities)

The main server must:
1. **Verify client authenticity** via HMAC — only official clients get access
2. **Authenticate users** — check license key validity
3. **Deliver proxy configuration** — which proxy server to connect to, protocol details
4. **Manage domain pool** — can update the list of its own domains the client uses
5. **Host rule file updates** — geo rule-sets (.srs files), custom rule templates
6. **Hide behind a domain pool** — multiple domains pointing to the same backend,
   so if one domain is blocked, the client automatically tries the next

## Running the stub

```bash
cd server-spec/stub
go run .
# Stub server starts on http://localhost:8080
```

Configure the client to use `localhost:8080` by adding it to `domain_pool` in `app.json`.

## Security Considerations

- `app_hmac` must be verified server-side: `sha256(app_id:version:timestamp:SECRET)`
- `timestamp` must be within ±300 seconds of server time (replay protection)
- All rule file downloads must be served over HTTPS
- The server's own domain pool should be distributed redundantly (different TLDs, CDNs)