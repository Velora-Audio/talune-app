use std::io;

use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite, AsyncWriteExt};

use super::protocol::{Message, MAX_FRAME_BYTES};

pub struct FrameReader<R> {
    reader: R,
    line: Vec<u8>,
}

impl<R: AsyncBufRead + Unpin> FrameReader<R> {
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            line: Vec::new(),
        }
    }

    pub async fn next_frame(&mut self) -> io::Result<Option<String>> {
        loop {
            let chunk = self.reader.fill_buf().await?;
            if chunk.is_empty() {
                return if self.line.is_empty() {
                    Ok(None)
                } else {
                    Err(io::ErrorKind::UnexpectedEof.into())
                };
            }
            let newline = chunk.iter().position(|byte| *byte == b'\n');
            let take = newline.unwrap_or(chunk.len());
            if self.line.len() + take > MAX_FRAME_BYTES + 1 {
                return Err(frame_too_large());
            }
            self.line.extend_from_slice(&chunk[..take]);
            self.reader.consume(take + usize::from(newline.is_some()));
            if newline.is_some() {
                return self.finish_line().map(Some);
            }
        }
    }

    fn finish_line(&mut self) -> io::Result<String> {
        let mut line = std::mem::take(&mut self.line);
        if line.last() == Some(&b'\r') {
            line.pop();
        }
        if line.len() > MAX_FRAME_BYTES {
            return Err(frame_too_large());
        }
        String::from_utf8(line).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
    }

    pub async fn next_message(&mut self) -> io::Result<Option<Message>> {
        loop {
            let Some(frame) = self.next_frame().await? else {
                return Ok(None);
            };
            if frame.trim().is_empty() {
                continue;
            }
            return serde_json::from_str::<Message>(&frame)
                .map(Some)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()));
        }
    }
}

pub async fn write_message<W: AsyncWrite + Unpin>(
    writer: &mut W,
    message: &Message,
) -> io::Result<()> {
    let mut line = serde_json::to_vec(message)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;
    if line.len() > MAX_FRAME_BYTES {
        return Err(frame_too_large());
    }
    line.push(b'\n');
    writer.write_all(&line).await?;
    writer.flush().await
}

fn frame_too_large() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "frame acima do limite")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tokio::io::{duplex, BufReader};

    fn reader(bytes: Vec<u8>) -> FrameReader<BufReader<io::Cursor<Vec<u8>>>> {
        FrameReader::new(BufReader::new(io::Cursor::new(bytes)))
    }

    #[tokio::test]
    async fn reads_frames_and_strips_the_carriage_return() {
        let mut frames = reader(b"\nfirst\n  \nsecond\r\n".to_vec());
        assert_eq!(
            frames.next_frame().await.expect("frame").as_deref(),
            Some("")
        );
        assert_eq!(
            frames.next_frame().await.expect("frame").as_deref(),
            Some("first")
        );
        assert_eq!(
            frames.next_frame().await.expect("frame").as_deref(),
            Some("  ")
        );
        assert_eq!(
            frames.next_frame().await.expect("frame").as_deref(),
            Some("second")
        );
        assert_eq!(frames.next_frame().await.expect("frame"), None);
    }

    #[tokio::test]
    async fn messages_skip_blank_lines() {
        let input = b"{\"type\":\"event\",\"method\":\"position\"}\n\n   \n{\"type\":\"event\",\"method\":\"queue.changed\"}\n";
        let mut frames = reader(input.to_vec());
        let first = frames
            .next_message()
            .await
            .expect("frame")
            .expect("mensagem");
        let second = frames
            .next_message()
            .await
            .expect("frame")
            .expect("mensagem");
        let Message::Event(first) = first else {
            panic!("esperava event");
        };
        let Message::Event(second) = second else {
            panic!("esperava event");
        };
        assert_eq!(first.method, "position");
        assert_eq!(second.method, "queue.changed");
        assert_eq!(frames.next_message().await.expect("frame"), None);
    }

    #[tokio::test]
    async fn a_frame_split_across_reads_is_reassembled() {
        let (mut writer, stream) = duplex(8);
        let mut frames = FrameReader::new(BufReader::new(stream));
        let written = tokio::spawn(async move {
            writer.write_all(b"{\"type\":\"e").await.expect("parte");
            writer.flush().await.expect("flush");
            tokio::task::yield_now().await;
            writer.write_all(b"vent\"}\n").await.expect("resto");
            writer.flush().await.expect("flush");
        });
        assert_eq!(
            frames.next_frame().await.expect("frame").as_deref(),
            Some("{\"type\":\"event\"}")
        );
        written.await.expect("escrita");
    }

    #[tokio::test]
    async fn rejects_a_frame_above_the_limit() {
        let mut input = vec![b'a'; MAX_FRAME_BYTES + 1];
        input.push(b'\n');
        let error = reader(input).next_frame().await.expect_err("limite");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[tokio::test]
    async fn rejects_an_unterminated_oversized_frame() {
        let input = vec![b'a'; MAX_FRAME_BYTES + 2];
        let error = reader(input).next_frame().await.expect_err("limite");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[tokio::test]
    async fn eof_in_the_middle_of_a_frame_is_an_error() {
        let error = reader(b"partial".to_vec())
            .next_frame()
            .await
            .expect_err("eof");
        assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
    }

    #[tokio::test]
    async fn message_round_trips_through_the_writer() {
        let message = Message::Event(super::super::protocol::Event::with_seq(
            1,
            "position",
            json!({"position_ms": 12}),
        ));
        let mut buffer = Vec::new();
        write_message(&mut buffer, &message).await.expect("escrita");
        assert_eq!(buffer.last(), Some(&b'\n'));
        let parsed = reader(buffer).next_message().await.expect("leitura");
        assert_eq!(parsed, Some(message));
    }
}
