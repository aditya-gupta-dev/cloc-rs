mod language;
mod parser;
mod scanner;
mod stats;

use clap::Parser;
use comfy_table::{Cell, Color, Table};
use language::Config;
use scanner::scan;
use stats::Stats;
use std::time::Instant;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Files or directories to scan
    #[arg(required = true)]
    paths: Vec<String>,
    /// Ignore files that are in .gitignore
    #[arg(long)]
    use_gitignore: bool,
}

fn main() {
    let args = Args::parse();
    let config = Config::default();

    let start = Instant::now();
    let stats_map = scan(&args.paths, &config, args.use_gitignore);
    let duration = start.elapsed();

    let mut total = Stats::default();
    let mut table = Table::new();
    table.set_header(vec!["Language", "Files", "Lines", "Blank", "Comment", "Code"]);

    // Sort by language name for consistent output
    let mut sorted_stats: Vec<_> = stats_map.into_iter().collect();
    sorted_stats.sort_by_key(|(lang, _)| lang.name());

    for (lang, stats) in sorted_stats {
        total += stats.clone();
        let lines = stats.blank + stats.comment + stats.code;
        table.add_row(vec![
            Cell::new(lang.name()).fg(Color::Green),
            Cell::new(stats.files.to_string()),
            Cell::new(lines.to_string()),
            Cell::new(stats.blank.to_string()),
            Cell::new(stats.comment.to_string()).fg(Color::DarkGrey),
            Cell::new(stats.code.to_string()).fg(Color::Cyan),
        ]);
    }

    let total_lines = total.blank + total.comment + total.code;
    table.add_row(vec![
        Cell::new("Total").fg(Color::Yellow),
        Cell::new(total.files.to_string()).fg(Color::Yellow),
        Cell::new(total_lines.to_string()).fg(Color::Yellow),
        Cell::new(total.blank.to_string()).fg(Color::Yellow),
        Cell::new(total.comment.to_string()).fg(Color::Yellow),
        Cell::new(total.code.to_string()).fg(Color::Yellow),
    ]);

    println!("{}", table);
    println!("Time: {:.2?}", duration);
}
