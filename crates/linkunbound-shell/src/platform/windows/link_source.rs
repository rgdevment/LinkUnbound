use crate::platform::{Current, LinkSource};
use linkunbound_core::Origin;

impl LinkSource for Current {
    type Watching = ();

    fn watch(&self) {}

    fn clicked_in(&self) -> Option<Origin> {
        linkunbound_win::source_app()
    }

    fn program_of(&self, origin: &Origin) -> Option<String> {
        let front = linkunbound_win::foreground_process_path()?;
        let stem = std::path::Path::new(&front)
            .file_stem()?
            .to_str()?
            .to_lowercase();
        (stem == origin.key).then_some(front)
    }
}
