//! Original synthetic records for 3D polylines, a record of object schema 100
//! stored without property groups, attribute definitions in a space and in a
//! block, and a second space that holds a record of the viewport class. No
//! CAD-authored drawing data.
#![allow(dead_code)]
use super::base;

const LINE: &str = "17ecf72d-c046-4e9a-8416-fd8220fd33b5";
const TEXT: &str = "76d76221-4358-465d-bc53-4449b3004657";
const POLYLINE_3D: &str = "d5cee002-6408-4d9b-be79-6c4cf4efe4d6";
const ATTRIBUTE_DEFINITION: &str = "e218226d-dd73-4a9d-aa95-764b4d3bc072";
const BLOCK: &str = "b65f3081-5c0e-4d00-97b4-0c5231051af1";
const PAPER: &str = "979f2fd6-ca62-42b8-9cb8-d47716dd1dd7";
/// The class of a viewport in a layout space. Its fields are not decoded.
pub const VIEWPORT: &str = "257d27f1-f719-424a-bcd0-4f1bd6540b14";

fn attributes(major: u32) -> Vec<u8> {
    let mut b = vec![0; if major >= 18 { 37 } else { 33 }];
    b[0..4].copy_from_slice(&0x800000u32.to_le_bytes());
    b[4..8].copy_from_slice(&(-24i32).to_le_bytes());
    b[8..12].copy_from_slice(&0x800000u32.to_le_bytes());
    b[12..16].copy_from_slice(&(-19i32).to_le_bytes());
    b[29..33].copy_from_slice(&1f32.to_le_bytes());
    b
}
fn f(b: &mut Vec<u8>, values: &[f64]) {
    for v in values {
        b.extend(v.to_le_bytes());
    }
}
fn schema(major: u32) -> u8 {
    if major >= 18 {
        100
    } else {
        1
    }
}
fn guid(kind: &str) -> [u8; 16] {
    uuid::Uuid::parse_str(kind).unwrap().to_bytes_le()
}
fn line_body(major: u32, values: [f64; 4]) -> Vec<u8> {
    let mut b = attributes(major);
    f(
        &mut b,
        &[values[0], values[1], 0., values[2], values[3], 0.],
    );
    b
}
fn polyline_3d_body(major: u32, vertices: &[[f64; 3]]) -> Vec<u8> {
    let mut b = attributes(major);
    b.extend((vertices.len() as u32).to_le_bytes());
    for vertex in vertices {
        f(&mut b, vertex);
    }
    b.extend(0u32.to_le_bytes());
    b
}
fn text_body(major: u32, contents: &str, at: [f64; 2]) -> Vec<u8> {
    let mut b = attributes(major);
    b.extend(base::text(contents));
    f(&mut b, &[3.5, 4., 20., 0.]);
    b.push(0);
    b.extend(0u32.to_le_bytes());
    f(&mut b, &[1.]);
    b.extend(0x800000u32.to_le_bytes());
    b.extend((-33i32).to_le_bytes());
    f(&mut b, &[at[0], at[1], 0.]);
    if major <= 10 {
        b.extend([0; 4]);
    }
    f(&mut b, &[-1.]);
    b.extend([0; 4]);
    if major >= 15 {
        b.extend([0; 14]);
    }
    if major > 10 {
        b.extend(guid("6cabfdc4-340a-44d6-a844-d865a15538c0"));
        b.extend([0; 4]);
    }
    if major >= 15 {
        b.extend([0; 24]);
    }
    b
}
/// A definition whose stored text shows its tag, as a CAD program writes it.
fn attribute_definition_body(major: u32, tag: &str, prompt: &str, at: [f64; 2]) -> Vec<u8> {
    let mut b = attributes(major);
    b.extend(base::text(tag));
    b.extend(base::text(prompt));
    b.extend(base::text(""));
    let text = text_body(major, tag, at);
    b.extend(guid(TEXT));
    b.extend(0i32.to_le_bytes());
    b.extend(0i32.to_le_bytes());
    b.extend([1, 0]);
    b.extend((text.len() as u32).to_le_bytes());
    b.extend(text);
    if major > 10 {
        b.extend(0x80000001u32.to_le_bytes());
    }
    b
}
/// Object schema 100 without property groups: the counted body follows the
/// two schema bytes directly.
fn bare_schema_100_record(id: i32, owner: i32, kind: &str, body: &[u8]) -> Vec<u8> {
    let mut b = guid(kind).to_vec();
    b.extend(id.to_le_bytes());
    b.extend(owner.to_le_bytes());
    b.extend([100, 0]);
    b.extend((body.len() as u32).to_le_bytes());
    b.extend(body);
    b
}
fn block_record(id: i32, major: u32, name: &str) -> Vec<u8> {
    let mut body = base::text(name);
    body.extend([0; 9]);
    if major > 10 {
        body.extend([0; 10]);
        body.extend(base::text(""));
        body.extend(base::text(""));
        body.push(0);
    }
    base::record(id, -4, BLOCK, schema(major), &body)
}
fn space_record(id: i32, major: u32, name: &str, block: i32) -> Vec<u8> {
    let mut paper = vec![0; 120];
    for _ in 0..10 {
        paper.extend(base::text(""));
    }
    paper.extend(base::text(name));
    paper.extend([0; 4]);
    paper.extend(1f64.to_le_bytes());
    paper.extend([0; 32]);
    paper.extend(0x800000u32.to_le_bytes());
    paper.extend(block.to_le_bytes());
    paper.extend([0; 60]);
    if major > 10 {
        paper.extend([0; 4]);
    }
    if major >= 17 {
        paper.extend([0; 16]);
    }
    base::record(id, -6, PAPER, 1, &paper)
}

