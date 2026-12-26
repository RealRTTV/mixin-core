use crate::Path;
use crate::path_lookup::PathLookup;

pub struct ApplyCtx<P: PathLookup> {
    pub path_lookup: P,
    pub path_prefix: Path,
}

impl<P: PathLookup> ApplyCtx<P> {
    #[must_use]
    pub fn new(path_lookup: P, path_prefix: Path) -> Self {
        Self {
            path_lookup,
            path_prefix,
        }
    }

    #[must_use]
    pub fn finish(mut self) -> Result<P, P::Error> {
        self.path_lookup.save_files()?;
        Ok(self.path_lookup)
    }
}
