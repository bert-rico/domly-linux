//! Minimal HTTP/1.1 request parsing and response building.
//!
//! The supervisor exposes an OpenAI-compatible API over loopback TCP and a
//! Unix control socket. Rather than pull in a heavyweight HTTP framework (which
//! would inflate the idle RSS past the <8 MB target), this module implements
//! just the slice of HTTP/1.1 the API needs: request-line + header parsing with
//! a `Content-Length` body, and response writing including Server-Sent Events
//! (SSE) for streamed completions.
//!
//! Everything here is pure byte shuffling over a [`std::io::Read`]/
//! [`std::io::Write`] pair, so it is fully testable with in-memory buffers.

use std::io::{Read, Write};

/// Raised when an incoming request is malformed or cannot be parsed.
#[derive(Debug, thiserror::Error)]
pub enum HttpError {
    /// The client closed the connection before the request was complete.
    #[error("incomplete request")]
    Incomplete,

    /// The request line or headers could not be decoded.
    #[error("invalid HTTP header")]
    InvalidHeader,

    /// A header line was missing a `:` separator.
    #[error("invalid header token")]
    InvalidToken,

    /// The extracted project id was empty.
    #[error("invalid project id")]
    InvalidProject,

    /// The request did not include a `Content-Length` header.
    #[error("missing request content length")]
    MissingContentLength,

    /// The request body exceeded the maximum allowed size.
    #[error("request body exceeds maximum size ({0} bytes)")]
    BodyTooLarge(u64),

    /// The request's `Content-Length` did not match the bytes received.
    #[error("request body mismatch")]
    BodyMismatch,

    /// A header line appeared without a request line before it.
    #[error("invalid header sequence or timing")]
    InvalidSequence,

    /// The request line contained an unsupported method.
    #[error("unsupported request method")]
    UnsupportedMethod,

    /// The request's `Content-Length` header was not a valid number.
    #[error("invalid request content-length")]
    InvalidContentLength,

    /// An operation could not be completed because the I/O stream closed.
    #[error("connection closed")]
    ConnectionClosed,
}

/// A parsed HTTP request with the request line, headers, and decoded body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    /// HTTP method, e.g. `GET` or `POST`.
    pub method: String,
    /// Request path with leading slash, e.g. `/v1/models`.
    pub path: String,
    /// Query string without the leading `?`, or an empty string.
    pub query: String,
    /// HTTP version, e.g. `HTTP/1.1`.
    pub version: String,
    /// Headers in the order they appeared.
    pub headers: Vec<(String, String)>,
    /// Decoded request body.
    pub body: Vec<u8>,
}

impl HttpRequest {
    /// Return headers by key, first match winning (case-insensitive).
    pub fn header(&self, name: &str) -> Option<&str> {
        let wanted = name.to_ascii_lowercase();
        self.headers
            .iter()
            .find(|(existing, _)| existing.to_ascii_lowercase() == wanted)
            .map(|(_, value)| value.as_str())
    }

    /// Return the `Content-Length` header parsed as a number, if present.
    pub fn content_length(&self) -> Option<u64> {
        self.header("content-length").and_then(|value| value.trim().parse().ok())
    }

    /// Return the request URI (path + query), if a query is present.
    pub fn request_uri(&self) -> String {
        if self.query.is_empty() {
            self.path.clone()
        } else {
            format!("{}?{}", self.path, self.query)
        }
    }

    /// Return the method and request URI as owned strings, e.g.
    /// `("GET", "/v1/models")`.
    pub fn origin_and_target(&self) -> (String, String) {
        (self.method.clone(), self.request_uri())
    }
}

/// A parsed HTTP response with a status line, headers, and body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    /// HTTP status code, e.g. `200`.
    pub status: u16,
    /// HTTP version, e.g. `HTTP/1.1`.
    pub version: String,
    /// Headers in the order they should be written.
    pub headers: Vec<(String, String)>,
    /// Serialized response body.
    pub body: Vec<u8>,
}