/// Identifiers of the appended records, in stream order.
pub const PLANAR_POLYLINE_3D: i32 = 400;
pub const LIFTED_POLYLINE_3D: i32 = 401;
pub const BARE_SCHEMA_LINE: i32 = 402;
pub const AFTER_BARE_LINE: i32 = 403;
pub const SPACE_ATTRIBUTE_DEFINITION: i32 = 404;
pub const BLOCK_ATTRIBUTE_DEFINITION: i32 = 405;
pub const LAYOUT_LINE: i32 = 406;
pub const LAYOUT_VIEWPORT: i32 = 407;
/// The second space and the block that holds its members.
pub const LAYOUT_SPACE: i32 = -8;
pub const LAYOUT_BLOCK: i32 = -70;

pub const PLANAR_VERTICES: [[f64; 3]; 3] = [[0., 0., 0.], [30., 0., 0.], [30., 20., 0.]];
pub const LIFTED_VERTICES: [[f64; 3]; 4] = [
    [0., 40., 0.],
    [10., 40., 5.],
    [20., 50., 12.5],
    [30., 50., 12.5],
];

/// The stored-document fixture with the records above appended: six to its
/// space and its block, two to a second space.
pub fn fixture(major: u32) -> Vec<u8> {
    let schema = schema(major);
    let bytes = base::mutate_stream(&base::fixture(major), "/*BlockStg/*GBlock", |data| {
        let mut add = |id: i32, owner: i32, kind: &str, body: &[u8]| {
            data.extend(base::record(id, owner, kind, schema, body));
        };
        add(
            PLANAR_POLYLINE_3D,
            -5,
            POLYLINE_3D,
            &polyline_3d_body(major, &PLANAR_VERTICES),
        );
        add(
            LIFTED_POLYLINE_3D,
            -5,
            POLYLINE_3D,
            &polyline_3d_body(major, &LIFTED_VERTICES),
        );
        data.extend(bare_schema_100_record(
            BARE_SCHEMA_LINE,
            -5,
            LINE,
            &line_body(major, [50., 0., 60., 10.]),
        ));
        let mut add = |id: i32, owner: i32, kind: &str, body: &[u8]| {
            data.extend(base::record(id, owner, kind, schema, body));
        };
        add(
            AFTER_BARE_LINE,
            -5,
            LINE,
            &line_body(major, [60., 10., 70., 10.]),
        );
        add(
            SPACE_ATTRIBUTE_DEFINITION,
            -5,
            ATTRIBUTE_DEFINITION,
            &attribute_definition_body(major, "PART NAME", "Name of the part", [80., 20.]),
        );
        add(
            BLOCK_ATTRIBUTE_DEFINITION,
            -60,
            ATTRIBUTE_DEFINITION,
            &attribute_definition_body(major, "ITEM", "Item number", [1., 1.]),
        );
        data.extend(block_record(LAYOUT_BLOCK, major, "Layout contents"));
        let mut add = |id: i32, owner: i32, kind: &str, body: &[u8]| {
            data.extend(base::record(id, owner, kind, schema, body));
        };
        add(
            LAYOUT_LINE,
            LAYOUT_BLOCK,
            LINE,
            &line_body(major, [0., 0., 100., 0.]),
        );
        // No display records and no decoded fields: an unsupported entity.
        let mut viewport = attributes(major);
        f(&mut viewport, &[50., 35., 0., 80., 60., 0.5]);
        add(LAYOUT_VIEWPORT, LAYOUT_BLOCK, VIEWPORT, &viewport);
    });
    base::mutate_stream(&bytes, "/*SpaceStream", |data| {
        data.extend(space_record(LAYOUT_SPACE, major, "Layout 1", LAYOUT_BLOCK));
    })
}
