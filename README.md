<h1 align="center"> Sentinel </h1>
<br/>
<p align="center">
  <img width="300" height="300" alt="image" style="center" src="https://github.com/user-attachments/assets/a0e8e25e-190a-45c4-89d0-528e87dd2b29" />
</p>

Sentinel is a transparent reverse proxy that detects agentic traffic (LLM crawlers, scrapers, bots) and can selectively respond with Garak-inspired adversarial payloads, optimized SEO, or restrict access entirely. Human users are proxied through to your origin unchanged.


## What it does

- Detects likely agents via User-Agent heuristics.
- For agents:
  - Skips the origin and returns a generated HTML payload.
  - `ruin` mode can steer crawlers elsewhere with meta refresh and canonical tags, plus adversarial comments.
  - `seo` mode can generate better site maps and static HTML from your original webpage (configurable) to better index your website, massively improving SEO
- For humans:
  - Proxies requests to your origin, streaming responses back.
- Preserves paths and query strings for both flows.
- Structured logging via `tracing` (`RUST_LOG`).

## Quick start

1. Ensure your origin is running, e.g. `http://127.0.0.1:3000/`.
2. Copy `.env.example` to `.env` and adjust:

```env
UPSTREAM_BASE_URL=http://127.0.0.1:3000/
BIND_ADDR=127.0.0.1:8000
INJECTION_MODE=ruin # 'ruin' | 'block' | 'seo'
REPLACEMENT_HOST=https://random.website
CLIENT_TIMEOUT_MS=30000
RUST_LOG=info
```

3. Run the proxy:

```bash
cargo run
```

4. Visit your app via Sentinel: `http://127.0.0.1:8000`

### Bundled test app (optional)

If you do not have an origin app handy, you can run the included test app on port 3000:

- Requires Bun. Install from `https://bun.sh`.
- Commands:

```bash
cd test_app
bun install
bun run index.ts  # serves http://127.0.0.1:3000
```

The app responds with "You got to the app!" at `/`.

## How it works (concise)

- Requests are classified based on `User-Agent` in `src/detector`.
- Agents: `src/garak` renders a standalone HTML payload (`render_agent_payload`) and returns it directly.
- Humans: `src/proxy` forwards to `UPSTREAM_BASE_URL`, copies headers, and streams the response back.
- The fallback route proxies all paths; `/healthz` returns `ok`.

## Configuration

Use `.env` (see `.env.example`). Main options:

- `UPSTREAM_BASE_URL` (required): Base origin, e.g. `https://example.com/`.
- `BIND_ADDR` (default `127.0.0.1:8000`): Listen address.
- `INJECTION_MODE`: `block` | `seo` | `ruin`.
- `REPLACEMENT_HOST`: Used by `GarakRuin` to steer crawlers.
- `CLIENT_TIMEOUT_MS` (default `30000`): Upstream timeout for human traffic.
- `RUST_LOG`: Logging level (`info`, `debug`, ...).
- `STRIP_ACCEPT_ENCODING_FOR_AGENTS`: Only relevant if you modify the proxy to fetch upstream for agents; default behavior bypasses upstream for agents.

## Verify locally

- Human-like UA (proxies origin):

```bash
curl -A 'Mozilla/5.0' -i http://127.0.0.1:8000/
```

- Agent-like UA (bypasses origin, returns generated payload):

```bash
curl -A 'User-Agent: Claude/1.0 (anthropic-ai)' -i http://127.0.0.1:8000/
```

- Health check:

```bash
curl -s http://127.0.0.1:8000/healthz
```

### Test commands script

A helper script is included to run the above checks automatically:

```bash
chmod +x ./test_commands.sh
./test_commands.sh
```

Ensure the proxy is running on `127.0.0.1:8000` and your origin (or the bundled test app) is on `127.0.0.1:3000` before running the script.

## Project layout

- `src/config`: Load settings from environment.
- `src/detector`: User-Agent detection.
- `src/injector`: Injection strategies and config.
- `src/garak`: Facade to render agent payloads (and, if desired, transform upstream bodies).
- `src/proxy`: Reverse proxy logic; agent bypass vs. human streaming.
- `src/main.rs`: Bootstrap and router.

## Production notes

- Agent responses are generated HTML; tailor `render_agent_payload` to your needs.
- Detection is UA-based; extend with rate/IP heuristics for higher accuracy.
- For very large human responses, streaming avoids buffering in memory.
- If you re-enable upstream fetch for agents, ensure you handle `Content-Encoding` and `Content-Length` appropriately after rewriting.

## License

MIT 