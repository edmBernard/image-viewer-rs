use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::path::Path;

use regex::Regex;

// A cell's pattern: where to search, the full tail after radix, and regex.
#[derive(Debug, Clone)]
pub struct CellPattern {
    pub directory: String,
    pub tail: String,
    pub regex_str: String,
    // regex_str compiled once; None when invalid, the cell then matches nothing
    regex: Option<Regex>,
}

impl CellPattern {
    pub fn new(directory: String, tail: String, regex_str: String) -> Self {
        let regex = match Regex::new(&regex_str) {
            Ok(re) => Some(re),
            Err(e) => {
                println!("Invalid regex '{}': {}", regex_str, e);
                None
            }
        };
        CellPattern {
            directory,
            tail,
            regex_str,
            regex,
        }
    }

    // The radix captured from `filename`, if it matches this cell
    fn capture_radix<'a>(&self, filename: &'a str) -> Option<&'a str> {
        let caps = self.regex.as_ref()?.captures(filename)?;
        Some(caps.get(1)?.as_str())
    }
}

// Result of analyzing a batch of filenames.
#[derive(Debug, Clone)]
pub struct ExtractionResult {
    pub radix: String,
    pub cell_patterns: Vec<CellPattern>,
}

struct InputPattern<'a> {
    directory: String,
    filename: &'a str,
}

fn longest_common_prefix(strings: &[&str]) -> String {
    if strings.is_empty() {
        return String::new();
    }
    let first = strings[0].as_bytes();
    let mut len = first.len();
    for s in &strings[1..] {
        let b = s.as_bytes();
        len = len.min(b.len());
        for i in 0..len {
            if first[i] != b[i] {
                len = i;
                break;
            }
        }
    }
    strings[0][..len].to_string()
}

// Core algorithm: find common prefix across filenames, determine radix boundary,
// then derive per-cell tails and regexes.
// Each cell stores its full tail (separator + label + extension) so mixed extensions work.
// Returns None if < 2 files or no common structure.
#[cfg(test)]
fn extract_patterns(filenames: &[&str]) -> Option<ExtractionResult> {
    let inputs: Vec<InputPattern> = filenames
        .iter()
        .map(|filename| InputPattern {
            directory: String::new(),
            filename,
        })
        .collect();
    extract_patterns_from_inputs(&inputs)
}

pub fn extract_patterns_from_paths(paths: &[&Path]) -> Option<ExtractionResult> {
    let mut inputs = Vec::new();
    for path in paths {
        let filename = path.file_name().and_then(|filename| filename.to_str())?;
        let directory = path
            .parent()
            .map(|dir| dir.to_string_lossy().to_string())
            .unwrap_or_default();
        inputs.push(InputPattern { directory, filename });
    }
    extract_patterns_from_inputs(&inputs)
}

fn extract_patterns_from_inputs(inputs: &[InputPattern]) -> Option<ExtractionResult> {
    if inputs.len() < 2 {
        return None;
    }

    let filenames: Vec<&str> = inputs.iter().map(|input| input.filename).collect();

    let raw_prefix = longest_common_prefix(&filenames);
    if raw_prefix.is_empty() {
        return None;
    }

    let sep_chars: &[char] = &['_', '-', '.'];

    // Check chars immediately after the prefix in each filename
    let all_non_sep = filenames
        .iter()
        .all(|f| f[raw_prefix.len()..].starts_with(|c: char| !sep_chars.contains(&c)));

    let radix = if all_non_sep {
        // We're mid-word (e.g. prefix="frame001_v" from v1/v2), walk back to last separator
        let pos = raw_prefix.rfind(sep_chars)?;
        &raw_prefix[..pos]
    } else {
        // At least one file has a separator right after prefix → prefix IS the radix
        &raw_prefix
    };

    if radix.is_empty() {
        return None;
    }

    let mut cell_patterns = Vec::new();
    for input in inputs {
        let f = input.filename;
        let tail = &f[radix.len()..];
        let regex_str = format!("^(.*){}$", regex::escape(tail));
        cell_patterns.push(CellPattern::new(input.directory.clone(), tail.to_string(), regex_str));
    }

    // Verify cells are distinct. Identical tails are allowed when the source directories differ.
    let unique_cells: BTreeSet<(&str, &str)> = cell_patterns
        .iter()
        .map(|c| (c.directory.as_str(), c.tail.as_str()))
        .collect();
    if unique_cells.len() != cell_patterns.len() {
        return None;
    }

    Some(ExtractionResult {
        radix: radix.to_string(),
        cell_patterns,
    })
}

