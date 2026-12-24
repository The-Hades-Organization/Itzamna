
## Publish

```bash
docker compose up --build          # local, at http://localhost:3000
fly deploy                         # Fly.io, using the bundled fly.toml
```

The `Dockerfile` is multi-stage: it compiles with the full toolchain and serves
from a slim image that holds only the binary and the assets.
