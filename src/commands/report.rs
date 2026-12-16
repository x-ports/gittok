#[derive(Default)]
pub struct Reporter {
    failures: usize,
    warnings: usize,
}

impl Reporter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn ok(&self, message: impl AsRef<str>) {
        println!("[ok]   {}", message.as_ref());
    }

    pub fn warn(&mut self, message: impl AsRef<str>) {
        self.warnings += 1;
        println!("[warn] {}", message.as_ref());
    }

    pub fn fail(&mut self, message: impl AsRef<str>) {
        self.failures += 1;
        println!("[fail] {}", message.as_ref());
    }

    pub fn failures(&self) -> usize {
        self.failures
    }

    pub fn warnings(&self) -> usize {
        self.warnings
    }
}
