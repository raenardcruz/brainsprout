use base64::{engine::general_purpose::STANDARD as B64, Engine as _};

use crate::{
    error::AppError,
    models::topic::{CreateTopicDocumentInput, TopicDocumentRow},
    services::gemini::GeminiPartInput,
};

pub const MAX_DOCUMENTS_PER_TOPIC: usize = 5;
pub const MAX_DOCUMENT_BYTES: usize = 10 * 1024 * 1024;
pub const MAX_TOTAL_DOCUMENT_BYTES: usize = 12 * 1024 * 1024;
pub const MAX_TOTAL_TEXT_CHARS: usize = 400_000;

#[derive(Debug, Clone)]
pub struct PreparedDocument {
    pub filename: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub text_content: Option<String>,
    pub binary_base64: Option<String>,
}

enum DocumentKind {
    Pdf,
    Image(&'static str),
    Text(String),
}

const TEXT_EXTENSIONS: &[&str] = &[
    "txt", "md", "markdown", "csv", "tsv", "json", "yaml", "yml", "xml", "html", "htm", "css",
    "js", "mjs", "cjs", "ts", "tsx", "jsx", "py", "rs", "go", "java", "kt", "swift", "c", "h",
    "cpp", "hpp", "cs", "rb", "php", "sh", "bash", "zsh", "sql", "toml", "ini", "cfg", "tex",
    "org", "rst", "log",
];

fn sanitize_filename(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let base = trimmed
        .rsplit(|c| c == '/' || c == '\\')
        .next()
        .unwrap_or("")
        .trim();

    if base.is_empty() {
        return Err(AppError::BadRequest(
            "Uploaded file must have a valid filename.".to_string(),
        ));
    }

    let cleaned: String = base.chars().take(255).collect();
    Ok(cleaned)
}

fn strip_data_url_prefix(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("data:") {
        if let Some(idx) = rest.find(";base64,") {
            return &rest[idx + ";base64,".len()..];
        }
        if let Some(idx) = rest.find(',') {
            return &rest[idx + 1..];
        }
    }
    trimmed
}

fn decode_base64_payload(raw: &str, filename: &str) -> Result<Vec<u8>, AppError> {
    let body = strip_data_url_prefix(raw);
    let compact: String = body.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    if compact.is_empty() {
        return Err(AppError::BadRequest(format!(
            "Uploaded file '{filename}' is empty."
        )));
    }
    B64.decode(compact.as_bytes()).map_err(|_| {
        AppError::BadRequest(format!(
            "Uploaded file '{filename}' has invalid base64 content."
        ))
    })
}

fn file_extension(filename: &str) -> String {
    filename
        .rsplit_once('.')
        .map(|(_, ext)| ext.trim().to_ascii_lowercase())
        .unwrap_or_default()
}

fn classify_document(filename: &str, raw_mime: &str) -> Result<DocumentKind, AppError> {
    let mime = raw_mime
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let ext = file_extension(filename);

    if mime == "application/pdf" || ext == "pdf" {
        return Ok(DocumentKind::Pdf);
    }

    if mime == "image/png" || ext == "png" {
        return Ok(DocumentKind::Image("image/png"));
    }
    if mime == "image/jpeg" || mime == "image/jpg" || ext == "jpg" || ext == "jpeg" {
        return Ok(DocumentKind::Image("image/jpeg"));
    }
    if mime == "image/webp" || ext == "webp" {
        return Ok(DocumentKind::Image("image/webp"));
    }

    let is_text_mime = mime.starts_with("text/")
        || matches!(
            mime.as_str(),
            "application/json"
                | "application/xml"
                | "application/javascript"
                | "application/x-javascript"
                | "application/x-yaml"
                | "application/yaml"
        );
    let is_text_ext = TEXT_EXTENSIONS.contains(&ext.as_str());

    if is_text_mime || is_text_ext {
        let normalized_mime = if is_text_mime {
            mime
        } else {
            match ext.as_str() {
                "md" | "markdown" => "text/markdown".to_string(),
                "csv" => "text/csv".to_string(),
                "json" => "application/json".to_string(),
                "html" | "htm" => "text/html".to_string(),
                _ => "text/plain".to_string(),
            }
        };
        return Ok(DocumentKind::Text(normalized_mime));
    }

    Err(AppError::BadRequest(format!(
        "Unsupported file '{filename}'. Supported formats: PDF, TXT, Markdown, CSV, JSON, HTML, code files, and PNG/JPG/WebP images."
    )))
}

fn validate_magic_bytes(kind: &DocumentKind, bytes: &[u8], filename: &str) -> Result<(), AppError> {
    match kind {
        DocumentKind::Pdf => {
            if !bytes.starts_with(b"%PDF-") {
                return Err(AppError::BadRequest(format!(
                    "File '{filename}' is not a valid PDF document."
                )));
            }
        }
        DocumentKind::Image("image/png") => {
            if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
                return Err(AppError::BadRequest(format!(
                    "File '{filename}' is not a valid PNG image."
                )));
            }
        }
        DocumentKind::Image("image/jpeg") => {
            if !bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
                return Err(AppError::BadRequest(format!(
                    "File '{filename}' is not a valid JPEG image."
                )));
            }
        }
        DocumentKind::Image("image/webp") => {
            if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WEBP" {
                return Err(AppError::BadRequest(format!(
                    "File '{filename}' is not a valid WebP image."
                )));
            }
        }
        DocumentKind::Image(_) | DocumentKind::Text(_) => {}
    }
    Ok(())
}

