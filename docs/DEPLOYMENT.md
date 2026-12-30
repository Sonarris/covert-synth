# Enterprise Container Deployment (`covert-synth`)
- **Bind Address:** `127.0.0.1:9092` (loopback-only zero-trust default; override via `COVERT_SYNTH_BIND`).
- **Health & OpenAPI:** `GET /health` returns `{"status":"ok","service":"covert-synth","version":"0.2.0"}`; `GET /openapi.json` serves the OpenAPI 3.1 contract; `POST /rpc` executes JSON-RPC 2.0 `synthesize_2adic_c2a` into `/data`.
