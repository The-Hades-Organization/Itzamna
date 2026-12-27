
## Publish

```bash
docker compose up --build          # local, at http://localhost:3000
```

Compose keeps the forms in a volume. Fly.io needs one too: without it, **the forms are
lost** when the machine stops or a new version is deployed. If the page has forms, add
this to the bundled `fly.toml` before the first deploy:

```toml
[mounts]
  source = "forms"
  destination = "/app/data"
```

Then create the app, the volume and one machine. Two machines would have a file each.

```bash
fly launch --no-deploy --copy-config
fly volumes create forms --size 1
fly deploy --ha=false
```

The `Dockerfile` is multi-stage: it compiles with the full toolchain and serves
from a slim image that holds only the binary and the assets.