pub fn validate_and_prepare_documents(
    inputs: &[CreateTopicDocumentInput],
) -> Result<Vec<PreparedDocument>, AppError> {
    if inputs.len() > MAX_DOCUMENTS_PER_TOPIC {
        return Err(AppError::BadRequest(format!(
            "You can upload at most {MAX_DOCUMENTS_PER_TOPIC} files per topic."
        )));
    }

    let mut prepared = Vec::with_capacity(inputs.len());
    let mut total_bytes: usize = 0;
    let mut total_text_chars: usize = 0;

    for input in inputs {
        let filename = sanitize_filename(&input.filename)?;
        let kind = classify_document(&filename, &input.mime_type)?;
        let bytes = decode_base64_payload(&input.content_base64, &filename)?;

        if bytes.is_empty() {
            return Err(AppError::BadRequest(format!(
                "Uploaded file '{filename}' is empty."
            )));
        }
        if bytes.len() > MAX_DOCUMENT_BYTES {
            return Err(AppError::BadRequest(format!(
                "File '{filename}' exceeds the 10 MB per-file limit."
            )));
        }
        total_bytes = total_bytes.saturating_add(bytes.len());
        if total_bytes > MAX_TOTAL_DOCUMENT_BYTES {
            return Err(AppError::BadRequest(
                "Total uploaded files exceed the 12 MB combined limit.".to_string(),
            ));
        }

        validate_magic_bytes(&kind, &bytes, &filename)?;

        match kind {
            DocumentKind::Pdf => {
                prepared.push(PreparedDocument {
                    filename,
                    mime_type: "application/pdf".to_string(),
                    size_bytes: bytes.len() as i32,
                    text_content: None,
                    binary_base64: Some(B64.encode(&bytes)),
                });
            }
            DocumentKind::Image(mime) => {
                prepared.push(PreparedDocument {
                    filename,
                    mime_type: mime.to_string(),
                    size_bytes: bytes.len() as i32,
                    text_content: None,
                    binary_base64: Some(B64.encode(&bytes)),
                });
            }
            DocumentKind::Text(mime) => {
                if bytes.contains(&0) {
                    return Err(AppError::BadRequest(format!(
                        "File '{filename}' appears to contain binary data and cannot be read as text."
                    )));
                }
                let raw_text = match std::str::from_utf8(&bytes) {
                    Ok(s) => s.to_string(),
                    Err(_) => String::from_utf8_lossy(&bytes).into_owned(),
                };
                let cleaned = raw_text.strip_prefix('\u{feff}').unwrap_or(&raw_text).to_string();
                if cleaned.trim().is_empty() {
                    return Err(AppError::BadRequest(format!(
                        "Uploaded text file '{filename}' has no readable text."
                    )));
                }
                total_text_chars = total_text_chars.saturating_add(cleaned.chars().count());
                if total_text_chars > MAX_TOTAL_TEXT_CHARS {
                    return Err(AppError::BadRequest(
                        "Uploaded text documents exceed the 400,000-character combined limit."
                            .to_string(),
                    ));
                }

                prepared.push(PreparedDocument {
                    filename,
                    mime_type: mime,
                    size_bytes: bytes.len() as i32,
                    text_content: Some(cleaned),
                    binary_base64: None,
                });
            }
        }
    }

    Ok(prepared)
}

