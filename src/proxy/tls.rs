use std::ops::Range;

/// Returns the absolute range of the server name inside a TLS ClientHello record.
pub fn server_name(record: &[u8]) -> Option<Range<usize>> {
    if record.len() < 9 || record[0] != 0x16 || record[1] != 0x03 {
        return None;
    }

    let record_end = 5 + usize::from(u16::from_be_bytes([record[3], record[4]]));
    if record_end > record.len() || record[5] != 0x01 {
        return None;
    }

    let handshake_end = 9 + u24([record[6], record[7], record[8]]);
    if handshake_end > record_end {
        return None;
    }

    let mut cursor = 9;
    cursor += 2; // client version
    cursor += 32; // random
    cursor = skip_prefixed(record, cursor, 1, handshake_end)?;
    cursor = skip_prefixed(record, cursor, 2, handshake_end)?;
    cursor = skip_prefixed(record, cursor, 1, handshake_end)?;

    if cursor + 2 > handshake_end {
        return None;
    }

    let extensions_end =
        cursor + 2 + usize::from(u16::from_be_bytes([record[cursor], record[cursor + 1]]));
    cursor += 2;
    let extensions_end = extensions_end.min(handshake_end);

    while cursor + 4 <= extensions_end {
        let kind = u16::from_be_bytes([record[cursor], record[cursor + 1]]);
        let length = usize::from(u16::from_be_bytes([record[cursor + 2], record[cursor + 3]]));
        let start = cursor + 4;
        let end = start.checked_add(length)?;
        if end > extensions_end {
            return None;
        }

        if kind == 0 {
            return sni_in_extension(record, start, end);
        }

        cursor = end;
    }

    None
}

/// Split points for the first TLS record. Splitting inside the SNI is what
/// makes a naive DPI miss the hostname; it never alters the bytes themselves.
pub fn split_points(record: &[u8]) -> Vec<usize> {
    let length = record.len();
    if length < 8 {
        return Vec::new();
    }

    let range = server_name(record);
    let mut points = if let Some(range) = range {
        if range.len() >= 4 {
            vec![range.start + 1, range.start + 2, range.end - 1]
        } else {
            vec![range.start + 1]
        }
    } else {
        vec![length / 2]
    };

    points.retain(|point| *point > 0 && *point < length);
    points.sort_unstable();
    points.dedup();
    points
}

fn sni_in_extension(record: &[u8], start: usize, end: usize) -> Option<Range<usize>> {
    if start + 2 > end {
        return None;
    }

    let list_length = usize::from(u16::from_be_bytes([record[start], record[start + 1]]));
    let mut cursor = start + 2;
    let list_end = (cursor + list_length).min(end);

    while cursor + 3 <= list_end {
        let kind = record[cursor];
        let length = usize::from(u16::from_be_bytes([record[cursor + 1], record[cursor + 2]]));
        let name_start = cursor + 3;
        let name_end = name_start.checked_add(length)?;
        if name_end > list_end {
            return None;
        }

        if kind == 0 {
            return Some(name_start..name_end);
        }

        cursor = name_end;
    }

    None
}

fn skip_prefixed(record: &[u8], cursor: usize, length_bytes: usize, end: usize) -> Option<usize> {
    if cursor + length_bytes > end {
        return None;
    }

    let length = match length_bytes {
        1 => usize::from(record[cursor]),
        2 => usize::from(u16::from_be_bytes([record[cursor], record[cursor + 1]])),
        _ => return None,
    };

    let next = cursor + length_bytes + length;
    (next <= end).then_some(next)
}

fn u24(bytes: [u8; 3]) -> usize {
    (usize::from(bytes[0]) << 16) | (usize::from(bytes[1]) << 8) | usize::from(bytes[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hello(sni: &[u8]) -> Vec<u8> {
        let mut body = Vec::new();
        body.extend_from_slice(&[0x03, 0x03]); // client version
        body.extend_from_slice(&[0u8; 32]); // random
        body.push(0); // session id
        body.extend_from_slice(&[0x00, 0x02, 0x13, 0x01]); // cipher suites
        body.extend_from_slice(&[0x01, 0x00]); // compression

        let mut name = Vec::new();
        name.push(0x00); // host_name
        name.extend_from_slice(&(sni.len() as u16).to_be_bytes());
        name.extend_from_slice(sni);

        let mut list = Vec::new();
        list.extend_from_slice(&(name.len() as u16).to_be_bytes());
        list.extend_from_slice(&name);

        let mut extension = Vec::new();
        extension.extend_from_slice(&[0x00, 0x00]); // server_name
        extension.extend_from_slice(&(list.len() as u16).to_be_bytes());
        extension.extend_from_slice(&list);

        let mut extensions = Vec::new();
        extensions.extend_from_slice(&(extension.len() as u16).to_be_bytes());
        extensions.extend_from_slice(&extension);
        body.extend_from_slice(&extensions);

        let mut handshake = Vec::new();
        handshake.push(0x01);
        handshake.extend_from_slice(&(body.len() as u32).to_be_bytes()[1..]);
        handshake.extend_from_slice(&body);

        let mut record = Vec::new();
        record.extend_from_slice(&[0x16, 0x03, 0x01]);
        record.extend_from_slice(&(handshake.len() as u16).to_be_bytes());
        record.extend_from_slice(&handshake);
        record
    }

    #[test]
    fn finds_the_server_name() {
        let record = hello(b"example.com");
        let range = server_name(&record).unwrap();
        assert_eq!(&record[range.clone()], b"example.com");
        assert!(range.start > 5);
    }

    #[test]
    fn splits_inside_the_server_name() {
        let record = hello(b"example.com");
        let range = server_name(&record).unwrap();
        let points = split_points(&record);
        assert!(points
            .iter()
            .any(|point| *point > range.start && *point < range.end));
    }

    #[test]
    fn malformed_input_is_ignored() {
        assert!(server_name(&[]).is_none());
        assert!(server_name(&[0x16, 0x03, 0x01, 0, 4]).is_none());
        assert!(split_points(&[0x00, 0x01]).is_empty());
    }
}
