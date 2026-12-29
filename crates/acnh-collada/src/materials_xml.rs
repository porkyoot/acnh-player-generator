//! COLLADA `<library_images>`, `<library_effects>`, and `<library_materials>` parser.

use std::collections::BTreeMap;

use roxmltree::Node;

use crate::types::{MaterialChannel, WrapMode};

/// Extracts all materials and their diffuse/normal/mix texture filenames from `root`.
#[must_use]
pub fn parse_materials(root: Node<'_, '_>) -> BTreeMap<String, MaterialChannel> {
    let images = collect_images(root);
    let effects = collect_effects(root, &images);
    let mut materials = BTreeMap::new();

    for lib in root
        .children()
        .filter(|n| n.has_tag_name("library_materials"))
    {
        for mat in lib.children().filter(|n| n.has_tag_name("material")) {
            let Some(id) = mat.attribute("id").or_else(|| mat.attribute("name")) else {
                continue;
            };
            let effect_id = mat
                .children()
                .find(|n| n.has_tag_name("instance_effect"))
                .and_then(|ie| ie.attribute("url"))
                .map(|u| u.trim_start_matches('#'));
            let channel = effect_id
                .and_then(|eid| effects.get(eid).cloned())
                .unwrap_or_default();
            materials.insert(id.to_owned(), channel);
            if let Some(name) = mat.attribute("name")
                && name != id
            {
                materials.insert(name.to_owned(), materials[id].clone());
            }
        }
    }
    materials
}

fn collect_images(root: Node<'_, '_>) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for lib in root.children().filter(|n| n.has_tag_name("library_images")) {
        for img in lib.children().filter(|n| n.has_tag_name("image")) {
            let Some(id) = img.attribute("id") else {
                continue;
            };
            let file = img
                .children()
                .find(|n| n.has_tag_name("init_from"))
                .and_then(|n| n.text())
                .map(str::trim);
            if let Some(filename) = file
                && !filename.is_empty()
            {
                map.insert(id.to_owned(), filename.to_owned());
            }
        }
    }
    map
}

#[derive(Default)]
struct SamplerDef {
    source_sid: String,
    wrap_s: WrapMode,
    wrap_t: WrapMode,
}

struct EffectLookups<'a> {
    images: &'a BTreeMap<String, String>,
    surfaces: BTreeMap<String, String>,
    samplers: BTreeMap<String, SamplerDef>,
}

struct ResolvedSlot {
    file: String,
    wrap_s: WrapMode,
    wrap_t: WrapMode,
}

fn collect_effects(
    root: Node<'_, '_>,
    images: &BTreeMap<String, String>,
) -> BTreeMap<String, MaterialChannel> {
    let mut out = BTreeMap::new();
    for lib in root
        .children()
        .filter(|n| n.has_tag_name("library_effects"))
    {
        for eff in lib.children().filter(|n| n.has_tag_name("effect")) {
            if let Some(id) = eff.attribute("id") {
                out.insert(id.to_owned(), parse_single_effect(eff, images));
            }
        }
    }
    out
}

fn parse_single_effect(eff: Node<'_, '_>, images: &BTreeMap<String, String>) -> MaterialChannel {
    let mut surfaces = BTreeMap::new();
    let mut samplers = BTreeMap::new();

    for param in eff.descendants().filter(|n| n.has_tag_name("newparam")) {
        let Some(sid) = param.attribute("sid") else {
            continue;
        };
        if let Some(surf) = param.children().find(|n| n.has_tag_name("surface"))
            && let Some(img_id) = surf
                .children()
                .find(|n| n.has_tag_name("init_from"))
                .and_then(|n| n.text())
        {
            surfaces.insert(sid.to_owned(), img_id.trim().to_owned());
        }
        if let Some(samp) = param.children().find(|n| n.has_tag_name("sampler2D")) {
            samplers.insert(sid.to_owned(), parse_sampler_node(samp));
        }
    }

    let lookups = EffectLookups {
        images,
        surfaces,
        samplers,
    };
    let diffuse = resolve_effect_slot(eff, "diffuse", &lookups);
    let normal = resolve_effect_slot(eff, "bump", &lookups);
    let mix = resolve_effect_slot(eff, "specular", &lookups);

    let wrap_s = diffuse.as_ref().map_or(WrapMode::Repeat, |s| s.wrap_s);
    let wrap_t = diffuse.as_ref().map_or(WrapMode::Repeat, |s| s.wrap_t);

    MaterialChannel {
        diffuse_image: diffuse.map(|slot| slot.file),
        normal_image: normal.map(|slot| slot.file),
        mix_image: mix.map(|slot| slot.file),
        wrap_s,
        wrap_t,
    }
}