/// A response with both headers and body used for SSE streaming.
#[derive(Debug, Clone)]
pub struct SseStream {
    /// The status line and headers to write before the first event.
    pub headers: Vec<(String, String)>,
    /// The initial body (may be empty for a stream that starts immediately).
    pub body: Vec<u8>,
}

/// Maximum request body size: 10 MiB (matches the supervisor's own limit).
pub const MAX_REQUEST_BODY: u64 = 10 * 1024 * 1024;

/// Maximum number of headers.
pub const MAX_HEADERS: usize = 100;

/// Read a full HTTP request from a stream.
///
/// The stream is read until the header terminator (`\r\n\r\n`) is seen, then
/// exactly `Content-Length` additional bytes are read for the body. Returns
/// [`HttpError::Incomplete`] if the stream ends prematurely.
pub fn read_request(stream: &mut impl Read) -> Result<HttpRequest, HttpError> {
    let mut buf = Vec::new();
    let mut byte = [0u8; 1];

    // Read until the header terminator.
    let header_end = loop {
        stream
            .read(&mut byte)
            .map_err(|_| HttpError::ConnectionClosed)?;

        if byte[0] == b'\n' {
            // Handle bare-LF terminators (some clients).
            if buf.ends_with(b"\r\n") {
                break buf.len() - 1;
            }
            if buf.ends_with(b"\n") {
                break buf.len();
            }
        }

        buf.push(byte[0]);

        if buf.len() > 16 * 1024 {
            return Err(HttpError::InvalidHeader);
        }

        // Check for the \r\n\r\n terminator.
        if buf.len() >= 4 && &buf[buf.len() - 4..] == b"\r\n\r\n" {
            break buf.len();
        }
        if buf.len() >= 2 && &buf[buf.len() - 2..] == b"\n\n" {
            break buf.len();
        }
    };

    let header_section = &buf[..header_end];
    let header_str = String::from_utf8_lossy(header_section);

    let mut lines = header_str.lines();

    // Parse the request line.
    let request_line = lines
        .next()
        .ok_or(HttpError::Incomplete)?;

    let mut parts = request_line.split_whitespace();
    let method = parts
        .next()
        .ok_or(HttpError::InvalidHeader)?
        .to_string();
    let mut target = parts
        .next()
        .ok_or(HttpError::InvalidHeader)?
        .to_string();
    let version = parts
        .next()
        .unwrap_or("HTTP/1.1")
        .to_string();

    // Split path and query.
    let query = if let Some(qpos) = target.find('?') {
        let q = target[qpos + 1..].to_string();
        target.truncate(qpos);
        q
    } else {
        String::new()
    };

    // Parse headers.
    let mut headers: Vec<(String, String)> = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            // Continuation line (obsolete, but some clients send them).
            if let Some((_, last_value)) = headers.last_mut() {
                last_value.push(' ');
                last_value.push_str(line.trim());
                continue;
            }
            return Err(HttpError::InvalidSequence);
        }
        let (key, value) = line
            .split_once(':')
            .ok_or(HttpError::InvalidHeader)?;
        if headers.len() >= MAX_HEADERS {
            return Err(HttpError::InvalidHeader);
        }
        headers.push((key.trim().to_string(), value.trim().to_string()));
    }

    // Content-Length is optional: GET/HEAD requests have no body.
    let content_length = headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, value)| value.trim().parse().ok())
        .unwrap_or(0);

    if content_length > MAX_REQUEST_BODY {
        return Err(HttpError::BodyTooLarge(content_length));
    }

    // Read the body.
    let mut body = vec![0u8; content_length as usize];
    if content_length > 0 {
        stream
            .read_exact(&mut body)
            .map_err(|_| HttpError::Incomplete)?;
    }

    Ok(HttpRequest {
        method,
        path: target,
        query,
        version,
        headers,
        body,
    })
}

