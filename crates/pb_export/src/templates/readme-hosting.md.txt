
## Publicar

```bash
docker compose up --build          # local, em http://localhost:3000
fly deploy                         # Fly.io, usando o fly.toml incluso
```

O `Dockerfile` e' multi-stage: compila com a toolchain completa e serve a partir
de uma imagem slim so' com o binario e os assets.
