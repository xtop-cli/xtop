use std::io::BufRead;

/// Read one bounded line. Returns `Ok(None)` on EOF with no pending bytes.
pub(super) fn read_line_limited<R: BufRead>(
    reader: &mut R,
    max: usize,
) -> Result<Option<Vec<u8>>, String> {
    let mut buf = Vec::new();
    loop {
        let available = match reader.fill_buf() {
            Ok(bytes) => bytes,
            Err(error) => return Err(format!("failed to read response: {error}")),
        };
        if available.is_empty() {
            return if buf.is_empty() {
                Ok(None)
            } else {
                Ok(Some(buf))
            };
        }
        if let Some(pos) = available.iter().position(|&byte| byte == b'\n') {
            if buf.len() + pos + 1 > max {
                return Err(format!("response line exceeds {max} bytes"));
            }
            buf.extend_from_slice(&available[..=pos]);
            let consumed = pos + 1;
            reader.consume(consumed);
            return Ok(Some(buf));
        }
        let len = available.len();
        if buf.len() + len > max {
            return Err(format!("response line exceeds {max} bytes"));
        }
        buf.extend_from_slice(available);
        reader.consume(len);
    }
}
