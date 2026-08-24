// A arvore de views do editor aninha `View<View<...>>` fundo o bastante para
// estourar o limite padrao de 128 ao computar layouts. So' aparece em `--release`:
// em dev o rustc nao chega a monomorfizar essas camadas todas.
#![recursion_limit = "512"]

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::Router;
    use axum::routing::get;
    use leptos::logging::log;
    use leptos::prelude::*;
    use leptos_axum::{LeptosRoutes, generate_route_list};
    use page_builder::app::{App, shell};

    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://data/page-builder.db".to_string());
    if let Some(dir) = db_url.strip_prefix("sqlite://").and_then(|p| std::path::Path::new(p).parent())
    {
        let _ = tokio::fs::create_dir_all(dir).await;
    }
    page_builder::api::db::init(&db_url)
        .await
        .expect("falha ao abrir o banco");

    let conf = get_configuration(None).expect("falha ao ler a configuracao do Leptos");
    let mut leptos_options = conf.leptos_options;

    // Plataformas de hospedagem (Render, Fly, Railway...) escolhem a porta e a
    // anunciam em PORT. Ela precisa vencer o `site-addr` do Cargo.toml, e o host
    // vira 0.0.0.0 porque o 127.0.0.1 do desenvolvimento nao e' alcancavel de
    // fora do container.
    if let Some(port) = std::env::var("PORT").ok().and_then(|p| p.parse::<u16>().ok()) {
        leptos_options.site_addr = std::net::SocketAddr::from(([0, 0, 0, 0], port));
    }

    let addr = leptos_options.site_addr;
    let routes = generate_route_list(App);

    let app = Router::new()
        .route("/export/{file}", get(export_handler))
        .leptos_routes(&leptos_options, routes, {
            let opts = leptos_options.clone();
            move || shell(opts.clone())
        })
        .fallback(leptos_axum::file_and_error_handler(shell))
        .with_state(leptos_options);

    log!("servindo em http://{addr}");
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}

/// Entrega o projeto gerado como um zip para download.
///
/// E' uma rota comum do Axum, e nao uma server function: o navegador baixa o
/// arquivo direto de um `<a download>`, sem que megabytes de zip atravessem o
/// protocolo de chamada de funcao so' para serem remontados no cliente.
#[cfg(feature = "ssr")]
async fn export_handler(
    axum::extract::Path(file): axum::extract::Path<String>,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<(axum::http::HeaderMap, Vec<u8>), (axum::http::StatusCode, String)> {
    use axum::http::{HeaderMap, StatusCode, header};
    use page_builder::api::documents::load_document;
    use pb_export::{ExportOptions, export_zip, slug};

    let Some(id) = file.strip_suffix(".zip") else {
        return Err((StatusCode::NOT_FOUND, "esperado /export/{id}.zip".into()));
    };

    let opened = load_document(id.to_string())
        .await
        .map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))?;

    let options = ExportOptions {
        hosting: params.get("hosting").map(|v| v == "1").unwrap_or(false),
    };
    let bytes = export_zip(&opened.doc, options)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let filename = format!("{}.zip", slug(&opened.doc.name));
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "application/zip".parse().unwrap());
    headers.insert(
        header::CONTENT_DISPOSITION,
        format!("attachment; filename=\"{filename}\"").parse().unwrap(),
    );
    Ok((headers, bytes))
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // O binario so' existe no build de servidor; no build wasm o ponto de
    // entrada e' `hydrate()` em lib.rs.
}