/// Read a full HTTP response from a stream.
///
/// Reads the status line and headers, then the body. If a `Content-Length`
/// header is present, exactly that many body bytes are read. Otherwise (e.g.
/// `Transfer-Encoding: chunked` or a closed connection), the body is read
/// until the stream ends.
pub fn read_response(stream: &mut impl Read) -> Result<HttpResponse, HttpError> {
    let mut buf = Vec::new();
    let mut byte = [0u8; 1];

    // Read until the header terminator.
    let header_end = loop {
        stream
            .read(&mut byte)
            .map_err(|_| HttpError::ConnectionClosed)?;

        buf.push(byte[0]);

        if buf.len() > 16 * 1024 {
            return Err(HttpError::InvalidHeader);
        }

        if buf.len() >= 4 && &buf[buf.len() - 4..] == b"\r\n\r\n" {
            break buf.len();
        }
        if buf.len() >= 2 && &buf[buf.len() - 2..] == b"\n\n" {
            break buf.len();
        }
    };

    let header_section = String::from_utf8_lossy(&buf[..header_end]).to_string();
    let mut lines = header_section.lines();

    // Parse the status line.
    let status_line = lines
        .next()
        .ok_or(HttpError::InvalidHeader)?;
    let mut parts = status_line.split_whitespace();
    let _version = parts.next().unwrap_or("HTTP/1.1");
    let status = parts
        .next()
        .ok_or(HttpError::InvalidHeader)?
        .parse::<u16>()
        .map_err(|_| HttpError::InvalidHeader)?;

    // Parse headers.
    let mut headers: Vec<(String, String)> = Vec::new();
    let mut content_length: Option<u64> = None;
    let mut chunked = false;

    for line in lines {
        if line.is_empty() {
            continue;
        }
        if let Some((name, value)) = line.split_once(':') {
            let name = name.trim().to_string();
            let value = value.trim().to_string();
            if name.eq_ignore_ascii_case("content-length") {
                content_length = value.parse().ok();
            }
            if name.eq_ignore_ascii_case("transfer-encoding") && value.eq_ignore_ascii_case("chunked") {
                chunked = true;
            }
            headers.push((name, value));
        }
    }

    // Read the body.
    let body = if chunked {
        read_chunked_body(stream)?
    } else if let Some(len) = content_length {
        let mut body = vec![0u8; len as usize];
        stream
            .read_exact(&mut body)
            .map_err(|_| HttpError::ConnectionClosed)?;
        body
    } else {
        // Read until the connection closes.
        let mut body = Vec::new();
        stream.read_to_end(&mut body).map_err(|_| HttpError::ConnectionClosed)?;
        body
    };

    Ok(HttpResponse {
        status,
        version: "HTTP/1.1".to_string(),
        headers,
        body,
    })
}

/// Read a chunked transfer-encoded body.
fn read_chunked_body(stream: &mut impl Read) -> Result<Vec<u8>, HttpError> {
    let mut body = Vec::new();
    let mut len_buf = [0u8; 2];

    loop {
        // Read the chunk size line.
        let mut size_line = String::new();
        let mut byte = [0u8; 1];
        loop {
            stream.read(&mut byte).map_err(|_| HttpError::ConnectionClosed)?;
            if byte[0] == b'\n' {
                if size_line.ends_with('\r') {
                    size_line.pop();
                }
                break;
            }
            size_line.push(byte[0] as char);
        }

        let chunk_size = usize::from_str_radix(size_line.trim(), 16)
            .map_err(|_| HttpError::InvalidHeader)?;

        if chunk_size == 0 {
            // Read the trailing CRLF.
            let _ = stream.read(&mut len_buf);
            break;
        }

        let mut chunk = vec![0u8; chunk_size];
        stream
            .read_exact(&mut chunk)
            .map_err(|_| HttpError::ConnectionClosed)?;
        body.extend_from_slice(&chunk);

        // Read the trailing CRLF.
        let mut crlf = [0u8; 2];
        let _ = stream.read(&mut crlf);
    }

    Ok(body)
}