fn append_doc_parts(
    out: &mut Vec<GeminiPartInput>,
    filename: &str,
    mime_type: &str,
    text_content: Option<&str>,
    binary_base64: Option<&str>,
) {
    if let Some(text) = text_content {
        out.push(GeminiPartInput::Text(format!(
            "=== UPLOADED SOURCE DOCUMENT: {filename} ===\n{text}\n=== END DOCUMENT: {filename} ==="
        )));
    } else if let Some(b64) = binary_base64 {
        out.push(GeminiPartInput::Text(format!(
            "Attached source document: {filename} ({mime_type})"
        )));
        out.push(GeminiPartInput::InlineData {
            mime_type: mime_type.to_string(),
            data: b64.to_string(),
        });
    }
}

pub fn prepared_docs_to_gemini_parts(docs: &[PreparedDocument]) -> Vec<GeminiPartInput> {
    let mut parts = Vec::new();
    for d in docs {
        append_doc_parts(
            &mut parts,
            &d.filename,
            &d.mime_type,
            d.text_content.as_deref(),
            d.binary_base64.as_deref(),
        );
    }
    parts
}

pub fn stored_docs_to_gemini_parts(docs: &[TopicDocumentRow]) -> Vec<GeminiPartInput> {
    let mut parts = Vec::new();
    for d in docs {
        append_doc_parts(
            &mut parts,
            &d.filename,
            &d.mime_type,
            d.text_content.as_deref(),
            d.binary_base64.as_deref(),
        );
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_input(filename: &str, mime_type: &str, raw: &[u8]) -> CreateTopicDocumentInput {
        CreateTopicDocumentInput {
            filename: filename.to_string(),
            mime_type: mime_type.to_string(),
            content_base64: B64.encode(raw),
        }
    }

    #[test]
    fn prepares_text_and_code_files_with_bom_stripped() {
        let md = make_input("notes/study.md", "", "\u{feff}# Chapter 1\nOwnership".as_bytes());
        let rs = make_input("main.rs", "application/octet-stream", b"fn main() {}");
        let docs = validate_and_prepare_documents(&[md, rs]).unwrap();

        assert_eq!(docs.len(), 2);
        assert_eq!(docs[0].filename, "study.md");
        assert_eq!(docs[0].mime_type, "text/markdown");
        assert_eq!(
            docs[0].text_content.as_deref(),
            Some("# Chapter 1\nOwnership")
        );
        assert!(docs[0].binary_base64.is_none());

        assert_eq!(docs[1].filename, "main.rs");
        assert_eq!(docs[1].mime_type, "text/plain");
        assert_eq!(docs[1].text_content.as_deref(), Some("fn main() {}"));

        let parts = prepared_docs_to_gemini_parts(&docs);
        assert_eq!(parts.len(), 2);
        assert!(matches!(
            &parts[0],
            GeminiPartInput::Text(t) if t.contains("=== UPLOADED SOURCE DOCUMENT: study.md ===")
        ));
    }

    #[test]
    fn validates_pdf_and_image_magic_bytes() {
        let valid_pdf = make_input(
            "syllabus.pdf",
            "application/pdf",
            b"%PDF-1.7\n1 0 obj\n<<>>\nendobj",
        );
        let valid_png = make_input(
            "diagram.png",
            "image/png",
            b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR",
        );
        let valid_jpg = make_input("photo.jpg", "image/jpeg", b"\xFF\xD8\xFF\xE0\x00\x10JFIF");
        let docs = validate_and_prepare_documents(&[valid_pdf, valid_png, valid_jpg]).unwrap();
        assert_eq!(docs.len(), 3);
        assert_eq!(docs[0].mime_type, "application/pdf");
        assert!(docs[0].binary_base64.is_some());

        let parts = prepared_docs_to_gemini_parts(&docs);
        assert_eq!(parts.len(), 6);
        assert!(matches!(
            &parts[1],
            GeminiPartInput::InlineData { mime_type, .. } if mime_type == "application/pdf"
        ));

        let bad_pdf = make_input("fake.pdf", "application/pdf", b"not a pdf");
        assert!(validate_and_prepare_documents(&[bad_pdf]).is_err());

        let bad_png = make_input("fake.png", "image/png", b"not a png");
        assert!(validate_and_prepare_documents(&[bad_png]).is_err());
    }

    #[test]
    fn rejects_unsupported_extension_and_too_many_files() {
        let exe = make_input("program.exe", "application/octet-stream", b"MZ\x90\x00");
        assert!(validate_and_prepare_documents(&[exe]).is_err());

        let too_many: Vec<_> = (0..6)
            .map(|i| make_input(&format!("doc{i}.txt"), "text/plain", b"hello"))
            .collect();
        assert!(validate_and_prepare_documents(&too_many).is_err());
    }
}
