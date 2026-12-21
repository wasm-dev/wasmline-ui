use std::collections::BTreeMap;

fn read_leb_u32(bytes: &[u8], offset: &mut usize) -> Option<u32> {
    let mut result = 0u32;
    // A u32 uses at most five bytes. The fifth byte has only four value bits;
    // accepting a sixth used to shift by 35 and panic on an untrusted name section.
    for index in 0..5 {
        let byte = *bytes.get(*offset)?;
        *offset += 1;
        if index == 4 && byte & 0xf0 != 0 {
            return None;
        }
        result |= ((byte & 0x7f) as u32) << (index * 7);
        if byte & 0x80 == 0 {
            return Some(result);
        }
    }
    None
}

pub(super) fn parse_name_section(bytes: &[u8]) -> BTreeMap<u32, String> {
    let mut names = BTreeMap::new();
    let mut offset = 0usize;
    while offset + 2 <= bytes.len() {
        let id = bytes[offset];
        offset += 1;
        let Some(size) = read_leb_u32(bytes, &mut offset) else {
            break;
        };
        let end = (offset as usize).saturating_add(size as usize).min(bytes.len());
        if id == 1 {
            let subsection = &bytes[offset..end];
            let mut cursor = 0usize;
            if let Some(count) = read_leb_u32(subsection, &mut cursor) {
                for _ in 0..count {
                    let Some(index) = read_leb_u32(subsection, &mut cursor) else {
                        break;
                    };
                    let Some(length) = read_leb_u32(subsection, &mut cursor) else {
                        break;
                    };
                    let start = cursor;
                    let finish = (cursor + length as usize).min(subsection.len());
                    if start <= finish {
                        if let Ok(name) = std::str::from_utf8(&subsection[start..finish]) {
                            names.insert(index, name.to_string());
                        }
                    }
                    cursor = finish;
                }
            }
        }
        offset = end;
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_full_u32_and_rejects_overlong_or_overflowing_values() {
        let mut offset = 0;
        assert_eq!(read_leb_u32(&[0xff, 0xff, 0xff, 0xff, 0x0f], &mut offset), Some(u32::MAX));
        assert_eq!(offset, 5);
        for bytes in [
            &[0x80, 0x80, 0x80, 0x80, 0x80, 0x00][..],
            &[0xff, 0xff, 0xff, 0xff, 0x10][..],
            &[0x80][..],
        ] {
            assert_eq!(read_leb_u32(bytes, &mut 0), None);
        }
    }

    #[test]
    fn malformed_name_length_does_not_panic() {
        // Function-name subsection containing a six-byte name length.
        let bytes = [1, 8, 1, 0, 0x80, 0x80, 0x80, 0x80, 0x80, 0];
        assert!(parse_name_section(&bytes).is_empty());
    }

    #[test]
    fn reads_existing_function_name_subsection() {
        assert_eq!(parse_name_section(&[1, 5, 1, 7, 2, b'o', b'k']).get(&7), Some(&"ok".to_string()));
    }
}
