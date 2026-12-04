use super::LinkSource;
use linkunbound_core::Origin;

pub fn link_source<S: LinkSource>(system: &S) {
    let _watching = system.watch();
    let nobody = Origin::named("linkunbound-conformance-no-such-app");
    assert_eq!(system.program_of(&nobody), None);
    let _ = system.clicked_in();
}
