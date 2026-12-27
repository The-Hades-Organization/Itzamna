
## Publish

```bash
docker compose up --build          # local, at http://localhost:3000
fly deploy                         # Fly.io, using the bundled fly.toml
```

Compose keeps the forms in a volume. Fly.io does not until you create one: without it,
**the forms are lost** when the machine stops or a new version is deployed.

```bash
fly volumes create forms --size 1
```

Then add this to `fly.toml`:

```toml
[mounts]
  source = "forms"
  destination = "/app/data"
```

The `Dockerfile` is multi-stage: it compiles with the full toolchain and serves
from a slim image that holds only the binary and the assets.
