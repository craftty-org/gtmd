use std::error::Error;

#[derive(Default)]
pub struct Emitter;

impl Emitter {
    pub fn add_instructions<T>(&mut self, _t: &T) -> Result<&mut Self, Box<dyn Error>> {
        Ok(self)
    }
    pub fn emit(&mut self) -> Result<(), Box<dyn Error>> {
        println!("cargo:rustc-env=VERGEN_GIT_SHA=unknown");
        println!("cargo:rustc-env=VERGEN_GIT_COMMIT_DATE=unknown");
        println!("cargo:rustc-env=VERGEN_BUILD_DATE=unknown");
        println!("cargo:rustc-env=VERGEN_GIT_DESCRIBE=unknown");
        println!("cargo:rustc-env=VERGEN_GIT_BRANCH=unknown");
        Ok(())
    }
}

#[derive(Default)]
pub struct BuildBuilder;

impl BuildBuilder {
    pub fn build_timestamp(&mut self, _v: bool) -> &mut Self { self }
    pub fn build_date(&mut self, _v: bool) -> &mut Self { self }
    pub fn build(&self) -> Result<Build, Box<dyn Error>> { Ok(Build) }
}

pub struct Build;

#[derive(Default)]
pub struct GitclBuilder;

impl GitclBuilder {
    pub fn sha(&mut self, _short: bool) -> &mut Self { self }
    pub fn commit_date(&mut self, _v: bool) -> &mut Self { self }
    pub fn branch(&mut self, _v: bool) -> &mut Self { self }
    pub fn commit_timestamp(&mut self, _v: bool) -> &mut Self { self }
    pub fn describe(&mut self, _v: bool, _dirty: bool, _pattern: Option<&str>) -> &mut Self { self }
    pub fn build(&self) -> Result<Gitcl, Box<dyn Error>> { Ok(Gitcl) }
}

pub struct Gitcl;