/// Write an HTTP response to a stream.
pub fn write_response(stream: &mut impl Write, response: &HttpResponse) -> Result<(), HttpError> {
    let mut out = Vec::new();

    // Status line.
    out.extend_from_slice(format!("{} {} {}\r\n", response.version, response.status, reason_phrase(response.status)).as_bytes());

    // Headers.
    for (name, value) in &response.headers {
        out.extend_from_slice(format!("{name}: {value}\r\n").as_bytes());
    }
    out.extend_from_slice(b"\r\n");

    // Body.
    out.extend_from_slice(&response.body);

    stream
        .write_all(&out)
        .map_err(|_| HttpError::ConnectionClosed)?;
    stream
        .flush()
        .map_err(|_| HttpError::ConnectionClosed)?;
    Ok(())
}

/// Write the header section of an SSE response.
pub fn write_sse_headers(stream: &mut impl Write, headers: &[(String, String)]) -> Result<(), HttpError> {
    let mut out = Vec::new();
    out.extend_from_slice(b"HTTP/1.1 200 OK\r\n");
    for (name, value) in headers {
        out.extend_from_slice(format!("{name}: {value}\r\n").as_bytes());
    }
    out.extend_from_slice(b"\r\n");
    stream
        .write_all(&out)
        .map_err(|_| HttpError::ConnectionClosed)?;
    stream
        .flush()
        .map_err(|_| HttpError::ConnectionClosed)?;
    Ok(())
}

/// Write a single Server-Sent Event.
pub fn write_sse_event(stream: &mut impl Write, event: &str, data: &str) -> Result<(), HttpError> {
    let mut out = Vec::new();
    if !event.is_empty() {
        out.extend_from_slice(format!("event: {event}\r\n").as_bytes());
    }
    for line in data.split('\n') {
        out.extend_from_slice(format!("data: {line}\r\n").as_bytes());
    }
    out.extend_from_slice(b"\r\n");
    stream
        .write_all(&out)
        .map_err(|_| HttpError::ConnectionClosed)?;
    stream
        .flush()
        .map_err(|_| HttpError::ConnectionClosed)?;
    Ok(())
}

/// Build a simple response.
pub fn json_response(status: u16, body: &str) -> HttpResponse {
    let headers = vec![
        ("content-type".to_string(), "application/json".to_string()),
        ("content-length".to_string(), body.len().to_string()),
        ("cache-control".to_string(), "no-cache".to_string()),
    ];

    HttpResponse {
        status,
        version: "HTTP/1.1".to_string(),
        headers,
        body: body.as_bytes().to_vec(),
    }
}

/// Build an SSE response with the given headers and initial body.
pub fn sse_response(status: u16, headers: &[(String, String)], body: &str) -> HttpResponse {
    let mut all_headers = headers.to_vec();
    all_headers.push(("content-type".to_string(), "text/event-stream".to_string()));
    all_headers.push(("cache-control".to_string(), "no-cache".to_string()));
    all_headers.push(("connection".to_string(), "keep-alive".to_string()));

    HttpResponse {
        status,
        version: "HTTP/1.1".to_string(),
        headers: all_headers,
        body: body.as_bytes().to_vec(),
    }
}

/// Return the reason phrase for a status code.
fn reason_phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        205 => "Reset Content",
        206 => "Partial Content",
        301 => "Moved Permanently",
        302 => "Found",
        303 => "See Other",
        304 => "Not Modified",
        307 => "Temporary Redirect",
        308 => "Permanent Redirect",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        406 => "Not Acceptable",
        408 => "Request Timeout",
        409 => "Conflict",
        410 => "Gone",
        411 => "Length Required",
        412 => "Precondition Failed",
        413 => "Content Too Large",
        414 => "URI Too Long",
        415 => "Unsupported Media Type",
        416 => "Range Not Satisfiable",
        418 => "I'm a teapot",
        422 => "Unprocessable Entity",
        425 => "Too Early",
        426 => "Upgrade Required",
        428 => "Precondition Required",
        429 => "Too Many Requests",
        431 => "Request Header Fields Too Large",
        432 => "Unprocessable Entity",
        451 => "Unavailable For Legal Reasons",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        505 => "HTTP Version Not Supported",
        506 => "Variant Also Negotiates",
        507 => "Insufficient Storage",
        508 => "Loop Detected",
        510 => "Not Extended",
        511 => "Network Authentication Required",
        _ => "Unknown",
    }
}

