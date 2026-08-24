//! Funcoes de servidor para persistir documentos.

use leptos::prelude::*;
use leptos::server_fn::codec::Json;
use pb_model::Document;
use serde::{Deserialize, Serialize};

/// Uma entrada da lista de paginas.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentSummary {
    pub id: String,
    pub name: String,
    pub updated_at: String,
}

/// O documento aberto no editor, com o id sob o qual ele foi salvo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OpenDocument {
    pub id: String,
    pub doc: Document,
}

#[server(name = ListDocuments, prefix = "/api")]
pub async fn list_documents() -> Result<Vec<DocumentSummary>, ServerFnError> {
    use crate::api::db::pool;

    let rows: Vec<(String, String, String)> =
        sqlx::query_as("SELECT id, name, updated_at FROM documents ORDER BY updated_at DESC")
            .fetch_all(pool())
            .await
            .map_err(to_server_error)?;

    Ok(rows
        .into_iter()
        .map(|(id, name, updated_at)| DocumentSummary { id, name, updated_at })
        .collect())
}

/// Abre a pagina mais recente, criando uma inicial se o banco estiver vazio.
///
/// Roda no servidor durante o SSR, entao o editor ja' renderiza o documento
/// certo na primeira pintura — sem piscar um documento provisorio.
#[server(name = OpenLatest, prefix = "/api")]
pub async fn open_latest() -> Result<OpenDocument, ServerFnError> {
    use crate::api::db::pool;

    let row: Option<(String, String)> =
        sqlx::query_as("SELECT id, doc_json FROM documents ORDER BY updated_at DESC LIMIT 1")
            .fetch_optional(pool())
            .await
            .map_err(to_server_error)?;

    match row {
        Some((id, json)) => {
            let doc = serde_json::from_str(&json).map_err(to_server_error)?;
            Ok(OpenDocument { id, doc })
        }
        None => {
            let doc = Document::starter();
            let id = insert(&doc).await?;
            Ok(OpenDocument { id, doc })
        }
    }
}

#[server(name = LoadDocument, prefix = "/api")]
pub async fn load_document(id: String) -> Result<OpenDocument, ServerFnError> {
    use crate::api::db::pool;

    let row: Option<(String,)> = sqlx::query_as("SELECT doc_json FROM documents WHERE id = ?")
        .bind(&id)
        .fetch_optional(pool())
        .await
        .map_err(to_server_error)?;

    let Some((json,)) = row else {
        return Err(ServerFnError::new(format!("página `{id}` não encontrada")));
    };
    Ok(OpenDocument {
        id,
        doc: serde_json::from_str(&json).map_err(to_server_error)?,
    })
}

/// O `input = Json` nao e' opcional: a codificacao padrao de server function e'
/// form-urlencoded, que serializa `bool` como a string `"true"` e nao consegue
/// desserializar de volta o `Document` — que tem booleanos aninhados em
/// `theme.dark` e `navbar.sticky`.
#[server(name = SaveDocument, prefix = "/api", input = Json)]
pub async fn save_document(id: String, doc: Document) -> Result<(), ServerFnError> {
    use crate::api::db::pool;

    let json = serde_json::to_string(&doc).map_err(to_server_error)?;
    sqlx::query(
        "UPDATE documents SET name = ?, doc_json = ?, updated_at = datetime('now') WHERE id = ?",
    )
    .bind(&doc.name)
    .bind(&json)
    .bind(&id)
    .execute(pool())
    .await
    .map_err(to_server_error)?;

    Ok(())
}

#[server(name = CreateDocument, prefix = "/api")]
pub async fn create_document(name: String) -> Result<OpenDocument, ServerFnError> {
    let mut doc = Document::starter();
    doc.name = name;
    let id = insert(&doc).await?;
    Ok(OpenDocument { id, doc })
}

#[server(name = DeleteDocument, prefix = "/api")]
pub async fn delete_document(id: String) -> Result<(), ServerFnError> {
    use crate::api::db::pool;

    sqlx::query("DELETE FROM documents WHERE id = ?")
        .bind(&id)
        .execute(pool())
        .await
        .map_err(to_server_error)?;
    Ok(())
}

#[cfg(feature = "ssr")]
async fn insert(doc: &Document) -> Result<String, ServerFnError> {
    use crate::api::db::pool;

    let id = uuid::Uuid::new_v4().to_string();
    let json = serde_json::to_string(doc).map_err(to_server_error)?;
    sqlx::query("INSERT INTO documents (id, name, doc_json) VALUES (?, ?, ?)")
        .bind(&id)
        .bind(&doc.name)
        .bind(&json)
        .execute(pool())
        .await
        .map_err(to_server_error)?;
    Ok(id)
}

#[cfg(feature = "ssr")]
fn to_server_error(e: impl std::fmt::Display) -> ServerFnError {
    ServerFnError::new(e.to_string())
}
