use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use regex::Regex;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CaseTransform {
    None,
    Lower,
    Upper,
    Title,
}

impl CaseTransform {
    pub fn label(&self) -> &'static str {
        match self {
            CaseTransform::None => "Ponechat (Leave as is)",
            CaseTransform::Lower => "malá písmena (lowercase)",
            CaseTransform::Upper => "VELKÁ PÍSMENA (UPPERCASE)",
            CaseTransform::Title => "První Velká (Title Case)",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExtTransform {
    Keep,
    Lower,
    Upper,
}

impl ExtTransform {
    pub fn label(&self) -> &'static str {
        match self {
            ExtTransform::Keep => "Ponechat (Keep)",
            ExtTransform::Lower => ".ext (lowercase)",
            ExtTransform::Upper => ".EXT (UPPERCASE)",
        }
    }
}

#[derive(Clone, Debug)]
pub struct RenamePreview {
    pub original_name: String,
    pub new_name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub has_change: bool,
    pub has_collision: bool,
}

#[derive(Clone, Debug)]
pub struct MultiRenameConfig {
    pub find_pattern: String,
    pub replace_pattern: String,
    pub use_regex: bool,
    pub case_sensitive: bool,
    pub counter_start: u32,
    pub counter_step: u32,
    pub counter_digits: usize,
    pub case_transform: CaseTransform,
    pub ext_transform: ExtTransform,
}

impl Default for MultiRenameConfig {
    fn default() -> Self {
        Self {
            find_pattern: String::new(),
            replace_pattern: String::new(),
            use_regex: false,
            case_sensitive: false,
            counter_start: 1,
            counter_step: 1,
            counter_digits: 2,
            case_transform: CaseTransform::None,
            ext_transform: ExtTransform::Keep,
        }
    }
}

pub fn compute_rename_previews(
    items: &[(PathBuf, String, bool)],
    config: &MultiRenameConfig,
) -> Vec<RenamePreview> {
    let mut results = Vec::with_capacity(items.len());
    let mut seen_names = HashSet::new();

    let compiled_regex = if config.use_regex && !config.find_pattern.is_empty() {
        let pattern = if config.case_sensitive {
            config.find_pattern.clone()
        } else {
            format!("(?i){}", config.find_pattern)
        };
        Regex::new(&pattern).ok()
    } else {
        None
    };

    let mut current_counter = config.counter_start;

    for (idx, (path, orig_name, is_dir)) in items.iter().enumerate() {
        let (stem, ext) = split_stem_ext(orig_name, *is_dir);

        let counter_str = format!("{:0width$}", current_counter, width = config.counter_digits);

        // 1. Process stem with find & replace
        let mut new_stem = if config.find_pattern.is_empty() {
            if config.replace_pattern.is_empty() {
                stem.to_string()
            } else {
                expand_placeholders(&config.replace_pattern, stem, ext, &counter_str, idx + 1)
            }
        } else if let Some(ref re) = compiled_regex {
            let replaced_tmpl = expand_placeholders(&config.replace_pattern, stem, ext, &counter_str, idx + 1);
            re.replace_all(stem, replaced_tmpl.as_str()).to_string()
        } else {
            let expanded_replace = expand_placeholders(&config.replace_pattern, stem, ext, &counter_str, idx + 1);
            if config.case_sensitive {
                stem.replace(&config.find_pattern, &expanded_replace)
            } else {
                replace_case_insensitive(stem, &config.find_pattern, &expanded_replace)
            }
        };

        // 2. Apply case transformation to stem
        new_stem = match config.case_transform {
            CaseTransform::None => new_stem,
            CaseTransform::Lower => new_stem.to_lowercase(),
            CaseTransform::Upper => new_stem.to_uppercase(),
            CaseTransform::Title => to_title_case(&new_stem),
        };

        // 3. Apply extension transformation
        let new_ext = match config.ext_transform {
            ExtTransform::Keep => ext.to_string(),
            ExtTransform::Lower => ext.to_lowercase(),
            ExtTransform::Upper => ext.to_uppercase(),
        };

        let new_name = if new_ext.is_empty() {
            new_stem
        } else {
            format!("{}.{}", new_stem, new_ext)
        };

        let has_change = &new_name != orig_name;
        let is_duplicate = seen_names.contains(&new_name.to_lowercase());
        seen_names.insert(new_name.to_lowercase());

        results.push(RenamePreview {
            original_name: orig_name.clone(),
            new_name,
            path: path.clone(),
            is_dir: *is_dir,
            has_change,
            has_collision: is_duplicate,
        });

        current_counter = current_counter.saturating_add(config.counter_step);
    }

    results
}

fn split_stem_ext(name: &str, is_dir: bool) -> (&str, &str) {
    if is_dir {
        return (name, "");
    }
    match name.rfind('.') {
        Some(dot_idx) if dot_idx > 0 && dot_idx < name.len() - 1 => {
            (&name[..dot_idx], &name[dot_idx + 1..])
        }
        _ => (name, ""),
    }
}

fn expand_placeholders(
    template: &str,
    orig_stem: &str,
    orig_ext: &str,
    counter_str: &str,
    _index_num: usize,
) -> String {
    template
        .replace("[N]", orig_stem)
        .replace("[n]", orig_stem)
        .replace("[E]", orig_ext)
        .replace("[e]", orig_ext)
        .replace("[C]", counter_str)
        .replace("[c]", counter_str)
}

fn replace_case_insensitive(haystack: &str, needle: &str, replacement: &str) -> String {
    let lower_h = haystack.to_lowercase();
    let lower_n = needle.to_lowercase();

    let mut result = String::new();
    let mut last_idx = 0;

    for (start_idx, _) in lower_h.match_indices(&lower_n) {
        result.push_str(&haystack[last_idx..start_idx]);
        result.push_str(replacement);
        last_idx = start_idx + needle.len();
    }
    result.push_str(&haystack[last_idx..]);
    result
}

fn to_title_case(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut capitalize_next = true;

    for c in s.chars() {
        if c.is_alphanumeric() {
            if capitalize_next {
                result.extend(c.to_uppercase());
                capitalize_next = false;
            } else {
                result.extend(c.to_lowercase());
            }
        } else {
            result.push(c);
            capitalize_next = true;
        }
    }
    result
}

pub fn execute_local_renames(previews: &[RenamePreview]) -> Result<usize, String> {
    let mut renamed_count = 0;

    // To prevent conflicts when A -> B and B -> C, rename to temp files first if needed
    // or perform direct rename
    for p in previews {
        if !p.has_change || p.has_collision {
            continue;
        }
        let target_path = p.path.with_file_name(&p.new_name);
        fs::rename(&p.path, &target_path)
            .map_err(|e| format!("Failed to rename '{}' to '{}': {}", p.original_name, p.new_name, e))?;
        renamed_count += 1;
    }

    Ok(renamed_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rename_counter_and_replace() {
        let items = vec![
            (PathBuf::from("/tmp/photo_a.jpg"), "photo_a.jpg".to_string(), false),
            (PathBuf::from("/tmp/photo_b.jpg"), "photo_b.jpg".to_string(), false),
        ];

        let config = MultiRenameConfig {
            find_pattern: "photo_".to_string(),
            replace_pattern: "vacation_[C]_".to_string(),
            counter_start: 1,
            counter_step: 1,
            counter_digits: 2,
            ..Default::default()
        };

        let previews = compute_rename_previews(&items, &config);
        assert_eq!(previews.len(), 2);
        assert_eq!(previews[0].new_name, "vacation_01_a.jpg");
        assert_eq!(previews[1].new_name, "vacation_02_b.jpg");
    }

    #[test]
    fn test_case_transform() {
        let items = vec![
            (PathBuf::from("/tmp/my_file.PNG"), "my_file.PNG".to_string(), false),
        ];

        let config = MultiRenameConfig {
            case_transform: CaseTransform::Upper,
            ext_transform: ExtTransform::Lower,
            ..Default::default()
        };

        let previews = compute_rename_previews(&items, &config);
        assert_eq!(previews[0].new_name, "MY_FILE.png");
    }

    #[test]
    fn test_regex_replace_and_case_sensitivity() {
        let items = vec![
            (PathBuf::from("/tmp/IMG_1234.jpg"), "IMG_1234.jpg".to_string(), false),
            (PathBuf::from("/tmp/img_5678.jpg"), "img_5678.jpg".to_string(), false),
        ];

        // Case-insensitive regex with capture group
        let cfg_ci = MultiRenameConfig {
            find_pattern: r"img_(\d+)".to_string(),
            replace_pattern: "shot_$1".to_string(),
            use_regex: true,
            case_sensitive: false,
            ..Default::default()
        };
        let previews_ci = compute_rename_previews(&items, &cfg_ci);
        assert_eq!(previews_ci[0].new_name, "shot_1234.jpg");
        assert_eq!(previews_ci[1].new_name, "shot_5678.jpg");

        // Case-sensitive regex only renames lowercase match
        let cfg_cs = MultiRenameConfig {
            case_sensitive: true,
            ..cfg_ci.clone()
        };
        let previews_cs = compute_rename_previews(&items, &cfg_cs);
        assert_eq!(previews_cs[0].new_name, "IMG_1234.jpg");
        assert!(!previews_cs[0].has_change);
        assert_eq!(previews_cs[1].new_name, "shot_5678.jpg");
        assert!(previews_cs[1].has_change);

        // Invalid regex does not panic and leaves names unchanged
        let cfg_invalid = MultiRenameConfig {
            find_pattern: "[unclosed".to_string(),
            replace_pattern: "x".to_string(),
            use_regex: true,
            ..Default::default()
        };
        let previews_invalid = compute_rename_previews(&items, &cfg_invalid);
        assert_eq!(previews_invalid[0].new_name, "IMG_1234.jpg");
    }

    #[test]
    fn test_placeholders_and_custom_counter() {
        let items = vec![
            (PathBuf::from("/tmp/doc.txt"), "doc.txt".to_string(), false),
            (PathBuf::from("/tmp/notes.md"), "notes.md".to_string(), false),
        ];
        let cfg = MultiRenameConfig {
            find_pattern: String::new(),
            replace_pattern: "[C]_[n]_[E]".to_string(),
            counter_start: 10,
            counter_step: 5,
            counter_digits: 3,
            ..Default::default()
        };
        let previews = compute_rename_previews(&items, &cfg);
        assert_eq!(previews[0].new_name, "010_doc_txt.txt");
        assert_eq!(previews[1].new_name, "015_notes_md.md");
    }

    #[test]
    fn test_title_case_lower_and_ext_upper() {
        let items = vec![
            (PathBuf::from("/tmp/hello_world-test file.jpg"), "hello_world-test file.jpg".to_string(), false),
        ];
        let cfg_title = MultiRenameConfig {
            case_transform: CaseTransform::Title,
            ext_transform: ExtTransform::Upper,
            ..Default::default()
        };
        let previews = compute_rename_previews(&items, &cfg_title);
        assert_eq!(previews[0].new_name, "Hello_World-Test File.JPG");

        let cfg_lower = MultiRenameConfig {
            case_transform: CaseTransform::Lower,
            ext_transform: ExtTransform::Keep,
            ..Default::default()
        };
        let upper_items = vec![
            (PathBuf::from("/tmp/FOO.Bar"), "FOO.Bar".to_string(), false),
        ];
        let previews_lower = compute_rename_previews(&upper_items, &cfg_lower);
        assert_eq!(previews_lower[0].new_name, "foo.Bar");
    }

    #[test]
    fn test_directories_and_dotfiles_preserve_stem() {
        let items = vec![
            (PathBuf::from("/tmp/archive.v1.2"), "archive.v1.2".to_string(), true),
            (PathBuf::from("/tmp/.gitignore"), ".gitignore".to_string(), false),
            (PathBuf::from("/tmp/trailing."), "trailing.".to_string(), false),
        ];
        let cfg = MultiRenameConfig {
            case_transform: CaseTransform::Upper,
            ext_transform: ExtTransform::Lower,
            ..Default::default()
        };
        let previews = compute_rename_previews(&items, &cfg);
        assert_eq!(previews[0].new_name, "ARCHIVE.V1.2");
        assert_eq!(previews[1].new_name, ".GITIGNORE");
        assert_eq!(previews[2].new_name, "TRAILING.");
    }

    #[test]
    fn test_collision_detection_case_insensitive() {
        let items = vec![
            (PathBuf::from("/tmp/a.txt"), "a.txt".to_string(), false),
            (PathBuf::from("/tmp/b.txt"), "b.txt".to_string(), false),
            (PathBuf::from("/tmp/c.txt"), "c.txt".to_string(), false),
        ];
        let cfg = MultiRenameConfig {
            find_pattern: String::new(),
            replace_pattern: "same".to_string(),
            ..Default::default()
        };
        let previews = compute_rename_previews(&items, &cfg);
        assert!(!previews[0].has_collision);
        assert!(previews[1].has_collision);
        assert!(previews[2].has_collision);
    }

    #[test]
    fn test_no_change_and_counter_saturating_add() {
        let items = vec![
            (PathBuf::from("/tmp/a.txt"), "a.txt".to_string(), false),
            (PathBuf::from("/tmp/b.txt"), "b.txt".to_string(), false),
        ];
        let cfg_noop = MultiRenameConfig::default();
        let previews = compute_rename_previews(&items, &cfg_noop);
        assert!(previews.iter().all(|p| !p.has_change && !p.has_collision));

        let cfg_overflow = MultiRenameConfig {
            replace_pattern: "[N]_[C]".to_string(),
            counter_start: u32::MAX,
            counter_step: 10,
            counter_digits: 1,
            ..Default::default()
        };
        let overflow_previews = compute_rename_previews(&items, &cfg_overflow);
        assert_eq!(overflow_previews[0].new_name, format!("a_{}.txt", u32::MAX));
        assert_eq!(overflow_previews[1].new_name, format!("b_{}.txt", u32::MAX));
    }

    #[test]
    fn test_execute_local_renames_skips_unchanged_and_collisions() {
        let dir = std::env::temp_dir().join(format!(
            "ruster_rename_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let f1 = dir.join("old.txt");
        let f2 = dir.join("keep.txt");
        let f3 = dir.join("dup.txt");
        fs::write(&f1, "1").unwrap();
        fs::write(&f2, "2").unwrap();
        fs::write(&f3, "3").unwrap();

        let previews = vec![
            RenamePreview {
                original_name: "old.txt".to_string(),
                new_name: "new.txt".to_string(),
                path: f1.clone(),
                is_dir: false,
                has_change: true,
                has_collision: false,
            },
            RenamePreview {
                original_name: "keep.txt".to_string(),
                new_name: "keep.txt".to_string(),
                path: f2.clone(),
                is_dir: false,
                has_change: false,
                has_collision: false,
            },
            RenamePreview {
                original_name: "dup.txt".to_string(),
                new_name: "new.txt".to_string(),
                path: f3.clone(),
                is_dir: false,
                has_change: true,
                has_collision: true,
            },
        ];

        let count = execute_local_renames(&previews).unwrap();
        assert_eq!(count, 1);
        assert!(!f1.exists());
        assert!(dir.join("new.txt").exists());
        assert!(f2.exists());
        assert!(f3.exists());

        // Missing source file returns Err
        let err = execute_local_renames(&[RenamePreview {
            original_name: "missing.txt".to_string(),
            new_name: "target.txt".to_string(),
            path: dir.join("missing.txt"),
            is_dir: false,
            has_change: true,
            has_collision: false,
        }]);
        assert!(err.is_err());

        let _ = fs::remove_dir_all(&dir);
    }
}
