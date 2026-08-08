use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    C,
    Cpp,
    Rust,
    Python,
    Java,
    JavaScript,
    TypeScript,
    Go,
    Ruby,
    Shell,
    Html,
    Css,
}

impl Language {
    pub fn name(&self) -> &'static str {
        match self {
            Language::C => "C",
            Language::Cpp => "C++",
            Language::Rust => "Rust",
            Language::Python => "Python",
            Language::Java => "Java",
            Language::JavaScript => "JavaScript",
            Language::TypeScript => "TypeScript",
            Language::Go => "Go",
            Language::Ruby => "Ruby",
            Language::Shell => "Shell",
            Language::Html => "HTML",
            Language::Css => "CSS",
        }
    }

    pub fn single_line_comments(&self) -> Vec<&'static str> {
        match self {
            Language::C | Language::Cpp | Language::Rust | Language::Java | Language::JavaScript | Language::TypeScript | Language::Go => vec!["//"],
            Language::Python | Language::Ruby | Language::Shell => vec!["#"],
            Language::Html | Language::Css => vec![],
        }
    }

    pub fn multi_line_comments(&self) -> Vec<(&'static str, &'static str)> {
        match self {
            Language::C | Language::Cpp | Language::Rust | Language::Java | Language::JavaScript | Language::TypeScript | Language::Go | Language::Css => vec![("/*", "*/")],
            Language::Html => vec![("<!--", "-->")],
            Language::Python => vec![("\"\"\"", "\"\"\""), ("'''", "'''")],
            Language::Ruby => vec![("=begin", "=end")],
            Language::Shell => vec![],
        }
    }
}

pub struct Config {
    pub ext_to_lang: HashMap<&'static str, Language>,
}

impl Config {
    pub fn default() -> Self {
        let mut ext_to_lang = HashMap::new();
        ext_to_lang.insert("c", Language::C);
        ext_to_lang.insert("h", Language::C);
        ext_to_lang.insert("cpp", Language::Cpp);
        ext_to_lang.insert("hpp", Language::Cpp);
        ext_to_lang.insert("cc", Language::Cpp);
        ext_to_lang.insert("cxx", Language::Cpp);
        ext_to_lang.insert("rs", Language::Rust);
        ext_to_lang.insert("py", Language::Python);
        ext_to_lang.insert("java", Language::Java);
        ext_to_lang.insert("js", Language::JavaScript);
        ext_to_lang.insert("jsx", Language::JavaScript);
        ext_to_lang.insert("ts", Language::TypeScript);
        ext_to_lang.insert("tsx", Language::TypeScript);
        ext_to_lang.insert("go", Language::Go);
        ext_to_lang.insert("rb", Language::Ruby);
        ext_to_lang.insert("sh", Language::Shell);
        ext_to_lang.insert("html", Language::Html);
        ext_to_lang.insert("htm", Language::Html);
        ext_to_lang.insert("css", Language::Css);
        Self { ext_to_lang }
    }
}