fn pattern_directory<'a>(default_directory: &'a Path, cell_pattern: &'a CellPattern) -> &'a Path {
    if cell_pattern.directory.is_empty() {
        default_directory
    } else {
        Path::new(&cell_pattern.directory)
    }
}

// Flat read_dir of each cell's directory (each directory read once), matching every filename
// against the cell regexes. Calls `on_match(cell_idx, radix, directory, filename)` for each hit.
// Cells with an invalid regex are skipped.
fn for_each_match(
    default_directory: &Path,
    cell_patterns: &[CellPattern],
    mut on_match: impl FnMut(usize, &str, &Path, &str),
) {
    let mut patterns_by_directory: HashMap<&Path, Vec<usize>> = HashMap::new();
    for (cell_idx, cell_pattern) in cell_patterns.iter().enumerate() {
        if cell_pattern.regex.is_none() {
            continue;
        }
        let directory = pattern_directory(default_directory, cell_pattern);
        patterns_by_directory.entry(directory).or_default().push(cell_idx);
    }

    for (directory, cells) in patterns_by_directory {
        let Ok(entries) = std::fs::read_dir(directory) else {
            continue;
        };
        for entry in entries {
            let Ok(entry) = entry else { continue };
            let file_name = entry.file_name();
            let Some(name) = file_name.to_str() else {
                continue;
            };
            for &cell_idx in &cells {
                let Some(radix) = cell_patterns[cell_idx].capture_radix(name) else {
                    continue;
                };
                on_match(cell_idx, radix, directory, name);
            }
        }
    }
}

// Collect unique radixes (sorted).
// Only keeps radixes that match every cell pattern, so navigating always gives a complete set:
// with 4 cells, images that only exist in 2 versions are skipped. This also filters out false
// positives from broad regexes (e.g. "^(.*)\.jpg$" matching every .jpg file).
pub fn scan_radixes(directory: &Path, cell_patterns: &[CellPattern]) -> Vec<String> {
    // Track which cell indices each radix matches
    let mut radix_cells: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for_each_match(directory, cell_patterns, |cell_idx, radix, _, _| {
        radix_cells.entry(radix.to_string()).or_default().insert(cell_idx);
    });

    let mut radixes = Vec::new();
    for (radix, cells) in radix_cells {
        if cells.len() == cell_patterns.len() {
            radixes.push(radix);
        }
    }
    radixes
}

// For a given radix, find the matching file for each cell by applying the regex against
// directory entries. This works even when the user has manually edited the regex patterns.
// Returns None for cells where no matching file is found.
pub fn resolve_files_for_radix(directory: &Path, radix: &str, cell_patterns: &[CellPattern]) -> Vec<Option<String>> {
    let mut result: Vec<Option<String>> = vec![None; cell_patterns.len()];
    for_each_match(directory, cell_patterns, |cell_idx, matched_radix, dir, name| {
        if matched_radix == radix && result[cell_idx].is_none() {
            result[cell_idx] = Some(dir.join(name).to_string_lossy().to_string());
        }
    });
    result
}

// Given a single filename, find the radix (set identifier) it belongs to by matching it
// against the cell patterns. Returns the first radix captured by any matching cell regex.
// Used by drag-to-switch mode to jump to the set a dropped image belongs to.
pub fn match_radix(filename: &str, cell_patterns: &[CellPattern]) -> Option<String> {
    for cell_pattern in cell_patterns {
        if let Some(radix) = cell_pattern.capture_radix(filename) {
            return Some(radix.to_string());
        }
    }
    None
}