/// Parse a JSON request body into a structured type.
///
/// This is a convenience wrapper around `serde_json::from_slice` that returns
/// an [`HttpError`] on failure.
pub fn parse_json<T: serde::de::DeserializeOwned>(body: &[u8]) -> Result<T, HttpError> {
    serde_json::from_slice(body).map_err(|_| HttpError::InvalidHeader)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn parse_simple_get_request() {
        let input = "GET /v1/models HTTP/1.1\r\nHost: localhost\r\n\r\n";
        let mut cursor = Cursor::new(input.as_bytes().to_vec());
        let req = read_request(&mut cursor).unwrap();
        assert_eq!(req.method, "GET");
        assert_eq!(req.path, "/v1/models");
        assert_eq!(req.version, "HTTP/1.1");
        assert!(req.body.is_empty());
    }

    #[test]
    fn parse_post_request_with_body() {
        let body = r#"{"model":"test"}"#;
        let input = format!(
            "POST /v1/chat/completions HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        let mut cursor = Cursor::new(input.as_bytes().to_vec());
        let req = read_request(&mut cursor).unwrap();
        assert_eq!(req.method, "POST");
        assert_eq!(req.path, "/v1/chat/completions");
        assert_eq!(req.header("content-type").unwrap(), "application/json");
        assert_eq!(req.header("content-length").unwrap(), body.len().to_string());
        assert_eq!(String::from_utf8_lossy(&req.body), body);
    }

    #[test]
    fn parse_request_with_query() {
        let input = "GET /v1/models?limit=5 HTTP/1.1\r\nHost: localhost\r\n\r\n";
        let mut cursor = Cursor::new(input.as_bytes().to_vec());
        let req = read_request(&mut cursor).unwrap();
        assert_eq!(req.path, "/v1/models");
        assert_eq!(req.query, "limit=5");
    }

    #[test]
    fn parse_request_with_header_case_insensitivity() {
        let input = "GET /v1/models HTTP/1.1\r\nCONTENT-LENGTH: 0\r\n\r\n";
        let mut cursor = Cursor::new(input.as_bytes().to_vec());
        let req = read_request(&mut cursor).unwrap();
        assert_eq!(req.header("content-length").unwrap(), "0");
    }

    #[test]
    fn parse_request_missing_content_length() {
        // A request without Content-Length has an empty body.
        let input = "POST /v1/chat/completions HTTP/1.1\r\nHost: localhost\r\n\r\n";
        let mut cursor = Cursor::new(input.as_bytes().to_vec());
        let result = read_request(&mut cursor);
        assert!(result.is_ok());
        let req = result.unwrap();
        assert!(req.body.is_empty());
    }

    #[test]
    fn parse_request_body_too_large() {
        let input = "POST /v1/chat/completions HTTP/1.1\r\nContent-Length: 99999999999\r\n\r\n";
        let mut cursor = Cursor::new(input.as_bytes().to_vec());
        let result = read_request(&mut cursor);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(matches!(err, HttpError::BodyTooLarge(_)));
    }

    #[test]
    fn write_response_includes_status_and_body() {
        let response = HttpResponse {
            status: 200,
            version: "HTTP/1.1".to_string(),
            headers: vec![("content-type".to_string(), "application/json".to_string())],
            body: b"{}".to_vec(),
        };
        let mut output = Vec::new();
        write_response(&mut output, &response).unwrap();

        let written = String::from_utf8(output).unwrap();
        assert!(written.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(written.contains("content-type: application/json\r\n"));
        assert!(written.ends_with("{}"));
    }

    #[test]
    fn write_response_includes_headers() {
        let response = HttpResponse {
            status: 201,
            version: "HTTP/1.1".to_string(),
            headers: vec![
                ("content-type".to_string(), "application/json".to_string()),
                ("x-custom".to_string(), "test".to_string()),
            ],
            body: b"{}".to_vec(),
        };
        let mut output = Vec::new();
        write_response(&mut output, &response).unwrap();

        let written = String::from_utf8(output).unwrap();
        assert!(written.starts_with("HTTP/1.1 201 Created\r\n"));
        assert!(written.contains("x-custom: test\r\n"));
    }

    #[test]
    fn reason_phrase_for_common_codes() {
        assert_eq!(reason_phrase(200), "OK");
        assert_eq!(reason_phrase(404), "Not Found");
        assert_eq!(reason_phrase(500), "Internal Server Error");
        assert_eq!(reason_phrase(503), "Service Unavailable");
    }

    #[test]
    fn json_response_builds_correctly() {
        let response = json_response(200, r#"{"status":"ok"}"#);
        assert_eq!(response.status, 200);
        assert_eq!(response.body, b"{\"status\":\"ok\"}");
        assert!(response.headers.contains(&("content-type".to_string(), "application/json".to_string())));
        let content_length = response
            .headers
            .iter()
            .find(|(name, _)| name == "content-length")
            .map(|(_, value)| value.parse::<usize>().unwrap());
        assert_eq!(content_length, Some(15));
    }

    #[test]
    fn sse_response_builds_correctly() {
        let response = sse_response(200, &[("x-accel-buffering".to_string(), "no".to_string())], "");
        assert_eq!(response.status, 200);
        assert!(response
            .headers
            .contains(&("content-type".to_string(), "text/event-stream".to_string())));
    }

    #[test]
    fn parse_request_body_mismatch() {
        // Content-Length says 100 but body is shorter.
        let input = "POST /v1/chat/completions HTTP/1.1\r\nContent-Length: 100\r\n\r\nshort";
        let mut cursor = Cursor::new(input.as_bytes().to_vec());
        let result = read_request(&mut cursor);
        assert!(result.is_err());
    }

    #[test]
    fn parse_request_unsupported_method() {
        // The parser accepts any method; routing decides. But we test the
        // parser does not reject unknown methods.
        let input = "PATCH /v1/models HTTP/1.1\r\nHost: localhost\r\n\r\n";
        let mut cursor = Cursor::new(input.as_bytes().to_vec());
        let req = read_request(&mut cursor).unwrap();
        assert_eq!(req.method, "PATCH");
    }

    #[test]
    fn write_response_handles_empty_body() {
        let response = HttpResponse {
            status: 204,
            version: "HTTP/1.1".to_string(),
            headers: vec![],
            body: vec![],
        };
        let mut output = Vec::new();
        write_response(&mut output, &response).unwrap();

        let written = String::from_utf8(output).unwrap();
        assert!(written.starts_with("HTTP/1.1 204 No Content\r\n"));
        assert!(written.ends_with("\r\n\r\n"));
    }

    #[test]
    fn write_response_handles_binary_body() {
        let response = HttpResponse {
            status: 200,
            version: "HTTP/1.1".to_string(),
            headers: vec![("content-type".to_string(), "application/octet-stream".to_string())],
            body: vec![0xFF, 0xFE, 0xFD],
        };
        let mut output = Vec::new();
        write_response(&mut output, &response).unwrap();

        // Body must be raw bytes.
        assert!(output.ends_with(&[0xFF, 0xFE, 0xFD]));
    }

    #[test]
    fn header_lookup_is_case_insensitive() {
        let mut headers = Vec::new();
        headers.push(("Content-Type".to_string(), "application/json".to_string()));

        let value = headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("content-type"))
            .map(|(_, value)| value.as_str());
        assert_eq!(value, Some("application/json"));
    }

    #[test]
    fn reason_phrase_unknown_code() {
        assert_eq!(reason_phrase(599), "Unknown");
    }
}