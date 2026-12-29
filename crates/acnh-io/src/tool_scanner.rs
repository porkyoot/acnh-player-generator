//! Scanner for `Tool/` (including customizable `Re/Body` and `Re/Fabric` variants) and `Umbrella/`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use acnh_core::{AssetKind, Category, VariantItem};

use crate::path_naming::{
    GroupKey, VariantInsert, collect_nin_dirs, first_dae_filename, push_variant_bucket,
    second_segment,
};
use crate::thumbnail::find_primary_albedo_png;

struct ToolBaseDir {
    subtype: String,
    rel_dir: String,
    dae_file: String,
}

struct ToolReDir {
    parent_key: String,
    subtype: String,
    rel_dir: String,
}

/// Scans `Tool/` and `Umbrella/` into `buckets`, pairing `Re/{Body,Fabric}` textures to base `.dae`s.
pub(crate) fn scan_handheld_categories(
    dump_root: &Path,
    buckets: &mut BTreeMap<GroupKey, Vec<VariantItem>>,
) {
    let (base_by_parent, re_entries) = collect_tool_dirs(dump_root);
    emit_tool_variants(base_by_parent, re_entries, buckets);
    collect_nin_dirs(dump_root, "Umbrella", |dir, rel| {
        if let Some(dae) = first_dae_filename(dir) {
            push_variant_bucket(
                buckets,
                VariantInsert {
                    category: Category::Handheld,
                    subtype: "Umbrella",
                    rel_dir: rel,
                    dae_file: Some(dae),
                    kind: AssetKind::StandaloneMesh,
                },
            );
        }
    });
}

fn collect_tool_dirs(dump_root: &Path) -> (BTreeMap<String, ToolBaseDir>, Vec<ToolReDir>) {
    let mut base_by_parent: BTreeMap<String, ToolBaseDir> = BTreeMap::new();
    let mut re_entries: Vec<ToolReDir> = Vec::new();
    collect_nin_dirs(dump_root, "Tool", |dir, rel| {
        let subtype = second_segment(rel);
        if subtype == "Animation" || subtype == "Plt" {
            return;
        }
        if let Some(parent_key) = tool_re_parent(rel) {
            if find_primary_albedo_png(dir).is_some() {
                re_entries.push(ToolReDir {
                    parent_key: parent_key.to_owned(),
                    subtype: subtype.to_owned(),
                    rel_dir: rel.to_owned(),
                });
            }
        } else if let Some(dae_file) = first_dae_filename(dir)
            && let Some(parent_key) = rel_parent_dir(rel)
        {
            base_by_parent.insert(
                parent_key.to_owned(),
                ToolBaseDir {
                    subtype: subtype.to_owned(),
                    rel_dir: rel.to_owned(),
                    dae_file,
                },
            );
        }
    });
    (base_by_parent, re_entries)
}

fn emit_tool_variants(
    base_by_parent: BTreeMap<String, ToolBaseDir>,
    re_entries: Vec<ToolReDir>,
    buckets: &mut BTreeMap<GroupKey, Vec<VariantItem>>,
) {
    let mut parents_with_re: BTreeSet<String> = BTreeSet::new();
    for entry in re_entries {
        if let Some(base) = base_by_parent.get(&entry.parent_key) {
            parents_with_re.insert(entry.parent_key);
            push_variant_bucket(
                buckets,
                VariantInsert {
                    category: Category::Handheld,
                    subtype: &entry.subtype,
                    rel_dir: &entry.rel_dir,
                    dae_file: None,
                    kind: AssetKind::PairedHandheld {
                        base_mesh_dir: base.rel_dir.clone(),
                    },
                },
            );
        }
    }
    for (parent_key, base) in base_by_parent {
        if !parents_with_re.contains(&parent_key) {
            push_variant_bucket(
                buckets,
                VariantInsert {
                    category: Category::Handheld,
                    subtype: &base.subtype,
                    rel_dir: &base.rel_dir,
                    dae_file: Some(base.dae_file),
                    kind: AssetKind::StandaloneMesh,
                },
            );
        }
    }
}

fn tool_re_parent(rel: &str) -> Option<&str> {
    let (parent, _) = rel.split_once("/Re/")?;
    (!parent.is_empty()).then_some(parent)
}

fn rel_parent_dir(rel: &str) -> Option<&str> {
    let (parent, _) = rel.rsplit_once('/')?;
    (!parent.is_empty()).then_some(parent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_re_parent_extracts_base_folder_for_two_and_three_level_tools() {
        assert_eq!(
            tool_re_parent("Tool/Net/Star/Re/Body/ToolNetStarReBody0.Nin_NX_NVN"),
            Some("Tool/Net/Star")
        );
        assert_eq!(
            tool_re_parent("Tool/Lantern/Re/Body/ToolLanternReBody0.Nin_NX_NVN"),
            Some("Tool/Lantern")
        );
        assert_eq!(tool_re_parent("Tool/Net/Star/ToolNetStar.Nin_NX_NVN"), None);
        assert_eq!(
            rel_parent_dir("Tool/Net/Star/ToolNetStar.Nin_NX_NVN"),
            Some("Tool/Net/Star")
        );
    }
}
