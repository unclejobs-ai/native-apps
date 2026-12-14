//! A tiny loopback Crewboard for tests: `/api/library/doc` and
//! `/api/media/translate`, token-checked like the real server.

use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
    thread,
};

use crate::api::{DocMeta, Heading, LibraryDoc};

/// The document the mock serves as `doc-1`.
pub fn sample_doc() -> LibraryDoc {
    sample_doc_with_body(SAMPLE_BODY)
}

/// The mock document with another body (perf uses a 10k-line one).
pub fn sample_doc_with_body(body: &str) -> LibraryDoc {
    LibraryDoc {
        doc: DocMeta {
            id: "doc-1".into(),
            title: "Reading list — how Frame reads".into(),
            root_label: "Library".into(),
            rel_path: "notes/frame-reading.md".into(),
        },
        kind: "markdown".into(),
        body: body.into(),
        truncated: false,
        headings: vec![
            Heading {
                level: 1,
                text: "How Frame reads".into(),
                slug: "how-frame-reads".into(),
            },
            Heading {
                level: 2,
                text: "Original and Korean".into(),
                slug: "original-and-korean".into(),
            },
            Heading {
                level: 2,
                text: "Clips".into(),
                slug: "clips".into(),
            },
        ],
    }
}

const SAMPLE_BODY: &str = "# How Frame reads\n\nFrame opens one Library item from Crewboard and sets it as native text in a 680 column. Nothing is rendered in a web view.\n\n## Original and Korean\n\nThe toggle in the head swaps each paragraph in place. 한국어 문단은 같은 자리에서 바뀝니다.\n\n- Headings keep three sizes.\n- Lists and code stay native.\n\n```rust\nlet doc = client.library_doc(\"doc-1\")?;\n```\n\n## Clips\n\nSelect a passage to clip it into your notes.\n";

/// A running mock; dropped with the test.
#[derive(Debug)]
pub struct MockCrewboard {
    base: String,
    hits: Arc<Mutex<HashMap<String, usize>>>,
}

impl MockCrewboard {
    /// Serve [`sample_doc`] behind `token`.
    pub fn start(token: &str) -> Self {
        Self::start_with(token, sample_doc())
    }

    /// Serve `doc` as `doc-1` behind `token`.
    #[allow(
        clippy::unwrap_used,
        reason = "test support: a failed bind should stop the test"
    )]
    pub fn start_with(token: &str, doc: LibraryDoc) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let hits = Arc::new(Mutex::new(HashMap::new()));
        let token = token.to_owned();
        let doc = Arc::new(doc);
        let counter = hits.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (token, doc, counter) = (token.clone(), doc.clone(), counter.clone());
                thread::spawn(move || serve(stream, &token, &doc, &counter));
            }
        });
        Self { base, hits }
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    /// How many requests reached `path`.
    pub fn hits(&self, path: &str) -> usize {
        self.hits
            .lock()
            .map(|h| h.get(path).copied().unwrap_or(0))
            .unwrap_or(0)
    }
}

fn serve(stream: TcpStream, token: &str, doc: &LibraryDoc, hits: &Mutex<HashMap<String, usize>>) {
    let Ok(read_half) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(read_half);
    let mut line = String::new();
    if reader.read_line(&mut line).is_err() {
        return;
    }
    let target = line.split_whitespace().nth(1).unwrap_or("/").to_owned();
    let (path, query) = target.split_once('?').unwrap_or((target.as_str(), ""));
    let (mut length, mut sent_token) = (0usize, None);
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header).is_err() || header.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':') {
            let value = value.trim().to_owned();
            match name.trim().to_ascii_lowercase().as_str() {
                "content-length" => length = value.parse().unwrap_or(0),
                "x-crewboard-token" => sent_token = Some(value),
                _ => {}
            }
        }
    }
    let mut body = vec![0; length];
    if reader.read_exact(&mut body).is_err() {
        return;
    }
    if let Ok(mut h) = hits.lock() {
        *h.entry(path.to_owned()).or_insert(0) += 1;
    }
    let (status, json) = if sent_token.as_deref() != Some(token) {
        (401, serde_json::json!({ "error": "unauthorized" }))
    } else if path == "/api/library/doc" {
        if query == format!("id={}", doc.doc.id) {
            (200, serde_json::to_value(doc).unwrap_or_default())
        } else {
            (404, serde_json::json!({ "error": "document not found" }))
        }
    } else if path == "/api/media/translate" {
        let request: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
        let lang = request["target_lang"].as_str().unwrap_or("ko").to_owned();
        let results: Vec<_> = request["blocks"]
            .as_array()
            .map(|blocks| {
                blocks
                    .iter()
                    .map(|b| serde_json::json!({ "id": b["id"], "text": korean(b["text"].as_str().unwrap_or(""), &lang), "cached": false }))
                    .collect()
            })
            .unwrap_or_default();
        (
            200,
            serde_json::json!({ "target_lang": lang, "model": "mock", "route": "mock", "results": results }),
        )
    } else {
        (404, serde_json::json!({ "error": "no route" }))
    };
    let payload = json.to_string();
    let mut stream = stream;
    let reason = if status == 200 { "OK" } else { "ERR" };
    let _ignored = write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{payload}",
        payload.len()
    );
}

/// The mock's "translation": known sample lines get real Korean, the rest a marker.
fn korean(text: &str, lang: &str) -> String {
    let known = [
        ("# How Frame reads", "# Frame이 읽는 법"),
        (
            "Frame opens one Library item from Crewboard and sets it as native text in a 680 column. Nothing is rendered in a web view.",
            "Frame은 크루보드 라이브러리 항목 하나를 열어 680 너비 단에 네이티브 글로 놓습니다. 웹 보기로 그리는 것은 없습니다.",
        ),
        ("## Original and Korean", "## 원문과 한국어"),
        (
            "The toggle in the head swaps each paragraph in place. 한국어 문단은 같은 자리에서 바뀝니다.",
            "머리줄의 전환은 문단마다 제자리에서 바꿉니다. 한국어 문단은 같은 자리에서 바뀝니다.",
        ),
        (
            "- Headings keep three sizes.\n- Lists and code stay native.",
            "- 제목은 세 크기를 지킵니다.\n- 목록과 코드는 네이티브 그대로입니다.",
        ),
        ("## Clips", "## 클립"),
        (
            "Select a passage to clip it into your notes.",
            "구절을 골라 노트에 클립하세요.",
        ),
    ];
    known
        .iter()
        .find(|(en, _)| *en == text)
        .map_or_else(|| format!("[{lang}] {text}"), |(_, ko)| (*ko).to_owned())
}
