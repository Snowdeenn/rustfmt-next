//! Real-world graphics/allocator sources; see tests/corpus/README.md for licenses.
use formatter_config::Config;
use formatter_core::{format, validate};
#[test]
fn real_world_graphics_and_allocator_corpus()
{
    for source in [
        include_str!("corpus/ash/source.rs"),
        include_str!("corpus/allocator-api2/source.rs"),
    ]
    {
        for preset in ["default", "systems", "compact", "preserve"]
        {
            let mut c = Config::preset(preset).unwrap();
            c.backend.rustfmt = false;
            let out = format(source, &c)
                .unwrap_or_else(|e| panic!("{preset}: {e}"));
            assert_eq!(format(&out, &c).unwrap(), out);
            // This corpus has no numeric normalization candidates: strict tokens agree.
            validate(source, &out, "corpus").unwrap();
        }
    }
}