#[cfg(test)]
fn extract_radix_from_filename(regex_str: &str, filename: &str) -> Option<String> {
    let re = Regex::new(regex_str).ok()?;
    let caps = re.captures(filename)?;
    caps.get(1).map(|m| m.as_str().to_string())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    // -- Pattern extraction --

    #[test]
    fn two_variants_same_ext() {
        let result = extract_patterns(&["shot_001_diffuse.jpg", "shot_001_specular.jpg"]).unwrap();
        assert_eq!(result.radix, "shot_001");
        assert_eq!(result.cell_patterns.len(), 2);
        assert_eq!(result.cell_patterns[0].tail, "_diffuse.jpg");
        assert_eq!(result.cell_patterns[1].tail, "_specular.jpg");
    }

    #[test]
    fn mixed_extensions_with_bare_radix() {
        let result = extract_patterns(&["shot_001.jpg", "shot_001_diffuse.tiff", "shot_001_specular.jpeg"]).unwrap();
        assert_eq!(result.radix, "shot_001");
        assert_eq!(result.cell_patterns.len(), 3);
        assert_eq!(result.cell_patterns[0].tail, ".jpg");
        assert_eq!(result.cell_patterns[1].tail, "_diffuse.tiff");
        assert_eq!(result.cell_patterns[2].tail, "_specular.jpeg");
    }

    #[test]
    fn version_suffix() {
        let result = extract_patterns(&["frame001_v1.jpg", "frame001_v2.jpg"]).unwrap();
        assert_eq!(result.radix, "frame001");
    }

    #[test]
    fn dash_separator() {
        let result = extract_patterns(&["img-001-left.png", "img-001-right.png"]).unwrap();
        assert_eq!(result.radix, "img-001");
    }

    #[test]
    fn three_variants_same_ext() {
        let result =
            extract_patterns(&["render_042_beauty.exr", "render_042_depth.exr", "render_042_normal.exr"]).unwrap();
        assert_eq!(result.radix, "render_042");
        assert_eq!(result.cell_patterns.len(), 3);
    }

    #[test]
    fn single_file_returns_none() {
        assert!(extract_patterns(&["shot_001_diffuse.jpg"]).is_none());
    }

    #[test]
    fn no_separator_between_radix_and_variant() {
        let result = extract_patterns(&["frame001.jpg", "frame001v2.jpg"]).unwrap();
        assert_eq!(result.radix, "frame001");
        assert_eq!(result.cell_patterns[0].tail, ".jpg");
        assert_eq!(result.cell_patterns[1].tail, "v2.jpg");
    }

    #[test]
    fn no_common_structure_returns_none() {
        assert!(extract_patterns(&["abc.png", "xyz.jpg"]).is_none());
    }

    // -- Regex matching --

    #[test]
    fn regex_matches_different_radix() {
        let result = extract_patterns(&["shot_001_diffuse.jpg", "shot_001_specular.jpg"]).unwrap();
        let radix = extract_radix_from_filename(&result.cell_patterns[0].regex_str, "shot_042_diffuse.jpg");
        assert_eq!(radix, Some("shot_042".to_string()));
    }

    #[test]
    fn regex_matches_mixed_ext() {
        let result = extract_patterns(&["shot_001.jpg", "shot_001_diffuse.tiff", "shot_001_specular.jpeg"]).unwrap();
        let radix = extract_radix_from_filename(&result.cell_patterns[1].regex_str, "shot_042_diffuse.tiff");
        assert_eq!(radix, Some("shot_042".to_string()));
    }

    #[test]
    fn regex_rejects_unrelated_file() {
        let result = extract_patterns(&["shot_001_diffuse.jpg", "shot_001_specular.jpg"]).unwrap();
        let radix = extract_radix_from_filename(&result.cell_patterns[0].regex_str, "photo_holiday.png");
        assert!(radix.is_none());
    }

    // -- Drag-to-switch radix matching --

    #[test]
    fn match_radix_finds_set_from_any_cell() {
        let result = extract_patterns(&["shot_001_diffuse.jpg", "shot_001_specular.jpg"]).unwrap();
        // A dropped file matching the second cell still resolves to the right radix.
        assert_eq!(
            match_radix("shot_042_specular.jpg", &result.cell_patterns),
            Some("shot_042".to_string())
        );
    }

    #[test]
    fn match_radix_rejects_unrelated_file() {
        let result = extract_patterns(&["shot_001_diffuse.jpg", "shot_001_specular.jpg"]).unwrap();
        assert!(match_radix("photo_holiday.png", &result.cell_patterns).is_none());
    }

    // -- Directory scanning (temp dir with test files) --

    #[test]
    fn scan_finds_radixes_same_ext() {
        let dir = tempfile::tempdir().unwrap();
        for radix in &["shot_001", "shot_002", "shot_003"] {
            for tail in &["_diffuse.jpg", "_specular.jpg"] {
                fs::write(dir.path().join(format!("{}{}", radix, tail)), b"").unwrap();
            }
        }
        fs::write(dir.path().join("unrelated.txt"), b"").unwrap();

        let result = extract_patterns(&["shot_001_diffuse.jpg", "shot_001_specular.jpg"]).unwrap();
        let radixes = scan_radixes(dir.path(), &result.cell_patterns);
        assert_eq!(radixes, vec!["shot_001", "shot_002", "shot_003"]);
    }

    #[test]
    fn scan_finds_radixes_mixed_ext() {
        let dir = tempfile::tempdir().unwrap();
        for radix in &["shot_001", "shot_002", "shot_003"] {
            for tail in &[".jpg", "_diffuse.tiff", "_specular.jpeg"] {
                fs::write(dir.path().join(format!("{}{}", radix, tail)), b"").unwrap();
            }
        }
        fs::write(dir.path().join("unrelated.txt"), b"").unwrap();

        let result = extract_patterns(&["shot_001.jpg", "shot_001_diffuse.tiff", "shot_001_specular.jpeg"]).unwrap();
        let radixes = scan_radixes(dir.path(), &result.cell_patterns);
        assert_eq!(radixes, vec!["shot_001", "shot_002", "shot_003"]);
    }

    #[test]
    fn scan_single_cell_match_filtered_out() {
        let dir = tempfile::tempdir().unwrap();
        // Only one cell matches → radix should be filtered out
        fs::write(dir.path().join("shot_003_diffuse.jpg"), b"").unwrap();

        let result = extract_patterns(&["shot_001_diffuse.jpg", "shot_001_specular.jpg"]).unwrap();
        let radixes = scan_radixes(dir.path(), &result.cell_patterns);
        assert!(radixes.is_empty());
    }

    #[test]
    fn scan_partial_match_filtered_out() {
        let dir = tempfile::tempdir().unwrap();
        // 2 out of 3 cells match → incomplete set, radix should be filtered out
        fs::write(dir.path().join("shot_003.jpg"), b"").unwrap();
        fs::write(dir.path().join("shot_003_diffuse.tiff"), b"").unwrap();
        // shot_003_specular.jpeg is missing

        let result = extract_patterns(&["shot_001.jpg", "shot_001_diffuse.tiff", "shot_001_specular.jpeg"]).unwrap();
        let radixes = scan_radixes(dir.path(), &result.cell_patterns);
        assert!(radixes.is_empty());
    }

    #[test]
    fn scan_keeps_only_complete_sets() {
        let dir = tempfile::tempdir().unwrap();
        // Every image has v1/v2, only img_002 and img_004 also have v3/v4
        for radix in &["img_001", "img_002", "img_003", "img_004"] {
            for tail in &["_v1.jpg", "_v2.jpg"] {
                fs::write(dir.path().join(format!("{}{}", radix, tail)), b"").unwrap();
            }
        }
        for radix in &["img_002", "img_004"] {
            for tail in &["_v3.jpg", "_v4.jpg"] {
                fs::write(dir.path().join(format!("{}{}", radix, tail)), b"").unwrap();
            }
        }

        let four = extract_patterns(&["img_002_v1.jpg", "img_002_v2.jpg", "img_002_v3.jpg", "img_002_v4.jpg"]).unwrap();
        assert_eq!(
            scan_radixes(dir.path(), &four.cell_patterns),
            vec!["img_002", "img_004"]
        );

        // Reviewing only 2 versions still walks through every image
        let two = extract_patterns(&["img_002_v1.jpg", "img_002_v2.jpg"]).unwrap();
        assert_eq!(
            scan_radixes(dir.path(), &two.cell_patterns),
            vec!["img_001", "img_002", "img_003", "img_004"]
        );
    }

    #[test]
    fn scan_uses_cell_directories() {
        let dir = tempfile::tempdir().unwrap();
        let left_dir = dir.path().join("left");
        let right_dir = dir.path().join("right");
        fs::create_dir(&left_dir).unwrap();
        fs::create_dir(&right_dir).unwrap();

        fs::write(left_dir.join("shot_001.jpg"), b"").unwrap();
        fs::write(right_dir.join("shot_001.jpg"), b"").unwrap();
        fs::write(left_dir.join("shot_002.jpg"), b"").unwrap();
        fs::write(right_dir.join("shot_002.jpg"), b"").unwrap();
        fs::write(left_dir.join("left_only.jpg"), b"").unwrap();

        let initial_paths = [left_dir.join("shot_001.jpg"), right_dir.join("shot_001.jpg")];
        let path_refs: Vec<&Path> = initial_paths.iter().map(|path| path.as_path()).collect();
        let result = extract_patterns_from_paths(&path_refs).unwrap();

        assert_eq!(result.radix, "shot_001.jpg");
        assert_eq!(result.cell_patterns[0].directory, left_dir.to_string_lossy());
        assert_eq!(result.cell_patterns[1].directory, right_dir.to_string_lossy());

        let radixes = scan_radixes(dir.path(), &result.cell_patterns);
        assert_eq!(radixes, vec!["shot_001.jpg", "shot_002.jpg"]);
    }

    // -- File resolution --

    #[test]
    fn resolve_all_present() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("shot_001_diffuse.jpg"), b"").unwrap();
        fs::write(dir.path().join("shot_001_specular.jpg"), b"").unwrap();

        let result = extract_patterns(&["shot_001_diffuse.jpg", "shot_001_specular.jpg"]).unwrap();
        let files = resolve_files_for_radix(dir.path(), "shot_001", &result.cell_patterns);
        assert!(files[0].is_some());
        assert!(files[1].is_some());
    }

    #[test]
    fn resolve_mixed_ext() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("shot_001.jpg"), b"").unwrap();
        fs::write(dir.path().join("shot_001_diffuse.tiff"), b"").unwrap();
        fs::write(dir.path().join("shot_001_specular.jpeg"), b"").unwrap();

        let result = extract_patterns(&["shot_001.jpg", "shot_001_diffuse.tiff", "shot_001_specular.jpeg"]).unwrap();
        let files = resolve_files_for_radix(dir.path(), "shot_001", &result.cell_patterns);
        assert!(files[0].is_some());
        assert!(files[1].is_some());
        assert!(files[2].is_some());
    }

    #[test]
    fn resolve_missing_cell() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("shot_001_diffuse.jpg"), b"").unwrap();

        let result = extract_patterns(&["shot_001_diffuse.jpg", "shot_001_specular.jpg"]).unwrap();
        let files = resolve_files_for_radix(dir.path(), "shot_001", &result.cell_patterns);
        assert!(files[0].is_some());
        assert!(files[1].is_none());
    }

    #[test]
    fn resolve_uses_cell_directories() {
        let dir = tempfile::tempdir().unwrap();
        let left_dir = dir.path().join("left");
        let right_dir = dir.path().join("right");
        fs::create_dir(&left_dir).unwrap();
        fs::create_dir(&right_dir).unwrap();

        fs::write(left_dir.join("shot_001.jpg"), b"").unwrap();
        fs::write(right_dir.join("shot_001.jpg"), b"").unwrap();
        fs::write(left_dir.join("shot_002.jpg"), b"").unwrap();
        fs::write(right_dir.join("shot_002.jpg"), b"").unwrap();

        let initial_paths = [left_dir.join("shot_001.jpg"), right_dir.join("shot_001.jpg")];
        let path_refs: Vec<&Path> = initial_paths.iter().map(|path| path.as_path()).collect();
        let result = extract_patterns_from_paths(&path_refs).unwrap();

        let files = resolve_files_for_radix(dir.path(), "shot_002.jpg", &result.cell_patterns);
        assert_eq!(
            files[0],
            Some(left_dir.join("shot_002.jpg").to_string_lossy().to_string())
        );
        assert_eq!(
            files[1],
            Some(right_dir.join("shot_002.jpg").to_string_lossy().to_string())
        );
    }
}
