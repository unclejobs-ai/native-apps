//! `inkwake://`, `frame://` and `folio://` links.

use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppId {
    Inkwake,
    Frame,
    Folio,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// `<app>://doc/<library id>`
    OpenDoc(String),
    /// `frame://open?url=<https url>`
    OpenUrl(String),
    /// `folio://block/<id>`
    OpenBlock(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeepLink {
    pub app: AppId,
    pub action: Action,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum LinkError {
    #[error("not a link: {0}")]
    Malformed(String),
    #[error("unknown app scheme {0}")]
    Scheme(String),
    #[error("unsupported link {0}")]
    Unsupported(String),
}

/// Parse a link.
///
/// # Errors
/// [`LinkError`] for a malformed link, an unknown scheme or an action the app does not take.
pub fn parse(link: &str) -> Result<DeepLink, LinkError> {
    let url = Url::parse(link).map_err(|e| LinkError::Malformed(e.to_string()))?;
    let app = match url.scheme() {
        "inkwake" => AppId::Inkwake,
        "frame" => AppId::Frame,
        "folio" => AppId::Folio,
        other => return Err(LinkError::Scheme(other.to_owned())),
    };
    let host = url.host_str().unwrap_or_default();
    let tail = url.path().trim_start_matches('/');
    let unsupported = || LinkError::Unsupported(link.to_owned());
    let action = match (app, host) {
        (_, "doc") if !tail.is_empty() && !tail.contains('/') => Action::OpenDoc(tail.to_owned()),
        (AppId::Frame, "open") => {
            let target = url
                .query_pairs()
                .find(|(k, _)| k == "url")
                .map(|(_, v)| v.into_owned())
                .ok_or_else(unsupported)?;
            let parsed = Url::parse(&target).map_err(|_| unsupported())?;
            if !matches!(parsed.scheme(), "https" | "http") {
                return Err(unsupported());
            }
            Action::OpenUrl(target)
        }
        (AppId::Folio, "block") if !tail.is_empty() => Action::OpenBlock(tail.to_owned()),
        _ => return Err(unsupported()),
    };
    Ok(DeepLink { app, action })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_each_scheme() {
        assert_eq!(
            parse("frame://doc/abc123").unwrap(),
            DeepLink {
                app: AppId::Frame,
                action: Action::OpenDoc("abc123".into())
            }
        );
        assert_eq!(
            parse("inkwake://doc/n-1").unwrap().action,
            Action::OpenDoc("n-1".into())
        );
        assert_eq!(
            parse("folio://block/b9").unwrap(),
            DeepLink {
                app: AppId::Folio,
                action: Action::OpenBlock("b9".into())
            }
        );
        assert_eq!(
            parse("frame://open?url=https%3A%2F%2Fexample.com%2Fa")
                .unwrap()
                .action,
            Action::OpenUrl("https://example.com/a".into())
        );
    }

    #[test]
    fn rejects_the_rest() {
        assert!(matches!(parse("https://x"), Err(LinkError::Scheme(_))));
        assert!(matches!(
            parse("frame://open?url=file%3A%2F%2F%2Fetc%2Fpasswd"),
            Err(LinkError::Unsupported(_))
        ));
        assert!(matches!(
            parse("frame://doc/"),
            Err(LinkError::Unsupported(_))
        ));
        assert!(matches!(
            parse("frame://doc/a/b"),
            Err(LinkError::Unsupported(_))
        ));
        assert!(matches!(
            parse("inkwake://block/x"),
            Err(LinkError::Unsupported(_))
        ));
        assert!(matches!(parse("not a link"), Err(LinkError::Malformed(_))));
    }
}
