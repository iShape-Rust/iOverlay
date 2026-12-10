use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use std::{fs, path::PathBuf};

pub(crate) type HierarchyTest = Vec<Vec<Vec<[i32; 2]>>>;

pub(crate) struct HierarchyResource {
    #[cfg(not(target_arch = "wasm32"))]
    files: Vec<(usize, PathBuf)>,
    pub(crate) count: usize,
    tests: HashMap<usize, HierarchyTest>,
}

impl HierarchyResource {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn with_path(folder: &str) -> Self {
        let mut files: Vec<_> = match fs::read_dir(folder) {
            Ok(entries) => entries
                .filter_map(|entry| {
                    let path = entry.ok()?.path();
                    let name = path.file_name()?.to_str()?;
                    let number = name.strip_prefix("test_")?.strip_suffix(".json")?;
                    if !path.is_file() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
                        return None;
                    }
                    Some((number.parse::<usize>().ok()?, path))
                })
                .collect(),
            Err(error) => {
                eprintln!("Failed to read {folder}: {error}");
                Vec::new()
            }
        };
        files.sort_unstable();
        Self {
            count: files.len(),
            files,
            tests: HashMap::new(),
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn with_content(content: &str) -> Self {
        let fixtures: Vec<HierarchyTest> = serde_json::from_str(content).unwrap_or_else(|error| {
            eprintln!("Failed to parse hierarchy tests: {error}");
            Vec::new()
        });
        Self {
            count: fixtures.len(),
            tests: fixtures.into_iter().enumerate().collect(),
        }
    }

    pub(crate) fn test_number(&self, index: usize) -> usize {
        #[cfg(not(target_arch = "wasm32"))]
        return self.files[index].0;

        #[cfg(target_arch = "wasm32")]
        index
    }

    pub(crate) fn load(&mut self, index: usize) -> Option<HierarchyTest> {
        if let Some(test) = self.tests.get(&index) {
            return Some(test.clone());
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (_, path) = self.files.get(index)?;
            let contents = fs::read_to_string(path)
                .map_err(|error| eprintln!("Failed to read {}: {error}", path.display()))
                .ok()?;
            let test: HierarchyTest = serde_json::from_str(&contents)
                .map_err(|error| eprintln!("Failed to parse {}: {error}", path.display()))
                .ok()?;
            self.tests.insert(index, test.clone());
            Some(test)
        }
        #[cfg(target_arch = "wasm32")]
        None
    }
}