fn resolve_effect_slot(
    eff: Node<'_, '_>,
    slot_tag: &str,
    lookups: &EffectLookups<'_>,
) -> Option<ResolvedSlot> {
    let slot = eff.descendants().find(|n| n.has_tag_name(slot_tag))?;
    let tex = slot.descendants().find(|n| n.has_tag_name("texture"))?;
    let samp_ref = tex.attribute("texture")?;
    if let Some(samp) = lookups.samplers.get(samp_ref) {
        let img_id = lookups
            .surfaces
            .get(&samp.source_sid)
            .map_or(samp.source_sid.as_str(), String::as_str);
        let file = lookups.images.get(img_id)?.clone();
        Some(ResolvedSlot {
            file,
            wrap_s: samp.wrap_s,
            wrap_t: samp.wrap_t,
        })
    } else {
        let file = lookups.images.get(samp_ref)?.clone();
        Some(ResolvedSlot {
            file,
            wrap_s: WrapMode::Repeat,
            wrap_t: WrapMode::Repeat,
        })
    }
}

fn parse_sampler_node(samp: Node<'_, '_>) -> SamplerDef {
    let source_sid = samp
        .children()
        .find(|n| n.has_tag_name("source"))
        .and_then(|n| n.text())
        .map_or_else(String::new, |s| s.trim().to_owned());
    let wrap_s = samp
        .children()
        .find(|n| n.has_tag_name("wrap_s"))
        .and_then(|n| n.text())
        .map_or(WrapMode::Repeat, WrapMode::from_collada);
    let wrap_t = samp
        .children()
        .find(|n| n.has_tag_name("wrap_t"))
        .and_then(|n| n.text())
        .map_or(WrapMode::Repeat, WrapMode::from_collada);
    SamplerDef {
        source_sid,
        wrap_s,
        wrap_t,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use roxmltree::Document;

    #[test]
    fn parse_materials_resolves_diffuse_normal_and_mix_channels() {
        let xml = concat!(
            "<COLLADA>",
            "<library_images>",
            "<image id=\"a\"><init_from>a_Alb.png</init_from></image>",
            "<image id=\"n\"><init_from>a_Nrm.png</init_from></image>",
            "<image id=\"m\"><init_from>a_Mix.png</init_from></image>",
            "</library_images>",
            "<library_materials><material id=\"mat1\" name=\"mat1_alias\"><instance_effect url=\"#e1\"/></material></library_materials>",
            "<library_effects><effect id=\"e1\"><profile_COMMON>",
            "<newparam sid=\"s1\"><surface><init_from>a</init_from></surface></newparam>",
            "<newparam sid=\"p1\"><sampler2D><source>s1</source><wrap_s>MIRROR</wrap_s></sampler2D></newparam>",
            "<technique><phong>",
            "<diffuse><texture texture=\"p1\"/></diffuse>",
            "<bump><texture texture=\"n\"/></bump>",
            "<specular><texture texture=\"m\"/></specular>",
            "</phong></technique></profile_COMMON></effect></library_effects></COLLADA>"
        );
        let doc = Document::parse(xml);
        assert!(doc.is_ok());
        if let Ok(d) = doc {
            let mats = parse_materials(d.root_element());
            assert_eq!(mats.len(), 2);
            assert!(mats.contains_key("mat1_alias"));
            let ch = mats.get("mat1");
            assert!(ch.is_some());
            if let Some(c) = ch {
                assert_eq!(c.diffuse_image.as_deref(), Some("a_Alb.png"));
                assert_eq!(c.normal_image.as_deref(), Some("a_Nrm.png"));
                assert_eq!(c.mix_image.as_deref(), Some("a_Mix.png"));
                assert_eq!(c.wrap_s, WrapMode::MirroredRepeat);
            }
        }
    }
}
