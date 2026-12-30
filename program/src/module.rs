//! The game code as a library that the setup made (`prepare.rs`) and `setup/glue.c` joins with the runtime.

use std::path::Path;

use kirikae_rt::Entry;

/// The runtime's functions the game code calls, in the order of the jumps in `setup/glue.c`.
const NAMES: [&str; 11] = [
    "kirikae_svc",
    "kirikae_undefined",
    "kirikae_call_indirect",
    "kirikae_call_site",
    "kirikae_tail_site",
    "kirikae_poll_slow",
    "kirikae_sysreg",
    "kirikae_set_sysreg",
    "kirikae_op",
    "kirikae_simd",
    "kirikae_store_exclusive",
];

type Bind = unsafe extern "C" fn(*const *const u8, *const u8, *mut u64) -> *const Entry;

pub fn load(file: &Path) -> Result<&'static [Entry], String> {
    let helpers = kirikae_rt::abi::helpers();
    let address = |name: &str| helpers.iter().find(|h| h.0 == name).map(|h| h.1).ok_or_else(|| format!("no {name}"));
    let jumps = NAMES.iter().map(|n| address(n)).collect::<Result<Vec<_>, _>>()?;
    let table = address("kirikae_rsqrt_table")?;
    let bind = crate::system::library_function(file, c"kirikae_bind")?;
    let mut count = 0;
    // SAFETY: `prepare::check_ready` has found that this program's setup made the library, so `kirikae_bind` is
    // the function in setup/glue.c and `Entry` the layout its table has. The library is never unloaded.
    let entries = unsafe {
        let bind: Bind = std::mem::transmute(bind);
        let first = bind(jumps.as_ptr(), table, &mut count);
        std::slice::from_raw_parts(first, count as usize)
    };
    let places = || entries.iter().map(|e| e.func as usize);
    if let (Some(low), Some(high)) = (places().min(), places().max()) {
        kirikae_rt::fault::add_code_range(low..high + 0x1_0000);
    }
    Ok(entries)
}
