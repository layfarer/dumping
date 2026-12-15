//! Ch4 - Encoding & evolution: old and new code must coexist during rolling upgrades.
//!
//! Field TAGS (numbers), not field names, identify data in the payload - the idea
//! behind Protocol Buffers / Thrift. That is what makes both directions work:
//! - backward compatibility: NEW code reads data written by OLD code
//! - forward compatibility:  OLD code reads data written by NEW code

const TAG_ID: u8 = 1;
const TAG_NAME: u8 = 2;
const TAG_EMAIL: u8 = 3; // added in schema v2

#[derive(Debug, Default)]
struct UserV1 {
    id: u32,
    name: String,
}

#[derive(Debug, Default)]
struct UserV2 {
    id: u32,
    name: String,
    email: Option<String>,
}

/// Wire format: repeated (tag: u8, len: u8, bytes). No field names, no validation (demo only).
fn put_field(buf: &mut Vec<u8>, tag: u8, bytes: &[u8]) {
    buf.push(tag);
    buf.push(bytes.len() as u8);
    buf.extend_from_slice(bytes);
}

fn fields(buf: &[u8]) -> impl Iterator<Item = (u8, &[u8])> {
    let mut rest = buf;
    std::iter::from_fn(move || {
        let (&tag, tail) = rest.split_first()?;
        let (&len, tail) = tail.split_first()?;
        let (value, tail) = tail.split_at(len as usize);
        rest = tail;
        Some((tag, value))
    })
}

fn encode_v1(u: &UserV1) -> Vec<u8> {
    let mut buf = Vec::new();
    put_field(&mut buf, TAG_ID, &u.id.to_be_bytes());
    put_field(&mut buf, TAG_NAME, u.name.as_bytes());
    buf
}

fn encode_v2(u: &UserV2) -> Vec<u8> {
    let mut buf = Vec::new();
    put_field(&mut buf, TAG_ID, &u.id.to_be_bytes());
    put_field(&mut buf, TAG_NAME, u.name.as_bytes());
    if let Some(email) = &u.email {
        put_field(&mut buf, TAG_EMAIL, email.as_bytes());
    }
    buf
}

/// OLD code reading NEW data: unknown tags are skipped (forward compatibility)
fn decode_v1(buf: &[u8]) -> UserV1 {
    let mut user = UserV1::default();
    for (tag, value) in fields(buf) {
        match tag {
            TAG_ID => user.id = u32::from_be_bytes(value.try_into().unwrap()),
            TAG_NAME => user.name = String::from_utf8_lossy(value).into_owned(),
            _ => {} // unknown field: ignore it, do not crash
        }
    }
    user
}

/// NEW code reading OLD data: a missing field becomes a default (backward compatibility)
fn decode_v2(buf: &[u8]) -> UserV2 {
    let mut user = UserV2::default();
    for (tag, value) in fields(buf) {
        match tag {
            TAG_ID => user.id = u32::from_be_bytes(value.try_into().unwrap()),
            TAG_NAME => user.name = String::from_utf8_lossy(value).into_owned(),
            TAG_EMAIL => user.email = Some(String::from_utf8_lossy(value).into_owned()),
            _ => {}
        }
    }
    user
}

fn main() {
    let old_bytes = encode_v1(&UserV1 {
        id: 7,
        name: "Ada".into(),
    });
    println!("v1 payload: {} bytes", old_bytes.len());
    println!("new code reads old data -> {:?}", decode_v2(&old_bytes));

    let new_bytes = encode_v2(&UserV2 {
        id: 7,
        name: "Ada".into(),
        email: Some("ada@example.com".into()),
    });
    println!("\nv2 payload: {} bytes", new_bytes.len());
    println!("old code reads new data -> {:?}", decode_v1(&new_bytes));

    // For comparison: the same v1 record as JSON carries every field name in every record
    let json = format!(r#"{{"id":{},"name":"{}"}}"#, 7, "Ada");
    println!("{json:?}");
    println!(
        "\nsame v1 record as JSON: {} bytes (field names repeated in every record)",
        json.len()
    );
}
