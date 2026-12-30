use std::{future::Future, io};

use hydroflow_app::decode_json;
use rmcp::{
    ErrorData, RoleServer, ServiceExt,
    model::{ClientJsonRpcMessage, RequestId, ServerJsonRpcMessage},
    transport::{
        Transport,
        async_rw::{AsyncRwTransport, DEFAULT_MAX_LINE_LENGTH},
        stdio_pipes,
    },
};
use serde::{Deserialize, de::IgnoredAny};
use tokio::{
    io::{AsyncBufReadExt, AsyncRead, AsyncWrite, BufReader, Empty},
    task::JoinHandle,
};

use crate::{HydroTools, bound_rpc_error, limits, oversized_rpc_response, request_id_error};

pub async fn serve_stdio(tools: HydroTools) -> io::Result<()> {
    let (reader, writer) = stdio_pipes();
    tools
        .serve(CheckedStdio::new(reader, writer))
        .await
        .map_err(io::Error::other)?
        .waiting()
        .await?;
    Ok(())
}

/// Keep incoming bytes until the shared decoder checks every object for duplicate keys.
/// The SDK still owns protocol lifecycle and writes the delimited responses.
struct CheckedStdio<R, W: AsyncWrite> {
    reader: BufReader<R>,
    writer: AsyncRwTransport<RoleServer, Empty, W>,
    line: Vec<u8>,
    oversized: bool,
    pending_error: Option<JoinHandle<io::Result<()>>>,
    max_line_length: usize,
}

impl<R: AsyncRead + Unpin, W: AsyncWrite + Unpin + Send + 'static> CheckedStdio<R, W> {
    fn new(reader: R, writer: W) -> Self {
        Self {
            reader: BufReader::new(reader),
            writer: AsyncRwTransport::new_server(tokio::io::empty(), writer),
            line: Vec::new(),
            oversized: false,
            pending_error: None,
            max_line_length: DEFAULT_MAX_LINE_LENGTH,
        }
    }

    async fn read_line(&mut self) -> io::Result<bool> {
        loop {
            let bytes = self.reader.fill_buf().await?;
            if bytes.is_empty() {
                return Ok(false);
            }
            let newline = bytes.iter().position(|byte| *byte == b'\n');
            let end = newline.unwrap_or(bytes.len());
            if end > self.max_line_length - self.line.len() {
                self.oversized = true;
            }
            if !self.oversized {
                self.line.extend_from_slice(&bytes[..end]);
            }
            self.reader.consume(end + usize::from(newline.is_some()));
            if newline.is_some() {
                return Ok(true);
            }
        }
    }
}

impl<R, W> Transport<RoleServer> for CheckedStdio<R, W>
where
    R: AsyncRead + Unpin + Send,
    W: AsyncWrite + Unpin + Send + 'static,
{
    type Error = io::Error;

    fn send(
        &mut self,
        item: ServerJsonRpcMessage,
    ) -> impl Future<Output = io::Result<()>> + Send + 'static {
        let item = match item {
            ServerJsonRpcMessage::Error(error) => {
                ServerJsonRpcMessage::Error(bound_rpc_error(error))
            }
            ServerJsonRpcMessage::Response(response) if !limits::fits(&response) => {
                ServerJsonRpcMessage::Error(oversized_rpc_response(Some(response.id)))
            }
            item => item,
        };
        self.writer.send(item)
    }

    async fn receive(&mut self) -> Option<ClientJsonRpcMessage> {
        loop {
            // The service may cancel a read to handle another ready message.
            if let Some(write) = self.pending_error.as_mut() {
                write.await.ok()?.ok()?;
                self.pending_error = None;
            }
            if !self.read_line().await.ok()? {
                return None;
            }
            let oversized = std::mem::take(&mut self.oversized);
            let line = &self.line;
            let parsed = if oversized {
                Err(ServerJsonRpcMessage::error(
                    ErrorData::invalid_request("MCP message exceeds the line limit", None),
                    None,
                ))
            } else if line.iter().all(|byte| matches!(byte, b' ' | b'\t' | b'\r')) {
                self.line.clear();
                continue;
            } else {
                decode_json(line).map_err(|error| invalid_message(line, error.to_string()))
            };
            self.line.clear();
            let response = match parsed {
                Ok(ClientJsonRpcMessage::Request(request)) => match request_id_error(&request.id) {
                    Some(error) => ServerJsonRpcMessage::Error(error),
                    None => return Some(ClientJsonRpcMessage::Request(request)),
                },
                Ok(message) => return Some(message),
                Err(response) => response,
            };
            self.pending_error = Some(tokio::spawn(self.send(response)));
        }
    }

    async fn close(&mut self) -> io::Result<()> {
        if let Some(write) = self.pending_error.take() {
            write.await??;
        }
        self.writer.close().await
    }
}

fn invalid_message(line: &[u8], message: String) -> ServerJsonRpcMessage {
    #[derive(Deserialize)]
    struct Envelope {
        id: Option<RequestId>,
    }

    if serde_json::from_slice::<IgnoredAny>(line).is_err() {
        return ServerJsonRpcMessage::error(ErrorData::parse_error(message, None), None);
    }
    let id = serde_json::from_slice::<Envelope>(line)
        .ok()
        .and_then(|envelope| envelope.id);
    match id.as_ref().and_then(request_id_error) {
        Some(error) => ServerJsonRpcMessage::Error(error),
        None => ServerJsonRpcMessage::error(ErrorData::invalid_request(message, None), id),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use rmcp::model::{ClientRequest, JsonRpcMessage};
    use serde_json::Value;
    use tokio::io::{AsyncWriteExt, duplex, split};

    use super::*;

    #[tokio::test]
    async fn malformed_duplicate_and_oversized_lines_leave_the_next_request_intact() {
        let (client, server) = duplex(4096);
        let (read, write) = split(server);
        let mut transport = CheckedStdio::new(read, write);
        transport.max_line_length = 384;
        let (read, mut write) = split(client);
        let mut read = BufReader::new(read).lines();

        write.write_all(b"malformed JSON\n").await.unwrap();
        write
            .write_all(
                br#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"validate","arguments":{"grid":{"rows":3,"r\u006fws":4}}}}"#,
            )
            .await
            .unwrap();
        write.write_all(b"\n").await.unwrap();
        write.write_all(&[b'x'; 512]).await.unwrap();
        write
            .write_all(b"\n{\"jsonrpc\":\"2.0\",\"id\":5,\"method\":\"ping\"}\n")
            .await
            .unwrap();

        let message = tokio::time::timeout(Duration::from_secs(5), transport.receive())
            .await
            .unwrap()
            .unwrap();
        drop(transport);
        let JsonRpcMessage::Request(request) = message else {
            panic!("expected a request");
        };
        assert_eq!(request.id, RequestId::Number(5));
        assert!(matches!(request.request, ClientRequest::PingRequest(_)));

        let syntax: Value =
            serde_json::from_str(&read.next_line().await.unwrap().unwrap()).unwrap();
        assert_eq!(syntax["error"]["code"], -32700);
        assert!(syntax["id"].is_null());

        let duplicate: Value =
            serde_json::from_str(&read.next_line().await.unwrap().unwrap()).unwrap();
        assert_eq!(duplicate["id"], 4);
        assert_eq!(duplicate["error"]["code"], -32600);
        assert!(
            duplicate["error"]["message"]
                .as_str()
                .unwrap()
                .contains("duplicate key \"rows\"")
        );

        let oversized: Value =
            serde_json::from_str(&read.next_line().await.unwrap().unwrap()).unwrap();
        assert_eq!(oversized["error"]["code"], -32600);
    }
}
