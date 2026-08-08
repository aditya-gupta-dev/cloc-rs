use std::ops::AddAssign;

#[derive(Debug, Default, Clone)]
pub struct Stats {
    pub files: usize,
    pub blank: usize,
    pub comment: usize,
    pub code: usize,
}

impl AddAssign for Stats {
    fn add_assign(&mut self, other: Self) {
        self.files += other.files;
        self.blank += other.blank;
        self.comment += other.comment;
        self.code += other.code;
    }
}
