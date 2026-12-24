use crate::platform::{AppNames, Current};
use linkunbound_core::{SeenApp, key_read_as, name_read_for, told_apart};

/// A rule saves the program's file; the name the person reads comes with the links seen from it.
impl AppNames for Current {
    fn key_named(&self, said: &str) -> Option<String> {
        key_read_as(&self.told_apart(crate::store().apps_seen()), said)
    }

    fn name_of(&self, saved: &str) -> Option<String> {
        name_read_for(&self.told_apart(crate::store().apps_seen()), saved)
    }

    fn told_apart(&self, seen: Vec<SeenApp>) -> Vec<SeenApp> {
        told_apart(seen)
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::Current;
    use crate::platform::fake::{self, WindowsLike};

    #[test]
    fn it_names_nothing_it_never_saw_like_its_untold_double() {
        fake::names_nothing_like_its_untold_double::<WindowsLike>(&Current);
    }
}
