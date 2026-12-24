import json
import subprocess
import sys
from pathlib import Path

import pytest

import ezexb
from ezexb import raw
from ezexb.document import AttributeDefinition, Line, Polyline3D
from ezexb.world import WorldPolyline

DATA = Path(__file__).parent / "data"
VIEWPORT = "257d27f1-f719-424a-bcd0-4f1bd6540b14"
PLANAR = ((0.0, 0.0, 0.0), (30.0, 0.0, 0.0), (30.0, 20.0, 0.0))
LIFTED = ((0.0, 40.0, 0.0), (10.0, 40.0, 5.0), (20.0, 50.0, 12.5), (30.0, 50.0, 12.5))


def _codes(doc, entity_id):
    return [d.code for d in doc.report.diagnostics if d.record_id == entity_id]


@pytest.mark.parametrize("major", [16, 18])
def test_polyline_3d_keeps_its_stored_vertices(major):
    path = DATA / f"polyline3d-{major}.cfb"
    doc = ezexb.read(path, strict=False)
    assert doc == ezexb.read_bytes(path.read_bytes(), strict=False)
    with raw.open(path) as container:
        assert container.document(strict=False) == doc
    entities = {e.id: e for e in doc.entities}

    planar = entities[400]
    assert planar.kind == "Polyline3D" and planar.block_id == -5
    assert isinstance(planar.geometry, Polyline3D)
    assert planar.geometry.vertices == PLANAR
    assert planar.geometry.tail_raw == 0
    assert planar.geometry.planar
    assert planar.style.layer_name == "Test layer"
    assert _codes(doc, 400) == []

    # Stored Z is returned as it is; the diagnostic names the polyline that leaves
    # the XY plane.
    lifted = entities[401]
    assert isinstance(lifted.geometry, Polyline3D)
    assert lifted.geometry.vertices == LIFTED
    assert not lifted.geometry.planar
    assert _codes(doc, 401) == ["nonplanar_polyline_3d"]
    note = next(d for d in doc.report.diagnostics if d.record_id == 401)
    assert note.type_id == lifted.type_id == "d5cee002-6408-4d9b-be79-6c4cf4efe4d6"
    assert "XY" in note.message


@pytest.mark.parametrize("major", [16, 18])
def test_object_schema_100_without_property_groups_is_framed(major):
    doc = ezexb.read(DATA / f"polyline3d-{major}.cfb", strict=False)
    assert not any(d.code == "unframed_records" for d in doc.report.diagnostics)
    entities = {e.id: e for e in doc.entities}
    # The six entities of the stored-document fixture, six added to its space and
    # its block, and the line of the second space.
    assert len(entities) == 13
    bare = entities[402]
    assert bare.object_schema == 100 and bare.properties == ()
    assert bare.geometry == Line((50.0, 0.0, 0.0), (60.0, 10.0, 0.0))
    # Everything stored behind that record is read.
    assert entities[403].geometry == Line((60.0, 10.0, 0.0), (70.0, 10.0, 0.0))
    for entity_id, block_id, tag in ((404, -5, "PART NAME"), (405, -60, "ITEM")):
        definition = entities[entity_id]
        assert definition.block_id == block_id
        assert isinstance(definition.geometry, AttributeDefinition)
        assert definition.geometry.tag.value == tag
        assert definition.geometry.text.contents == tag
    assert [space.id for space in doc.spaces] == [-7, -8]
    assert [e.id for e in doc.entities_in_space(-8)] == [406]
    # The viewport class is not decoded and has no cached display records.
    unsupported = [d for d in doc.report.diagnostics if d.code == "unsupported_entity"]
    assert [(d.record_id, d.type_id) for d in unsupported] == [(407, VIEWPORT)]
    assert doc.report.unsupported_entity_count == 1
    with raw.open(DATA / f"polyline3d-{major}.cfb") as container:
        headers = container.record_headers("/*BlockStg/*GBlock")
    assert headers.framing_complete and headers.stop_reason is None
    record = next(r for r in headers.records if r.id_raw == 402)
    assert (record.object_schema, record.properties_present, record.schema) == (100, False, 0x0064)
    assert record.property_groups == ()


def test_strict_reading_stays_incomplete_and_world_and_svg_draw_the_xy_chain():
    path = DATA / "polyline3d-16.cfb"
    with pytest.raises(ezexb.IncompleteReadError) as caught:
        ezexb.read(path)
    codes = {d.code for d in caught.value.report.diagnostics}
    assert {"unsupported_entity", "nonplanar_polyline_3d"} <= codes
    scene = ezexb.read_world(path, -7, strict=False)
    for entity_id, vertices in ((400, PLANAR), (401, LIFTED)):
        instance = next(i for i in scene.instances if i.entity_id == entity_id)
        assert isinstance(instance.geometry, WorldPolyline)
        assert not instance.geometry.closed
        chain = [(s.curve.start, s.curve.end) for s in instance.geometry.segments]
        flat = [(x, y, 0.0) for x, y, _z in vertices]
        assert chain == list(zip(flat, flat[1:]))
        assert not any(d.record_id == entity_id for d in scene.diagnostics)
    preview = ezexb.svg_preview(path, -7, strict=False)
    plain = ezexb.svg_preview(DATA / "document-10.cfb", -7)
    # Two and three polyline segments and the two lines around the bare record.
    assert preview.rendered_curve_count == plain.rendered_curve_count + 7


def test_cli_reads_polyline_3d_as_json():
    result = subprocess.run(
        [
            sys.executable,
            "-m",
            "ezexb",
            "read",
            str(DATA / "polyline3d-18.cfb"),
            "--partial",
            "--json",
        ],
        capture_output=True,
        text=True,
        check=True,
    )
    document = json.loads(result.stdout)
    geometry = {e["id"]: e["geometry"] for e in document["entities"]}
    assert geometry[401]["kind"] == "Polyline3D"
    assert geometry[401]["vertices"] == [list(vertex) for vertex in LIFTED]
    assert geometry[401]["tail_raw"] == 0
    assert geometry[402]["kind"] == "Line"
