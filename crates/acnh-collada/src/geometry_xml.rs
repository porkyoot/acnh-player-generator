//! COLLADA `<library_geometries>` triangle mesh extractor.

use std::collections::BTreeMap;

use roxmltree::Node;

use crate::math_parse::{parse_f32_list, parse_usize_list};
use crate::skin_xml::SkinWeightTable;
use crate::types::{ColladaError, ParsedSubMesh};
use crate::vertex_reader::{FloatSource, InputLayout, assemble_vertex};

/// Extracts all triangle sub-meshes from `<library_geometries>` and attaches skin weights.
///
/// # Errors
///
/// Returns [`ColladaError`] if vertex float arrays or `<p>` index lists are malformed.
pub fn parse_geometries(
    root: Node<'_, '_>,
    skin_map: &SkinWeightTable,
) -> Result<Vec<ParsedSubMesh>, ColladaError> {
    let mut meshes = Vec::new();
    for lib in root
        .children()
        .filter(|n| n.has_tag_name("library_geometries"))
    {
        for geo in lib.children().filter(|n| n.has_tag_name("geometry")) {
            parse_single_geometry(geo, skin_map, &mut meshes)?;
        }
    }
    Ok(meshes)
}

struct GeometryContext<'a> {
    geo_name: &'a str,
    sources: BTreeMap<String, FloatSource>,
    vertices_map: BTreeMap<String, String>,
    skin_weights: Option<&'a [([u16; 4], [f32; 4])]>,
}

fn parse_single_geometry(
    geo: Node<'_, '_>,
    skin_map: &SkinWeightTable,
    out: &mut Vec<ParsedSubMesh>,
) -> Result<(), ColladaError> {
    let geo_id = geo.attribute("id").unwrap_or("");
    let geo_name = geo.attribute("name").unwrap_or(geo_id);
    let Some(mesh) = geo.children().find(|n| n.has_tag_name("mesh")) else {
        return Ok(());
    };

    let ctx = GeometryContext {
        geo_name,
        sources: collect_mesh_sources(mesh)?,
        vertices_map: resolve_vertices_position_id(mesh),
        skin_weights: skin_map.get(geo_id).map(Vec::as_slice),
    };

    for tri in mesh.children().filter(|n| n.has_tag_name("triangles")) {
        if let Some(sub) = build_triangle_submesh(tri, &ctx)? {
            out.push(sub);
        }
    }
    Ok(())
}

fn collect_mesh_sources(mesh: Node<'_, '_>) -> Result<BTreeMap<String, FloatSource>, ColladaError> {
    let mut map = BTreeMap::new();
    for src in mesh.children().filter(|n| n.has_tag_name("source")) {
        let Some(id) = src.attribute("id") else {
            continue;
        };
        let Some(fa) = src.children().find(|n| n.has_tag_name("float_array")) else {
            continue;
        };
        let data = parse_f32_list(fa.text().unwrap_or(""))?;
        let stride = src
            .descendants()
            .find(|n| n.has_tag_name("accessor"))
            .and_then(|a| a.attribute("stride"))
            .and_then(|s| s.parse::<usize>().ok());
        map.insert(id.to_owned(), FloatSource { data, stride });
    }
    Ok(map)
}

fn resolve_vertices_position_id(mesh: Node<'_, '_>) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for vtx in mesh.children().filter(|n| n.has_tag_name("vertices")) {
        let Some(vid) = vtx.attribute("id") else {
            continue;
        };
        if let Some(pos_src) = vtx
            .children()
            .find(|n| n.has_tag_name("input") && n.attribute("semantic") == Some("POSITION"))
            .and_then(|n| n.attribute("source"))
        {
            map.insert(vid.to_owned(), pos_src.trim_start_matches('#').to_owned());
        }
    }
    map
}

fn build_triangle_submesh(
    tri: Node<'_, '_>,
    ctx: &GeometryContext<'_>,
) -> Result<Option<ParsedSubMesh>, ColladaError> {
    let layout = parse_triangle_inputs(tri, &ctx.sources, &ctx.vertices_map);
    if layout.pos.is_none() {
        return Ok(None);
    }
    let Some(p_text) = tri
        .children()
        .find(|n| n.has_tag_name("p"))
        .and_then(|n| n.text())
    else {
        return Ok(None);
    };
    let raw_idx = parse_usize_list(p_text)?;
    if layout.stride == 0 || raw_idx.len() < layout.stride * 3 {
        return Ok(None);
    }

    let (vertices, mut indices) = dedup_triangle_tuples(&raw_idx, &layout, ctx.skin_weights);
    let rem = indices.len() % 3;
    if rem != 0 {
        indices.truncate(indices.len() - rem);
    }
    let material_name = tri.attribute("material").unwrap_or("default").to_owned();
    Ok(Some(ParsedSubMesh {
        name: ctx.geo_name.to_owned(),
        material_name,
        vertices,
        indices,
    }))
}

