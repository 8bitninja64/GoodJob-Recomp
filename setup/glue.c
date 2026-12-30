// Joins the recompiled game code with the program that loads it (program/src/module.rs). The game code calls
// eleven functions of the runtime and reads one table; here they are jumps through addresses that
// `kirikae_bind` fills in. tools/build_program.py compiles this file, so a player's PC only links.
#define JUMP(name, index) __attribute__((naked)) void name(void) { __asm__("jmpq *kirikae_jumps+8*" #index "(%rip)"); }

#ifdef _WIN32
#define EXPORT __declspec(dllexport)
int _fltused;
#else
#define EXPORT __attribute__((visibility("default")))
#endif
#define HIDDEN __attribute__((visibility("hidden")))

enum { JUMPS = 11, TABLE = 768 };
HIDDEN const void *volatile kirikae_jumps[JUMPS];
HIDDEN volatile unsigned char kirikae_rsqrt_table[TABLE];

// In the order of NAMES in program/src/module.rs.
JUMP(kirikae_svc, 0)
JUMP(kirikae_undefined, 1)
JUMP(kirikae_call_indirect, 2)
JUMP(kirikae_call_site, 3)
JUMP(kirikae_tail_site, 4)
JUMP(kirikae_poll_slow, 5)
JUMP(kirikae_sysreg, 6)
JUMP(kirikae_set_sysreg, 7)
JUMP(kirikae_op, 8)
JUMP(kirikae_simd, 9)
JUMP(kirikae_store_exclusive, 10)

struct entry { unsigned long long address; void *function; };
extern HIDDEN const struct entry kirikae_entries[];
extern HIDDEN const unsigned long long kirikae_entry_count;

EXPORT const struct entry *kirikae_bind(const void *const *jumps, const unsigned char *table, unsigned long long *count) {
  for (int i = 0; i < JUMPS; i++) kirikae_jumps[i] = jumps[i];
  for (int i = 0; i < TABLE; i++) kirikae_rsqrt_table[i] = table[i];
  *count = kirikae_entry_count;
  return kirikae_entries;
}
