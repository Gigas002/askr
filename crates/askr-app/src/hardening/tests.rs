use rustix::process::{DumpableBehavior, Resource, dumpable_behavior, getrlimit};

use super::*;

#[test]
fn forbid_dumps_disables_core_and_dumpable() {
    forbid_dumps().unwrap();
    assert_eq!(dumpable_behavior().unwrap(), DumpableBehavior::NotDumpable);
    let lim = getrlimit(Resource::Core);
    assert_eq!(lim.current, Some(0));
    assert_eq!(lim.maximum, Some(0));
}