fn dedup_triangle_tuples(
    raw_idx: &[usize],
    layout: &InputLayout<'_>,
    skin_weights: Option<&[([u16; 4], [f32; 4])]>,
) -> (Vec<crate::types::Vertex>, Vec<u32>) {
    let Some((pos_offset, pos_src)) = layout.pos else {
        return (Vec::new(), Vec::new());
    };
    let mut dedup: BTreeMap<[usize; 4], u32> = BTreeMap::new();
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for tuple in raw_idx.chunks_exact(layout.stride) {
        let key = [
            tuple[pos_offset],
            layout.nrm.map_or(0, |(off, _)| tuple[off]),
            layout.uv0.map_or(0, |(off, _)| tuple[off]),
            layout.col.map_or(0, |(off, _)| tuple[off]),
        ];
        let idx = if let Some(&existing) = dedup.get(&key) {
            existing
        } else {
            let Ok(next_idx) = u32::try_from(vertices.len()) else {
                break;
            };
            vertices.push(assemble_vertex(key, pos_src, layout, skin_weights));
            dedup.insert(key, next_idx);
            next_idx
        };
        indices.push(idx);
    }
    (vertices, indices)
}

fn parse_triangle_inputs<'a>(
    tri: Node<'_, '_>,
    sources: &'a BTreeMap<String, FloatSource>,
    vertices_map: &BTreeMap<String, String>,
) -> InputLayout<'a> {
    let mut layout = InputLayout::default();
    for inp in tri.children().filter(|n| n.has_tag_name("input")) {
        let offset = inp
            .attribute("offset")
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0);
        layout.stride = layout.stride.max(offset + 1);
        let src_ref = inp
            .attribute("source")
            .unwrap_or("")
            .trim_start_matches('#');
        match inp.attribute("semantic").unwrap_or("") {
            "VERTEX" => {
                let resolved = vertices_map.get(src_ref).map_or(src_ref, String::as_str);
                layout.pos = sources.get(resolved).map(|s| (offset, s));
            }
            "POSITION" => layout.pos = sources.get(src_ref).map(|s| (offset, s)),
            "NORMAL" => layout.nrm = sources.get(src_ref).map(|s| (offset, s)),
            "TEXCOORD" if inp.attribute("set").unwrap_or("0") == "0" => {
                layout.uv0 = sources.get(src_ref).map(|s| (offset, s));
            }
            "COLOR" if inp.attribute("set").unwrap_or("0") == "0" => {
                layout.col = sources.get(src_ref).map(|s| (offset, s));
            }
            _ => {}
        }
    }
    layout
}

#[cfg(test)]
mod tests {
    use super::*;
    use roxmltree::Document;

    #[test]
    fn parse_geometries_deduplicates_vertices_and_reads_rgb_colors() -> Result<(), ColladaError> {
        let xml = concat!(
            "<COLLADA><library_geometries><geometry id=\"g\" name=\"Colored\"><mesh>",
            "<source id=\"p\"><float_array count=\"9\">0 0 0 1 0 0 0 1 0</float_array></source>",
            "<source id=\"n\"><float_array count=\"3\">0 0 1</float_array></source>",
            "<source id=\"u0\"><float_array count=\"2\">0.5 0.25</float_array></source>",
            "<source id=\"u1\"><float_array count=\"2\">0.9 0.9</float_array></source>",
            "<source id=\"c\"><float_array count=\"9\">1 0 0 0 1 0 0 0 1</float_array>",
            "<technique_common><accessor stride=\"3\"/></technique_common></source>",
            "<source id=\"c1\"><float_array count=\"3\">0 0 0</float_array></source>",
            "<vertices id=\"v\"><extra/><input semantic=\"NORMAL\" source=\"#n\"/>",
            "<input semantic=\"POSITION\" source=\"#p\"/></vertices>",
            "<triangles material=\"m_short\" count=\"1\">",
            "<input semantic=\"VERTEX\" source=\"#v\" offset=\"0\"/>",
            "<input semantic=\"COLOR\" source=\"#c\" offset=\"1\"/><p>0 0 1 1 2</p></triangles>",
            "<triangles material=\"m_no_inp\" count=\"1\"><p>0 1 2</p></triangles>",
            "<triangles material=\"m1\" count=\"2\">",
            "<input semantic=\"VERTEX\" source=\"#v\" offset=\"0\"/>",
            "<input semantic=\"COLOR\" source=\"#c\" offset=\"1\" set=\"0\"/>",
            "<input semantic=\"COLOR\" source=\"#c1\" offset=\"1\" set=\"1\"/>",
            "<p>0 0 1 1 2 2 0 0 2 2 1 1 0 0</p>",
            "</triangles>",
            "<triangles material=\"m2\" count=\"1\">",
            "<input semantic=\"POSITION\" source=\"#p\" offset=\"0\"/>",
            "<input semantic=\"NORMAL\" source=\"#n\" offset=\"1\"/>",
            "<input semantic=\"TEXCOORD\" source=\"#u0\" offset=\"2\" set=\"0\"/>",
            "<input semantic=\"TEXCOORD\" source=\"#u1\" offset=\"2\" set=\"1\"/>",
            "<p>0 0 0 1 0 0 2 0 0</p></triangles>",
            "</mesh></geometry></library_geometries></COLLADA>"
        );
        let doc = Document::parse(xml).map_err(|e| ColladaError::XmlParse(e.to_string()))?;
        let meshes = parse_geometries(doc.root_element(), &BTreeMap::new())?;
        assert_eq!(meshes.len(), 2);
        assert_eq!(meshes[0].vertices.len(), 3);
        assert_eq!(meshes[0].indices.len(), 6);
        assert_eq!(meshes[0].vertices[1].position, [1.0, 0.0, 0.0]);
        assert_eq!(meshes[0].vertices[0].color, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(meshes[1].vertices[0].normal, [0.0, 0.0, 1.0]);
        assert!((meshes[1].vertices[0].uv[0] - 0.5).abs() < 1e-6);
        Ok(())
    }
}
