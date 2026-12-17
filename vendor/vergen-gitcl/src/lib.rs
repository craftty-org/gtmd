pub struct Emitter;
impl Default for Emitter {
    fn default() -> Self { Self }
}
impl Emitter {
    pub fn add_instructions<T>(&mut self, _t: &T) -> Result<&mut Self, Box<dyn std::error::Error>> {
        Ok(self)
    }
    pub fn emit(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }
}

#[derive(Default)]
pub struct BuildBuilder;
impl BuildBuilder {
    pub fn build_timestamp(&mut self) -> &mut Self { self }
    pub fn build(&self) -> Result<Build, Box<dyn std::error::Error>> { Ok(Build) }
}
pub struct Build;

#[derive(Default)]
pub struct GitclBuilder;
impl GitclBuilder {
    pub fn sha(&mut self, _short: bool) -> &mut Self { self }
    pub fn build(&self) -> Result<Gitcl, Box<dyn std::error::Error>> { Ok(Gitcl) }
}
pub struct Gitcl;
