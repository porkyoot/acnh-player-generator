//! Path stem, segment, directory walk, and `.dae` file loader helpers for `ACNH2.0`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use acnh_collada::{ParsedDae, WearablePart, parse_dae};
use acnh_core::{
    Category, ItemGroup, TransformTweak, VariantItem, calibrated_anchor, split_variant_stem,
};
use walkdir::WalkDir;

use crate::types::IoError;

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct GroupKey {
    pub category: Category,
    pub subtype: String,
    pub group_id: String,
}

#[derive(Clone, Copy)]
pub(crate) struct PartPlacement<'a> {
    pub category: Category,
    pub subtype: &'a str,
    pub tweak: TransformTweak,
}

pub(crate) fn finalize_groups(buckets: BTreeMap<GroupKey, Vec<VariantItem>>) -> Vec<ItemGroup> {
    buckets
        .into_iter()
        .map(|(key, mut variants)| {
            variants.sort_by(|a, b| a.id.cmp(&b.id));
            let title = humanize_group_title(&key.group_id, &key.subtype);
            ItemGroup {
                group_id: key.group_id,
                title,
                category: key.category,
                subtype: key.subtype,
                variants,
            }
        })
        .collect()
}

pub(crate) fn load_dir_part(
    dump_root: &Path,
    rel_dir: &str,
    slot_prefix: &str,
    placement: PartPlacement<'_>,
) -> Result<Option<WearablePart>, IoError> {
    let dir = dump_root.join(rel_dir);
    let Some(dae_path) = find_dae_in_dir(&dir) else {
        return Ok(None);
    };
    let dae = read_and_parse_dae(&dae_path)?;
    Ok(Some(WearablePart {
        slot_prefix: String::from(slot_prefix),
        dae,
        anchor: calibrated_anchor(placement.category, placement.subtype),
        tweak: placement.tweak,
    }))
}

pub(crate) fn read_and_parse_dae(path: &Path) -> Result<ParsedDae, IoError> {
    let xml = fs::read_to_string(path).map_err(|e| IoError::Disk {
        path: path.display().to_string(),
        reason: e.to_string(),
    })?;
    Ok(parse_dae(&xml)?)
}

pub(crate) fn find_dae_in_dir(dir: &Path) -> Option<PathBuf> {
    first_dae_filename(dir).map(|name| dir.join(name))
}

pub(crate) fn collect_dae_stems(dump_root: &Path, rel_sub: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let target = dump_root.join(rel_sub);
    if !target.is_dir() {
        return map;
    }
    for entry in WalkDir::new(&target).into_iter().filter_map(Result::ok) {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("dae")
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
            && let Some(parent) = path.parent()
            && let Ok(rel) = parent.strip_prefix(dump_root)
        {
            map.insert(stem.to_owned(), rel_to_slash(rel));
        }
    }
    map
}

pub(crate) fn collect_nin_dirs<F: FnMut(&Path, &str)>(dump_root: &Path, sub: &str, mut on_dir: F) {
    let base = dump_root.join(sub);
    if !base.is_dir() {
        return;
    }
    for entry in WalkDir::new(&base).into_iter().filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir()
            && path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with(".Nin_NX_NVN"))
            && let Ok(rel_path) = path.strip_prefix(dump_root)
        {
            on_dir(path, &rel_to_slash(rel_path));
        }
    }
}

fn humanize_group_title(group_id: &str, subtype: &str) -> String {
    for prefix in [
        "TopsTexTop",
        "TopsTex",
        "BottomsTex",
        "SocksTex",
        "Player",
        "Accessory",
        "Cap",
        "Shoes",
        "Bag",
        "Tool",
        "Umbrella",
    ] {
        if let Some(rest) = group_id.strip_prefix(prefix) {
            let trimmed = rest.strip_prefix(subtype).unwrap_or(rest);
            if !trimmed.is_empty() {
                return trimmed.to_owned();
            }
        }
    }
    group_id.to_owned()
}

pub(crate) fn first_dae_filename(dir: &Path) -> Option<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|s| {
            Path::new(s)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("dae"))
        })
        .collect();
    names.sort();
    names
        .iter()
        .find(|n| n.eq_ignore_ascii_case("Main.dae"))
        .cloned()
        .or_else(|| names.into_iter().next())
}

fn resolve_group_and_variant_label<'a>(stem: &'a str, rel_dir: &'a str) -> (&'a str, &'a str) {
    let (base, label) = split_variant_stem(stem);
    if label != "default" {
        let clean_base = base
            .strip_suffix("ReBody")
            .or_else(|| base.strip_suffix("ReFabric"))
            .filter(|s| !s.is_empty())
            .unwrap_or(base);
        return (clean_base, label);
    }
    let segs: Vec<&str> = rel_dir.split('/').collect();
    if let Some(&leaf) = (segs.len() >= 5).then(|| &segs[segs.len() - 2])
        && let Some(stripped) = stem.strip_suffix(leaf)
        && !stripped.is_empty()
    {
        return (stripped, leaf);
    }
    (base, label)
}

pub(crate) struct VariantInsert<'a> {
    pub category: Category,
    pub subtype: &'a str,
    pub rel_dir: &'a str,
    pub dae_file: Option<String>,
    pub kind: acnh_core::AssetKind,
}

pub(crate) fn push_variant_bucket(
    buckets: &mut BTreeMap<GroupKey, Vec<VariantItem>>,
    ins: VariantInsert<'_>,
) {
    let stem = nin_stem(ins.rel_dir);
    let (base, var_label) = if matches!(ins.category, Category::Hair | Category::Body) {
        (stem, "default")
    } else {
        resolve_group_and_variant_label(stem, ins.rel_dir)
    };
    let key = GroupKey {
        category: ins.category,
        subtype: ins.subtype.to_owned(),
        group_id: base.to_owned(),
    };
    buckets.entry(key).or_default().push(VariantItem {
        id: stem.to_owned(),
        variant_key: var_label.to_owned(),
        rel_dir: ins.rel_dir.to_owned(),
        dae_file: ins.dae_file,
        kind: ins.kind,
    });
}

pub(crate) fn nin_stem(rel: &str) -> &str {
    let last = rel.rsplit('/').next().unwrap_or(rel);
    last.strip_suffix(".Nin_NX_NVN").unwrap_or(last)
}

pub(crate) fn second_segment(rel: &str) -> &str {
    rel.split('/').nth(1).unwrap_or("General")
}

pub(crate) fn third_or_second_segment(rel: &str) -> &str {
    let mut it = rel.split('/');
    let _first = it.next();
    let second = it.next().unwrap_or("General");
    if second == "Tex" {
        it.next().unwrap_or(second)
    } else {
        second
    }
}

fn rel_to_slash(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_and_segment_extractors_normalize_acnh_paths() {
        assert_eq!(humanize_group_title("CapHatAcorn", "Hat"), "Acorn");
        assert_eq!(humanize_group_title("CustomName", "Hat"), "CustomName");
        assert_eq!(
            nin_stem("Cap/Hat/Acorn/CapHatAcorn0.Nin_NX_NVN"),
            "CapHatAcorn0"
        );
        assert_eq!(second_segment("Shoes/Sandal/Zori"), "Sandal");
        assert_eq!(third_or_second_segment("Tops/Tex/Onepiece/A"), "Onepiece");
        assert_eq!(third_or_second_segment("Tops/Direct"), "Direct");
        assert_eq!(rel_to_slash(Path::new("a/b/c")), "a/b/c");
        assert_eq!(
            collect_dae_stems(Path::new("/nonexistent"), "Tops").len(),
            0
        );
    }
}
