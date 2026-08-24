# Deploy no Render

O serviço sobe como **Docker web service**. O `render.yaml` na raiz descreve
tudo; o Dockerfile faz o build de verdade.

## Subir

1. **New > Blueprint** no painel do Render, apontando para este repositório.
2. Confirmar. O Render lê o `render.yaml`, cria o serviço `rust-page-builder` e
   dispara o primeiro build.
3. A URL sai como `https://rust-page-builder.onrender.com` (o Render acrescenta
   um sufixo se o nome já estiver tomado).

Não há nada a preencher: a única variável de ambiente do serviço,
`DATABASE_URL`, já vem no blueprint.

Se preferir criar pela interface em vez do blueprint: **New > Web Service**,
runtime **Docker**, health check path `/`, e a mesma `DATABASE_URL`.

## Persistência — leia antes de usar para valer

O sistema de arquivos do Render é **efêmero**. No plano `free`, o
`data/page-builder.db` some a cada deploy, restart ou hibernação (o free
hiberna depois de ~15 min sem tráfego). O editor volta com o documento de
exemplo, como numa instalação nova.

Para os documentos sobreviverem, é preciso um disco — e disco exige plano pago.
No `render.yaml`:

```yaml
plan: starter          # em vez de free

disk:
  name: page-builder-data
  mountPath: /var/data
  sizeGB: 1
```

O `DATABASE_URL` já aponta para `/var/data/page-builder.db`, que é o ponto de
montagem — então essa é a única mudança necessária, sem tocar em código.

## O que o Dockerfile faz, e por quê

**Parte do `node:22-bookworm-slim`, não de uma imagem Rust.** O Tailwind v4 quer
Node ≥ 20 e o que o Debian empacota é mais antigo; instalar Rust em cima do Node
é uma linha de `rustup`. A versão do Rust não vem da imagem — vem do
`rust-toolchain.toml` do repositório, que é quem pina o nightly.

**Copia o `rust-toolchain.toml` antes do código.** Baixar o nightly e o target
wasm é o passo mais lento, e assim ele só se repete quando o pin muda.

**Baixa os binários prontos do `cargo-leptos` e do `cargo-chef`** em vez de
compilá-los: seriam minutos de CPU em cada deploy.

**Roda `npm ci` antes do build.** O `cargo leptos` chama o Tailwind por
`node_modules/.bin/tailwindcss`; sem esse passo o CSS sai vazio e a página
aparece sem estilo nenhum.

## O cache das dependências

O Render guarda as **camadas do Docker** entre deploys. Isso já bastava para a
toolchain e o `npm ci`, que ficam nas primeiras camadas, mas não para a parte
cara: o `COPY . .` invalida tudo o que vem depois, então qualquer linha alterada
em `src/` mandava os ~400 crates de dependência para a fila de compilação de
novo.

O `cargo-chef` resolve isso. Um estágio à parte lê só os manifestos e escreve
uma *receita* — a lista de dependências, sem nada do código do projeto. O
estágio de build recebe essa receita, compila as dependências e só então copia o
código. Como a camada da receita só muda quando um `Cargo.toml` ou o
`Cargo.lock` mudam, um deploy que só mexe em código reaproveita as dependências
já compiladas.

São **duas cozidas**, porque o `cargo leptos` compila duas vezes:

```
cargo build --package=page_builder --bin=page_builder \
            --no-default-features --features=ssr --release

cargo build --package=page_builder --lib --target-dir=target/front \
            --target=wasm32-unknown-unknown \
            --no-default-features --features=hydrate --profile=wasm-release
```

Os `cargo chef cook` do Dockerfile espelham esses parâmetros — incluindo o
`target/front`, que é um diretório de saída separado que o `cargo-leptos` usa
para o wasm. **Qualquer divergência anula o cache**: o cargo considera os
artefatos de outra combinação de feature/perfil/alvo como inválidos e recompila
tudo, e o build fica mais lento do que era sem cache nenhum. Se um dia o
`cargo-leptos` mudar essas invocações, é aqui que se ajusta.

