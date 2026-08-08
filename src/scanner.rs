use crate::language::{Config, Language};
use crate::parser::parse_file;
use crate::stats::Stats;
use ignore::WalkBuilder;
use rayon::prelude::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub fn scan(paths: &[String], config: &Config, use_gitignore: bool) -> HashMap<Language, Stats> {
    let mut walk_builder = WalkBuilder::new(&paths[0]);
    
    if !use_gitignore {
        walk_builder.git_ignore(false);
        walk_builder.ignore(false);
        walk_builder.git_global(false);
        walk_builder.git_exclude(false);
    }
    for path in paths.iter().skip(1) {
        walk_builder.add(path);
    }

    let files: Vec<(PathBuf, Language)> = walk_builder
        .build()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().map_or(false, |ft| ft.is_file()))
        .filter_map(|entry| {
            let path = entry.path();
            if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                if let Some(&lang) = config.ext_to_lang.get(ext) {
                    return Some((path.to_path_buf(), lang));
                }
            }
            None
        })
        .collect();

    let results: Vec<(Language, Stats)> = files
        .into_par_iter()
        .filter_map(|(path, lang)| {
            parse_file(&path, lang).ok().map(|stats| (lang, stats))
        })
        .collect();

    let mut aggregated_stats: HashMap<Language, Stats> = HashMap::new();
    for (lang, stats) in results {
        let entry = aggregated_stats.entry(lang).or_default();
        *entry += stats;
    }

    aggregated_stats
}