Medido numa máquina de desenvolvimento, com a imagem final em 167 MB:

| | tempo |
|---|---|
| Build frio, nada em cache | 3 min 50 s |
| Deploy com o código alterado, dependências em cache | **53 s** |

O build frio ficou ~50 s mais lento do que era sem o `cargo-chef` — é o preço de
compilar as dependências num passo separado. Todo deploy seguinte que não mexa
nos manifestos paga só os 53 s. A máquina de build do Render é mais modesta que
uma de desenvolvimento, então conte com algumas vezes esses números.

Uma ressalva medida: mesmo com as dependências em cache, meia dúzia de crates do
Leptos recompila. Elas leem variáveis de ambiente que o `cargo-leptos` define no
momento do build (`LEPTOS_OUTPUT_NAME` e companhia), e isso entra na impressão
digital do cargo — o `chef cook`, que roda sem essas variáveis, produz artefatos
que não servem. São segundos, não minutos, e persegui-los exigiria espelhar à
mão uma lista de variáveis não documentada, que quebraria calada na próxima
versão do `cargo-leptos`.

E vale saber onde isso falha: o cache é de camadas do Docker, e camadas de
vários GB são as primeiras a serem despejadas quando o disco do build aperta.
Num build assim o `chef cook` roda de novo e o deploy volta aos ~4 min. Não é
erro; é o cache tendo sido descartado.

## A porta

O Render escolhe a porta e a anuncia em `PORT`. O `src/main.rs` lê essa variável
e, quando ela existe, sobrescreve o `site-addr` do `Cargo.toml` ligando em
`0.0.0.0` — o `127.0.0.1:3000` do desenvolvimento não é alcançável de fora do
container. É a única concessão do código à hospedagem, e serve igual para Fly,
Railway ou Heroku.

## Testar a imagem localmente

Vale a pena antes de gastar um deploy: o build é o mesmo.

```bash
docker build -t page-builder .
docker run --rm -p 8080:8080 -e PORT=8080 page-builder
```

`http://localhost:8080` deve mostrar o editor. Vale conferir três coisas, que
são exatamente as que quebram calado num deploy:

- `/pkg/page_builder.css` volta com dezenas de KB, e não vazio — se vier vazio,
  o Tailwind não rodou;
- o HTML de `/` já vem com os blocos renderizados (`data-pb-block`), o que prova
  que o SSR e o SQLite subiram;
- o log diz `servindo em http://0.0.0.0:<PORT>`, e não `127.0.0.1`.

Para exercitar também a persistência com disco:

```bash
docker run --rm -p 8080:8080 -e PORT=8080 -v pb-data:/var/data page-builder
```

O banco fica em `/var/data/page-builder.db` e sobrevive à recriação do
container — é o mesmo mecanismo do disco do Render.

## Variáveis de ambiente

| Variável | Padrão na imagem | Para que serve |
|---|---|---|
| `PORT` | — | Injetada pelo Render. Vence o `site-addr`. |
| `DATABASE_URL` | `sqlite:///var/data/page-builder.db` | Arquivo do SQLite. O diretório é criado no arranque. |
| `LEPTOS_SITE_ROOT` | `./site` | Onde o `cargo leptos build` deixou os assets. |
| `LEPTOS_OUTPUT_NAME` | `page_builder` | Nome do bundle wasm/CSS servido em `/pkg`. |
| `LEPTOS_ENV` | `PROD` | Desliga o que é de desenvolvimento. |

## Limitação conhecida do plano free

O builder não tem autenticação — foi uma decisão de escopo, para uso de uma
pessoa só. Publicado numa URL aberta, **qualquer um que a conheça edita e
exporta os documentos**. Para uso além de demonstração, ponha o serviço atrás de
algum controle de acesso.
